//! A Node site as the converter sees it: `package.json` (its type, entry, scripts, packages,
//! workspaces), `tsconfig.json` (paths, decorators, JSX; comments and trailing commas allowed, as
//! TypeScript reads it, and `extends` followed inside the site), the framework it is written on
//! and the files of its server. Read only: nothing is run, `node_modules` is never read, and
//! `.env` is never opened (it holds passwords; the converted site reads it when it runs).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::strip::Options;

/// A JSON value (enough for package.json and tsconfig.json).
#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl Json {
    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Obj(v) => v.iter().rev().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    pub fn str(&self) -> Option<&str> {
        match self {
            Json::Str(s) => Some(s),
            _ => None,
        }
    }

    pub fn bool(&self) -> Option<bool> {
        match self {
            Json::Bool(b) => Some(*b),
            _ => None,
        }
    }

    pub fn entries(&self) -> &[(String, Json)] {
        match self {
            Json::Obj(v) => v,
            _ => &[],
        }
    }

    pub fn items(&self) -> &[Json] {
        match self {
            Json::Arr(v) => v,
            _ => &[],
        }
    }
}

/// Reads JSON, with the comments and trailing commas tsconfig.json may hold. Nesting is
/// bounded (a file of brackets alone cannot overflow the stack).
pub fn parse_json(s: &str) -> Result<Json, String> {
    let mut p = JsonP { b: s.as_bytes(), s, i: 0, depth: 0 };
    p.ws();
    let v = p.value()?;
    p.ws();
    if p.i < p.b.len() {
        return Err(format!("เกินมาที่ตำแหน่ง / trailing text at {}", p.i));
    }
    Ok(v)
}

struct JsonP<'a> {
    b: &'a [u8],
    s: &'a str,
    i: usize,
    depth: usize,
}

impl<'a> JsonP<'a> {
    fn ws(&mut self) {
        loop {
            while self.i < self.b.len() && (self.b[self.i] as char).is_ascii_whitespace() {
                self.i += 1;
            }
            if self.s[self.i..].starts_with("//") {
                self.i = self.s[self.i..].find('\n').map(|j| self.i + j).unwrap_or(self.b.len());
            } else if self.s[self.i..].starts_with("/*") {
                self.i = self.s[self.i + 2..].find("*/").map(|j| self.i + 2 + j + 2).unwrap_or(self.b.len());
            } else if self.s[self.i..].starts_with('\u{feff}') {
                self.i += 3;
            } else {
                return;
            }
        }
    }

    fn value(&mut self) -> Result<Json, String> {
        self.depth += 1;
        if self.depth > 256 {
            return Err("ซ้อนลึกเกินไป / nested too deeply".into());
        }
        let r = self.value_inner();
        self.depth -= 1;
        r
    }

    fn value_inner(&mut self) -> Result<Json, String> {
        match self.b.get(self.i) {
            None => Err("จบก่อนเวลา / unexpected end".into()),
            Some(b'{') => {
                self.i += 1;
                let mut v = Vec::new();
                loop {
                    self.ws();
                    if self.b.get(self.i) == Some(&b'}') {
                        self.i += 1;
                        return Ok(Json::Obj(v));
                    }
                    let k = self.string()?;
                    self.ws();
                    if self.b.get(self.i) != Some(&b':') {
                        return Err(format!("ต้องมี : ที่ / expected ':' at {}", self.i));
                    }
                    self.i += 1;
                    self.ws();
                    let val = self.value()?;
                    v.push((k, val));
                    self.ws();
                    match self.b.get(self.i) {
                        Some(b',') => self.i += 1,
                        Some(b'}') => {}
                        _ => return Err(format!("ต้องมี , หรือ }} ที่ / expected ',' or '}}' at {}", self.i)),
                    }
                }
            }
            Some(b'[') => {
                self.i += 1;
                let mut v = Vec::new();
                loop {
                    self.ws();
                    if self.b.get(self.i) == Some(&b']') {
                        self.i += 1;
                        return Ok(Json::Arr(v));
                    }
                    v.push(self.value()?);
                    self.ws();
                    match self.b.get(self.i) {
                        Some(b',') => self.i += 1,
                        Some(b']') => {}
                        _ => return Err(format!("ต้องมี , หรือ ] ที่ / expected ',' or ']' at {}", self.i)),
                    }
                }
            }
            Some(b'"') => Ok(Json::Str(self.string()?)),
            Some(b't') if self.s[self.i..].starts_with("true") => {
                self.i += 4;
                Ok(Json::Bool(true))
            }
            Some(b'f') if self.s[self.i..].starts_with("false") => {
                self.i += 5;
                Ok(Json::Bool(false))
            }
            Some(b'n') if self.s[self.i..].starts_with("null") => {
                self.i += 4;
                Ok(Json::Null)
            }
            Some(_) => {
                let start = self.i;
                while self.i < self.b.len() && matches!(self.b[self.i], b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9') {
                    self.i += 1;
                }
                self.s[start..self.i]
                    .parse::<f64>()
                    .map(Json::Num)
                    .map_err(|_| format!("อ่านค่าไม่ได้ที่ / no value at {start}"))
            }
        }
    }

