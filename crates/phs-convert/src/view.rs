//! A PHP template (a view: HTML with `<?= ?>` and `<?php ?>`) written as a page part of ภาษาไผ่
//! (`.phs`), its values PHP's (`phs::php::Value`): Phai Studio's docs/phs_blueprint.md พ4 ก3.
//!
//! What a view gets (`extract($data)`) is the part's value (`part`), each variable it reads a `let`
//! at the top. `<?= e($x) ?>` is `<?= x ?>`: ภาษาไผ่ escapes the value where it lands. What PHP sends
//! out without escaping is sent the same (`<?raw f::raw(..) ?>`), and said as a place to look at
//! when the converter cannot tell it is safe. The site's own functions and classes are called in
//! `app::` (written from the site's PHP by ก4). What a `.phs` cannot hold (a value changed after it
//! is set, `while`, `for`...) makes the view one not converted yet, each place with its line.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use phs_compile::html::{Place, Tokenizer};
use phs_compile::Pos;

use crate::ast::*;

/// What the converter knows of the site's own PHP, read from all its files.
#[derive(Default, Debug, Clone)]
pub struct SiteIndex {
    /// The site's functions (lowercase, without namespace).
    pub functions: HashSet<String>,
    /// Functions whose body is `return htmlspecialchars($x ...)`: an echo of them is `<?= x ?>`.
    pub escapes: HashSet<String>,
    /// Static methods that render a template of a folder: `(class, method)` → the folder
    /// (`View::partial` renders `views/$template.php`).
    pub renderers: HashMap<(String, String), String>,
    /// The site's classes (short names).
    pub classes: HashSet<String>,
    /// The files of the site's public folder (`js/phai.js`): `asset('js/phai.js')` of one of them
    /// is written `BUILD.asset("/js/phai.js")`, the file with its version in ภาษาไผ่.
    pub public: HashSet<String>,
}

impl SiteIndex {
    /// Learns what one file declares.
    pub fn learn(&mut self, stmts: &[Stmt]) {
        for s in stmts {
            match &s.s {
                S::Namespace { body: Some(b), .. } => self.learn(b),
                S::Function(f) => {
                    let name = f.name.to_ascii_lowercase();
                    if escapes_its_argument(f) {
                        self.escapes.insert(name.clone());
                    }
                    self.functions.insert(name);
                }
                S::Class(c) => {
                    if c.name.is_empty() {
                        continue;
                    }
                    let cname = c.name.clone();
                    self.classes.insert(cname.clone());
                    for m in &c.members {
                        if let Member::Method { func: f, .. } = m {
                            if let Some(dir) = renders_folder(f) {
                                self.renderers.insert((cname.clone(), f.name.to_ascii_lowercase()), dir);
                            }
                        }
                    }
                }
                S::If { then, elifs, els, .. } => {
                    // `if (!function_exists('e')) { function e() ... }`
                    self.learn(then);
                    for (_, b) in elifs {
                        self.learn(b);
                    }
                    if let Some(b) = els {
                        self.learn(b);
                    }
                }
                S::Block(b) => self.learn(b),
                _ => {}
            }
        }
    }
}

/// `function e($v) { return htmlspecialchars((string) $v, ...); }`.
fn escapes_its_argument(f: &Func) -> bool {
    let Some(body) = &f.body else { return false };
    let Some(first) = f.params.first() else { return false };
    let real: Vec<&Stmt> = body.iter().filter(|s| !matches!(s.s, S::Nop)).collect();
    let [one] = real.as_slice() else { return false };
    let S::Return(Some(Expr::Call { func, args })) = &one.s else { return false };
    let Expr::Name(n) = &**func else { return false };
    if !n.trim_start_matches('\\').eq_ignore_ascii_case("htmlspecialchars") {
        return false;
    }
    let mut a = args.first().map(|a| &a.value);
    while let Some(Expr::Cast { e, .. }) = a {
        a = Some(e);
    }
    matches!(a, Some(Expr::Var(v)) if *v == first.name)
}

/// A method that renders `"<folder>/$param.php"` with its parameter: the folder.
fn renders_folder(f: &Func) -> Option<String> {
    let body = f.body.as_ref()?;
    let first = &f.params.first()?.name;
    let mut found = None;
    walk_exprs(body, &mut |e| {
        if let Expr::Interp(parts) = e {
            if let [Part::Lit(a), Part::Expr(Expr::Var(v)), Part::Lit(b)] = parts.as_slice() {
                if v == first && b == ".php" && a.ends_with('/') && !a.contains("..") {
                    // `PHAI_ROOT . "/views/{$t}.php"`: the folder under the site, not the disk's root
                    let dir = a.trim_matches('/').trim_start_matches("./");
                    if !dir.is_empty() {
                        found = Some(dir.to_string());
                    }
                }
            }
        }
    });
    found
}

/// Every expression in statements (not into nested functions' bodies).
fn walk_exprs(stmts: &[Stmt], f: &mut dyn FnMut(&Expr)) {
    for s in stmts {
        match &s.s {
            S::Echo(es) => es.iter().for_each(|e| walk_expr(e, f)),
            S::Expr(e) | S::Return(Some(e)) => walk_expr(e, f),
            S::If { cond, then, elifs, els } => {
                walk_expr(cond, f);
                walk_exprs(then, f);
                for (c, b) in elifs {
                    walk_expr(c, f);
                    walk_exprs(b, f);
                }
                if let Some(b) = els {
                    walk_exprs(b, f);
                }
            }
            S::Foreach { subject, body, .. } => {
                walk_expr(subject, f);
                walk_exprs(body, f);
            }
            S::While { cond, body } | S::DoWhile { body, cond } => {
                walk_expr(cond, f);
                walk_exprs(body, f);
            }
            S::For { body, .. } | S::Block(body) => walk_exprs(body, f),
            S::Try { body, finally, catches } => {
                walk_exprs(body, f);
                for c in catches {
                    walk_exprs(&c.body, f);
                }
                if let Some(b) = finally {
                    walk_exprs(b, f);
                }
            }
            _ => {}
        }
    }
}

fn walk_expr(e: &Expr, f: &mut dyn FnMut(&Expr)) {
    f(e);
    let mut sub = |x: &Expr| walk_expr(x, f);
    match e {
        Expr::Interp(parts) => {
            for p in parts {
                if let Part::Expr(x) = p {
                    sub(x)
                }
            }
        }
        Expr::Array { items, .. } => {
            for it in items {
                if let Some(k) = &it.key {
                    sub(k)
                }
                sub(&it.value)
            }
        }
        Expr::Index { base, index } => {
            sub(base);
            if let Some(i) = index {
                sub(i)
            }
        }
        Expr::Prop { base, name, .. } => {
            sub(base);
            sub(name)
        }
        Expr::Call { func, args } => {
            sub(func);
            args.iter().for_each(|a| sub(&a.value))
        }
        Expr::MethodCall { obj, args, .. } => {
            sub(obj);
            args.iter().for_each(|a| sub(&a.value))
        }
        Expr::StaticCall { args, .. } | Expr::New { args, .. } => args.iter().for_each(|a| sub(&a.value)),
        Expr::Unary { e, .. } | Expr::Cast { e, .. } | Expr::Empty(e) | Expr::Ref(e) | Expr::Clone(e) | Expr::Print(e) | Expr::Throw(e) => sub(e),
        Expr::Binary { l, r, .. } => {
            sub(l);
            sub(r)
        }
        Expr::Assign { target, value, .. } | Expr::AssignRef { target, value } => {
            sub(target);
            sub(value)
        }
        Expr::Ternary { cond, then, els } => {
            sub(cond);
            if let Some(t) = then {
                sub(t)
            }
            sub(els)
        }
        Expr::Isset(es) => es.iter().for_each(&mut sub),
        Expr::Match { subject, arms } => {
            sub(subject);
            for a in arms {
                if let Some(c) = &a.conds {
                    c.iter().for_each(&mut sub)
                }
                sub(&a.body)
            }
        }
        Expr::ArrowFn { body, .. } => sub(body),
        Expr::IncDec { e, .. } => sub(e),
        Expr::Include { e, .. } => sub(e),
        _ => {}
    }
}

