//! `phs convert`: a site written in PHP made a site of ภาษาไผ่ (Phai Studio's docs/phs_blueprint.md
//! พ4). Our own reader of PHP 8 (`lex`, `parse`: no php.exe, nothing downloaded), the platform the
//! site is written on (`platform`: PHP alone, Yii...), and what the converter will not be able to
//! make by itself, each with its file and line, so nothing is left out without a word.
//!
//! ก1 (this): read every file and say what is there. Later: ก2 its MySQL data into phai-sql, ก3
//! its templates as `.phs`, ก4 its classes and code as Rust.

#![forbid(unsafe_code)]

pub mod ast;
pub mod lex;
pub mod parse;
pub mod platform;
pub mod view;
pub mod out;
pub mod clock;
pub mod code;
pub mod patterns;
pub mod ts;

use std::path::{Path, PathBuf};

use ast::{Expr, Stmt, S};

/// Folders never read: other people's code a site brings (`vendor`), tools, version control.
pub const SKIP: &[&str] = &["vendor", "node_modules", ".git", ".svn", ".idea", "bower_components"];

/// The most bytes one file may have (a site's PHP is far smaller; more is not code).
pub const MAX_FILE: u64 = 16 * 1024 * 1024;

/// A file's text: UTF-8 as it is; else Thai sites' TIS-620 (Windows-874) made UTF-8.
/// A `#!` first line (`#!/usr/bin/env php`) is left out as PHP leaves it out, its line kept empty
/// so the lines after keep their numbers.
pub fn text_of(bytes: &[u8]) -> (String, bool) {
    let (mut t, tis) = match std::str::from_utf8(bytes) {
        Ok(s) => (s.to_string(), false),
        Err(_) => (bytes.iter().map(|b| tis620(*b)).collect(), true),
    };
    if t.starts_with("#!") {
        let end = t.find('\n').unwrap_or(t.len());
        t.replace_range(..end, "");
    }
    (t, tis)
}

/// A PHP command-line script without `.php` (`bin/console`, `artisan`, `bin/phai`): a file with no
/// extension whose first line is `#!` naming php and whose PHP starts on the lines that follow.
pub fn is_php_script(p: &Path) -> bool {
    if p.extension().is_some() {
        return false;
    }
    let Ok(mut f) = std::fs::File::open(p) else { return false };
    let mut head = [0u8; 256];
    let n = std::io::Read::read(&mut f, &mut head).unwrap_or(0);
    let head = &head[..n];
    let Some(nl) = head.iter().position(|&b| b == b'\n') else { return false };
    head.starts_with(b"#!") && head[..nl].windows(3).any(|w| w == b"php") && head[nl..].windows(5).any(|w| w == b"<?php")
}

/// One byte of TIS-620 / Windows-874 as its character.
fn tis620(b: u8) -> char {
    match b {
        0x00..=0x7f => b as char,
        0x80 => '€',
        0x85 => '…',
        0x91 => '\u{2018}',
        0x92 => '\u{2019}',
        0x93 => '\u{201c}',
        0x94 => '\u{201d}',
        0x95 => '•',
        0x96 => '–',
        0x97 => '—',
        0xa0 => '\u{a0}',
        0xa1..=0xda | 0xdf..=0xfb => char::from_u32(0x0e01 + (b - 0xa1) as u32).unwrap_or('\u{fffd}'),
        _ => '\u{fffd}',
    }
}