    fn string(&mut self) -> Result<String, String> {
        if self.b.get(self.i) != Some(&b'"') {
            return Err(format!("ต้องมีข้อความที่ / expected a string at {}", self.i));
        }
        self.i += 1;
        let mut out = String::new();
        loop {
            let Some(&c) = self.b.get(self.i) else { return Err("ข้อความไม่จบ / unterminated string".into()) };
            match c {
                b'"' => {
                    self.i += 1;
                    return Ok(out);
                }
                b'\\' => {
                    let e = *self.b.get(self.i + 1).ok_or("ข้อความไม่จบ / unterminated string")?;
                    self.i += 2;
                    match e {
                        b'n' => out.push('\n'),
                        b't' => out.push('\t'),
                        b'r' => out.push('\r'),
                        b'b' => out.push('\u{8}'),
                        b'f' => out.push('\u{c}'),
                        b'u' => {
                            let h = self.s.get(self.i..self.i + 4).ok_or("\\u ไม่ครบ / short \\u")?;
                            let mut cp = u32::from_str_radix(h, 16).map_err(|_| "\\u ผิด / bad \\u")?;
                            self.i += 4;
                            if (0xd800..0xdc00).contains(&cp) && self.s[self.i..].starts_with("\\u") {
                                if let Some(lo) = self.s.get(self.i + 2..self.i + 6).and_then(|h| u32::from_str_radix(h, 16).ok()) {
                                    if (0xdc00..0xe000).contains(&lo) {
                                        cp = 0x10000 + ((cp - 0xd800) << 10) + (lo - 0xdc00);
                                        self.i += 6;
                                    }
                                }
                            }
                            out.push(char::from_u32(cp).unwrap_or('\u{fffd}'));
                        }
                        other => out.push(other as char),
                    }
                }
                _ => {
                    let ch = self.s[self.i..].chars().next().unwrap();
                    out.push(ch);
                    self.i += ch.len_utf8();
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Framework {
    Express,
    Nest,
    Fastify,
    Koa,
    Hapi,
    Next,
    /// `http.createServer` and the like, no framework.
    Plain,
}

impl Framework {
    pub fn title(self) -> &'static str {
        match self {
            Framework::Express => "Express",
            Framework::Nest => "NestJS",
            Framework::Fastify => "Fastify",
            Framework::Koa => "Koa",
            Framework::Hapi => "hapi",
            Framework::Next => "Next.js",
            Framework::Plain => "Node (ไม่มี framework / no framework)",
        }
    }

    /// Its layer is in the converter (blueprint 10.7: Express at ท5, NestJS and Fastify at ท6).
    pub fn ready(self) -> bool {
        matches!(self, Framework::Express | Framework::Plain)
    }
}

#[derive(Clone, Debug, Default)]
pub struct TsConfig {
    pub found: bool,
    pub base_url: Option<String>,
    /// `paths`: a pattern and where it points (first target).
    pub paths: Vec<(String, Vec<String>)>,
    pub root_dir: Option<String>,
    pub out_dir: Option<String>,
    pub target: Option<String>,
    pub module: Option<String>,
    pub jsx: Option<String>,
    pub jsx_factory: Option<String>,
    pub jsx_fragment: Option<String>,
    pub experimental_decorators: bool,
    pub emit_decorator_metadata: bool,
    pub include: Vec<String>,
    pub exclude: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct Project {
    pub root: PathBuf,
    pub name: String,
    /// `"type": "module"`: `.js` files are ES modules.
    pub esm: bool,
    pub main: Option<String>,
    pub scripts: Vec<(String, String)>,
    /// Packages and their versions (dependencies, then devDependencies marked).
    pub deps: BTreeMap<String, String>,
    pub dev_deps: BTreeMap<String, String>,
    pub workspaces: Vec<String>,
    pub framework: Framework,
    pub tsconfig: TsConfig,
    /// The first file the server runs, when it could be found.
    pub entry: Option<PathBuf>,
    /// Why the entry is that file.
    pub entry_why: String,
    /// What could not be read in package.json or tsconfig.json.
    pub problems: Vec<String>,
}

impl Project {
    /// The eraser's options for the files of this project.
    pub fn options(&self) -> Options {
        let t = &self.tsconfig;
        Options {
            ts: true,
            jsx: false,
            experimental_decorators: t.experimental_decorators,
            decorator_metadata: t.emit_decorator_metadata,
            jsx_factory: t.jsx_factory.clone().unwrap_or_else(|| "React.createElement".into()),
            jsx_fragment: t.jsx_fragment.clone().unwrap_or_else(|| "React.Fragment".into()),
        }
    }

    pub fn has_dep(&self, name: &str) -> bool {
        self.deps.contains_key(name) || self.dev_deps.contains_key(name)
    }
}

/// The site is a Node site (a `package.json` with server code), not a PHP one.
pub fn is_node_site(root: &Path) -> bool {
    if !root.join("package.json").is_file() {
        return false;
    }
    // A PHP site with a package.json for its front-end tools stays a PHP site.
    if root.join("composer.json").is_file() || root.join("index.php").is_file() || root.join("artisan").is_file() {
        return false;
    }
    true
}

/// Reads the project at `root` (None without a package.json).
pub fn read(root: &Path) -> Option<Project> {
    let text = std::fs::read_to_string(root.join("package.json")).ok()?;
    let mut problems = Vec::new();
    let pkg = match parse_json(&text) {
        Ok(j) => j,
        Err(e) => {
            problems.push(format!("package.json: {e}"));
            Json::Obj(Vec::new())
        }
    };
    let deps_of = |key: &str| -> BTreeMap<String, String> {
        pkg.get(key)
            .map(|d| d.entries().iter().map(|(k, v)| (k.clone(), v.str().unwrap_or("").to_string())).collect())
            .unwrap_or_default()
    };
    let deps = deps_of("dependencies");
    let dev_deps = deps_of("devDependencies");
    let scripts: Vec<(String, String)> = pkg
        .get("scripts")
        .map(|s| s.entries().iter().map(|(k, v)| (k.clone(), v.str().unwrap_or("").to_string())).collect())
        .unwrap_or_default();
    let workspaces = match pkg.get("workspaces") {
        Some(Json::Arr(v)) => v.iter().filter_map(|x| x.str().map(String::from)).collect(),
        Some(o @ Json::Obj(_)) => o.get("packages").map(|p| p.items().iter().filter_map(|x| x.str().map(String::from)).collect()).unwrap_or_default(),
        _ => Vec::new(),
    };
    let tsconfig = read_tsconfig(root, "tsconfig.json", &mut problems, 0);
    let has = |n: &str| deps.contains_key(n) || dev_deps.contains_key(n);
    let framework = if has("@nestjs/core") {
        Framework::Nest
    } else if has("next") {
        Framework::Next
    } else if has("fastify") {
        Framework::Fastify
    } else if has("koa") {
        Framework::Koa
    } else if has("@hapi/hapi") || has("hapi") {
        Framework::Hapi
    } else if has("express") {
        Framework::Express
    } else {
        Framework::Plain
    };
    let mut p = Project {
        root: root.to_path_buf(),
        name: pkg.get("name").and_then(|n| n.str()).unwrap_or("").to_string(),
        esm: pkg.get("type").and_then(|t| t.str()) == Some("module"),
        main: pkg.get("main").and_then(|m| m.str()).map(String::from),
        scripts,
        deps,
        dev_deps,
        workspaces,
        framework,
        tsconfig,
        entry: None,
        entry_why: String::new(),
        problems,
    };
    let (entry, why) = find_entry(&p);
    p.entry = entry;
    p.entry_why = why;
    Some(p)
}

/// tsconfig.json and what it `extends` inside the site (a package's config, outside it, is
/// noted and not read).
fn read_tsconfig(root: &Path, file: &str, problems: &mut Vec<String>, depth: usize) -> TsConfig {
    let path = root.join(file);
    let Ok(text) = std::fs::read_to_string(&path) else { return TsConfig::default() };
    let j = match parse_json(&text) {
        Ok(j) => j,
        Err(e) => {
            problems.push(format!("{file}: {e}"));
            return TsConfig { found: true, ..Default::default() };
        }
    };
    let mut t = TsConfig { found: true, ..Default::default() };
    if let Some(ext) = j.get("extends").and_then(|e| e.str()) {
        if (ext.starts_with("./") || ext.starts_with("../")) && depth < 8 {
            let base = Path::new(file).parent().unwrap_or(Path::new("")).join(ext);
            let base = if base.extension().is_none() { base.with_extension("json") } else { base };
            t = read_tsconfig(root, &base.to_string_lossy(), problems, depth + 1);
            t.found = true;
        } else {
            problems.push(format!("{file}: extends \"{ext}\" (ของ package ไม่ได้อ่าน / a package's config, not read)"));
        }
    }
    if let Some(co) = j.get("compilerOptions") {
        let s = |k: &str| co.get(k).and_then(|v| v.str()).map(String::from);
        if let Some(v) = s("baseUrl") {
            t.base_url = Some(v);
        }
        if let Some(v) = s("rootDir") {
            t.root_dir = Some(v);
        }
        if let Some(v) = s("outDir") {
            t.out_dir = Some(v);
        }
        if let Some(v) = s("target") {
            t.target = Some(v);
        }
        if let Some(v) = s("module") {
            t.module = Some(v);
        }
        if let Some(v) = s("jsx") {
            t.jsx = Some(v);
        }
        if let Some(v) = s("jsxFactory") {
            t.jsx_factory = Some(v);
        }
        if let Some(v) = s("jsxFragmentFactory") {
            t.jsx_fragment = Some(v);
        }
        if let Some(b) = co.get("experimentalDecorators").and_then(|v| v.bool()) {
            t.experimental_decorators = b;
        }
        if let Some(b) = co.get("emitDecoratorMetadata").and_then(|v| v.bool()) {
            t.emit_decorator_metadata = b;
        }
        if let Some(paths) = co.get("paths") {
            t.paths = paths
                .entries()
                .iter()
                .map(|(k, v)| (k.clone(), v.items().iter().filter_map(|x| x.str().map(String::from)).collect()))
                .collect();
        }
    }
    let list = |k: &str| -> Vec<String> {
        j.get(k).map(|v| v.items().iter().filter_map(|x| x.str().map(String::from)).collect()).unwrap_or_default()
    };
    let inc = list("include");
    if !inc.is_empty() {
        t.include = inc;
    }
    let exc = list("exclude");
    if !exc.is_empty() {
        t.exclude = exc;
    }
    t
}

const ENTRY_GUESSES: &[&str] = &[
    "src/main.ts",
    "src/index.ts",
    "src/server.ts",
    "src/app.ts",
    "server.ts",
    "index.ts",
    "app.ts",
    "src/index.js",
    "src/server.js",
    "src/app.js",
    "server.js",
    "index.js",
    "app.js",
    "bin/www",
];

/// The file the server starts from: the `start` script, `main`, then the usual names. A built
/// file (`dist/server.js`) is followed back to its source through rootDir/outDir.
fn find_entry(p: &Project) -> (Option<PathBuf>, String) {
    let root = &p.root;
    let from_built = |rel: &str| -> Option<PathBuf> {
        let rel = rel.trim_start_matches("./");
        let direct = root.join(rel);
        let out = p.tsconfig.out_dir.as_deref().unwrap_or("dist").trim_start_matches("./").trim_end_matches('/');
        let src = p.tsconfig.root_dir.as_deref().unwrap_or("src").trim_start_matches("./").trim_end_matches('/');
        if let Some(rest) = rel.strip_prefix(&format!("{out}/")) {
            let stem = Path::new(rest).with_extension("");
            for ext in ["ts", "mts", "cts", "tsx", "js", "mjs", "cjs"] {
                let c = root.join(src).join(&stem).with_extension(ext);
                if c.is_file() {
                    return Some(c);
                }
            }
        }
        if direct.is_file() {
            return Some(direct);
        }
        let stem = Path::new(rel).with_extension("");
        for ext in ["ts", "mts", "cts", "js", "mjs", "cjs"] {
            let c = root.join(&stem).with_extension(ext);
            if c.is_file() {
                return Some(c);
            }
        }
        None
    };
    for key in ["start", "dev", "serve", "start:prod"] {
        let Some((_, cmd)) = p.scripts.iter().find(|(k, _)| k == key) else { continue };
        if cmd.contains("nest start") {
            let f = root.join("src/main.ts");
            if f.is_file() {
                return (Some(f), format!("scripts.{key}: nest start"));
            }
        }
        for word in cmd.split_whitespace() {
            let w = word.trim_matches(|c| c == '"' || c == '\'');
            let looks = [".ts", ".js", ".mjs", ".cjs", ".mts", ".cts"].iter().any(|e| w.ends_with(e));
            if looks {
                if let Some(f) = from_built(w) {
                    return (Some(f), format!("scripts.{key}: {cmd}"));
                }
            }
        }
    }
    if let Some(m) = &p.main {
        if let Some(f) = from_built(m) {
            return (Some(f), format!("main: {m}"));
        }
    }
    for g in ENTRY_GUESSES {
        let f = root.join(g);
        if f.is_file() {
            return (Some(f), format!("ชื่อที่ใช้กันทั่วไป / the usual name {g}"));
        }
    }
    (None, "หาไม่เจอ / not found".into())
}

/// Folders never read: other people's code, what a build made, what the browser gets as it is.
const SKIP_DIRS: &[&str] =
    &["node_modules", ".git", "dist", "build", "out", ".next", ".nuxt", "coverage", ".turbo", ".cache", "tmp", ".vercel"];

/// The JavaScript and TypeScript files of the server, in a stable order. Declarations
/// (`.d.ts`), minified and built files are left out: they are not the site's source.
pub fn source_files(p: &Project) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut extra_skip: Vec<String> = Vec::new();
    if let Some(o) = &p.tsconfig.out_dir {
        extra_skip.push(o.trim_start_matches("./").trim_end_matches('/').to_string());
    }
    let mut stack = vec![p.root.clone()];
    let mut seen = 0usize;
    while let Some(dir) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        let mut entries: Vec<_> = rd.flatten().collect();
        entries.sort_by_key(|e| e.file_name());
        for e in entries {
            seen += 1;
            if seen > 200_000 {
                return out;
            }
            let path = e.path();
            let name = e.file_name().to_string_lossy().to_string();
            let Ok(ft) = e.file_type() else { continue };
            if ft.is_symlink() {
                continue;
            }
            if ft.is_dir() {
                let rel = path.strip_prefix(&p.root).unwrap_or(&path).to_string_lossy().replace('\\', "/");
                if SKIP_DIRS.contains(&name.as_str()) || name.starts_with('.') || extra_skip.iter().any(|x| *x == rel) {
                    continue;
                }
                stack.push(path);
                continue;
            }
            if is_source(&name) {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}

pub fn is_source(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    if lower.ends_with(".d.ts") || lower.ends_with(".d.mts") || lower.ends_with(".d.cts") || lower.contains(".min.") {
        return false;
    }
    [".ts", ".mts", ".cts", ".tsx", ".js", ".mjs", ".cjs", ".jsx"].iter().any(|e| lower.ends_with(e))
}

/// A file that a tool made (bundled or minified), known by its text: lines far longer than
/// people write, or a bundler's mark at the top.
pub fn looks_built(text: &str) -> bool {
    let head: String = text.chars().take(400).collect();
    if head.contains("webpackBootstrap") || head.contains("__webpack_require__") || head.contains("/*! For license information") {
        return true;
    }
    let lines = text.lines().count().max(1);
    let long = text.lines().filter(|l| l.len() > 1000).count();
    text.len() > 5000 && (text.len() / lines > 500 || long * 2 > lines)
}

/// What `import "x"` names: a package (its name, `@scope/name` whole), or `None` for a file of
/// the site, a Node built-in (`node:fs`, `fs`) or a `paths` alias.
pub fn package_of(spec: &str, p: &Project) -> Option<String> {
    if spec.starts_with('.') || spec.starts_with('/') || spec.starts_with("node:") {
        return None;
    }
    for (pat, _) in &p.tsconfig.paths {
        let prefix = pat.trim_end_matches('*');
        if spec == pat || (pat.ends_with('*') && spec.starts_with(prefix)) {
            return None;
        }
    }
    let mut parts = spec.split('/');
    let first = parts.next()?;
    let name = if first.starts_with('@') { format!("{first}/{}", parts.next().unwrap_or("")) } else { first.to_string() };
    if NODE_BUILTINS.contains(&name.as_str()) {
        return None;
    }
    Some(name)
}

pub const NODE_BUILTINS: &[&str] = &[
    "assert", "async_hooks", "buffer", "child_process", "cluster", "console", "constants", "crypto", "dgram",
    "diagnostics_channel", "dns", "domain", "events", "fs", "http", "http2", "https", "inspector", "module", "net",
    "os", "path", "perf_hooks", "process", "punycode", "querystring", "readline", "repl", "stream", "string_decoder",
    "sys", "timers", "tls", "trace_events", "tty", "url", "util", "v8", "vm", "wasi", "worker_threads", "zlib",
    "sqlite", "test",
];