/// A template's kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A view: a part that takes `$data`.
    Part,
    /// A layout: `$content` is the page's slot; what else it reads, the page sets.
    Layout,
}

/// A place a person must look at: its line, what, and the PHP of that line.
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    pub line: u32,
    pub what: String,
}

/// A template written as `.phs`.
#[derive(Clone, Debug, Default)]
pub struct Written {
    /// The `.phs`; None when the template holds what a `.phs` cannot (see `cannot`).
    pub phs: Option<String>,
    /// Places to look at (the page is written; each is sent as PHP sent it, or fails loudly).
    pub look: Vec<Look>,
    /// What a `.phs` cannot hold, each with its line: the template is not written.
    pub cannot: Vec<Look>,
    /// Variables the template reads that its data gives (a layout's: what each page must set).
    pub reads: BTreeSet<String>,
    /// The site's functions and classes it calls in `app::` (for ก4, and for the names written now).
    pub app: BTreeSet<AppName>,
    /// Parts it puts in (`View::partial('crud/_x')` → `crud__x`).
    pub parts: BTreeSet<String>,
}

/// A name of the site's own code called from a page.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum AppName {
    Function(String),
    Method(String, String),
    Const(String),
    ClassConst(String, String),
}

/// The part's name of a template under `views/`: `accounting/bank-book` → `accounting__bank-book`.
pub fn part_name(template: &str) -> String {
    template.trim_end_matches(".php").replace('/', "__")
}

/// Rust's words and the names a written page uses itself: a PHP variable of one of these names
/// gets `_` after it.
const TAKEN: &[&str] = &[
    "as", "break", "const", "continue", "crate", "else", "enum", "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true", "type", "unsafe", "use", "where", "while", "async", "await", "dyn", "abstract", "become", "box", "do", "final", "macro", "override", "priv", "typeof", "unsized", "virtual", "yield", "try", "union", "gen", "part", "req", "out", "f", "v", "arr", "func", "cat", "app", "NULL", "Value", "Array", "Key", "Db", "open_db", "Command", "t", "baht", "money", "thai_date", "BUILD", "Html", "Reply", "Request", "Result", "a",
];

fn ident(php: &str) -> String {
    let clean: String = php.chars().map(|c| if c.is_alphanumeric() || c == '_' { c } else { '_' }).collect();
    let clean = if clean.chars().next().is_some_and(|c| c.is_ascii_digit()) { format!("_{clean}") } else { clean };
    if TAKEN.contains(&clean.as_str()) {
        format!("{clean}_")
    } else {
        clean
    }
}

/// A Rust string literal.
pub(crate) fn lit(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            '\0' => o.push_str("\\0"),
            c if (c as u32) < 0x20 || c == '\u{7f}' => o.push_str(&format!("\\u{{{:x}}}", c as u32)),
            // `?>` would end the tag the code is in (docs/phs.md 8)
            '>' if o.ends_with('?') => o.push_str("\\x3e"),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

/// A PHP integer literal (`0x1F`, `0b11`, `0o17`, `017`, `1_000`) as i64.
pub(crate) fn php_int(t: &str) -> Option<i64> {
    let t = t.replace('_', "");
    let l = t.to_ascii_lowercase();
    if let Some(h) = l.strip_prefix("0x") {
        i64::from_str_radix(h, 16).ok()
    } else if let Some(b) = l.strip_prefix("0b") {
        i64::from_str_radix(b, 2).ok()
    } else if let Some(o) = l.strip_prefix("0o") {
        i64::from_str_radix(o, 8).ok()
    } else if l.len() > 1 && l.starts_with('0') {
        i64::from_str_radix(&l[1..], 8).ok()
    } else {
        l.parse().ok()
    }
}

/// PHP's constants a page may use, as values.
pub(crate) fn php_const(name: &str) -> Option<String> {
    let n = name.trim_start_matches('\\');
    Some(match n.to_ascii_lowercase().as_str() {
        "true" => "v(true)".into(),
        "false" => "v(false)".into(),
        "null" => "NULL".into(),
        _ => {
            let int = match n {
                "JSON_HEX_TAG" => 1,
                "JSON_HEX_AMP" => 2,
                "JSON_HEX_APOS" => 4,
                "JSON_HEX_QUOT" => 8,
                "JSON_FORCE_OBJECT" => 16,
                "JSON_NUMERIC_CHECK" => 32,
                "JSON_UNESCAPED_SLASHES" => 64,
                "JSON_PRETTY_PRINT" => 128,
                "JSON_UNESCAPED_UNICODE" => 256,
                "JSON_PARTIAL_OUTPUT_ON_ERROR" => 512,
                "JSON_PRESERVE_ZERO_FRACTION" => 1024,
                "JSON_THROW_ON_ERROR" => 4194304,
                "ENT_QUOTES" => 3,
                "ENT_COMPAT" => 2,
                "ENT_NOQUOTES" => 0,
                "ENT_HTML5" => 48,
                "ENT_SUBSTITUTE" => 8,
                "STR_PAD_LEFT" => 0,
                "STR_PAD_RIGHT" => 1,
                "STR_PAD_BOTH" => 2,
                "ARRAY_FILTER_USE_KEY" => 2,
                "ARRAY_FILTER_USE_BOTH" => 1,
                "SORT_REGULAR" => 0,
                "SORT_NUMERIC" => 1,
                "SORT_STRING" => 2,
                "COUNT_RECURSIVE" => 1,
                "PHP_INT_MAX" => return Some("v(i64::MAX)".into()),
                "PHP_INT_MIN" => return Some("v(i64::MIN)".into()),
                "PHP_INT_SIZE" => 8,
                "PHP_FLOAT_EPSILON" => return Some("v(f64::EPSILON)".into()),
                "PHP_EOL" => return Some("v(\"\\n\")".into()),
                "M_PI" => return Some("v(std::f64::consts::PI)".into()),
                "PHP_ROUND_HALF_UP" => 1,
                _ => return None,
            };
            format!("v({int}i64)")
        }
    })
}

/// One variable's place: where it was set.
#[derive(Clone, Debug)]
struct Scope {
    names: HashSet<String>,
}

struct Writer<'a> {
    site: &'a SiteIndex,
    kind: Kind,
    src_lines: Vec<&'a str>,
    out: String,
    /// The HTML written so far, read as phs build reads it: where the next value lands.
    html: Tokenizer,
    scopes: Vec<Scope>,
    /// Variables set anywhere in the template, and where (block depth).
    set_somewhere: HashMap<String, usize>,
    /// Closures known to give escaped text (`$T = fn ($k) => e(...)`).
    escaped_closures: HashSet<String>,
    /// Closures by their PHP name.
    closures: HashSet<String>,
    /// Closures known to give plain text (a number).
    plain_closures: HashSet<String>,
    /// Closures that are one expression: their parameters and body (to write a call where it lands).
    closure_bodies: HashMap<String, (Vec<Param>, Expr)>,
    /// A parameter of a closure written in place: its PHP name → the page's name for it.
    renames: HashMap<String, String>,
    fresh: usize,
    /// Variables known to hold plain text (set from a number or a literal), or escaped HTML.
    plain_vars: HashSet<String>,
    escaped_vars: HashSet<String>,
    /// `use X\Y as Z`: Z → Y.
    aliases: HashMap<String, String>,
    line: u32,
    w: Written,
}

