//! `phs convert SRC --out DIR`: the site written as a site of ภาษาไผ่ (Phai Studio's
//! docs/phs_blueprint.md พ4 ก3): each view under the folder the site renders from (`views/`) a part
//! `parts/<folder>__<name>.phs`, each layout (`views/layouts/`) a layout, the site's own names its
//! pages call in `src/app.rs` (waiting for ก4), and `CONVERT.md`: what was written, each place to
//! look at with its code, each view not written yet and why.
//!
//! What if: DIR is there and is not a conversion's (refused: nothing of someone's is written over);
//! DIR is an earlier conversion's (marked by `.phs-convert`): the files it wrote are written again,
//! a part whose view is gone is taken away, files a person added are left; two views whose names
//! become one part (`a/b-c` and `a__b-c`): the second is said, not written over; the site's PHP is
//! only read.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use crate::view::{self, AppName, Kind, SiteIndex, Written};

/// The mark of a conversion's folder: what it wrote, one path a line.
pub const MARK: &str = ".phs-convert";

/// One template and what became of it.
#[derive(Debug, Clone)]
pub struct Template {
    /// Its path under the site (`views/accounting/bank-book.php`).
    pub path: String,
    pub kind: Kind,
    /// The part's or layout's name.
    pub name: String,
    pub written: Written,
    /// Its PHP's lines (for the code shown with each place).
    pub code: Vec<String>,
}

/// What a conversion wrote.
#[derive(Debug, Default)]
pub struct SiteOut {
    pub templates: Vec<Template>,
    /// Files not read (with why), not written.
    pub unread: Vec<(String, String)>,
    /// The site's settings (`config.php`...): never converted (passwords), read when it runs.
    pub settings: Vec<String>,
    /// The site has a front controller (`public/index.php`): every path goes to it (`pages/[...path].rs`).
    pub front: bool,
    /// Its code uses PHP's PDO: phs-db gives it, to the site's Phai SQL file.
    pub pdo: bool,
    pub app: BTreeSet<AppName>,
    pub files: Vec<String>,
    /// When it started (seconds since 1970) and the zone to show it in.
    pub started: i64,
    pub zone: i32,
    /// The site's code written as Rust (ก4): places to look at, PHP's functions not there yet,
    /// and what was written.
    pub code_spots: Vec<crate::code::Spot>,
    pub code_missing: BTreeMap<String, usize>,
    /// Where each missing function is first called, and with how many arguments: a pattern's draft.
    pub code_missing_at: BTreeMap<String, crate::code::FirstCall>,
    /// Every call to a function phs lacks, with its PHP (each place told, not only the first).
    pub code_missing_calls: BTreeMap<String, Vec<crate::code::Spot>>,
    /// Each pattern used (its id), how often.
    pub patterns_used: BTreeMap<String, usize>,
    pub code_files: usize,
    pub code_classes: usize,
    pub code_functions: usize,
    pub code_methods: usize,
}

impl SiteOut {
    pub fn written(&self) -> usize {
        self.templates.iter().filter(|t| t.written.phs.is_some()).count()
    }
}

/// The PHP site's front controller, where its web server sends every path.
const FRONT: &str = "public/index.php";

/// `pages/[...path].rs`: every path of the site (but its public files, served before) answered by
/// its PHP's front controller, run as PHP would run it (phs::php::sapi::serve). The PHP keeps its
/// own CSRF check (phs's is off here: the site's forms carry the PHP's token, not phs's).
fn front_page(title: &str, pdo: bool) -> String {
    let pdo_line = if pdo { "    phs_db::pdo::ready();\n" } else { "" };
    let mut s = format!(
        "//! Every path of {title}: its PHP's front controller ({FRONT}) runs here as PHP's web server\n//! ran it (phs::php::sapi). Written by phs convert: convert again, or take it as yours (CONVERT.md).\nuse crate::phs_site::prelude::*;\n\n/// The PHP checks its own CSRF token (its forms carry the PHP's, not phs's).\npub const CSRF: bool = false;\n\nfn front(req: &Request) -> Result<Reply> {{\n{pdo_line}    code::ready();\n    let root = phs::php::rt::site_path(\"public\").string();\n    Ok(phs::php::sapi::serve(&req.incoming(\"/index.php\", &root), {FRONT:?}).into())\n}}\n"
    );
    for m in ["get", "post", "put", "patch", "delete"] {
        s.push_str(&format!("\npub fn {m}(req: &Request, _db: &Db) -> Result<Reply> {{\n    front(req)\n}}\n"));
    }
    s
}

fn rel(root: &Path, p: &Path) -> String {
    p.strip_prefix(root).unwrap_or(p).to_string_lossy().replace('\\', "/")
}

/// Reads the site and writes its templates as ภาษาไผ่ into `out` (made when missing).
/// `phs_crate`: the path a site's Cargo.toml gives for `phs`; `zone`: the machine's, seconds east of
/// UTC, for the time CONVERT.md says it was written.
pub fn write_site(root: &Path, out: &Path, phs_crate: &str, zone: i32) -> Result<SiteOut, String> {
    write_site_on(root, out, phs_crate, zone, None)
}

