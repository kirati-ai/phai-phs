//! A whole site (docs/phs.md 1): its pages, parts and layouts found, each page checked and written
//! as Rust beside it (`shop.phs` → `shop_page.rs`, as Studio writes `_ui.rs` beside a form), and
//! the routes written to `src/phs_site.rs`. Files are written only when what they hold changes,
//! so a build after no change builds nothing.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::gen::{self, Job, Output, PartRef};
use crate::page::{self, FileKind, Page};
use crate::rust::{self, Token};
use crate::tags::Code;
use crate::{Error, Pos, Result};

/// The first line of every file phs writes: a file without it is never written over.
pub const HEADER: &str = "// Written by phs";

/// What a `.rs` beside a page declares, as far as the page needs to know.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RsInfo {
    /// Named structs and their fields: `Page`, `Part`, `Db`.
    pub structs: BTreeMap<String, Vec<String>>,
    /// Types declared by `type X = ...;` or `enum X`.
    pub types: Vec<String>,
    /// `pub fn` at the top: name and how many parameters.
    pub fns: BTreeMap<String, usize>,
    /// `const` at the top: name and the first token of its value (`CSRF` = `false`).
    pub consts: BTreeMap<String, String>,
}

impl RsInfo {
    pub fn has_type(&self, name: &str) -> bool {
        self.structs.contains_key(name) || self.types.iter().any(|t| t == name)
    }
}