/// Writes a template. `src` is its PHP (for the lines shown with each place to look at).
pub fn write(stmts: &[Stmt], src: &str, kind: Kind, site: &SiteIndex) -> Written {
    let mut wr = Writer {
        site,
        kind,
        src_lines: src.lines().collect(),
        out: String::new(),
        html: Tokenizer::new(),
        scopes: vec![Scope { names: HashSet::new() }],
        set_somewhere: HashMap::new(),
        escaped_closures: HashSet::new(),
        closures: HashSet::new(),
        plain_closures: HashSet::new(),
        closure_bodies: HashMap::new(),
        renames: HashMap::new(),
        fresh: 0,
        plain_vars: HashSet::new(),
        escaped_vars: HashSet::new(),
        aliases: HashMap::new(),
        line: 1,
        w: Written::default(),
    };
    note_sets(stmts, 0, &mut wr.set_somewhere);
    wr.stmts(stmts);
    let mut w = wr.w;
    if w.cannot.is_empty() {
        let mut head = String::new();
        if kind == Kind::Part {
            for name in &w.reads {
                head.push_str(&format!("<?phs let {} = part.at({}); ?>\n", ident(name), lit(name)));
            }
        }
        w.phs = Some(head + &wr.out);
    }
    w
}

/// Where each variable is set (its smallest block depth).
fn note_sets(stmts: &[Stmt], depth: usize, out: &mut HashMap<String, usize>) {
    for s in stmts {
        match &s.s {
            S::Expr(Expr::Assign { target, .. }) => {
                if let Expr::Var(n) = &**target {
                    let d = out.entry(n.clone()).or_insert(depth);
                    *d = (*d).min(depth);
                }
            }
            S::If { then, elifs, els, .. } => {
                note_sets(then, depth + 1, out);
                for (_, b) in elifs {
                    note_sets(b, depth + 1, out);
                }
                if let Some(b) = els {
                    note_sets(b, depth + 1, out);
                }
            }
            S::Foreach { key, value, body, .. } => {
                for e in key.iter().chain(std::iter::once(value)) {
                    if let Expr::Var(n) = e {
                        out.entry(n.clone()).or_insert(depth + 1);
                    }
                }
                note_sets(body, depth + 1, out);
            }
            S::While { body, .. } | S::DoWhile { body, .. } | S::For { body, .. } | S::Block(body) => note_sets(body, depth + 1, out),
            _ => {}
        }
    }
}

