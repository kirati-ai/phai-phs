//! The converter's TypeScript and JavaScript side (convert-blueprint 10): a Node site read
//! (PHS-ท1), then written as Rust on `phs::js` (ท2 onward).
//!
//! The reader is in two steps, both here: `strip` makes JavaScript of each file the way
//! TypeScript emits it, on the same lines; phai-javascript's parser (Phai Studio's, as it is)
//! reads that JavaScript. So the converter has one JavaScript syntax tree for `.ts`, `.tsx`,
//! `.js` and `.jsx` alike, and every line it reports is the line of the file the person wrote.

pub mod code;
pub mod jsx;
pub mod lex;
pub mod look;
pub mod project;
pub mod react;
pub mod strip;
pub mod view;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use crate::Hard;
use project::Project;

/// One file read.
#[derive(Clone, Debug)]
pub struct TsFile {
    pub path: PathBuf,
    pub lines: usize,
    /// Read as an ES module (`import`/`export`), else as a CommonJS script.
    pub module: bool,
    /// A file a tool made (bundled or minified): not converted.
    pub built: bool,
    /// Where phai-javascript stopped reading it, and why.
    pub error: Option<(u32, String)>,
    pub hard: Vec<Hard>,
    /// Modules it names, with the line.
    pub imports: Vec<(String, u32)>,
}

/// The packages of the site the converter has a replacement for (patterns/npm.json).
pub const NPM_FILE: &str = include_str!("../../patterns/npm.json");

/// A package the converter knows: its name, the versions compared, and the stage that brings
/// it.
#[derive(Clone, Debug)]
pub struct Known {
    pub name: String,
    pub versions: String,
    pub stage: String,
    pub with: String,
}

pub fn known_packages() -> Vec<Known> {
    let Ok(j) = project::parse_json(NPM_FILE) else { return Vec::new() };
    j.get("packages")
        .map(|p| {
            p.items()
                .iter()
                .filter_map(|x| {
                    Some(Known {
                        name: x.get("name")?.str()?.to_string(),
                        versions: x.get("versions").and_then(|v| v.str()).unwrap_or("").to_string(),
                        stage: x.get("stage").and_then(|v| v.str()).unwrap_or("").to_string(),
                        with: x.get("with").and_then(|v| v.str()).unwrap_or("").to_string(),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// A Node site read.
pub struct TsReport {
    pub project: Project,
    pub files: Vec<TsFile>,
    /// Each package the site's code names, and where (file, line).
    pub packages: BTreeMap<String, Vec<(PathBuf, u32)>>,
    /// Helpers the lowered code calls (`__decorate`...).
    pub helpers: BTreeSet<&'static str>,
}

impl TsReport {
    pub fn lines(&self) -> usize {
        self.files.iter().map(|f| f.lines).sum()
    }

    pub fn read_ok(&self) -> usize {
        self.files.iter().filter(|f| f.error.is_none() && !f.built).count()
    }
}

/// The line (from 1) of byte `pos` in `text`.
pub fn line_at(text: &str, pos: usize) -> u32 {
    text.as_bytes()[..pos.min(text.len())].iter().filter(|&&b| b == b'\n').count() as u32 + 1
}

fn code_line(src: &str, line: u32) -> String {
    src.lines().nth(line.saturating_sub(1) as usize).unwrap_or("").trim().chars().take(200).collect()
}

/// The file is an ES module: `.mjs`/`.mts`, a `"type": "module"` package's `.js`, TypeScript
/// (which writes `import`), or any file whose own text imports or exports.
fn is_module(path: &Path, js: &str, p: &Project) -> bool {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    match ext.as_str() {
        "mjs" | "mts" => return true,
        "cjs" | "cts" => return false,
        _ => {}
    }
    if p.esm {
        return true;
    }
    let mut lx = lex::Lexer::new(js);
    let mut at_start = true;
    loop {
        let t = lx.next();
        let here = at_start || t.nl;
        match t.k {
            lex::K::Eof => return false,
            lex::K::Word if here && matches!(t.text(js), "import" | "export") => {
                let n = lx.clone().next();
                if !(n.k == lex::K::Punct && matches!(n.text(js), "(" | ".")) {
                    return true;
                }
            }
            _ => {}
        }
        at_start = t.k == lex::K::Punct && matches!(t.text(js), ";" | "}" | "{");
    }
}

/// Reads one file: erased, then parsed; the places to look at.
pub fn read_file(path: &Path, p: &Project) -> (TsFile, BTreeSet<&'static str>) {
    let bytes = std::fs::read(path).unwrap_or_default();
    let (text, _) = crate::text_of(&bytes);
    let lines = text.lines().count();
    let mut f = TsFile { path: path.to_path_buf(), lines, module: false, built: false, error: None, hard: Vec::new(), imports: Vec::new() };
    if project::looks_built(&text) {
        f.built = true;
        return (f, BTreeSet::new());
    }
    let o = p.options().for_file(path);
    let s = strip::strip(&text, &o);
    for n in &s.notes {
        f.hard.push(Hard { line: n.line as u32, what: n.what.clone(), code: n.code.clone(), missing: None });
    }
    f.module = is_module(path, &s.js, p);
    let opts = phai_javascript::ParseOptions { annex_b: !f.module, ..Default::default() };
    let parsed =
        if f.module { phai_javascript::parse_module(&s.js, &opts) } else { phai_javascript::parse_script(&s.js, &opts) };
    match parsed {
        Err(e) => {
            let line = line_at(&s.js, e.span.start as usize);
            f.error = Some((line, e.message));
        }
        Ok(prog) => {
            let found = look::look(&prog);
            for (at, what) in found.hard {
                let line = line_at(&s.js, at as usize);
                f.hard.push(Hard { line, what, code: code_line(&text, line), missing: None });
            }
            for m in found.modules {
                f.imports.push((m.spec, line_at(&s.js, m.at as usize)));
            }
        }
    }
    f.hard.sort_by_key(|h| h.line);
    (f, s.helpers)
}

/// Reads a Node site: its project and every file of its server (`node_modules` never).
pub fn read_site(root: &Path) -> Option<TsReport> {
    let project = project::read(root)?;
    let mut files = Vec::new();
    let mut helpers = BTreeSet::new();
    let mut packages: BTreeMap<String, Vec<(PathBuf, u32)>> = BTreeMap::new();
    for path in project::source_files(&project) {
        let (f, h) = read_file(&path, &project);
        helpers.extend(h);
        for (spec, line) in &f.imports {
            if let Some(pkg) = project::package_of(spec, &project) {
                packages.entry(pkg).or_default().push((path.clone(), *line));
            }
        }
        files.push(f);
    }
    Some(TsReport { project, files, packages, helpers })
}