/// As [`write_site`], on the platform the reader took (`--platform`); None: as found in the site.
/// Its framework's patterns are the reader's, so both see the same code.
pub fn write_site_on(root: &Path, out: &Path, phs_crate: &str, zone: i32, platform: Option<crate::platform::Platform>) -> Result<SiteOut, String> {
    let started = std::time::Instant::now();
    let root = root.canonicalize().map_err(|e| format!("{}: {e}", root.display()))?;
    // DIR: empty, missing, or an earlier conversion's
    let earlier: Option<Vec<String>> = if out.exists() {
        let mark = out.join(MARK);
        if mark.is_file() {
            Some(std::fs::read_to_string(&mark).unwrap_or_default().lines().map(String::from).collect())
        } else if std::fs::read_dir(out).map(|mut d| d.next().is_some()).unwrap_or(true) {
            return Err(format!("{}: มีไฟล์อยู่แล้วและไม่ใช่ของ phs convert: ไม่เขียนทับ / holds files that are not a conversion's: nothing written over", out.display()));
        } else {
            None
        }
    } else {
        None
    };
    // DIR inside the PHP site would put the new site into the old one (and be read as its PHP next
    // time): refused, also when DIR is not made yet (its nearest folder that is, and the rest)
    let abs = if out.is_absolute() { out.to_path_buf() } else { std::env::current_dir().map_err(|e| e.to_string())?.join(out) };
    let mut base = abs.as_path();
    let mut rest = Vec::new();
    let real = loop {
        if let Ok(r) = base.canonicalize() {
            break r;
        }
        match (base.file_name(), base.parent()) {
            (Some(n), Some(p)) => {
                rest.push(n.to_os_string());
                base = p;
            }
            _ => break abs.clone(),
        }
    };
    let real = rest.iter().rev().fold(real, |p, n| p.join(n));
    if real.starts_with(&root) || rest.iter().any(|n| n == "..") {
        return Err(format!("{}: อยู่ในเว็บ PHP ที่อ่าน: เขียนที่อื่น / is inside the PHP site: write elsewhere", out.display()));
    }
    // a wrong `phs-patterns.json` stops it: said with its line, nothing written
    let platform = platform.unwrap_or_else(|| crate::platform::detect(&root).0);
    let pats = crate::patterns::Patterns::for_site(&root, platform)?;
    // read everything once: the site's names from all of it
    let mut index = SiteIndex::default();
    let mut parsed: Vec<(PathBuf, String, Vec<crate::ast::Stmt>)> = Vec::new();
    let mut so = SiteOut { started: crate::clock::now_unix(), zone, ..SiteOut::default() };
    for p in crate::php_files(&root, false) {
        let Ok(bytes) = std::fs::read(&p) else { continue };
        if bytes.len() as u64 > crate::MAX_FILE {
            so.unread.push((rel(&root, &p), "ใหญ่เกิน / too big".into()));
            continue;
        }
        let (text, _) = crate::text_of(&bytes);
        match crate::parse::parse(&text) {
            Ok(st) => parsed.push((p, text, st)),
            Err(e) => so.unread.push((rel(&root, &p), format!("{}: {}", e.line, e.msg))),
        }
    }
    // the patterns (the site's `phs-patterns.json` first) change the code as the checker saw it
    // changed; a function the site declares itself is never one of theirs
    let declared = crate::patterns::declared_functions(parsed.iter().map(|(_, _, st)| st.as_slice()));
    for (_, _, st) in &mut parsed {
        pats.apply(st, &declared, &mut so.patterns_used);
        index.learn(st);
    }
    // the site's public folder: its files are the new site's (its PHP is not)
    let public_dir = root.join("public");
    let mut public: Vec<(String, PathBuf)> = Vec::new();
    if public_dir.is_dir() {
        let mut dirs = vec![public_dir.clone()];
        while let Some(d) = dirs.pop() {
            let Ok(rd) = std::fs::read_dir(&d) else { continue };
            for e in rd.flatten() {
                let Ok(ft) = e.file_type() else { continue };
                let p = e.path();
                if ft.is_dir() {
                    dirs.push(p);
                } else if ft.is_file() && !p.extension().is_some_and(|x| x.eq_ignore_ascii_case("php")) && !crate::is_php_script(&p) && !e.file_name().to_string_lossy().starts_with('.') {
                    public.push((rel(&public_dir, &p), p));
                }
            }
        }
        public.sort();
    }
    index.public = public.iter().map(|(r, _)| r.clone()).collect();
    // the site's own files that are not PHP and not public (`database/*.sql` its installer runs, a
    // font, a template): where they were, as its code finds them from `__DIR__`; `storage/` (what
    // the site writes as it runs) only as folders; never tests, vendor, dotfiles or what phs writes
    let mut own: Vec<(String, PathBuf)> = Vec::new();
    // the new site's folder inside the old one: not walked into
    let out_c = out.canonicalize().unwrap_or_else(|_| {
        let abs = std::path::absolute(out).unwrap_or_else(|_| out.to_path_buf());
        match (abs.parent().and_then(|d| d.canonicalize().ok()), abs.file_name()) {
            (Some(d), Some(n)) => d.join(n),
            _ => abs,
        }
    });
    let mut storage_dirs: Vec<String> = Vec::new();
    {
        let mut dirs = vec![root.to_path_buf()];
        while let Some(d) = dirs.pop() {
            let Ok(rd) = std::fs::read_dir(&d) else { continue };
            for e in rd.flatten() {
                let Ok(ft) = e.file_type() else { continue };
                let p = e.path();
                let name = e.file_name().to_string_lossy().into_owned();
                let r = rel(&root, &p);
                if name.starts_with('.') || p == public_dir || out_c.starts_with(&p) {
                    continue;
                }
                if ft.is_dir() {
                    let skip = crate::SKIP.contains(&name.as_str()) || name.eq_ignore_ascii_case("tests") || name.eq_ignore_ascii_case("test") || (d == *root && name == "target");
                    if r == "storage" || r.starts_with("storage/") {
                        storage_dirs.push(r);
                        dirs.push(p);
                    } else if !skip {
                        dirs.push(p);
                    }
                } else if ft.is_file() && !r.starts_with("storage/") && !p.extension().is_some_and(|x| x.eq_ignore_ascii_case("php")) && !crate::is_php_script(&p) && !written_by_phs(&r) {
                    own.push((r, p));
                }
            }
        }
        own.sort();
        storage_dirs.sort();
    }
    // the folder views are rendered from (`View::partial`'s), else views/
    let folder = index.renderers.values().next().cloned().unwrap_or_else(|| "views".into());
    let views = root.join(&folder);
    let layouts = views.join("layouts");
    let mut names: BTreeMap<String, String> = BTreeMap::new();
    for (p, text, st) in &parsed {
        if !p.starts_with(&views) {
            continue;
        }
        let under = rel(&views, p);
        let (kind, name) = if p.starts_with(&layouts) {
            (Kind::Layout, under.trim_start_matches("layouts/").trim_end_matches(".php").replace('/', "__"))
        } else {
            (Kind::Part, view::part_name(&under))
        };
        let key = format!("{kind:?}:{name}");
        let path = rel(&root, p);
        let mut written = view::write(st, text, kind, &index);
        if let Some(other) = names.insert(key, path.clone()) {
            written.phs = None;
            written.cannot.push(view::Look { line: 1, what: format!("ชื่อ {name} ซ้ำกับ {other} / the same name as {other}") });
        }
        so.app.extend(written.app.iter().cloned());
        so.templates.push(Template { path, kind, name, written, code: text.lines().map(String::from).collect() });
    }
    // the site's code (its classes and functions) as Rust: every file that declares one, but
    // the views
    // views and the site's tests (they test the PHP, they are not the site) left out
    // A site with a front controller (public/index.php that is code) renders its views itself
    // (`require` of a path it builds, after `extract`): there the views are code too, in the table
    // of the site's files, so they run as PHP runs them, byte for byte (ก4.4); the parts written
    // from them above stay, for a person who takes the site as theirs.
    let front = parsed.iter().any(|(p, _, _)| rel(&root, p) == FRONT);
    let is_code = |p: &Path| (front || !p.starts_with(&views)) && !is_settings(&rel(&root, p)) && !rel(&root, p).split('/').any(|d| d.eq_ignore_ascii_case("tests") || d.eq_ignore_ascii_case("test"));
    so.settings = parsed.iter().map(|(p, _, _)| rel(&root, p)).filter(|r| is_settings(r)).collect();
    let code_in: Vec<(String, Vec<crate::ast::Stmt>)> = parsed.iter().filter(|(p, _, _)| is_code(p)).map(|(p, _, st)| (rel(&root, p), st.clone())).collect();
    let code_src: HashMap<String, String> = parsed.iter().filter(|(p, _, _)| is_code(p)).map(|(p, t, _)| (rel(&root, p), t.clone())).collect();
    // the front controller's top level is the global scope (`global $x` in a function reads it)
    let code = crate::code::write_entry(&code_in, &code_src, Some(FRONT));
    so.code_spots = code.spots.clone();
    so.code_missing = code.missing.clone();
    so.code_missing_at = code.missing_at.clone();
    so.code_missing_calls = code.missing_calls.clone();
    so.code_files = code.files.len().saturating_sub(1);
    so.code_classes = code.classes;
    so.code_functions = code.functions;
    so.code_methods = code.methods;
    // the files
    let pkg = out.file_name().and_then(|n| n.to_str()).unwrap_or("site").chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).collect::<String>();
    let pkg = pkg.trim_matches('-');
    let pkg = if pkg.is_empty() || pkg.starts_with(|c: char| c.is_ascii_digit()) { format!("site-{pkg}") } else { pkg.to_string() };
    let title = root.file_name().and_then(|n| n.to_str()).unwrap_or("site").to_string();
    // the site's front controller (public/index.php, its code converted): every path goes to it,
    // as the PHP site's web server sent them (its rewrite to index.php), through phs::php::sapi
    so.front = code_src.contains_key(FRONT);
    // its PDO through phs-db (beside phs), to the site's own Phai SQL file
    // (a path as Cargo.toml gives it: from the new site's folder when it is not whole)
    let phs_db = Path::new(phs_crate).parent().map(|d| d.join("phs-db")).filter(|d| (if d.is_absolute() { d.clone() } else { out.join(d) }).join("Cargo.toml").is_file()).map(|d| d.to_string_lossy().replace('\\', "/"));
    so.pdo = so.front && code_src.values().any(|t| t.contains("PDO"));
    if so.pdo && phs_db.is_none() {
        return Err(format!("เว็บนี้ใช้ PDO แต่ไม่พบ phs-db ข้าง {phs_crate} / the site uses PDO and there is no phs-db beside {phs_crate}"));
    }
    let db_dep = match (&phs_db, so.pdo) {
        (Some(d), true) => format!("phs-db = {{ path = \"{d}\" }}\n"),
        _ => String::new(),
    };
    let db_profile = if so.pdo { "\n# phai-sql's MySQL server (PDO's) makes its RSA key as it starts: optimised, a moment\n[profile.dev.package.rsa]\nopt-level = 3\n\n[profile.dev.package.crypto-bigint]\nopt-level = 3\n" } else { "" };
    let mut files: Vec<(String, String)> = vec![
        (
            "Cargo.toml".into(),
            format!(
                "# {title} converted from PHP by phs convert (Phai Studio's docs/phs_blueprint.md พ4). `phs dev` runs it.\n[package]\nname = \"{pkg}\"\nversion = \"0.1.0\"\nedition = \"2021\"\npublish = false\n\n[package.metadata.phs]\ntitle = \"{}\"\n\n[dependencies]\nphs = {{ path = \"{phs_crate}\" }}\n{db_dep}\n# a site is a workspace of its own\n[workspace]\n\n[profile.dev]\ndebug = 0\n\n[profile.dev.package.phai-crypto]\nopt-level = 3\n{db_profile}",
                title.replace('"', "")
            ),
        ),
        (format!("{pkg}.phj"), format!("# Phai Studio project: a website of ภาษาไผ่ · PHS converted from PHP (phs convert).\nlanguage = \"phs\"\nname = \"{}\"\nabout = \"แปลงจาก PHP ด้วย phs convert\"\ncargo = \"Cargo.toml\"\nopen = \"CONVERT.md\"\n", title.replace('"', ""))),
        // phs-db only when the site has it (its PDO): a site without PDO has no phs_db to call
        ("src/main.rs".into(), format!("// A site of ภาษาไผ่ · PHS converted from PHP by phs convert: phs writes src/phs_site.rs from its pages.\n#![forbid(unsafe_code)]\nmod phs_site;\n\nfn main() {{\n    // `<site> cli bin/phai demo`: one of the site's PHP command-line scripts, as `php bin/phai demo` ran it\n    if let Some(status) = phs::php::sapi::cli_from_args(|| {{\n    {}    phs_site::site::code::ready();\n    }}) {{\n        std::process::exit(status);\n    }}\n    phs::run_php(phs_site::SITE);\n}}\n", if so.pdo { "    phs_db::pdo::ready();\n    " } else { "" })),
        (
            "src/site.rs".into(),
            "//! What every page of this site sees: PHP's values and functions (phs::php), and the site's own\n//! code its PHP had (app, written by phs convert).\n\npub use phs::php::prelude::*;\n\n#[path = \"app.rs\"]\npub mod app;\n\n#[path = \"code/mod.rs\"]\npub mod code;\n".into(),
        ),
        ("src/app.rs".into(), view::app_forward(&so.app, &code.class_names, &code.function_names)),
        if so.front {
            ("pages/[...path].rs".into(), front_page(&title, so.pdo))
        } else {
            (
            "pages/index.phs".into(),
            "<?# Written by phs convert until ก4 writes the site's own pages from its PHP. ?>\n<!DOCTYPE html>\n<html lang=\"th\"><head><meta charset=\"utf-8\"><title>phs convert</title></head>\n<body><p>เว็บนี้แปลงจาก PHP: หน้าจอเป็น part แล้ว หน้าของเว็บมาในขั้นถัดไป (CONVERT.md)</p></body></html>\n".into(),
            )
        },
        (".gitignore".into(), "/target\n/data\n".into()),
    ];
    for (f, text) in &code.files {
        files.push((format!("src/{f}"), text.clone()));
    }
    for t in &so.templates {
        let Some(phs) = &t.written.phs else { continue };
        let head = format!("<?# {} of {title}, written by phs convert: change the PHP and convert again, or take it as yours (CONVERT.md). ?>\n", t.path);
        match t.kind {
            Kind::Part => {
                files.push((format!("parts/{}.phs", t.name), head + phs));
                files.push((format!("parts/{}.rs", t.name), format!("//! {}: its data (`$data` of the PHP) as one PHP value.\npub type Part = phs::php::Value;\n", t.path)));
            }
            Kind::Layout => files.push((format!("layouts/{}.phs", t.name), head + phs)),
        }
    }
    // a part a page puts in that is not written (yet): one that says so when it is shown
    let written_parts: BTreeSet<&str> = so.templates.iter().filter(|t| t.kind == Kind::Part && t.written.phs.is_some()).map(|t| t.name.as_str()).collect();
    let wanted: BTreeSet<String> = so.templates.iter().filter(|t| t.written.phs.is_some()).flat_map(|t| t.written.parts.iter().cloned()).collect();
    for name in wanted.iter().filter(|n| !written_parts.contains(n.as_str())) {
        let why = match so.templates.iter().find(|t| t.kind == Kind::Part && &t.name == name) {
            Some(t) => format!("{} ยังไม่ได้แปลง (CONVERT.md) / not converted yet", t.path),
            None => format!("ไม่มี view {} ในเว็บ PHP / no such view in the PHP site", name.replace("__", "/")),
        };
        files.push((format!("parts/{name}.phs"), format!("<?# Written by phs convert in place of a view not converted: it answers 500 with why. ?>\n<?raw f::raw(&f::todo({})) ?>\n", crate::view::lit(&why))));
        files.push((format!("parts/{name}.rs"), "pub type Part = phs::php::Value;\n".into()));
    }
    files.push(("CONVERT.md".into(), report(&so, &title) + &format!("\n---\nแปลงเมื่อ {} ใช้เวลาอ่านและแปลง {} / converted {} in {:.1} s\n", crate::clock::date_time(so.started, zone), crate::clock::span(started.elapsed()), crate::clock::date_time(so.started, zone), started.elapsed().as_secs_f64())));
    // write, then take away what an earlier conversion wrote and this one did not
    let now: BTreeSet<String> = files.iter().map(|(f, _)| f.clone()).collect();
    for (f, content) in &files {
        let p = out.join(f);
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
        }
        // an unchanged file is not written (its time stays: phs build does not build it again)
        if std::fs::read_to_string(&p).ok().as_deref() != Some(content.as_str()) {
            std::fs::write(&p, content).map_err(|e| format!("{}: {e}", p.display()))?;
        }
    }
    // the public folder's files, copied when changed
    for (r, p) in &public {
        let to = out.join("public").join(r);
        let same = std::fs::metadata(&to).ok().zip(std::fs::metadata(p).ok()).is_some_and(|(a, b)| a.len() == b.len()) && std::fs::read(&to).ok() == std::fs::read(p).ok();
        if !same {
            if let Some(d) = to.parent() {
                std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
            }
            std::fs::copy(p, &to).map_err(|e| format!("{}: {e}", p.display()))?;
        }
    }
    // the site's own files, copied when changed; storage's folders made
    for (r, p) in &own {
        let to = out.join(r);
        let same = std::fs::metadata(&to).ok().zip(std::fs::metadata(p).ok()).is_some_and(|(a, b)| a.len() == b.len()) && std::fs::read(&to).ok() == std::fs::read(p).ok();
        if !same {
            if let Some(d) = to.parent() {
                std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
            }
            std::fs::copy(p, &to).map_err(|e| format!("{}: {e}", p.display()))?;
        }
    }
    for d in &storage_dirs {
        std::fs::create_dir_all(out.join(d)).map_err(|e| format!("{d}: {e}"))?;
    }
    let now: BTreeSet<String> = now.into_iter().chain(public.iter().map(|(r, _)| format!("public/{r}"))).chain(own.iter().map(|(r, _)| r.clone())).collect();
    for old in earlier.unwrap_or_default() {
        if !now.contains(&old) && !old.contains("..") && !old.is_empty() {
            let _ = std::fs::remove_file(out.join(&old));
        }
    }
    let mut mark = String::from("# what phs convert wrote here (it writes them again, and takes away those it no longer writes)\n");
    for f in &now {
        mark.push_str(f);
        mark.push('\n');
    }
    std::fs::write(out.join(MARK), mark).map_err(|e| e.to_string())?;
    so.files = now.into_iter().collect();
    Ok(so)
}