impl Writer<'_> {
    fn code_of(&self, line: u32) -> String {
        self.src_lines.get((line as usize).saturating_sub(1)).map(|l| l.trim().to_string()).unwrap_or_default()
    }

    fn look(&mut self, what: impl Into<String>) {
        let l = Look { line: self.line, what: what.into() };
        if !self.w.look.contains(&l) {
            self.w.look.push(l);
        }
    }

    fn cannot(&mut self, what: impl Into<String>) {
        let l = Look { line: self.line, what: what.into() };
        if !self.w.cannot.contains(&l) {
            self.w.cannot.push(l);
        }
    }

    fn bound(&self, name: &str) -> bool {
        self.scopes.iter().any(|s| s.names.contains(name))
    }

    fn bind(&mut self, name: &str) {
        self.scopes.last_mut().expect("a scope").names.insert(name.to_string());
    }

    /// The context after HTML text.
    fn html(&mut self, text: &str) {
        if text.contains("<?") {
            self.line_of_text(text);
            self.cannot("`<?` ในข้อความ HTML (ภาษาไผ่อ่านเป็นแท็ก) / `<?` in the HTML text");
        }
        self.out.push_str(text);
        self.html.feed(text, Pos { line: self.line, col: 1 });
        self.line += text.matches('\n').count() as u32;
    }

    fn line_of_text(&mut self, _text: &str) {}

    fn stmts(&mut self, stmts: &[Stmt]) {
        for s in stmts {
            self.line = s.line;
            self.stmt(s);
        }
    }

    fn tag(&mut self, code: &str) {
        let code = &tidy(code);
        // a tag alone on its line keeps the line its own (ภาษาไผ่ takes such a line away whole, as PHP
        // took the line break after `?>`)
        let alone = self.out.rsplit('\n').next().is_some_and(|l| l.trim().is_empty());
        self.out.push_str("<?phs ");
        self.out.push_str(code);
        self.out.push_str(" ?>");
        if alone {
            self.out.push('\n');
        }
    }

    fn block(&mut self, body: &[Stmt]) {
        self.scopes.push(Scope { names: HashSet::new() });
        self.stmts(body);
        self.scopes.pop();
    }

    fn stmt(&mut self, s: &Stmt) {
        match &s.s {
            S::Html(t) => self.html(t),
            S::Nop | S::Declare(_) => {}
            S::Use { items, .. } => {
                for it in items {
                    let short = it.name.rsplit('\\').next().unwrap_or(&it.name).to_string();
                    let alias = it.alias.clone().unwrap_or_else(|| short.clone());
                    self.aliases.insert(alias, short);
                }
            }
            S::Echo(es) => {
                for e in es {
                    self.echo(e);
                }
            }
            S::Expr(Expr::Assign { op: "=", target, value }) => {
                let Expr::Var(name) = &**target else {
                    self.cannot("ตั้งค่าในช่องของ array หรือ object (`$a['k'] = ...`): หน้าเปลี่ยนค่าไม่ได้ / sets an item of an array");
                    return;
                };
                let depth = self.scopes.len() - 1;
                // set again in a block, of a name set outside: the change would not last past the block
                if self.bound(name) && !self.scopes.last().expect("a scope").names.contains(name) {
                    self.cannot(format!("${name} ตั้งค่าใหม่ใน block ค่าที่เปลี่ยนต้องอยู่ต่อหลัง block / ${name} set again inside a block"));
                    return;
                }
                let _ = depth;
                if let Expr::ArrowFn { .. } | Expr::Closure { .. } = &**value {
                    self.closures.insert(name.clone());
                    if let (Some(body), Expr::ArrowFn { params, .. } | Expr::Closure { params, .. }) = (fn_body(value), &**value) {
                        self.closure_bodies.insert(name.clone(), (params.clone(), body.clone()));
                    }
                    if let Some(body) = fn_body(value) {
                        if self.escaped(body) {
                            self.escaped_closures.insert(name.clone());
                        } else if self.plain(body) {
                            self.plain_closures.insert(name.clone());
                        }
                    }
                }
                // what it holds, for its echoes; set once (set_somewhere counts each name once)
                self.plain_vars.remove(name);
                self.escaped_vars.remove(name);
                if self.plain(value) {
                    self.plain_vars.insert(name.clone());
                } else if self.escaped(value) {
                    self.escaped_vars.insert(name.clone());
                }
                let v = self.expr(value);
                self.bind(name);
                self.tag(&format!("let {} = {v};", ident(name)));
            }
            S::Expr(Expr::Assign { op, .. }) => self.cannot(format!("`{op}`: หน้าเปลี่ยนค่าไม่ได้ / a page changes no value")),
            S::Expr(Expr::IncDec { .. }) => self.cannot("`++`/`--`: หน้าเปลี่ยนค่าไม่ได้ / a page changes no value"),
            S::Expr(e) => {
                // a call made for what it does: a page does nothing but show
                let code = self.code_of(self.line);
                let _ = e;
                self.cannot(format!("คำสั่งที่ทำงานเอง / a statement that does work: {code}"));
            }
            S::If { cond, then, elifs, els } => {
                // each branch starts where the HTML stood before the if (as a browser reads only one)
                let before = self.html.clone();
                let c = self.cond(cond);
                self.tag(&format!("if {c} {{"));
                self.block(then);
                for (c, b) in elifs {
                    self.html = before.clone();
                    let c = self.cond(c);
                    self.tag(&format!("}} else if {c} {{"));
                    self.block(b);
                }
                if let Some(b) = els {
                    self.html = before.clone();
                    self.tag("} else {");
                    self.block(b);
                }
                self.tag("}");
            }
            S::Foreach { subject, key, value, by_ref, body } => {
                if *by_ref {
                    self.cannot("foreach ด้วย & / foreach by reference");
                    return;
                }
                let Expr::Var(vname) = value else {
                    self.cannot("foreach แยกค่าเป็นหลายตัว (`as [$a, $b]`) / foreach into a list");
                    return;
                };
                let s = self.expr(subject);
                // over a list of plain literals: each value is plain
                if let Expr::Array { items, .. } = subject {
                    if items.iter().all(|it| self.plain(&it.value)) {
                        self.plain_vars.insert(vname.clone());
                    }
                }
                if let Some(Expr::Var(k)) = key {
                    // a key is a number or a string of the array's: plain only if the keys are written plain
                    if let Expr::Array { items, .. } = subject {
                        if items.iter().all(|it| it.key.as_ref().is_none_or(|k| self.plain(k))) {
                            self.plain_vars.insert(k.clone());
                        }
                    }
                }
                self.scopes.push(Scope { names: HashSet::new() });
                let head = match key {
                    Some(Expr::Var(k)) => {
                        self.bind(k);
                        self.bind(vname);
                        format!("for ({}, {}) in {s}.iter() {{", ident(k), ident(vname))
                    }
                    Some(_) => {
                        self.cannot("foreach ที่ key ไม่ใช่ตัวแปร / foreach with an odd key");
                        return;
                    }
                    None => {
                        self.bind(vname);
                        format!("for {} in {s}.values() {{", ident(vname))
                    }
                };
                self.tag(&head);
                self.stmts(body);
                self.scopes.pop();
                self.tag("}");
            }
            S::While { .. } | S::DoWhile { .. } => self.cannot("while: หน้าไม่มี while / no while in a page"),
            S::For { .. } => self.cannot("for (;;): หน้าไม่มีลูปที่เปลี่ยนค่า / no counting loop in a page"),
            S::Switch { .. } => self.cannot("switch"),
            S::Break(_) | S::Continue(_) => self.cannot("break / continue"),
            S::Return(_) => self.cannot("return ในหน้า / return in a template"),
            S::Unset(_) => self.cannot("unset"),
            S::Global(_) => self.cannot("global"),
            S::StaticVar(_) => self.cannot("static"),
            S::Function(_) => self.cannot("ประกาศฟังก์ชันใน view / a function declared in a view"),
            S::Class(_) => self.cannot("ประกาศ class ใน view / a class declared in a view"),
            S::Try { .. } => self.cannot("try"),
            S::Block(b) => self.block(b),
            other => self.cannot(stmt_name(other).to_string()),
        }
    }

    /// Whether an expression gives HTML escaped already (or written as HTML by the page's author).
    fn escaped(&self, e: &Expr) -> bool {
        match e {
            Expr::Call { func, .. } => match &**func {
                Expr::Name(n) => {
                    let n = n.trim_start_matches('\\').to_ascii_lowercase();
                    n == "htmlspecialchars" || self.site.escapes.contains(&n)
                }
                Expr::Var(v) => self.escaped_closures.contains(v),
                _ => false,
            },
            Expr::Var(v) => self.escaped_vars.contains(v),
            // the author's own HTML around escaped values
            Expr::Binary { op: ".", l, r } => self.escaped_or_literal(l) && self.escaped_or_literal(r),
            Expr::Ternary { then: Some(t), els, .. } => self.escaped_or_literal(t) && self.escaped_or_literal(els),
            _ => false,
        }
    }

    fn escaped_or_literal(&self, e: &Expr) -> bool {
        if let Expr::Var(v) = e {
            if self.escaped_vars.contains(v) {
                return true;
            }
        }
        matches!(e, Expr::Str(_)) || self.escaped(e) || self.plain(e)
    }

    /// Whether an expression gives text with nothing HTML would read (a number, a count).
    fn plain(&self, e: &Expr) -> bool {
        match e {
            Expr::Int(_) | Expr::Float(_) => true,
            Expr::Var(v) => self.plain_vars.contains(v),
            Expr::Str(s) => !s.contains(['<', '>', '&', '"', '\'']),
            Expr::Cast { ty, .. } => matches!(ty.as_str(), "int" | "integer" | "float" | "double" | "bool" | "boolean"),
            Expr::Call { func, .. } if matches!(&**func, Expr::Name(_)) => matches!(&**func, Expr::Name(n) if matches!(n.trim_start_matches('\\').to_ascii_lowercase().as_str(), "number_format" | "count" | "sizeof" | "round" | "intval" | "floatval" | "abs" | "ceil" | "floor" | "max" | "min" | "array_sum" | "strlen" | "mb_strlen" | "rawurlencode" | "urlencode" | "http_build_query")),
            // arithmetic gives a number whatever it is given (an array + array gives "Array")
            Expr::Binary { op, .. } if matches!(*op, "+" | "-" | "*" | "/" | "%" | "**" | "<=>" | "&" | "|" | "^" | "<<" | ">>") => true,
            Expr::Unary { op: "-" | "+" | "~", .. } => true,
            Expr::Call { func, .. } if matches!(&**func, Expr::Var(v) if self.plain_closures.contains(v)) => true,
            Expr::Ternary { then: Some(t), els, .. } => self.plain(t) && self.plain(els),
            _ => false,
        }
    }

    /// An `echo` / `<?= ?>`.
    fn echo(&mut self, e: &Expr) {
        // `echo 'a' . $x . 'b'` writes a, then x, then b: each where it lands
        if let Expr::Binary { op: ".", l, r } = e {
            self.echo(l);
            self.echo(r);
            return;
        }
        // a string as it is: its text
        if let Expr::Str(s) = e {
            let s = s.clone();
            self.html(&s);
            return;
        }
        // `$on ? ' selected' : ''`: PHP chooses what HTML to write; the page chooses the same,
        // each branch written where it lands (an attribute's name, then, is the page's own HTML)
        if let Expr::Ternary { cond, then: Some(t), els } = e {
            if matches!(&**t, Expr::Str(_)) || matches!(&**els, Expr::Str(_)) {
                let before = self.html.clone();
                let c = self.cond(cond);
                self.tag(&format!("if {c} {{"));
                self.echo(t);
                if !matches!(&**els, Expr::Str(x) if x.is_empty()) {
                    self.html = before;
                    self.tag("} else {");
                    self.echo(els);
                }
                self.tag("}");
                return;
            }
        }
        let place = self.html.place();
        // `<button<?= $tip(t('x')) ?>>`: a closure that writes attributes, where only the page's own
        // HTML may stand: its body written here, its parameters given their values first
        if let (Place::Refused(..), Expr::Call { func, args }) = (&place, e) {
            if let Expr::Var(f) = &**func {
                if let Some((params, body)) = self.closure_bodies.get(f).cloned() {
                    if args.len() <= params.len() && args.iter().all(|a| !a.spread && a.name.is_none()) && params.iter().all(|p| !p.by_ref && !p.variadic) {
                        let mut values = Vec::new();
                        for (i, p) in params.iter().enumerate() {
                            match args.get(i).map(|a| a.value.clone()).or_else(|| p.default.clone()) {
                                Some(v) => values.push((p.name.clone(), v)),
                                None => {
                                    values.clear();
                                    break;
                                }
                            }
                        }
                        if values.len() == params.len() {
                            let mut saved = Vec::new();
                            for (name, value) in &values {
                                self.fresh += 1;
                                let fresh = format!("{}_{}", ident(name).trim_end_matches('_'), self.fresh);
                                let code = self.expr(value);
                                self.tag(&format!("let {fresh} = {code};"));
                                saved.push((name.clone(), self.renames.insert(name.clone(), fresh)));
                            }
                            self.echo(&body);
                            for (name, old) in saved.into_iter().rev() {
                                match old {
                                    Some(o) => self.renames.insert(name, o),
                                    None => self.renames.remove(&name),
                                };
                            }
                            return;
                        }
                    }
                }
            }
        }
        // a file of the site's own public folder with its version: `BUILD.asset("/js/a.js")`
        if !matches!(place, Place::Text | Place::Script) && self.html.value_empty() {
            if let Some(path) = self.asset_of(e) {
                self.put(&format!("<?= BUILD.asset(\"{path}\") ?>"));
                return;
            }
        }
        let in_text = place == Place::Text && self.html.in_data();
        // a layout's content: the page's slot
        if self.kind == Kind::Layout && matches!(e, Expr::Var(n) if n == "content") {
            if in_text {
                self.out.push_str("<?slot ?>");
            } else {
                self.cannot("$content นอกเนื้อความของแท็ก / $content outside an element's text");
            }
            return;
        }
        // a part
        if let Expr::StaticCall { class, name, args } = e {
            if let (Expr::Name(c), Expr::Name(m)) = (&**class, &**name) {
                let c = self.class_name(c);
                if self.site.renderers.contains_key(&(c, m.to_ascii_lowercase())) {
                    match args.first().map(|a| &a.value) {
                        Some(Expr::Str(t)) if in_text => {
                            let name = part_name(t);
                            let data = match args.get(1) {
                                Some(a) => self.expr(&a.value),
                                None => "arr([])".into(),
                            };
                            self.w.parts.insert(name.clone());
                            self.put(&format!("<?part \"{name}\" {data} ?>"));
                            return;
                        }
                        Some(Expr::Str(_)) => {
                            self.cannot("ใส่ part นอกเนื้อความของแท็ก / a part outside an element's text");
                            return;
                        }
                        _ => self.look("ใส่ part ที่ชื่อมาจากค่า / a part named by a value"),
                    }
                }
            }
        }
        let call = match e {
            Expr::Call { func, args } => match &**func {
                Expr::Name(n) => Some((n.trim_start_matches('\\').to_ascii_lowercase(), args.first().map(|a| a.value.clone()))),
                _ => None,
            },
            _ => None,
        };
        let escape_call = call.as_ref().filter(|(n, a)| a.is_some() && (n == "htmlspecialchars" || self.site.escapes.contains(n))).and_then(|(_, a)| a.clone());
        let code = self.code_of(self.line);
        match place {
            Place::Refused(th, en) => {
                self.cannot(format!("{th} / {en}: {code}"));
            }
            Place::Script => {
                // ภาษาไผ่ writes a value in a script as JSON
                if let Some((n, Some(a))) = &call {
                    if n == "json_encode" {
                        let x = self.expr(a);
                        self.put(&format!("<?= {x} ?>"));
                        return;
                    }
                }
                if self.plain(e) {
                    let x = self.expr(e);
                    self.put(&format!("<?= {x} ?>"));
                } else {
                    self.cannot(format!("PHP เขียน JavaScript จากค่า ภาษาไผ่ส่งค่าใน <script> เป็น JSON เท่านั้น (json_encode) / PHP writes JavaScript from a value; a value in a script is JSON only: {code}"));
                }
            }
            Place::Text if in_text => {
                if let Some(a) = escape_call {
                    let x = self.expr(&a);
                    self.put(&format!("<?= {x} ?>"));
                } else if self.plain(e) {
                    let x = self.expr(e);
                    self.put(&format!("<?= {x} ?>"));
                } else {
                    let x = self.expr(e);
                    if !self.escaped(e) {
                        self.look(format!("PHP ส่งค่านี้ออกโดยไม่ escape ส่งเหมือนเดิม / PHP sends this out unescaped, so does this page: {code}"));
                    }
                    self.put(&format!("<?raw f::raw(&{x}) ?>"));
                }
            }
            // an attribute's value, or the text of title or textarea: ภาษาไผ่ escapes what lands
            // there, and the browser reads it back to the same value
            _ => {
                let in_url_part = place == Place::UrlPart;
                if let Some(a) = escape_call {
                    let x = self.expr(&a);
                    if in_url_part && !self.plain(&a) {
                        self.look(format!("ภาษาไผ่เข้ารหัสค่านี้เป็นส่วนหนึ่งของที่อยู่ (/ ? & = # เป็น %..) PHP ไม่ได้เข้ารหัส / this value is percent-encoded as one part of the address, PHP did not: {code}"));
                    }
                    self.put(&format!("<?= {x} ?>"));
                    return;
                }
                if let Some((n, Some(a))) = &call {
                    if in_url_part && (n == "rawurlencode" || n == "urlencode") {
                        // ภาษาไผ่ encodes a part of an address as rawurlencode does
                        let x = self.expr(a);
                        self.put(&format!("<?= {x} ?>"));
                        return;
                    }
                }
                let x = self.expr(e);
                if self.plain(e) {
                    self.put(&format!("<?= {x} ?>"));
                } else if self.escaped(e) {
                    // escaped by PHP already: read back, then escaped again where it lands
                    if in_url_part {
                        self.look(format!("ภาษาไผ่เข้ารหัสค่านี้เป็นส่วนหนึ่งของที่อยู่ (/ ? & = # เป็น %..) PHP ไม่ได้เข้ารหัส / this value is percent-encoded as one part of the address, PHP did not: {code}"));
                    }
                    self.put(&format!("<?= f::htmlspecialchars_decode(&[{x}]) ?>"));
                } else {
                    self.look(format!("PHP ส่งค่านี้ออกโดยไม่ escape หน้านี้ escape ให้ ({}) / PHP sends this out unescaped, this page escapes it: {code}", if in_url_part { "และเข้ารหัสเป็นส่วนของที่อยู่" } else { "ใน attribute" }));
                    self.put(&format!("<?= {x} ?>"));
                }
            }
        }
    }

    /// Writes a value's tag: the HTML reader counts it as written (a second value in the same
    /// address is a part of it, as phs build reads it).
    fn put(&mut self, tag: &str) {
        self.out.push_str(&tidy(tag));
        self.html.placed();
    }

    /// `asset('js/a.js')` (or `e(asset(...))`): a site function given a file of its public folder.
    fn asset_of(&self, e: &Expr) -> Option<String> {
        let mut e = e;
        loop {
            let Expr::Call { func, args } = e else { return None };
            let Expr::Name(n) = &**func else { return None };
            let n = n.trim_start_matches('\\').to_ascii_lowercase();
            let first = &args.first()?.value;
            if args.len() == 1 && (n == "htmlspecialchars" || self.site.escapes.contains(&n)) {
                e = first;
                continue;
            }
            let Expr::Str(lit) = first else { return None };
            if args.len() != 1 || !self.site.functions.contains(&n) {
                return None;
            }
            let path = lit.trim_start_matches('/');
            let fine = !path.is_empty() && !path.contains("..") && !path.contains("//") && path.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'/' | b'.' | b'_' | b'-'));
            return (fine && self.site.public.contains(path)).then(|| format!("/{path}"));
        }
    }

    fn class_name(&self, c: &str) -> String {
        let short = c.trim_start_matches('\\').rsplit('\\').next().unwrap_or(c).to_string();
        self.aliases.get(&short).cloned().unwrap_or(short)
    }

    /// A condition as Rust's bool.
    fn cond(&mut self, e: &Expr) -> String {
        match e {
            Expr::Unary { op: "!", e } => format!("!{}", self.cond_atom(e)),
            Expr::Binary { op, l, r } => match *op {
                "&&" | "and" => format!("({} && {})", self.cond(l), self.cond(r)),
                "||" | "or" => format!("({} || {})", self.cond(l), self.cond(r)),
                "xor" => format!("({} != {})", self.cond(l), self.cond(r)),
                "==" | "!=" | "<>" | "===" | "!==" | "<" | ">" | "<=" | ">=" => {
                    let (a, b) = (self.expr(l), self.expr(r));
                    match *op {
                        "==" => format!("{a}.eq(&{b})"),
                        "!=" | "<>" => format!("!{a}.eq(&{b})"),
                        "===" => format!("{a}.same(&{b})"),
                        "!==" => format!("!{a}.same(&{b})"),
                        "<" => format!("{a}.lt(&{b})"),
                        ">" => format!("{a}.gt(&{b})"),
                        "<=" => format!("{a}.le(&{b})"),
                        _ => format!("{a}.ge(&{b})"),
                    }
                }
                _ => format!("{}.truthy()", self.expr(e)),
            },
            Expr::Isset(es) => {
                let parts: Vec<String> = es.iter().map(|x| format!("{}.is_set()", self.expr(x))).collect();
                if parts.len() == 1 {
                    parts[0].clone()
                } else {
                    format!("({})", parts.join(" && "))
                }
            }
            Expr::Empty(x) => format!("{}.empty()", self.expr(x)),
            _ => format!("{}.truthy()", self.expr(e)),
        }
    }

    fn cond_atom(&mut self, e: &Expr) -> String {
        let c = self.cond(e);
        if c.starts_with('(') || !c.contains(' ') {
            c
        } else {
            format!("({c})")
        }
    }

    fn args(&mut self, args: &[Arg]) -> String {
        let mut out = Vec::new();
        for a in args {
            if a.name.is_some() {
                self.look("argument ที่ใส่ชื่อ (`name: x`) ส่งตามลำดับ / a named argument, passed by place");
            }
            if a.spread {
                self.look("`...$x` ในการเรียก / spread in a call");
            }
            out.push(self.expr(&a.value));
        }
        format!("&[{}]", out.join(", "))
    }

    /// A value the code reads: `todo` for what this writer cannot read (the page fails loudly there).
    fn todo(&mut self, what: &str) -> String {
        let code = self.code_of(self.line);
        self.look(format!("{what}: {code}"));
        format!("f::todo({})", lit(&format!("บรรทัด {} / line {}: {what}", self.line, self.line)))
    }

    /// An expression as a Rust expression of `Value`.
    fn expr(&mut self, e: &Expr) -> String {
        match e {
            Expr::Var(n) if self.renames.contains_key(n) => format!("{}.clone()", self.renames[n]),
            Expr::Var(n) => {
                if n == "this" {
                    return self.todo("`$this` ใน view");
                }
                if n.starts_with('_') && ["_GET", "_POST", "_SERVER", "_COOKIE", "_SESSION", "_REQUEST", "_FILES", "_ENV", "GLOBALS"].contains(&n.as_str()) {
                    return self.todo(&format!("${n} ใน view (ให้ load() ส่งมา)"));
                }
                if !self.bound(n) {
                    if self.set_somewhere.contains_key(n) {
                        // set in a block the page has left: PHP still sees it, a page cannot
                        self.cannot(format!("${n} ตั้งใน block แล้วอ่านนอก block / set in a block, read after it"));
                    } else if self.kind == Kind::Part || n != "content" {
                        self.w.reads.insert(n.clone());
                    }
                }
                // a value is used as many times as PHP uses it: a copy each time (an Arc's count)
                format!("{}.clone()", ident(n))
            }
            Expr::Int(t) => match php_int(t) {
                Some(n) if (i32::MIN as i64..=i32::MAX as i64).contains(&n) => format!("v({n})"),
                Some(n) => format!("v({n}i64)"),
                None => format!("v({}f64)", t.replace('_', "").parse::<f64>().unwrap_or(0.0)),
            },
            Expr::Float(t) => {
                let x: f64 = t.replace('_', "").parse().unwrap_or(0.0);
                format!("v({x:?}f64)")
            }
            Expr::Str(s) => format!("v({})", lit(s)),
            Expr::Interp(parts) => {
                let items: Vec<String> = parts
                    .iter()
                    .map(|p| match p {
                        Part::Lit(s) => format!("v({})", lit(s)),
                        Part::Expr(x) => self.expr(x),
                    })
                    .collect();
                format!("f::cat(&[{}])", items.join(", "))
            }
            Expr::Name(n) => {
                if let Some(c) = php_const(n) {
                    return c;
                }
                let short = n.trim_start_matches('\\').rsplit('\\').next().unwrap_or(n).to_string();
                self.w.app.insert(AppName::Const(short.clone()));
                format!("app::{}().page()", short)
            }
            Expr::Array { items, .. } => {
                let mut out = Vec::new();
                for it in items {
                    if it.by_ref {
                        self.look("`&` ใน array / a reference in an array");
                    }
                    if it.spread {
                        let x = self.expr(&it.value);
                        out.push(format!("(Some(v(\"...\")), {x})"));
                        self.look("`...` ใน array");
                        continue;
                    }
                    let val = self.expr(&it.value);
                    match &it.key {
                        Some(k) => {
                            let k = self.expr(k);
                            out.push(format!("(Some({k}), {val})"));
                        }
                        None => out.push(format!("(None, {val})")),
                    }
                }
                format!("arr([{}])", out.join(", "))
            }
            Expr::Index { base, index } => {
                let b = self.expr(base);
                match index {
                    Some(i) => match &**i {
                        Expr::Str(s) => format!("{b}.at({})", lit(s)),
                        Expr::Int(t) if php_int(t).is_some() => format!("{b}.at({}i64)", php_int(t).unwrap_or(0)),
                        other => {
                            let k = self.expr(other);
                            format!("{b}.at(&{k})")
                        }
                    },
                    None => self.todo("`$a[]` อ่านค่า"),
                }
            }
            Expr::Prop { base, name, .. } => {
                let b = self.expr(base);
                match &**name {
                    Expr::Name(n) => format!("{b}.prop({})", lit(n)),
                    _ => self.todo("`->$name` ชื่อมาจากค่า"),
                }
            }
            Expr::StaticProp { .. } => self.todo("static property ของ class"),
            Expr::ClassConst { class, name } => {
                let Expr::Name(c) = &**class else { return self.todo("ค่าคงที่ของ class ที่ชื่อมาจากค่า") };
                let c = self.class_name(c);
                if name == "class" {
                    return format!("v({})", lit(&c));
                }
                self.w.app.insert(AppName::ClassConst(c.clone(), name.clone()));
                format!("app::{}::{}().page()", ident(&c), name)
            }
            Expr::Call { func, args } => match &**func {
                Expr::Name(n) => {
                    let bare = n.trim_start_matches('\\').rsplit('\\').next().unwrap_or(n).to_string();
                    let lower = bare.to_ascii_lowercase();
                    let a = self.args(args);
                    if self.site.escapes.contains(&lower) {
                        format!("f::htmlspecialchars({a})")
                    } else if self.site.functions.contains(&lower) {
                        self.w.app.insert(AppName::Function(lower.clone()));
                        format!("app::{}({a}).page()", ident(&lower))
                    } else if f_knows(&lower) {
                        // one that calls back may throw, as the function it calls
                        format!("f::{lower}({a}){}", if CALLS_BACK.contains(&lower.as_str()) { ".page()" } else { "" })
                    } else {
                        self.todo(&format!("ฟังก์ชัน {bare}() ของ PHP ที่ phs::php ยังไม่มี"))
                    }
                }
                Expr::Var(v) if self.closures.contains(v) => {
                    let a = self.args(args);
                    format!("{}.call({a}).page()", ident(v))
                }
                Expr::Var(_) => {
                    let fv = self.expr(func);
                    let a = self.args(args);
                    format!("f::call(&{fv}, {a}).page()")
                }
                _ => self.todo("เรียกฟังก์ชันจากค่า"),
            },
            Expr::CallableRef(_) => self.todo("`f(...)` ฟังก์ชันเป็นค่า"),
            Expr::MethodCall { .. } => self.todo("เรียก method ของ object ใน view"),
            Expr::StaticCall { class, name, args } => {
                let (Expr::Name(c), Expr::Name(m)) = (&**class, &**name) else { return self.todo("เรียก static ที่ชื่อมาจากค่า") };
                let c = self.class_name(c);
                if matches!(c.as_str(), "self" | "static" | "parent") {
                    return self.todo("self:: ใน view");
                }
                let a = self.args(args);
                self.w.app.insert(AppName::Method(c.clone(), m.clone()));
                format!("app::{}::{}({a}).page()", ident(&c), ident(m))
            }
            Expr::New { .. } | Expr::NewClass { .. } => self.todo("new ใน view"),
            Expr::Unary { op, e } => match *op {
                "!" => format!("v({})", self.not(e)),
                "-" => format!("{}.neg()", self.expr(e)),
                "+" => format!("{}.add(&v(0))", self.expr(e)),
                "@" => self.expr(e),
                "~" => format!("v(!{}.int())", self.expr(e)),
                _ => self.todo(&format!("ตัวดำเนินการ {op}")),
            },
            Expr::Binary { op, l, r } => {
                let op = *op;
                match op {
                    "." => {
                        let mut parts = Vec::new();
                        self.concat_parts(e, &mut parts);
                        format!("f::cat(&[{}])", parts.join(", "))
                    }
                    "&&" | "and" | "||" | "or" | "xor" | "==" | "!=" | "<>" | "===" | "!==" | "<" | ">" | "<=" | ">=" => format!("v({})", self.cond(e)),
                    "??" => {
                        let (a, b) = (self.expr(l), self.expr(r));
                        format!("{a}.or({b})")
                    }
                    "+" | "-" | "*" | "/" | "%" | "**" | "<=>" => {
                        let (a, b) = (self.expr(l), self.expr(r));
                        let m = match op {
                            "+" => "add",
                            "-" => "sub",
                            "*" => "mul",
                            "/" => "div",
                            "%" => "rem",
                            "**" => "pow",
                            _ => "spaceship",
                        };
                        format!("{a}.{m}(&{b})")
                    }
                    "&" | "|" | "^" | "<<" | ">>" => {
                        let (a, b) = (self.expr(l), self.expr(r));
                        let o = match op {
                            "<<" => "<<".to_string(),
                            ">>" => ">>".to_string(),
                            o => o.to_string(),
                        };
                        format!("v({a}.int() {o} {b}.int())")
                    }
                    _ => self.todo(&format!("ตัวดำเนินการ {op}")),
                }
            }
            Expr::Ternary { cond, then, els } => {
                let c = self.cond(cond);
                let b = self.expr(els);
                match then {
                    Some(t) => {
                        let a = self.expr(t);
                        format!("(if {c} {{ {a} }} else {{ {b} }})")
                    }
                    None => {
                        let a = self.expr(cond);
                        format!("{a}.or_falsy({b})")
                    }
                }
            }
            Expr::Cast { ty, e } => {
                let x = self.expr(e);
                match ty.as_str() {
                    "int" | "integer" => format!("v({x}.int())"),
                    "float" | "double" | "real" => format!("v({x}.float())"),
                    "string" | "binary" => format!("v({x}.string())"),
                    "bool" | "boolean" => format!("v({x}.truthy())"),
                    "array" => format!("{x}.to_array()"),
                    _ => self.todo(&format!("({ty})")),
                }
            }
            Expr::Isset(_) | Expr::Empty(_) => format!("v({})", self.cond(e)),
            Expr::Match { subject, arms } => {
                let s = self.expr(subject);
                let mut out = String::from("{ let m_ = ");
                out.push_str(&s);
                out.push_str("; ");
                let mut default = None;
                let mut first = true;
                for a in arms {
                    let body = self.expr(&a.body);
                    match &a.conds {
                        None => default = Some(body),
                        Some(cs) => {
                            let tests: Vec<String> = cs.iter().map(|c| format!("m_.same(&{})", self.expr(c))).collect();
                            out.push_str(if first { "if " } else { " else if " });
                            first = false;
                            out.push_str(&tests.join(" || "));
                            out.push_str(&format!(" {{ {body} }}"));
                        }
                    }
                }
                let d = default.unwrap_or_else(|| "f::todo(\"match: no arm (UnhandledMatchError)\")".into());
                if first {
                    out.push_str(&d);
                } else {
                    out.push_str(&format!(" else {{ {d} }}"));
                }
                out.push_str(" }");
                out
            }
            Expr::Closure { params, uses, body: stmts, .. } if one_return(stmts).is_some() => {
                if uses.iter().any(|(_, by_ref)| *by_ref) {
                    self.look("`use (&$x)` ของ function: ค่าที่ใช้ถูกคัดลอก / a closure's use by reference, taken by value");
                }
                let body = one_return(stmts).expect("one return");
                let arrow = Expr::ArrowFn { params: params.clone(), ret: None, by_ref: false, is_static: false, body: Box::new(body.clone()) };
                self.expr(&arrow)
            }
            Expr::ArrowFn { params, body, .. } => {
                // PHP's arrow function takes what it reads by value when it is made
                self.scopes.push(Scope { names: HashSet::new() });
                let mut head = String::new();
                for (i, p) in params.iter().enumerate() {
                    if p.by_ref || p.variadic {
                        self.look("พารามิเตอร์ & หรือ ... ของ fn");
                    }
                    self.bind(&p.name);
                    let dflt = match &p.default {
                        Some(d) => self.expr(d),
                        None => "NULL".into(),
                    };
                    head.push_str(&format!("let {} = a_.get({i}).cloned().unwrap_or({dflt}); ", ident(&p.name)));
                }
                let reads_before: BTreeSet<String> = self.w.reads.clone();
                let b = self.expr(body);
                let inner = self.scopes.pop().expect("a scope");
                // what it captures: names of the page it reads
                let mut caps: Vec<String> = Vec::new();
                for sc in &self.scopes {
                    for n in &sc.names {
                        if !inner.names.contains(n) && mentions(body, n) {
                            caps.push(ident(n));
                        }
                    }
                }
                for n in self.w.reads.iter() {
                    if !inner.names.contains(n) && mentions(body, n) && !caps.contains(&ident(n)) {
                        caps.push(ident(n));
                    }
                }
                let _ = reads_before;
                caps.sort();
                caps.dedup();
                let clones: String = caps.iter().map(|c| format!("let {c} = {c}.clone(); ")).collect();
                format!("{{ {clones}func(move |a_: &[Value]| -> Value {{ {head}{b} }}) }}")
            }
            Expr::Closure { .. } => self.todo("function () { ... } หลายคำสั่งใน view (ฟังก์ชันที่ทำงานเอง: ก4)"),
            Expr::Include { .. } => self.todo("include ใน view"),
            Expr::Assign { .. } | Expr::AssignRef { .. } | Expr::IncDec { .. } => self.todo("ตั้งค่ากลางนิพจน์"),
            Expr::Print(_) | Expr::Exit(_) | Expr::Throw(_) | Expr::Shell(_) | Expr::Yield { .. } | Expr::YieldFrom(_) | Expr::Clone(_) | Expr::InstanceOf { .. } | Expr::VarVar(_) | Expr::List(_) | Expr::Ref(_) => {
                self.todo("นิพจน์ที่ view ไม่ควรมี")
            }
        }
    }

    fn not(&mut self, e: &Expr) -> String {
        let c = self.cond_atom(e);
        format!("!{c}")
    }

    fn concat_parts(&mut self, e: &Expr, out: &mut Vec<String>) {
        if let Expr::Binary { op: ".", l, r } = e {
            self.concat_parts(l, out);
            self.concat_parts(r, out);
        } else {
            out.push(self.expr(e));
        }
    }
}