/// Reads a `.rs` for its top-level structs, types and public functions.
pub fn rs_info(src: &str) -> Result<RsInfo> {
    let tokens = rust::lex(&Code { text: src.to_string(), pos: Pos::new(1, 1) })?;
    let mut info = RsInfo::default();
    let mut depth = 0usize;
    let mut i = 0;
    while i < tokens.len() {
        let t = &tokens[i];
        if t.is("{") {
            depth += 1;
        } else if t.is("}") {
            depth = depth.saturating_sub(1);
        } else if depth == 0 {
            match t.ident() {
                Some("fn") if i > 0 && is_pub(&tokens, i) => {
                    if let (Some(name), Some(open)) = (tokens.get(i + 1).and_then(Token::ident), tokens[i + 1..].iter().position(|t| t.is("(")).map(|p| p + i + 1)) {
                        info.fns.insert(name.to_string(), count_params(&tokens, open));
                    }
                }
                Some("struct") => {
                    if let Some(name) = tokens.get(i + 1).and_then(Token::ident) {
                        let fields = struct_fields(&tokens, i + 2);
                        info.structs.insert(name.to_string(), fields.unwrap_or_default());
                    }
                }
                Some("type") | Some("enum") => {
                    if let Some(name) = tokens.get(i + 1).and_then(Token::ident) {
                        info.types.push(name.to_string());
                    }
                }
                Some("const") => {
                    if let Some(name) = tokens.get(i + 1).and_then(Token::ident) {
                        if let Some(eq) = tokens[i + 1..].iter().position(|t| t.is("=")).map(|p| p + i + 1) {
                            if let Some(v) = tokens.get(eq + 1) {
                                info.consts.insert(name.to_string(), src[v.start..v.end].to_string());
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        i += 1;
    }
    Ok(info)
}

fn is_pub(tokens: &[Token], fn_at: usize) -> bool {
    // `pub fn`, `pub(crate) fn`
    let before = &tokens[..fn_at];
    match before.last() {
        Some(t) if t.ident() == Some("pub") => true,
        Some(t) if t.is(")") => before.len() >= 4 && before[before.len() - 4].ident() == Some("pub"),
        _ => false,
    }
}

/// Parameters between `(` at `open` and its `)`: commas at the top, `<...>` counted as nesting.
fn count_params(tokens: &[Token], open: usize) -> usize {
    let mut depth = 0i32;
    let mut angle = 0i32;
    let mut commas = 0;
    let mut any = false;
    let mut last_comma = false;
    for t in &tokens[open..] {
        if t.is("(") || t.is("[") || t.is("{") {
            depth += 1;
            if depth == 1 {
                continue;
            }
        } else if t.is(")") || t.is("]") || t.is("}") {
            depth -= 1;
            if depth == 0 {
                break;
            }
        } else if t.is("<") {
            angle += 1;
        } else if t.is(">") {
            angle -= 1;
        } else if t.is(">>") {
            angle -= 2;
        }
        if depth == 1 && angle <= 0 && t.is(",") {
            commas += 1;
            last_comma = true;
            continue;
        }
        any = true;
        last_comma = false;
    }
    if !any {
        0
    } else if last_comma {
        commas
    } else {
        commas + 1
    }
}

/// The field names of `struct X { a: T, pub b: U }` (`None` for a tuple or unit struct).
fn struct_fields(tokens: &[Token], mut i: usize) -> Option<Vec<String>> {
    // skip generics
    if tokens.get(i).is_some_and(|t| t.is("<")) {
        let mut angle = 0;
        while let Some(t) = tokens.get(i) {
            if t.is("<") {
                angle += 1;
            } else if t.is(">") {
                angle -= 1;
                if angle == 0 {
                    i += 1;
                    break;
                }
            }
            i += 1;
        }
    }
    // `where` clauses are rare on a page's struct; skip to `{`
    while let Some(t) = tokens.get(i) {
        if t.is("{") {
            break;
        }
        if t.is(";") || t.is("(") {
            return None;
        }
        i += 1;
    }
    let mut fields = Vec::new();
    let mut depth = 0;
    let mut angle = 0;
    let mut expect_name = true;
    for (k, t) in tokens[i..].iter().enumerate() {
        if t.is("{") || t.is("(") || t.is("[") {
            depth += 1;
            continue;
        }
        if t.is("}") || t.is(")") || t.is("]") {
            depth -= 1;
            if depth == 0 {
                break;
            }
            continue;
        }
        if depth != 1 {
            continue;
        }
        if t.is("<") {
            angle += 1;
        } else if t.is(">") {
            angle -= 1;
        } else if t.is(">>") {
            angle -= 2;
        } else if t.is(",") && angle == 0 {
            expect_name = true;
        } else if expect_name {
            if let Some(name) = t.ident() {
                if name != "pub" && tokens.get(i + k + 1).is_some_and(|n| n.is(":")) {
                    fields.push(name.to_string());
                    expect_name = false;
                }
            }
        }
    }
    Some(fields)
}

/// One page of the site.
#[derive(Debug, Clone)]
pub struct PageFile {
    /// `pages/shop.phs` (forward slashes, from the site's folder).
    pub phs: Option<String>,
    /// `pages/shop.rs`, if there is one.
    pub rs: Option<String>,
    /// Path parts: `["product", "[id]"]`; empty for `pages/index.phs`.
    pub route: Vec<String>,
}

/// What a site folder holds.
#[derive(Debug, Clone, Default)]
pub struct Site {
    pub root: PathBuf,
    pub pages: Vec<PageFile>,
    /// name → (`parts/card.phs`, `parts/card.rs` if any)
    pub parts: BTreeMap<String, (String, Option<String>)>,
    pub layouts: BTreeMap<String, String>,
    /// `src/site.rs`, if there is one.
    pub site_rs: Option<String>,
    /// Warnings that do not stop the build (names only case tells apart).
    pub warnings: Vec<String>,
    /// Which build this is, written as `BUILD` (`phs::Build`): its id and when it was first
    /// built (phs fills it in; `None` writes an empty one).
    pub build: Option<(String, i64)>,
    /// The site switched PHS's signature off: its `Cargo.toml` says `signature = false` under
    /// `[package.metadata.phs]` ([`signature_setting`]). Written into `SITE.sign` as `on: false`.
    pub no_signature: bool,
}

/// The scheme of what this compiler writes into `SITE.sign`: the same as `phs::sign::SCHEME`, or
/// the runtime refuses the site, as its code and the runtime would not agree (apps/phs/tests
/// checks the two agree).
pub const SIGN_SCHEME: u32 = 1;

fn rel(root: &Path, p: &Path) -> String {
    p.strip_prefix(root).unwrap_or(p).to_string_lossy().replace('\\', "/")
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    let mut entries: Vec<PathBuf> = rd.filter_map(|e| e.ok().map(|e| e.path())).collect();
    entries.sort();
    for p in entries {
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if name.starts_with('.') {
            continue;
        }
        if p.is_dir() {
            walk(&p, out);
        } else {
            out.push(p);
        }
    }
}

/// Whether a file is one phs wrote.
pub fn is_written_by_phs(path: &Path) -> bool {
    std::fs::read_to_string(path).map(|s| s.starts_with(HEADER)).unwrap_or(false)
}

/// Whether `path` is `x_ui.rs` with a form `x.phf` beside it (Phai Studio's web form).
pub fn is_form_code(path: &Path) -> bool {
    let Some(stem) = path.file_name().and_then(|n| n.to_str()).and_then(|n| n.strip_suffix("_ui.rs")) else { return false };
    path.with_file_name(format!("{stem}.phf")).is_file()
}

/// The site's own setting of PHS's signature, from its `Cargo.toml`'s text: `signature = true`
/// or `false` under `[package.metadata.phs]`; on when it says nothing (the default for every
/// site). Any other value is an error, so a typo never switches it the wrong way unseen.
pub fn signature_setting(cargo_toml: &str) -> std::result::Result<bool, (String, String)> {
    let mut inside = false;
    for line in cargo_toml.lines() {
        let line = line.split('#').next().unwrap_or("").trim();
        if line.starts_with('[') {
            inside = line == "[package.metadata.phs]";
            continue;
        }
        if !inside {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else { continue };
        if key.trim() != "signature" {
            continue;
        }
        return match value.trim() {
            "true" => Ok(true),
            "false" => Ok(false),
            v => Err((
                format!("Cargo.toml [package.metadata.phs] signature = {v}: ใส่ได้แค่ true (แสดงบรรทัด PHS ท้ายหน้า) หรือ false (ไม่แสดง)"),
                format!("Cargo.toml [package.metadata.phs] signature = {v}: true (PHS's line at the end of each page) or false (none)"),
            )),
        };
    }
    Ok(true)
}

/// Finds the pages, parts and layouts of the site in `root`, and its settings.
pub fn scan(root: &Path) -> Result<Site> {
    let mut site = Site { root: root.to_path_buf(), ..Site::default() };
    if let Ok(cargo) = std::fs::read_to_string(root.join("Cargo.toml")) {
        match signature_setting(&cargo) {
            Ok(on) => site.no_signature = !on,
            Err((th, en)) => return Err(Error::new(Pos::new(1, 1), th, en).in_file("Cargo.toml")),
        }
    }
    let mut files = Vec::new();
    walk(&root.join("pages"), &mut files);
    let mut by_route: BTreeMap<Vec<String>, PageFile> = BTreeMap::new();
    // the file, without its extension, each route came from: pages/shop.phs and
    // pages/shop/index.phs are both /shop, and one would take the other's place unseen
    let mut from: BTreeMap<Vec<String>, String> = BTreeMap::new();
    for f in &files {
        let ext = f.extension().and_then(|e| e.to_str()).unwrap_or("");
        if ext != "phs" && ext != "rs" {
            continue;
        }
        if ext == "rs" && is_written_by_phs(f) {
            continue;
        }
        // a web form's code, which Phai Studio writes from x.phf beside it: put in x.rs by
        // include!, not a page of its own
        if ext == "rs" && is_form_code(f) {
            continue;
        }
        let r = rel(&root.join("pages"), &f.with_extension(""));
        let mut route: Vec<String> = r.split('/').map(str::to_string).collect();
        if route.last().is_some_and(|l| l == "index") {
            route.pop();
        }
        for (k, part) in route.iter().enumerate() {
            // `[...rest]`: the last part only (route.rs Seg::Rest)
            let inner = part.strip_prefix('[').and_then(|p| p.strip_suffix(']')).map(|p| match p.strip_prefix("...") {
                Some(r) if k + 1 == route.len() => r,
                Some(_) => "",
                None => p,
            });
            if part.starts_with('[') != part.ends_with(']') || inner.is_some_and(|n| n.is_empty() || !n.chars().all(|c| c.is_alphanumeric() || c == '_')) {
                return Err(Error::new(Pos::new(1, 1), format!("ชื่อ {part} ใช้ไม่ได้: [ชื่อ] ใช้ตัวอักษร ตัวเลข _"), format!("the name {part} is not allowed: [name] takes letters, digits, _")).in_file(&rel(root, f)));
            }
        }
        let name = rel(root, f);
        // [id] and [slug] in the same place are one address: either name catches every value
        // (Fable's review F-17)
        let key: Vec<String> = route.iter().map(|p| if p.starts_with('[') { "[]".to_string() } else { p.clone() }).collect();
        if let Some(other) = from.get(&key).filter(|o| **o != r) {
            let shown = format!("/{}", route.join("/"));
            return Err(Error::new(
                Pos::new(1, 1),
                format!("pages/{other} กับ {name} เป็นที่อยู่เดียวกัน {shown}: เก็บไว้ที่เดียว"),
                format!("pages/{other} and {name} are the same address {shown}: keep one"),
            )
            .in_file(&name));
        }
        from.insert(key, r.clone());
        let entry = by_route.entry(route.clone()).or_insert(PageFile { phs: None, rs: None, route });
        if ext == "phs" {
            entry.phs = Some(name);
        } else {
            entry.rs = Some(name);
        }
    }
    // names only case tells apart: one on Linux, two on Windows (docs/phs.md 8)
    let mut seen: BTreeMap<String, String> = BTreeMap::new();
    for p in by_route.values() {
        let shown = format!("/{}", p.route.join("/"));
        if let Some(other) = seen.insert(shown.to_lowercase(), shown.clone()) {
            site.warnings.push(format!("{other} กับ {shown} ต่างกันแค่ตัวพิมพ์ใหญ่เล็ก: Windows เห็นเป็นไฟล์เดียวกัน (differ only in case: one file on Windows)"));
        }
    }
    site.pages = by_route.into_values().collect();

    let mut parts = Vec::new();
    walk(&root.join("parts"), &mut parts);
    for f in &parts {
        let name = f.file_stem().and_then(|s| s.to_str()).unwrap_or("").to_string();
        match f.extension().and_then(|e| e.to_str()) {
            Some("phs") => {
                let e = site.parts.entry(name).or_insert((String::new(), None));
                e.0 = rel(root, f);
            }
            Some("rs") if !is_written_by_phs(f) => {
                let e = site.parts.entry(name).or_insert((String::new(), None));
                e.1 = Some(rel(root, f));
            }
            _ => {}
        }
    }
    site.parts.retain(|_, (phs, _)| !phs.is_empty());
    let mut layouts = Vec::new();
    walk(&root.join("layouts"), &mut layouts);
    for f in layouts.iter().filter(|f| f.extension().and_then(|e| e.to_str()) == Some("phs")) {
        site.layouts.insert(f.file_stem().and_then(|s| s.to_str()).unwrap_or("").to_string(), rel(root, f));
    }
    if root.join("src/site.rs").is_file() {
        site.site_rs = Some("src/site.rs".into());
    }
    Ok(site)
}

/// A module name for a file: ASCII letters, digits and `_` (Thai names become `_`), made unique
/// by the number in front.
fn module_name(prefix: &str, i: usize, name: &str) -> String {
    let clean: String = name.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '_' }).collect();
    format!("{prefix}_{i}_{}", clean.trim_matches('_'))
}

/// The file written beside a page: `pages/shop.phs` → `pages/shop_page.rs`.
pub fn view_file(phs: &str, suffix: &str) -> String {
    format!("{}_{suffix}.rs", phs.strip_suffix(".phs").unwrap_or(phs))
}

/// What a build writes: each file and its content, and the maps back to the `.phs` files.
#[derive(Debug, Default)]
pub struct Built {
    pub files: Vec<(String, String)>,
    pub maps: BTreeMap<String, Output>,
}

impl Built {
    /// The `.phs` place of a place in a file phs wrote: `pages/shop_page.rs:12:30` →
    /// `pages/shop.phs:3:9`.
    pub fn source_of(&self, file: &str, at: Pos) -> Option<(String, Pos)> {
        let file = file.replace('\\', "/");
        let out = self.maps.iter().find(|(f, _)| file.ends_with(f.as_str()))?.1;
        out.source_of(at).map(|(f, p)| (f.to_string(), p))
    }
}

/// What a page's `.rs` declares, with what it puts in its module by `include!("x_ui.rs");`: a
/// web form's `x_ui.rs`, which Phai Studio writes from `x.phf` (its `Page`, `load`, `post_form`).
/// Only a file beside it, named plainly (no folder, no `..`), and one level deep.
fn page_rs_info(root: &Path, rs: &str) -> Result<RsInfo> {
    let src = read(root, rs)?;
    let mut info = rs_info(&src).map_err(|e| e.in_file(rs))?;
    for name in included(&src) {
        let file = match rs.rsplit_once('/') {
            Some((dir, _)) => format!("{dir}/{name}"),
            None => name.clone(),
        };
        let more = read(root, &file).and_then(|s| rs_info(&s).map_err(|e| e.in_file(&file)))?;
        info.structs.extend(more.structs);
        info.types.extend(more.types);
        info.fns.extend(more.fns);
        info.consts.extend(more.consts);
    }
    Ok(info)
}

/// The files a `.rs` includes at its top: `include!("x_ui.rs");` on a line of its own, a plain
/// name of a `.rs` beside it.
fn included(src: &str) -> Vec<String> {
    let mut out: Vec<String> = src
        .lines()
        .filter_map(|l| l.trim().strip_prefix("include!(\"")?.strip_suffix("\");").map(str::to_string))
        .filter(|n| n.ends_with(".rs") && !n.contains(['/', '\\', '"']) && !n.starts_with('.'))
        .collect();
    out.sort();
    out.dedup();
    out
}

fn read(root: &Path, file: &str) -> Result<String> {
    std::fs::read_to_string(root.join(file)).map_err(|e| Error::new(Pos::new(1, 1), format!("อ่านไฟล์ไม่ได้: {e}"), format!("cannot read the file: {e}")).in_file(file))
}

/// Checks every page and writes their Rust (in memory): every error of the site, not only the first.
pub fn build(site: &Site, name: &str, release: bool) -> std::result::Result<Built, Vec<Error>> {
    let root = &site.root;
    let mut errors = Vec::new();
    let mut built = Built::default();
    let mut decls = String::new();
    let mut routes = String::new();
    let mut calls = String::new();
    let mut handlers = String::new();
    // PHS's signature, on unless the site's Cargo.toml switched it off: the pages that are whole
    // documents, and those that carry `out.sign()` (`SITE.sign`: crates/phs/src/sign.rs; with it
    // off, `out.sign()` writes nothing)
    let (mut documents, mut signed) = (0u32, 0u32);

    // layouts, checked once
    let mut layouts: BTreeMap<String, Page> = BTreeMap::new();
    for (lname, file) in &site.layouts {
        match read(root, file).and_then(|s| page::parse(&s, FileKind::Layout).map_err(|e| e.in_file(file))) {
            Ok(p) => {
                layouts.insert(lname.clone(), p);
            }
            Err(e) => errors.push(e),
        }
    }

    // src/site.rs: the site's own functions, and its Db if it has one
    let site_info = match &site.site_rs {
        Some(f) => read(root, f).and_then(|s| rs_info(&s).map_err(|e| e.in_file(f))).unwrap_or_else(|e| {
            errors.push(e);
            RsInfo::default()
        }),
        None => RsInfo::default(),
    };
    let has_db = site_info.has_type("Db");
    if has_db && !site_info.fns.contains_key("open_db") {
        errors.push(Error::new(Pos::new(1, 1), "src/site.rs มี Db แต่ไม่มี pub fn open_db() -> Result<Db>", "src/site.rs has a Db but no pub fn open_db() -> Result<Db>").in_file("src/site.rs"));
    }

    // parts
    let mut part_refs: BTreeMap<String, PartRef> = BTreeMap::new();
    let mut part_jobs = Vec::new();
    for (i, (pname, (phs, rs))) in site.parts.iter().enumerate() {
        let m = module_name("part", i + 1, pname);
        let view = format!("{m}_part");
        let info = match rs {
            Some(rs) => match read(root, rs).and_then(|s| rs_info(&s).map_err(|e| e.in_file(rs))) {
                Ok(info) => {
                    if !info.has_type("Part") {
                        errors.push(Error::new(Pos::new(1, 1), "parts/*.rs ต้องประกาศ pub struct Part (หรือ pub type Part = ...)", "parts/*.rs must declare pub struct Part (or pub type Part = ...)").in_file(rs));
                    }
                    decls.push_str(&format!("#[path = {}]\npub mod {m};\n", gen::literal(&format!("../{rs}"))));
                    Some(info)
                }
                Err(e) => {
                    errors.push(e);
                    None
                }
            },
            None => None,
        };
        let vf = view_file(phs, "part");
        decls.push_str(&format!("#[path = {}]\npub mod {view};\n", gen::literal(&format!("../{vf}"))));
        part_refs.insert(pname.clone(), PartRef { data_mod: rs.as_ref().map(|_| format!("crate::phs_site::{m}")), view_mod: format!("crate::phs_site::{view}") });
        part_jobs.push((phs.clone(), vf, rs.is_some().then(|| format!("crate::phs_site::{m}")), info));
    }
    let find_part = |n: &str| part_refs.get(n).cloned();
    for (phs, vf, data_mod, info) in &part_jobs {
        let result = read(root, phs).and_then(|s| page::parse(&s, FileKind::Part).map_err(|e| e.in_file(phs))).and_then(|p| {
            let fields = info.as_ref().and_then(|i| i.structs.get("Part").cloned());
            gen::page(&Job {
                file: phs,
                page: &p,
                layout: None,
                data_mod: data_mod.as_deref(),
                data_type: "Part",
                fields: fields.as_deref(),
                part: &find_part,
                release,
            })
        });
        match result {
            Ok(out) => {
                built.files.push((vf.clone(), out.code.clone()));
                built.maps.insert(vf.clone(), out);
            }
            Err(e) => errors.push(e.in_file(phs)),
        }
    }

    // pages
    for (i, p) in site.pages.iter().enumerate() {
        let shown = p.phs.as_deref().or(p.rs.as_deref()).unwrap_or("");
        let base = p.route.last().map(String::as_str).unwrap_or("index");
        let m = module_name("page", i + 1, base);
        let segs: Vec<String> = p
            .route
            .iter()
            .map(|s| match s.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
                // `[...rest].phs`: every part left (route.rs Seg::Rest)
                Some(param) => match param.strip_prefix("...") {
                    Some(rest) => format!("phs::Seg::Rest({})", gen::literal(rest)),
                    None => format!("phs::Seg::Param({})", gen::literal(param)),
                },
                None => format!("phs::Seg::Lit({})", gen::literal(s)),
            })
            .collect();
        let info = match &p.rs {
            Some(rs) => match page_rs_info(root, rs) {
                Ok(info) => info,
                Err(e) => {
                    routes.push_str(&format!("    phs::Route {{ segs: &[{}], file: {}, open: false }},\n", segs.join(", "), gen::literal(shown)));
                    errors.push(e);
                    continue;
                }
            },
            None => RsInfo::default(),
        };
        // a route other programs post to says so in its .rs: `pub const CSRF: bool = false;`
        let open = info.consts.get("CSRF").is_some_and(|v| v == "false");
        routes.push_str(&format!("    phs::Route {{ segs: &[{}], file: {}, open: {open} }},\n", segs.join(", "), gen::literal(shown)));
        let f = format!("page_{}", i + 1);
        calls.push_str(&format!("        {} => {f}(req, db, ans),\n", i));
        match (&p.phs, &p.rs) {
            (Some(phs), rs) => {
                if rs.is_some() && (info.has_type("Page") != info.fns.contains_key("load")) {
                    errors.push(Error::new(Pos::new(1, 1), "หน้าที่มี .rs ต้องมีทั้ง pub struct Page และ pub fn load(req, db) -> Result<Page>", "a page's .rs needs both pub struct Page and pub fn load(req, db) -> Result<Page>").in_file(rs.as_deref().unwrap()));
                    continue;
                }
                let has_data = rs.is_some() && info.has_type("Page");
                match rs {
                    Some(rs) => decls.push_str(&format!("#[path = {}]\npub mod {m};\n", gen::literal(&format!("../{rs}")))),
                    None => {}
                }
                let vf = view_file(phs, "page");
                if p.rs.as_deref() == Some(vf.as_str()) {
                    errors.push(Error::new(Pos::new(1, 1), format!("{vf} เป็นทั้ง .rs ของหน้าหนึ่ง และไฟล์ที่ phs เขียนให้ {phs}: เปลี่ยนชื่อหน้า"), format!("{vf} is both a page's .rs and the file phs writes for {phs}: rename the page")).in_file(phs));
                    continue;
                }
                let view = format!("{m}_page");
                decls.push_str(&format!("#[path = {}]\npub mod {view};\n", gen::literal(&format!("../{vf}"))));
                let parsed = read(root, phs).and_then(|s| page::parse(&s, FileKind::Page).map_err(|e| e.in_file(phs)));
                let out = parsed.and_then(|pg| {
                    let layout = match &pg.layout {
                        Some((lname, pos)) => match (layouts.get(lname), site.layouts.get(lname)) {
                            (Some(l), Some(lf)) => Some((lf.as_str(), l)),
                            _ => return Err(Error::new(*pos, format!("ไม่มี layouts/{lname}.phs"), format!("there is no layouts/{lname}.phs")).in_file(phs)),
                        },
                        None => None,
                    };
                    let has_sign = |p: &Page| p.nodes.iter().any(|n| matches!(n, page::Node::Sign));
                    if pg.document || layout.is_some_and(|(_, l)| l.document) {
                        documents += 1;
                        if has_sign(&pg) || layout.is_some_and(|(_, l)| has_sign(l)) {
                            signed += 1;
                        }
                    }
                    let fields = info.structs.get("Page").cloned();
                    let data_mod = has_data.then(|| format!("crate::phs_site::{m}"));
                    gen::page(&Job { file: phs, page: &pg, layout, data_mod: data_mod.as_deref(), data_type: "Page", fields: fields.as_deref(), part: &find_part, release })
                });
                match out {
                    Ok(out) => {
                        built.files.push((vf.clone(), out.code.clone()));
                        built.maps.insert(vf.clone(), out);
                    }
                    Err(e) => {
                        errors.push(e.in_file(phs));
                        continue;
                    }
                }
                let (load, render) = if has_data {
                    (format!("let page = {m}::load(req, db)?;\n"), format!("{view}::render(&page, req, out)"))
                } else {
                    (String::new(), format!("{view}::render(req, out)"))
                };
                let mut posts = String::new();
                for (fname, n) in &info.fns {
                    let Some(action) = fname.strip_prefix("post_") else { continue };
                    let body = match n {
                        2 => format!("{{ let r = {m}::{fname}(req, db)?; ans.reply(r) }}"),
                        3 => format!(
                            "match phs::FromForm::from_form(req) {{\n                Ok(f) => {{ let r = {m}::{fname}(req, db, f)?; ans.reply(r) }}\n                Err(errors) => {{ req.set_form_errors(errors); {load}ans.page(422, |out| {render}) }}\n            }}"
                        ),
                        _ => {
                            errors.push(Error::new(Pos::new(1, 1), format!("{fname} รับ (req, db) หรือ (req, db, form)"), format!("{fname} takes (req, db) or (req, db, form)")).in_file(p.rs.as_deref().unwrap_or(shown)));
                            continue;
                        }
                    };
                    posts.push_str(&format!("            Some({}) => {body},\n", gen::literal(action)));
                }
                let allow = if posts.is_empty() { "GET, HEAD" } else { "GET, HEAD, POST" };
                let post_arm = if posts.is_empty() {
                    String::new()
                } else {
                    format!("        \"POST\" => match req.action() {{\n{posts}            _ => ans.reply(phs::Reply::status(404)),\n        }},\n")
                };
                handlers.push_str(&format!(
                    "fn {f}(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {{\n    match req.method() {{\n        \"GET\" | \"HEAD\" => {{ {load}ans.page(200, |out| {render}) }}\n{post_arm}        _ => ans.reply(phs::Reply::status(405).with(\"Allow\", \"{allow}\")),\n    }}\n}}\n"
                ));
            }
            (None, Some(rs)) => {
                // an API route: pub fn get/post/put/patch/delete(req, db) -> Result<Reply>
                decls.push_str(&format!("#[path = {}]\npub mod {m};\n", gen::literal(&format!("../{rs}"))));
                let methods: Vec<&str> = ["get", "post", "put", "patch", "delete"].into_iter().filter(|x| info.fns.contains_key(*x)).collect();
                if methods.is_empty() {
                    errors.push(Error::new(Pos::new(1, 1), ".rs ที่ไม่มี .phs คือ API: ต้องมี pub fn get, post, put, patch หรือ delete (req, db) -> Result<Reply>", "a .rs without a .phs is an API: it needs pub fn get, post, put, patch or delete (req, db) -> Result<Reply>").in_file(rs));
                    continue;
                }
                let mut arms = String::new();
                for x in &methods {
                    let upper = x.to_uppercase();
                    let pat = if *x == "get" { "\"GET\" | \"HEAD\"".to_string() } else { format!("\"{upper}\"") };
                    arms.push_str(&format!("        {pat} => {{ let r = {m}::{x}(req, db)?; ans.reply(r) }}\n"));
                }
                let allow: Vec<String> = methods.iter().map(|x| x.to_uppercase()).collect();
                handlers.push_str(&format!(
                    "fn {f}(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {{\n    match req.method() {{\n{arms}        _ => ans.reply(phs::Reply::status(405).with(\"Allow\", \"{}\")),\n    }}\n}}\n",
                    allow.join(", ")
                ));
            }
            (None, None) => {}
        }
    }

    let (db_decl, open_db) = if has_db { ("pub use site::Db;\n", "site::open_db()") } else { ("pub type Db = ();\n", "Ok(())") };
    let (build_id, build_at) = site.build.as_ref().map(|(i, a)| (i.as_str(), *a)).unwrap_or(("", 0));
    let site_mod = if site.site_rs.is_some() { "#[path = \"site.rs\"]\npub mod site;\n" } else { "pub mod site {}\n" };
    let code = format!(
        "{HEADER} from this site's pages/, parts/ and layouts/: do not edit (docs/phs.md 1).\n\
#![allow(dead_code, unused_imports, unused_variables, non_snake_case, clippy::all)]\n\n\
{site_mod}{db_decl}\n\
/// Which build of the site this is (phs build writes it from what the site is made of).\n\
pub const BUILD: phs::Build = phs::Build {{ id: {}, at: {} }};\n\n\
/// What every page and `.rs` of this site sees.\n\
pub mod prelude {{\n    pub use phs::prelude::*;\n    pub use super::Db;\n    pub use super::site::*;\n    pub use super::BUILD;\n}}\n\n\
{decls}\n\
pub static ROUTES: &[phs::Route] = &[\n{routes}];\n\n\
fn open_db() -> phs::Result<Db> {{\n    {open_db}\n}}\n\n\
fn call(i: usize, req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {{\n    match i {{\n{calls}        _ => Err(phs::not_found()),\n    }}\n}}\n\n\
{handlers}\n\
/// The site, for `phs::run(phs_site::SITE)`.\n\
pub const SITE: phs::Site<Db> = phs::Site {{ name: {}, routes: ROUTES, call, open_db, sign: phs::sign::Seal {{ scheme: {SIGN_SCHEME}, documents: {documents}, signed: {signed}, on: {} }} }};\n",
        gen::literal(build_id),
        build_at,
        gen::literal(name),
        !site.no_signature
    );
    built.files.push(("src/phs_site.rs".into(), code));
    if errors.is_empty() {
        Ok(built)
    } else {
        Err(errors)
    }
}

/// Writes what [`build`] made, each file only if it changed, and never over a file phs did not
/// write. Returns the files written.
pub fn write(root: &Path, built: &Built) -> std::io::Result<Vec<String>> {
    let mut written = Vec::new();
    for (file, code) in &built.files {
        let path = root.join(file);
        match std::fs::read_to_string(&path) {
            Ok(old) if old == *code => continue,
            Ok(old) if !old.starts_with(HEADER) => {
                return Err(std::io::Error::other(format!("{file} มีอยู่แล้วและ phs ไม่ได้เขียน: ไม่เขียนทับ (exists and was not written by phs; not overwritten)")));
            }
            _ => {}
        }
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        // written whole or not at all: a temporary file, then a rename
        let tmp = path.with_extension("rs.phs-tmp");
        std::fs::write(&tmp, code)?;
        std::fs::rename(&tmp, &path)?;
        written.push(file.clone());
    }
    // a page or part removed or renamed leaves its old *_page.rs / *_part.rs behind: phs wrote
    // it (its header says so) and no longer writes it, so it goes (the audit of 2026-12-12)
    for dir in ["pages", "parts"] {
        let mut found = Vec::new();
        walk_generated(&root.join(dir), &mut found);
        for path in found {
            let rel = path.strip_prefix(root).unwrap_or(&path).to_string_lossy().replace('\\', "/");
            if built.files.iter().any(|(f, _)| *f == rel) {
                continue;
            }
            if std::fs::read_to_string(&path).is_ok_and(|t| t.starts_with(HEADER)) {
                std::fs::remove_file(&path)?;
                written.push(format!("-{rel}"));
            }
        }
    }
    Ok(written)
}

/// The `*_page.rs` and `*_part.rs` files under `dir`.
fn walk_generated(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if e.file_type().is_ok_and(|t| t.is_dir()) {
            walk_generated(&p, out);
        } else if p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.ends_with("_page.rs") || n.ends_with("_part.rs")) {
            out.push(p);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A web form: x.rs includes x_ui.rs (Phai Studio's), whose Page, load and post_form make
    /// the page; x_ui.rs beside x.phf is not a page of its own; only a plain name beside it.
    #[test]
    fn a_web_form_s_code_is_part_of_its_page() {
        let dir = site(&[
            ("pages/customer.phf", "format = 1\n"),
            ("pages/customer.phs", "<?raw form ?>"),
            ("pages/customer.rs", "use crate::phs_site::prelude::*;\n\ninclude!(\"customer_ui.rs\");\n\n#[derive(Default)]\npub struct Customer {}\n"),
            ("pages/customer_ui.rs", "pub struct Page { pub form: phs::Html }\npub fn load(req: &phs::Request, db: &crate::phs_site::Db) -> phs::Result<Page> { todo!() }\npub fn post_form(req: &phs::Request, db: &crate::phs_site::Db) -> phs::Result<phs::Reply> { todo!() }\n"),
            ("pages/other_ui.rs", "pub fn get(req: &Request, db: &Db) -> Result<Reply> { todo!() }\n"),
        ]);
        let s = scan(&dir).unwrap();
        let routes: Vec<String> = s.pages.iter().map(|p| p.route.join("/")).collect();
        assert_eq!(routes, ["customer", "other_ui"], "x_ui.rs without a form beside it is still a page");
        let b = build(&s, "t", false).unwrap_or_else(|e| panic!("{e:?}"));
        let site_rs = &b.files.iter().find(|(f, _)| f == "src/phs_site.rs").unwrap().1;
        assert!(site_rs.contains("::load(req, db)?;") && site_rs.contains("Some(\"form\") => { let r = "), "{site_rs}");
        assert_eq!(included("include!(\"a_ui.rs\");\n  include!(\"a_ui.rs\");\n// include!(\"b.rs\");\ninclude!(\"../c.rs\");\ninclude!(\"d.txt\");"), ["a_ui.rs"]);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn reading_a_page_rs() {
        let src = r#"
use crate::phs_site::prelude::*;
/// a page
#[derive(Debug)]
pub struct Page<'a> { pub user: User, pub(crate) products: Vec<Product>, map: HashMap<String, Vec<u8>>, x: &'a str }
pub struct Other(u8);
pub type Db = Conn;
pub fn load(req: &Request, db: &Db) -> Result<Page> { if a { b } Ok(x) }
pub fn post_buy(req: &Request, db: &Db, f: BuyForm,) -> Result<Reply> { todo!() }
pub(crate) fn post_x(req: &Request, db: &Db) -> Result<Reply> { todo!() }
fn helper(a: HashMap<u8, Vec<u8>>, b: u8) {}
impl X { pub fn inner(&self) {} }
"#;
        let i = rs_info(src).unwrap();
        assert_eq!(i.structs["Page"], vec!["user", "products", "map", "x"]);
        assert_eq!(i.structs["Other"], Vec::<String>::new());
        assert!(i.has_type("Db"));
        assert_eq!(i.fns.get("load"), Some(&2));
        assert_eq!(i.fns.get("post_buy"), Some(&3));
        assert_eq!(i.fns.get("post_x"), Some(&2));
        assert!(!i.fns.contains_key("helper") && !i.fns.contains_key("inner"));
    }

    fn site(files: &[(&str, &str)]) -> PathBuf {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static N: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!("phs-site-{}-{}", std::process::id(), N.fetch_add(1, Ordering::SeqCst)));
        let _ = std::fs::remove_dir_all(&dir);
        for (f, s) in files {
            let p = dir.join(f);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, s).unwrap();
        }
        dir
    }

    #[test]
    fn a_site_scanned_and_built() {
        let dir = site(&[
            ("pages/index.phs", "<h1>ไผ่</h1>"),
            ("pages/product/[id].phs", "<?phs layout \"main\" ?>\n<?phs let title = \"สินค้า\"; ?>\n<p><?= name ?></p>"),
            ("pages/product/[id].rs", "pub struct Page { pub name: String }\npub fn load(req: &Request, db: &Db) -> Result<Page> { Ok(Page { name: req.param(\"id\").into() }) }\nform! { pub struct F { qty: u32 } }\npub fn post_buy(req: &Request, db: &Db, f: F) -> Result<Reply> { Ok(Reply::redirect(\"/\")) }\n"),
            ("pages/api/stock.rs", "pub fn get(req: &Request, db: &Db) -> Result<Reply> { Ok(Reply::json(&1)) }\n"),
            ("pages/สินค้า.phs", "<?part \"card\" ?>"),
            ("parts/card.phs", "<div>card</div>"),
            ("layouts/main.phs", "<title><?= title ?></title><body><?slot ?></body>"),
        ]);
        let s = scan(&dir).unwrap();
        assert_eq!(s.pages.len(), 4);
        let b = build(&s, "test", false).unwrap();
        let names: Vec<&str> = b.files.iter().map(|(f, _)| f.as_str()).collect();
        assert!(names.contains(&"pages/product/[id]_page.rs") && names.contains(&"parts/card_part.rs") && names.contains(&"src/phs_site.rs"), "{names:?}");
        let site_rs = &b.files.iter().find(|(f, _)| f == "src/phs_site.rs").unwrap().1;
        assert!(site_rs.contains("phs::Seg::Lit(\"product\"), phs::Seg::Param(\"id\")"), "{site_rs}");
        assert!(site_rs.contains("Some(\"buy\") => match phs::FromForm::from_form(req)"));
        assert!(site_rs.contains("\"GET\" | \"HEAD\" => { let r = page_"));
        assert!(site_rs.contains("phs::Seg::Lit(\"สินค้า\")"));
        // PHS's signature: one page of the four is a whole document (through its layout), and it is signed
        assert!(site_rs.contains("sign: phs::sign::Seal { scheme: 1, documents: 1, signed: 1, on: true }"), "{site_rs}");
        let view = &b.files.iter().find(|(f, _)| f == "pages/product/[id]_page.rs").unwrap().1;
        assert_eq!(view.matches("out.sign()?;").count(), 1, "{view}");
        assert!(view.find("out.sign()?;") < view.find("</body>"), "{view}");
        assert!(write(&dir, &b).unwrap().len() >= 4);
        // nothing changed: nothing written
        assert!(write(&dir, &build(&scan(&dir).unwrap(), "test", false).unwrap()).unwrap().is_empty());
        // the written files are not taken for pages
        assert_eq!(scan(&dir).unwrap().pages.len(), 4);
        // a page and a part removed: their generated files go too (the audit of 2026-12-12)
        std::fs::remove_file(dir.join("pages/สินค้า.phs")).unwrap();
        std::fs::remove_file(dir.join("parts/card.phs")).unwrap();
        let now = build(&scan(&dir).unwrap(), "test", false).unwrap();
        let done = write(&dir, &now).unwrap();
        assert!(!dir.join("pages/สินค้า_page.rs").exists() && !dir.join("parts/card_part.rs").exists(), "{done:?}");
        assert!(dir.join("pages/index_page.rs").exists());
        // a file of the same name phs did not write stays
        std::fs::write(dir.join("pages/mine_page.rs"), "// mine").unwrap();
        write(&dir, &now).unwrap();
        assert!(dir.join("pages/mine_page.rs").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn every_error_of_a_site_at_once() {
        let dir = site(&[("pages/a.phs", "<?= x"), ("pages/b.phs", "<?phs layout \"none\" ?>"), ("pages/c.phs", "<?part \"nope\" ?>"), ("pages/d.rs", "fn helper() {}")]);
        let errs = build(&scan(&dir).unwrap(), "t", false).unwrap_err();
        let files: Vec<&str> = errs.iter().map(|e| e.file.as_str()).collect();
        assert_eq!(files, vec!["pages/a.phs", "pages/b.phs", "pages/c.phs", "pages/d.rs"], "{errs:?}");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn never_writes_over_someone_elses_file() {
        let dir = site(&[("pages/a.phs", "x"), ("pages/a_page.rs", "// my own code\n")]);
        let s = scan(&dir).unwrap();
        // a_page.rs is taken as the .rs of a page /a_page, an API without functions: refused
        assert!(build(&s, "t", false).is_err());
        let dir2 = site(&[("pages/a.phs", "x"), ("src/phs_site.rs", "// mine\n")]);
        let b = build(&scan(&dir2).unwrap(), "t", false).unwrap();
        assert!(write(&dir2, &b).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
        std::fs::remove_dir_all(&dir2).unwrap();
    }

    #[test]
    fn one_address_one_file() {
        // the audit of 2026-12-12 (v2 MEDIUM-03): the second file took the first's place unseen
        for files in [
            [("pages/shop.phs", "a"), ("pages/shop/index.phs", "b")],
            [("pages/shop.phs", "a"), ("pages/shop/index.rs", "pub fn get(req: &Request, db: &Db) -> Result<Reply> { Ok(Reply::json(&1)) }")],
            [("pages/docs.rs", "pub fn get(req: &Request, db: &Db) -> Result<Reply> { Ok(Reply::json(&1)) }"), ("pages/docs/index.phs", "b")],
            // Fable's review F-17: two names for one place catch the same values
            [("pages/item/[id].phs", "a"), ("pages/item/[slug].phs", "b")],
        ] {
            let dir = site(&files);
            let e = scan(&dir).unwrap_err();
            assert!(e.en.contains("the same address"), "{files:?}: {e}");
            std::fs::remove_dir_all(&dir).unwrap();
        }
        // a page and its own .rs are one address, as before
        let dir = site(&[("pages/shop/index.phs", "a"), ("pages/shop/index.rs", "pub struct Page {}"), ("pages/shop/item.phs", "b")]);
        assert_eq!(scan(&dir).unwrap().pages.len(), 2);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_file_name_with_a_quote_stays_a_name() {
        let dir = site(&[("pages/a\"b.phs", "x")]);
        let b = build(&scan(&dir).unwrap(), "t", false).unwrap();
        let site_rs = &b.files.iter().find(|(f, _)| f == "src/phs_site.rs").unwrap().1;
        assert!(site_rs.contains("#[path = \"../pages/a\\\"b_page.rs\"]"), "{site_rs}");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_signature_is_the_site_s_own_setting() {
        // on unless the site says false
        assert_eq!(signature_setting(""), Ok(true));
        assert_eq!(signature_setting("[package]\nname = \"x\"\n[package.metadata.phs]\ntitle = \"C# ร้าน\"\n"), Ok(true));
        assert_eq!(signature_setting("[package.metadata.phs]\nsignature = false # no line\n"), Ok(false));
        assert_eq!(signature_setting("[package.metadata.phs]\n  signature=true\n"), Ok(true));
        // only under [package.metadata.phs]: another section's `signature` is not this one
        assert_eq!(signature_setting("[package.metadata.phs.deploy]\nsignature = false\n[dependencies]\nsignature = false\n"), Ok(true));
        assert_eq!(signature_setting("[package.metadata.phs]\n[package.metadata.phs.deploy]\nsignature = false\n"), Ok(true));
        // a typo never switches it unseen
        for bad in ["\"false\"", "no", "0", ""] {
            let (th, en) = signature_setting(&format!("[package.metadata.phs]\nsignature = {bad}\n")).unwrap_err();
            assert!(th.contains("true") && en.contains("false"), "{bad}");
        }

        let page = ("pages/index.phs", "<!doctype html><html lang=th><body><h1>ไผ่</h1></body></html>");
        let off = site(&[("Cargo.toml", "[package]\nname = \"x\"\n\n[package.metadata.phs]\ntitle = \"x\"\nsignature = false\n"), page]);
        let s = scan(&off).unwrap();
        assert!(s.no_signature);
        let site_rs = build(&s, "x", false).unwrap().files.into_iter().find(|(f, _)| f == "src/phs_site.rs").unwrap().1;
        assert!(site_rs.contains("sign: phs::sign::Seal { scheme: 1, documents: 1, signed: 1, on: false }"), "{site_rs}");
        let on = site(&[("Cargo.toml", "[package]\nname = \"x\"\n\n[package.metadata.phs]\ntitle = \"x\"\n"), page]);
        let site_rs = build(&scan(&on).unwrap(), "x", false).unwrap().files.into_iter().find(|(f, _)| f == "src/phs_site.rs").unwrap().1;
        assert!(site_rs.contains("signed: 1, on: true }"), "{site_rs}");
        let bad = site(&[("Cargo.toml", "[package.metadata.phs]\nsignature = maybe\n"), page]);
        assert!(scan(&bad).unwrap_err().to_string().contains("signature = maybe"));
        for d in [off, on, bad] {
            let _ = std::fs::remove_dir_all(d);
        }
    }
}