/// CONVERT.md: what was written, the places to look at with their code, what is not written yet.
pub fn report(so: &SiteOut, title: &str) -> String {
    let parts = so.templates.iter().filter(|t| t.kind == Kind::Part).count();
    let mut o = format!(
        "# {title}: แปลงจาก PHP / converted from PHP\n\nเขียนโดย `phs convert` (Phai Studio's docs/phs_blueprint.md พ4 ก3). หน้าจอ (view) {parts} ไฟล์และ layout {} ไฟล์:\nเขียนเป็น `.phs` แล้ว {} ไฟล์, ยังไม่ได้เขียน {} ไฟล์ (ด้านล่างบอกเหตุพร้อม code)\n",
        so.templates.len() - parts,
        so.written(),
        so.templates.len() - so.written()
    );
    let fix_count: usize = so.templates.iter().map(|t| t.written.look.len() + t.written.cannot.len()).sum::<usize>() + so.code_spots.len() + so.code_missing_calls.values().map(Vec::len).sum::<usize>();
    o.push_str(&format!(
        "\n## แก้เองตรงไหน / what to fix yourself ({fix_count})\n\nตัวแปลงลองทุกทางแล้ว (pattern ของเว็บ ของ framework และของภาษา) จุดข้างล่างยังแปลงไม่ได้: ทุกจุดบอกไฟล์ บรรทัด โค้ด PHP และเหตุผล.\nแก้ได้สองทาง: แก้ PHP ตรงนั้นแล้วแปลงใหม่ (ทางที่ดี: แปลงครั้งต่อไปไม่ต้องแก้อีก) หรือเพิ่ม pattern ใน `{}` แล้วแปลงใหม่; แก้ใน Rust ที่เขียนแล้วก็ได้ แต่แปลงใหม่จะเขียนทับ.\n/ The converter tried every way (the site's, the framework's and the language's patterns); the places below did not convert. Each says its file, line, PHP and why. Fix the PHP there and convert again, or add a pattern; a fix in the written Rust is lost when converted again.\n",
        crate::patterns::SITE_FILE
    ));
    let code = |t: &Template, line: u32| t.code.get((line as usize).saturating_sub(1)).map(|l| l.trim().to_string()).unwrap_or_default();
    let looks: usize = so.templates.iter().map(|t| t.written.look.len()).sum();
    o.push_str(&format!("\n## จุดนี้ต้องดู / to look at ({looks})\n\nหน้าเขียนแล้ว แต่ตรงนี้ส่งค่าออกเหมือน PHP ทุกตัวอักษรโดยไม่รู้ว่าปลอดภัยไหม หรือยังแปลงไม่ได้ (ถึงตรงนั้นหน้าตอบ 500 บอกบรรทัด)\n\n"));
    for t in &so.templates {
        for l in &t.written.look {
            o.push_str(&format!("- `{}:{}` {}\n  ```php\n  {}\n  ```\n", t.path, l.line, l.what, code(t, l.line)));
        }
    }
    let not: Vec<&Template> = so.templates.iter().filter(|t| t.written.phs.is_none()).collect();
    o.push_str(&format!("\n## ยังไม่ได้เขียน / not written yet ({})\n\nทำงานเอง (ตั้งค่าซ้ำ, ลูปที่นับ...) ซึ่ง `.phs` ไม่มี: ส่วนนั้นจะย้ายไปเป็นฟังก์ชันใน `.rs` ของ part\n\n", not.len()));
    for t in not {
        o.push_str(&format!("### `{}`\n\n", t.path));
        for l in &t.written.cannot {
            o.push_str(&format!("- บรรทัด {}: {}\n  ```php\n  {}\n  ```\n", l.line, l.what, code(t, l.line)));
        }
        o.push('\n');
    }
    if so.front {
        o.push_str(&format!(
            "\n## ทางเข้าของเว็บ / the site's front controller\n\nทุกที่อยู่ (ยกเว้นไฟล์ใน `public/`) ไปที่ `{FRONT}` ของเว็บ ทำงานแบบที่ PHP ทำ (`pages/[...path].rs`: `$_SERVER`, `$_GET`, `$_POST`, session, header, cookie) เว็บตรวจ CSRF ของมันเอง{}\n",
            if so.pdo { "; PDO ไปที่ไฟล์ Phai SQL ของเว็บ (`data/site.phdb`, หรือ `PHS_DB`) ผ่าน MySQL ของ phai-sql ในโปรแกรมเดียวกัน: ค่า DSN รหัสผ่านใน PHP ไม่ใช้ / PDO goes to the site's Phai SQL file through phai-sql's MySQL, in the same program; the DSN and password in the PHP are not used" } else { "" }
        ));
    }
    if !so.settings.is_empty() {
        o.push_str(&format!("\n## ค่าตั้งของเว็บ / the site's settings ({})\n\nไม่ได้แปลงเป็นโค้ด (มีรหัสผ่าน และเว็บอาจเขียนเอง): วางไว้ในโฟลเดอร์ของเว็บใหม่ แล้ว phs อ่านตอนทำงาน ถ้ามีแต่ค่า (`return [...]`) / not converted (passwords; the site may write them): put them in the new site's folder, phs reads them when it runs, if they are only values.\n\n", so.settings.len()));
        for f in &so.settings {
            o.push_str(&format!("- `{f}`\n"));
        }
    }
    if !so.unread.is_empty() {
        o.push_str(&format!("\n## อ่านไม่ได้ / not read ({})\n\n", so.unread.len()));
        for (f, why) in &so.unread {
            o.push_str(&format!("- `{f}`: {why}\n"));
        }
    }
    // the code (ก4)
    o.push_str(&format!(
        "\n## code ของเว็บ / the site's code (ก4)\n\nเขียนเป็น Rust ใน `src/code/` แล้ว {} ไฟล์: class {} ตัว, method {} ตัว, ฟังก์ชัน {} ตัว\n",
        so.code_files, so.code_classes, so.code_methods, so.code_functions
    ));
    o.push_str(&format!("\n### จุดนี้ต้องดู / to look at ({})\n\nเขียนแล้วแต่ไม่เหมือน PHP ทุกอย่าง หรือยังแปลงไม่ได้ (ถึงตรงนั้นเกิด exception บอกไฟล์และบรรทัด)\n\n", so.code_spots.len()));
    for sp in &so.code_spots {
        o.push_str(&format!("- `{}:{}` {}\n", sp.file, sp.line, sp.what));
        if !sp.code.is_empty() {
            o.push_str(&format!("  ```php\n  {}\n  ```\n", sp.code));
        }
    }
    if !so.code_missing.is_empty() {
        let mut m: Vec<(&String, &usize)> = so.code_missing.iter().collect();
        m.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
        o.push_str(&format!("\n### ฟังก์ชันของ PHP ที่ phs::php ยังไม่มี / PHP's functions phs::php does not have yet ({})\n\nเรียกแล้วเกิด exception บอกชื่อ (ก4.2 เพิ่ม): ชื่อ (จำนวนที่เรียก)\n\n", m.len()));
        let line: Vec<String> = m.iter().map(|(n, c)| format!("`{n}` ({c})")).collect();
        o.push_str(&line.join(", "));
        o.push('\n');
        // each place it is called: the person fixes each, or one pattern fixes them all
        o.push_str("\nทุกที่ที่เรียก: แก้ทีละที่ หรือเพิ่ม pattern ตัวเดียวแก้ได้ทุกที่ / every place it is called: fix each, or one pattern fixes them all\n");
        for (n, _) in &m {
            let Some(calls) = so.code_missing_calls.get(*n) else { continue };
            o.push_str(&format!("\n- `{n}()` ({} ที่ / places)\n", calls.len()));
            for c in calls {
                o.push_str(&format!("  - `{}:{}`", c.file, c.line));
                if !c.code.is_empty() {
                    o.push_str(&format!(" `{}`", c.code.replace('`', "'")));
                }
                o.push('\n');
            }
        }
        // a draft for each: written into the site's phs-patterns.json, `then` filled in, and the
        // next conversion uses it (docs/convert-blueprint.md 4)
        o.push_str(&format!(
            "\n#### ร่าง pattern / draft patterns\n\nยังไม่มี pattern: ใส่ในไฟล์ `{}` ข้างโค้ด PHP เติม `then` (PHP ที่ phs มี) แล้วแปลงใหม่ / no pattern yet: put in `{}` beside the PHP, fill `then`, convert again\n\n```json\n{{\n  \"patterns\": [\n",
            crate::patterns::SITE_FILE,
            crate::patterns::SITE_FILE
        ));
        let drafts: Vec<String> = m
            .iter()
            .map(|(n, _)| {
                let (args, at) = match so.code_missing_at.get(*n) {
                    Some(f) => (f.args, format!("{}:{}", f.file, f.line)),
                    None => (0, String::new()),
                };
                let slots: Vec<String> = (1..=args).map(|i| format!("$a{i}")).collect();
                let n = n.replace('\\', "\\\\").replace('"', "\\\"");
                format!("    {{ \"id\": \"{n}\", \"when\": \"{n}({})\", \"then\": \"\", \"why\": \"{at}\" }}", slots.join(", "))
            })
            .collect();
        o.push_str(&drafts.join(",\n"));
        o.push_str("\n  ]\n}\n```\n");
    }
    if !so.patterns_used.is_empty() {
        o.push_str(&format!("\n### pattern ที่ใช้ / patterns used ({})\n\nแปลงตาม pattern (`{}` ของเว็บก่อน แล้ว patterns/php.json ของตัวแปลง): id (จำนวนที่แทน)\n\n", so.patterns_used.len(), crate::patterns::SITE_FILE));
        let used: Vec<String> = so.patterns_used.iter().map(|(id, n)| format!("`{id}` ({n})")).collect();
        o.push_str(&used.join(", "));
        o.push('\n');
    }
    o.push_str(&format!("\n## ชื่อของเว็บที่หน้าเรียก / the site's own names the pages call ({})\n\nอยู่ใน `src/app.rs`: แต่ละชื่อไปที่ code ของเว็บ (`src/code/`)\n\n", so.app.len()));
    for n in &so.app {
        o.push_str(&match n {
            AppName::Function(f) => format!("- `{f}()`\n"),
            AppName::Const(c) => format!("- `{c}`\n"),
            AppName::Method(c, m) => format!("- `{c}::{m}()`\n"),
            AppName::ClassConst(c, k) => format!("- `{c}::{k}`\n"),
        });
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("phs-convert-out-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    fn put(root: &Path, f: &str, text: &str) {
        let p = root.join(f);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }

    /// The site's own files that are not PHP go with it, where they were (its installer's SQL, a
    /// font under src/); storage/ only as folders; tests, vendor, dotfiles and what phs writes
    /// itself (Cargo.toml, data/site.phdb) are not copied; a file gone from the site goes again.
    #[test]
    fn the_site_s_own_files_go_with_it() {
        let src = tmp("own-src");
        let out = tmp("own-out");
        put(&src, "public/index.php", "<?php echo 1;");
        put(&src, "database/schema/a.sql", "CREATE TABLE t (id INT);");
        put(&src, "database/seeds/b.sql", "INSERT INTO t VALUES (1);");
        put(&src, "src/Core/fonts/f.ttf", "font");
        put(&src, "src/Core/Pdf.php", "<?php class Pdf {}");
        put(&src, "storage/logs/old.log", "a log line");
        put(&src, "storage/uploads/x/y.png", "png");
        put(&src, "tests/fixture.sql", "no");
        put(&src, "vendor/lib/readme.txt", "no");
        put(&src, ".env", "SECRET=no");
        put(&src, "Cargo.toml", "[package] # not this site's");
        put(&src, "data/site.phdb", "not phs's file");
        put(&src, "data/rates.csv", "1,2");
        // a command-line script: PHP, converted, not copied; a shell script beside it is a file
        put(&src, "bin/tool", "#!/usr/bin/env php\n<?php\necho count($argv), PHP_EOL;\nexit(3);\n");
        put(&src, "bin/backup", "#!/bin/sh\necho php is not this\n");
        // a place the writer cannot write carries a remark in the Rust, file and line (the owner: "ทำ remark ในไฟล์เลย")
        put(&src, "src/odd.php", "<?php\nfunction odd() {\n    $o = new class { public $a = 1; };\n    return $o;\n}\n");
        write_site(&src, &out, "../phs", 7 * 3600).expect("written");
        assert!(!out.join("bin/tool").exists(), "a PHP script is code, not a file");
        assert!(out.join("bin/backup").is_file());
        let odd = std::fs::read_to_string(out.join("src/code/src_odd.rs")).unwrap();
        assert!(odd.contains("/* ⚠ phs convert: src/odd.php:3: ") && odd.contains("new class"), "{odd}");
        let files = std::fs::read_to_string(out.join("src/code/mod.rs")).unwrap();
        assert!(files.contains("(\"bin/tool\", bin_tool::__file)"), "{files}");
        let tool = std::fs::read_to_string(out.join("src/code/bin_tool.rs")).unwrap();
        assert!(!tool.contains("/usr/bin/env") && tool.contains("rt::exit"), "{tool}");
        assert!(std::fs::read_to_string(out.join("src/main.rs")).unwrap().contains("sapi::cli_from_args"));
        for f in ["database/schema/a.sql", "database/seeds/b.sql", "src/Core/fonts/f.ttf", "data/rates.csv"] {
            assert_eq!(std::fs::read(out.join(f)).ok(), std::fs::read(src.join(f)).ok(), "{f}");
        }
        assert!(out.join("storage/logs").is_dir() && out.join("storage/uploads/x").is_dir());
        for f in ["storage/logs/old.log", "storage/uploads/x/y.png", "tests/fixture.sql", "vendor/lib/readme.txt", ".env", "src/Core/Pdf.php"] {
            assert!(!out.join(f).exists(), "{f} not copied");
        }
        assert_ne!(std::fs::read_to_string(out.join("Cargo.toml")).unwrap(), "[package] # not this site's");
        assert!(!out.join("data/site.phdb").exists() || std::fs::read_to_string(out.join("data/site.phdb")).unwrap() != "not phs's file");
        std::fs::remove_file(src.join("database/seeds/b.sql")).unwrap();
        write_site(&src, &out, "../phs", 7 * 3600).expect("again");
        assert!(!out.join("database/seeds/b.sql").exists(), "gone from the site, gone here");
        let _ = std::fs::remove_dir_all(&src);
        let _ = std::fs::remove_dir_all(&out);
    }

    #[test]
    fn a_site_written_and_written_again() {
        let src = tmp("src");
        put(&src, "src/helpers.php", "<?php function e($v) { return htmlspecialchars((string) $v); }\nclass View { public static function partial(string $t, array $d = []) { return self::file(\"views/{$t}.php\", $d); } }\n");
        put(&src, "views/a/list.php", "<ul><?php foreach ($rows as $r): ?><li><?= e($r) ?></li><?php endforeach ?></ul><?= View::partial('a/row', ['x' => 1]) ?>");
        put(&src, "views/a/row.php", "<?php $n = 0; $n += 1; ?><b><?= $n ?></b>");
        put(&src, "views/a/old.php", "<p>old</p>");
        put(&src, "views/layouts/app.php", "<html><body><?= $content ?></body></html>");
        put(&src, "public/js/app.js", "1");
        put(&src, "public/index.php", "<?php // the PHP site's door");
        put(&src, "config.php", "<?php return ['db' => ['password' => 'not-in-the-rust-9q7']];");
        put(&src, "src/Config.php", "<?php class Config { const X = 1; }");
        let out = tmp("out");
        let so = write_site(&src, &out, "../phs", 7 * 3600).expect("written");
        assert_eq!((so.templates.len(), so.written()), (4, 3), "{:?}", so.templates.iter().map(|t| (&t.path, &t.written.cannot)).collect::<Vec<_>>());
        let list = std::fs::read_to_string(out.join("parts/a__list.phs")).unwrap();
        assert!(list.contains("<li><?= r ?></li>") && list.contains("<?part \"a__row\""), "{list}");
        // a part used but not written: one that says why when shown
        let row = std::fs::read_to_string(out.join("parts/a__row.phs")).unwrap();
        assert!(row.contains("f::todo(") && row.contains("views/a/row.php"), "{row}");
        assert!(std::fs::read_to_string(out.join("layouts/app.phs")).unwrap().contains("<?slot ?>"));
        assert!(out.join("public/js/app.js").is_file() && !out.join("public/index.php").exists());
        let report = std::fs::read_to_string(out.join("CONVERT.md")).unwrap();
        assert!(report.contains("views/a/row.php") && report.contains("$n += 1;"), "{report}");
        // the settings: never in what is written, said in the report; a class named Config is code
        assert_eq!(so.settings, vec!["config.php".to_string()]);
        assert!(report.contains("`config.php`"), "{report}");
        let mut dirs = vec![out.clone()];
        while let Some(d) = dirs.pop() {
            for e in std::fs::read_dir(&d).unwrap().flatten() {
                if e.path().is_dir() {
                    dirs.push(e.path());
                } else {
                    let t = std::fs::read(e.path()).unwrap();
                    assert!(!t.windows(19).any(|w| w == b"not-in-the-rust-9q7"), "{}", e.path().display());
                }
            }
        }
        assert!(std::fs::read_to_string(out.join("src/code/mod.rs")).unwrap().contains("\"src/Config.php\""));
        // its front controller takes every path (no PDO here: no phs-db)
        let front = std::fs::read_to_string(out.join("pages/[...path].rs")).unwrap();
        assert!(front.contains("sapi::serve(") && front.contains("\"public/index.php\"") && front.contains("pub const CSRF: bool = false;") && !front.contains("phs_db"), "{front}");
        assert!(!out.join("pages/index.phs").exists() && !std::fs::read_to_string(out.join("Cargo.toml")).unwrap().contains("phs-db"));
        assert!(report.contains("public/index.php"), "{report}");
        // its program has no phs-db to call either (it did not build: phs_db unresolved)
        let main = std::fs::read_to_string(out.join("src/main.rs")).unwrap();
        assert!(!main.contains("phs_db") && main.contains("        phs_site::site::code::ready();\n    }) {"), "{main}");
        // written again: a view gone takes its part away; a file of the owner's stays
        std::fs::remove_file(src.join("views/a/old.php")).unwrap();
        put(&out, "parts/mine.phs", "<p>mine</p>");
        write_site(&src, &out, "../phs", 7 * 3600).expect("written again");
        assert!(!out.join("parts/a__old.phs").exists() && out.join("parts/a__list.phs").is_file());
        assert!(out.join("parts/mine.phs").is_file());
        // a folder of someone's, or inside the PHP site: nothing written
        let theirs = tmp("theirs");
        put(&theirs, "x.txt", "keep");
        assert!(write_site(&src, &theirs, "../phs", 7 * 3600).is_err());
        assert!(write_site(&src, &src.join("converted"), "../phs", 7 * 3600).is_err());
        assert!(write_site(&src, &src.join("a/b"), "../phs", 7 * 3600).is_err() && !src.join("a").exists());
        for d in [&src, &out, &theirs] {
            let _ = std::fs::remove_dir_all(d);
        }
    }

    #[test]
    fn a_site_with_pdo_takes_phs_db() {
        let src = tmp("pdo-src");
        put(&src, "public/index.php", "<?php require dirname(__DIR__) . '/src/db.php';");
        put(&src, "src/db.php", "<?php $pdo = new PDO('mysql:host=x;dbname=y', 'u', 'p'); echo $pdo->query('SELECT 1')->fetchColumn();");
        let phs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../phs").to_string_lossy().replace('\\', "/");
        let out = tmp("pdo-out");
        let so = write_site(&src, &out, &phs, 7 * 3600).expect("written");
        assert!(so.front && so.pdo);
        let cargo = std::fs::read_to_string(out.join("Cargo.toml")).unwrap();
        assert!(cargo.contains("phs-db = { path = ") && cargo.contains("[profile.dev.package.rsa]"), "{cargo}");
        let front = std::fs::read_to_string(out.join("pages/[...path].rs")).unwrap();
        // the library's classes given before the site's table is made
        assert!(front.find("phs_db::pdo::ready()") < front.find("code::ready()"), "{front}");
        let main = std::fs::read_to_string(out.join("src/main.rs")).unwrap();
        assert!(main.contains("        phs_db::pdo::ready();\n        phs_site::site::code::ready();\n"), "{main}");
        // no phs-db beside the phs it is given: said, nothing written
        let out2 = tmp("pdo-out2");
        assert!(write_site(&src, &out2, "../phs", 7 * 3600).unwrap_err().contains("phs-db") && !out2.exists());
        let _ = std::fs::remove_dir_all(&out2);
        for d in [&src, &out] {
            let _ = std::fs::remove_dir_all(d);
        }
    }
}

/// A file of the site's settings: a PHP file at its top whose name has `config` in it
/// (`config.php`, `config.example.php`, `app.config.php`). Never converted: it holds passwords and
/// the site may write it (an installer); phs reads it when it runs (phs::php::include).
/// A path `phs convert` writes in the new site: a site's own file there is not copied over it.
fn written_by_phs(rel: &str) -> bool {
    let top = rel.split('/').next().unwrap_or_default();
    matches!(rel, "Cargo.toml" | "Cargo.lock" | "CONVERT.md" | "src/main.rs" | "src/app.rs" | "src/site.rs" | "src/phs_site.rs" | "data/site.phdb" | "data/_users.phdb")
        || matches!(top, "pages" | "parts" | "target")
        || rel.starts_with("data/sessions/")
        || rel.starts_with("src/code/")
        || (!rel.contains('/') && rel.ends_with(".phj"))
}

pub fn is_settings(rel: &str) -> bool {
    !rel.contains('/') && rel.to_ascii_lowercase().contains("config") && rel.to_ascii_lowercase().ends_with(".php")
}