/// `x.clone().at(..)` is `x.at(..)`: a method that only reads needs no copy (`or` and
/// `or_falsy` take theirs). String literals are left as they are.
pub(crate) fn tidy(code: &str) -> String {
    const PAT: &str = ".clone().";
    let b = code.as_bytes();
    let mut out = String::with_capacity(code.len());
    let mut i = 0;
    let mut in_str = false;
    while i < code.len() {
        let c = b[i];
        if in_str {
            if c == b'\\' && i + 1 < code.len() {
                let n = code[i + 1..].chars().next().map_or(1, char::len_utf8);
                out.push_str(&code[i..i + 1 + n]);
                i += 1 + n;
                continue;
            }
            if c == b'"' {
                in_str = false;
            }
        } else if c == b'"' {
            in_str = true;
        } else if code[i..].starts_with(".clone()") && !code[i..].starts_with(PAT) && i > 0 && (b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_') && {
            // `&x.clone()`: a borrow of a copy is a borrow of x
            let start = out.trim_end_matches(|c: char| c.is_ascii_alphanumeric() || c == '_').len();
            out[..start].ends_with('&') && !out[..start].ends_with("&&")
        } {
            i += ".clone()".len();
            continue;
        } else if code[i..].starts_with(".clone() ?>") && i > 0 && (b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_') {
            // `<?= x.clone() ?>`: writing it only reads it
            i += ".clone()".len();
            continue;
        } else if code[i..].starts_with(PAT) && i > 0 && (b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_') {
            let after = &code[i + PAT.len()..];
            if !after.starts_with("or(") && !after.starts_with("or_falsy(") {
                out.push('.');
                i += PAT.len();
                continue;
            }
        }
        let n = code[i..].chars().next().map_or(1, char::len_utf8);
        out.push_str(&code[i..i + n]);
        i += n;
    }
    out
}