/// Every `.php` file under `root` (the folders in [`SKIP`] left out unless `with_vendor`), in a
/// steady order.
pub fn php_files(root: &Path, with_vendor: bool) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut dirs = vec![root.to_path_buf()];
    while let Some(d) = dirs.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else { continue };
        let mut entries: Vec<_> = rd.flatten().collect();
        entries.sort_by_key(|e| e.file_name());
        for e in entries {
            let p = e.path();
            // a link is not followed: a loop of links would never end
            let Ok(ft) = e.file_type() else { continue };
            if ft.is_dir() {
                let name = e.file_name().to_string_lossy().to_string();
                if with_vendor || !SKIP.contains(&name.as_str()) {
                    dirs.push(p);
                }
            } else if ft.is_file() && (p.extension().is_some_and(|x| x.eq_ignore_ascii_case("php")) || is_php_script(&p)) {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}

/// Something the converter cannot make by itself: where, and what.
#[derive(Clone, Debug, PartialEq)]
pub struct Hard {
    pub line: u32,
    pub what: String,
    /// The PHP on that line, as written (trimmed, at most 200 characters), to show the person.
    pub code: String,
    /// A function phs::php does not have, and how many arguments the call gives: a pattern can
    /// be drafted for it (`patterns::add_drafts`).
    pub missing: Option<(String, usize)>,
}

/// One file read.
#[derive(Clone, Debug)]
pub struct FileReport {
    pub path: PathBuf,
    pub lines: usize,
    /// It was TIS-620, read as such.
    pub tis620: bool,
    pub error: Option<lex::Error>,
    pub hard: Vec<Hard>,
    pub classes: usize,
    pub functions: usize,
    /// HTML outside the code: a template.
    pub template: bool,
}

/// A site read: its platform and each file.
#[derive(Clone, Debug)]
pub struct Report {
    pub platform: platform::Platform,
    pub why: Option<String>,
    pub files: Vec<FileReport>,
    /// Each pattern used (its id), how often.
    pub patterns_used: std::collections::BTreeMap<String, usize>,
    /// The site's `phs-patterns.json` is wrong: where and why (the converter's own were used).
    pub patterns_error: Option<String>,
}

impl Report {
    pub fn read_ok(&self) -> usize {
        self.files.iter().filter(|f| f.error.is_none()).count()
    }

    pub fn lines(&self) -> usize {
        self.files.iter().map(|f| f.lines).sum()
    }
}

/// One file read and parsed, not looked at yet: its report so far, its text and its code.
fn parse_file(path: &Path) -> (FileReport, String, Option<Vec<Stmt>>) {
    let mut r = FileReport { path: path.to_path_buf(), lines: 0, tis620: false, error: None, hard: Vec::new(), classes: 0, functions: 0, template: false };
    let size = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    if size > MAX_FILE {
        r.error = Some(lex::Error { line: 0, msg: format!("{size} bytes: more than a PHP file holds ({MAX_FILE})") });
        return (r, String::new(), None);
    }
    let bytes = match std::fs::read(path) {
        Ok(b) => b,
        Err(e) => {
            r.error = Some(lex::Error { line: 0, msg: e.to_string() });
            return (r, String::new(), None);
        }
    };
    let (text, tis) = text_of(&bytes);
    r.tis620 = tis;
    r.lines = text.lines().count();
    match parse::parse(&text) {
        Ok(stmts) => (r, text, Some(stmts)),
        Err(e) => {
            r.error = Some(e);
            (r, text, None)
        }
    }
}

/// What the converter cannot make in a file's code (after the patterns changed it).
fn look_file(r: &mut FileReport, text: &str, stmts: &[Stmt], declared: &std::collections::HashSet<String>) {
    r.template = stmts.iter().any(|s| matches!(&s.s, S::Html(h) if !h.trim().is_empty()));
    let mut v = Look { declared, hard: Vec::new(), classes: 0, functions: 0 };
    v.stmts(stmts);
    r.hard = v.hard;
    // the code itself beside each, for the person who looks
    let lines: Vec<&str> = text.lines().collect();
    for h in &mut r.hard {
        let at = lines.get((h.line as usize).saturating_sub(1)).map(|l| l.trim()).unwrap_or("");
        h.code = match at.char_indices().nth(200) {
            Some((cut, _)) => format!("{}…", &at[..cut]),
            None => at.to_string(),
        };
    }
    r.classes = v.classes;
    r.functions = v.functions;
}

/// Reads one file, with the converter's own patterns and the functions the file declares.
pub fn read_file(path: &Path) -> FileReport {
    let (mut r, text, stmts) = parse_file(path);
    if let Some(mut st) = stmts {
        let declared = patterns::declared_functions([st.as_slice()]);
        patterns::Patterns::builtin().apply(&mut st, &declared, &mut Default::default());
        look_file(&mut r, &text, &st, &declared);
    }
    r
}

/// Reads a whole site: its platform (`platform` when given), then every PHP file, each changed
/// by the patterns (the site's `phs-patterns.json` first) as the writer will change it.
pub fn read_site(root: &Path, platform: Option<platform::Platform>, with_vendor: bool) -> Report {
    let (detected, why) = platform::detect(root);
    let (platform, why) = match platform {
        Some(p) => (p, Some("--platform".to_string())),
        None => (detected, why),
    };
    let (pats, patterns_error) = match patterns::Patterns::for_site(root, platform) {
        Ok(p) => (p, None),
        Err(e) => (patterns::Patterns::builtin(), Some(e)),
    };
    let mut parsed: Vec<(FileReport, String, Option<Vec<Stmt>>)> = php_files(root, with_vendor).iter().map(|p| parse_file(p)).collect();
    let declared = patterns::declared_functions(parsed.iter().filter_map(|(_, _, s)| s.as_deref()));
    let mut patterns_used = std::collections::BTreeMap::new();
    let mut files = Vec::with_capacity(parsed.len());
    for (mut r, text, stmts) in parsed.drain(..) {
        if let Some(mut st) = stmts {
            pats.apply(&mut st, &declared, &mut patterns_used);
            look_file(&mut r, &text, &st, &declared);
        }
        files.push(r);
    }
    Report { platform, why, files, patterns_used, patterns_error }
}

/// Walks what was read for what the converter cannot make by itself.
struct Look<'a> {
    /// The functions the site declares itself (short, lowercase): never missing.
    declared: &'a std::collections::HashSet<String>,
    hard: Vec<Hard>,
    classes: usize,
    functions: usize,
}