/// A closure's body as one expression: an arrow function's, or a `function` that only returns.
fn fn_body(e: &Expr) -> Option<&Expr> {
    match e {
        Expr::ArrowFn { body, .. } => Some(body),
        Expr::Closure { body, .. } => one_return(body),
        _ => None,
    }
}

/// `{ return x; }`: x.
fn one_return(stmts: &[Stmt]) -> Option<&Expr> {
    let real: Vec<&Stmt> = stmts.iter().filter(|s| !matches!(s.s, S::Nop)).collect();
    match real.as_slice() {
        [one] => match &one.s {
            S::Return(Some(e)) => Some(e),
            _ => None,
        },
        _ => None,
    }
}

/// Whether an expression mentions the variable `$name`.
fn mentions(e: &Expr, name: &str) -> bool {
    let mut found = false;
    walk_expr(e, &mut |x| {
        if let Expr::Var(n) = x {
            if n == name {
                found = true;
            }
        }
    });
    found
}

fn f_knows(name: &str) -> bool {
    F_NAMES.contains(&name)
}

/// The functions `phs::php::f` has (kept in step with its `NAMES`; a test checks).
/// PHP's functions in `phs::php::f` that call back and so may throw (`f::CALLS_BACK`).
pub const CALLS_BACK: &[&str] = &["array_map", "array_filter"];

pub const F_NAMES: &[&str] = &[
    "htmlspecialchars", "htmlspecialchars_decode", "nl2br", "json_encode", "json_decode", "number_format", "round", "ceil", "floor", "abs", "intval", "floatval", "doubleval", "strval", "boolval", "max", "min", "array_sum", "strlen", "mb_strlen", "trim", "rtrim", "chop", "ltrim", "strtoupper", "strtolower", "mb_strtolower", "mb_strtoupper", "ucfirst", "substr", "mb_substr", "mb_strimwidth", "strpos", "strrpos", "str_contains", "str_starts_with", "str_ends_with", "str_replace", "str_pad", "str_repeat", "explode", "implode", "join", "rawurlencode", "urlencode", "http_build_query", "sprintf", "is_array", "is_string", "is_int", "is_integer", "is_long", "is_float", "is_double", "is_bool", "is_null", "is_numeric", "is_scalar", "is_callable", "count", "sizeof", "array_map", "array_filter", "array_keys", "array_values", "array_reverse", "array_merge", "array_replace", "array_combine", "array_flip", "array_column", "in_array", "array_search", "array_key_exists", "key_exists", "array_key_first", "array_key_last", "array_slice", "array_chunk", "array_unique", "array_diff_key", "array_diff", "array_intersect_key", "array_intersect_assoc", "array_unshift", "array_fill", "range", "date", "strtotime", "time", "mktime", "checkdate",
];