/// PHP's functions that work on names in strings or on the scope itself, that the converter
/// cannot write (code.rs). What it writes by itself is not said here, so the list is what a person
/// must change (the owner, 2026-12-14: "บอกว่า บันทัดไหน ที่ convert ไม่ได้"): `->$name`,
/// `->$m()`, `::$m()`, `new $class`, `include $file`, `global`, `call_user_func`, `compact('a')`
/// and `extract` (EXTR_OVERWRITE, EXTR_SKIP) are written and run.
const HARD_CALLS: &[(&str, &str)] = &[
    ("eval", "eval: โค้ดที่สร้างตอนเว็บทำงาน / code made while the site runs"),
    ("create_function", "create_function: โค้ดอยู่ในสตริง / code in a string"),
    ("get_defined_vars", "get_defined_vars: ตัวแปรทั้งหมดเป็น array / the scope as an array"),
    ("parse_str", "parse_str อาร์กิวเมนต์เดียว: ตัวแปรที่สร้างจาก query / parse_str with one argument: variables made from a query"),
    ("assert", "assert กับสตริง: โค้ดอยู่ในสตริง / assert with a string: code in a string"),
];

impl Look<'_> {
    fn say(&mut self, line: u32, what: impl Into<String>) {
        self.hard.push(Hard { line, what: what.into(), code: String::new(), missing: None });
    }

    fn stmts(&mut self, list: &[Stmt]) {
        for s in list {
            self.stmt(s);
        }
    }

    fn stmt(&mut self, s: &Stmt) {
        let l = s.line;
        match &s.s {
            S::Echo(es) | S::Unset(es) => es.iter().for_each(|e| self.expr(e, l)),
            S::Expr(e) => self.expr(e, l),
            S::If { cond, then, elifs, els } => {
                self.expr(cond, l);
                self.stmts(then);
                for (c, b) in elifs {
                    self.expr(c, l);
                    self.stmts(b);
                }
                if let Some(b) = els {
                    self.stmts(b);
                }
            }
            S::While { cond, body } | S::DoWhile { body, cond } => {
                self.expr(cond, l);
                self.stmts(body);
            }
            S::For { init, cond, step, body } => {
                init.iter().chain(cond).chain(step).for_each(|e| self.expr(e, l));
                self.stmts(body);
            }
            S::Foreach { subject, key, value, body, .. } => {
                self.expr(subject, l);
                if let Some(k) = key {
                    self.expr(k, l);
                }
                self.expr(value, l);
                self.stmts(body);
            }
            S::Switch { subject, cases } => {
                self.expr(subject, l);
                for c in cases {
                    if let Some(t) = &c.test {
                        self.expr(t, l);
                    }
                    self.stmts(&c.body);
                }
            }
            S::Break(Some(e)) | S::Continue(Some(e)) | S::Return(Some(e)) => self.expr(e, l),
            S::Function(f) => {
                self.functions += 1;
                if let Some(b) = &f.body {
                    self.stmts(b);
                }
            }
            S::Class(c) => self.class(c),
            S::Namespace { body: Some(b), .. } | S::Block(b) => self.stmts(b),
            S::Const(items) | S::Declare(items) => items.iter().for_each(|(_, e)| self.expr(e, l)),
            S::Try { body, catches, finally } => {
                self.stmts(body);
                for c in catches {
                    self.stmts(&c.body);
                }
                if let Some(f) = finally {
                    self.stmts(f);
                }
            }
            S::StaticVar(items) => items.iter().filter_map(|(_, e)| e.as_ref()).for_each(|e| self.expr(e, l)),
            S::Goto(label) => self.say(l, format!("goto {label}")),
            S::Halt => self.say(l, "__halt_compiler: ข้อมูลต่อท้ายโค้ด / data after the code"),
            _ => {}
        }
    }

    fn class(&mut self, c: &ast::Class) {
        self.classes += 1;
        for m in &c.members {
            match m {
                ast::Member::Method { func, .. } => {
                    self.functions += 1;
                    if let Some(b) = &func.body {
                        self.stmts(b);
                    }
                }
                ast::Member::Const { items, line, .. } => items.iter().for_each(|(_, e)| self.expr(e, *line)),
                ast::Member::Prop { items, line, .. } => items.iter().filter_map(|(_, e)| e.as_ref()).for_each(|e| self.expr(e, *line)),
                ast::Member::Case { value: Some(v), line, .. } => self.expr(v, *line),
                _ => {}
            }
        }
    }

    fn args(&mut self, args: &[ast::Arg], l: u32) {
        args.iter().for_each(|a| self.expr(&a.value, l));
    }

    fn expr(&mut self, e: &Expr, l: u32) {
        use Expr as E;
        match e {
            E::VarVar(inner) => {
                self.say(l, "$$: ตัวแปรที่ชื่อมาจากค่า / a variable named by a value");
                self.expr(inner, l);
            }
            E::Interp(parts) => parts.iter().for_each(|p| {
                if let ast::Part::Expr(x) = p {
                    self.expr(x, l)
                }
            }),
            E::Array { items, .. } => items.iter().for_each(|i| {
                if let Some(k) = &i.key {
                    self.expr(k, l);
                }
                self.expr(&i.value, l);
            }),
            E::List(items) => items.iter().flatten().for_each(|i| self.expr(&i.value, l)),
            E::Index { base, index } => {
                self.expr(base, l);
                if let Some(i) = index {
                    self.expr(i, l);
                }
            }
            E::Prop { base, name, .. } => {
                self.expr(base, l);
                if !matches!(**name, E::Name(_)) {
                    self.expr(name, l);
                }
            }
            E::StaticProp { class, name } => {
                self.expr(class, l);
                self.expr(name, l);
            }
            E::ClassConst { class, .. } => self.expr(class, l),
            E::Call { func, args } => {
                match &**func {
                    E::Name(n) => {
                        let bare = n.rsplit('\\').next().unwrap_or(n).to_ascii_lowercase();
                        // a function phs does not have yet: it throws when the site runs, until a
                        // pattern says what it becomes (one at most per line and name)
                        if !HARD_CALLS.iter().any(|(f, _)| *f == bare) && !self.declared.contains(&bare) && code::lacks(&bare) && !self.hard.iter().any(|h| h.line == l && h.missing.as_ref().is_some_and(|(m, _)| *m == bare)) {
                            self.hard.push(Hard {
                                line: l,
                                what: format!("ยังไม่มี pattern: {bare}() phs ยังไม่มี / no pattern yet: phs has no {bare}()"),
                                code: String::new(),
                                missing: Some((bare.clone(), args.len())),
                            });
                        }
                        if let Some((_, why)) = HARD_CALLS.iter().find(|(f, _)| *f == bare) {
                            let one_arg_parse_str = bare != "parse_str" || args.len() == 1;
                            let string_assert = bare != "assert" || matches!(args.first().map(|a| &a.value), Some(E::Str(_) | E::Interp(_)));
                            if one_arg_parse_str && string_assert {
                                self.say(l, *why);
                            }
                        }
                        // compact() with a name that is not written out, extract() with a way other
                        // than EXTR_OVERWRITE or EXTR_SKIP: what code.rs cannot write or run
                        if bare == "compact" && args.iter().any(|a| !matches!(a.value, E::Str(_))) {
                            self.say(l, "compact ที่ชื่อมาจากค่า / compact with names from values");
                        }
                        if bare == "extract" {
                            let plain = match args.get(1).map(|a| &a.value) {
                                None => true,
                                Some(E::Name(n)) => matches!(n.trim_start_matches('\\'), "EXTR_OVERWRITE" | "EXTR_SKIP"),
                                Some(E::Int(i)) => i == "0" || i == "1",
                                Some(_) => false,
                            };
                            if !plain || args.is_empty() {
                                self.say(l, "extract แบบอื่นนอกจาก EXTR_OVERWRITE, EXTR_SKIP / extract with another way");
                            }
                        }
                    }
                    // $f(): mostly a closure kept in a variable (`$num = fn...`), a Rust closure; a
                    // function's name in a string is looked up among the site's functions
                    E::Var(_) => {}
                    other => self.expr(other, l),
                }
                self.args(args, l);
            }
            E::CallableRef(f) => self.expr(f, l),
            E::MethodCall { obj, name, args, .. } => {
                self.expr(obj, l);
                if !matches!(**name, E::Name(_)) {
                    self.expr(name, l);
                }
                self.args(args, l);
            }
            E::StaticCall { class, name, args } => {
                self.expr(class, l);
                if !matches!(**name, E::Name(_)) {
                    self.expr(name, l);
                }
                self.args(args, l);
            }
            E::New { class, args } => {
                self.expr(class, l);
                self.args(args, l);
            }
            E::NewClass { class, args } => {
                self.class(class);
                self.args(args, l);
            }
            E::Unary { e, .. } | E::Cast { e, .. } | E::IncDec { e, .. } | E::Empty(e) | E::Print(e) | E::Clone(e) | E::Throw(e) | E::YieldFrom(e) | E::Ref(e) => self.expr(e, l),
            E::Binary { l: a, r: b, .. } | E::Assign { target: a, value: b, .. } | E::AssignRef { target: a, value: b } => {
                self.expr(a, l);
                self.expr(b, l);
            }
            E::Ternary { cond, then, els } => {
                self.expr(cond, l);
                if let Some(t) = then {
                    self.expr(t, l);
                }
                self.expr(els, l);
            }
            E::InstanceOf { e, class } => {
                self.expr(e, l);
                self.expr(class, l);
            }
            E::Isset(es) => es.iter().for_each(|x| self.expr(x, l)),
            E::Exit(Some(x)) => self.expr(x, l),
            E::Include { e, .. } => self.expr(e, l),
            E::Yield { key, value } => {
                for x in key.iter().chain(value.iter()) {
                    self.expr(x, l);
                }
            }
            E::Closure { body, .. } => self.stmts(body),
            E::ArrowFn { body, .. } => self.expr(body, l),
            E::Match { subject, arms } => {
                self.expr(subject, l);
                for a in arms {
                    for c in a.conds.iter().flatten() {
                        self.expr(c, l);
                    }
                    self.expr(&a.body, l);
                }
            }
            E::Shell(_) => self.say(l, "`command`: รันโปรแกรมบนเซิร์ฟเวอร์ / a program run on the server"),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests;