fn stmt_name(s: &S) -> &'static str {
    match s {
        S::Namespace { .. } => "namespace",
        S::Const(_) => "const",
        S::Label(_) | S::Goto(_) => "goto",
        S::Halt => "__halt_compiler",
        _ => "statement",
    }
}

/// The site's own names a converted page calls, written as Rust that waits for ก4: each takes its
/// arguments as PHP's list and fails loudly when called, naming itself.
pub fn app_stubs(names: &BTreeSet<AppName>) -> String {
    app_file(names, None)
}

/// The site's names its pages call, each going to the site's code written from its PHP
/// (`code`): `classes` short name (lowercase) → full names, `functions` short → full.
pub fn app_forward(names: &BTreeSet<AppName>, classes: &HashMap<String, Vec<String>>, functions: &HashMap<String, String>) -> String {
    app_file(names, Some((classes, functions)))
}

/// Where the site's names are: classes (short, lowercase → full names) and functions (short → full).
type SiteNames<'n> = (&'n HashMap<String, Vec<String>>, &'n HashMap<String, String>);

fn app_file(names: &BTreeSet<AppName>, to: Option<SiteNames>) -> String {
    let mut out = match to {
        None => String::from(
            "//! The site's own functions and classes its pages call, by the names its PHP gives them.\n\
             //! Written by phs convert: each waits for ก4 (Phai Studio's docs/phs_blueprint.md พ4), which writes\n\
             //! them from the site's PHP; until then a page that calls one answers 500, naming it.\n\
             #![allow(non_snake_case, non_camel_case_types, dead_code)]\n\
             use phs::php::prelude::*;\n\n",
        ),
        Some(_) => String::from(
            "//! The site's own functions and classes its pages call, by the names its PHP gives them: each goes to\n\
             //! the site's code, written from its PHP by phs convert (code/).\n\
             #![allow(non_snake_case, non_camel_case_types, dead_code)]\n\
             use phs::php::prelude::*;\n\
             use super::code;\n\n",
        ),
    };
    let class_full = |c: &str| -> String {
        to.and_then(|(cl, _)| cl.get(&c.to_ascii_lowercase()).and_then(|v| v.first().cloned())).unwrap_or_else(|| c.to_string())
    };
    let mut classes: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for n in names {
        match (n, to) {
            (AppName::Function(f), None) => out.push_str(&format!("pub fn {}(_a: &[Value]) -> R {{\n    Ok(f::todo(\"ก4: {f}()\"))\n}}\n\n", ident(f))),
            (AppName::Const(c), None) => out.push_str(&format!("pub fn {c}() -> R {{\n    Ok(f::todo(\"ก4: {c}\"))\n}}\n\n")),
            (AppName::Method(c, m), None) => classes.entry(c.clone()).or_default().push(format!("    pub fn {}(_a: &[Value]) -> R {{\n        Ok(f::todo(\"ก4: {c}::{m}()\"))\n    }}\n", ident(m))),
            (AppName::ClassConst(c, k), None) => classes.entry(c.clone()).or_default().push(format!("    pub fn {k}() -> R {{\n        Ok(f::todo(\"ก4: {c}::{k}\"))\n    }}\n")),
            (AppName::Function(f), Some((_, fns))) => {
                let full = fns.get(f).cloned().unwrap_or_else(|| f.clone());
                out.push_str(&format!("pub fn {}(a: &[Value]) -> R {{\n    code::ready();\n    rt::fcall({}, &mut a.to_vec())\n}}\n\n", ident(f), lit(&full)));
            }
            (AppName::Const(c), Some(_)) => out.push_str(&format!("pub fn {c}() -> R {{\n    code::ready();\n    rt::gconst({})\n}}\n\n", lit(c))),
            (AppName::Method(c, m), Some(_)) => classes.entry(c.clone()).or_default().push(format!(
                "    pub fn {}(a: &[Value]) -> R {{\n        code::ready();\n        rt::scall(&Ctx::NONE, {}, {}, &mut a.to_vec())\n    }}\n",
                ident(m),
                lit(&class_full(c)),
                lit(m)
            )),
            (AppName::ClassConst(c, k), Some(_)) => classes.entry(c.clone()).or_default().push(format!("    pub fn {k}() -> R {{\n        code::ready();\n        rt::cconst({}, {})\n    }}\n", lit(&class_full(c)), lit(k))),
        }
    }
    for (c, ms) in classes {
        out.push_str(&format!("pub struct {};\n\nimpl {} {{\n", ident(&c), ident(&c)));
        let mut seen = HashSet::new();
        for m in ms {
            if seen.insert(m.clone()) {
                out.push_str(&m);
            }
        }
        out.push_str("}\n\n");
    }
    out
}

#[cfg(test)]
#[path = "view_tests.rs"]
mod tests;
