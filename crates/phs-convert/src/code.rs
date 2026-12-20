//! A PHP site's code (its functions and classes) written as Rust on `phs::php::rt` (Phai Studio's
//! docs/phs_blueprint.md พ4 ก4.1). Each PHP function and method becomes a Rust function
//! `fn(&Ctx, &mut [Value]) -> R`, each class a `ClassInfo`, and `code/mod.rs` gives the site's
//! table to `rt::register`. The code keeps PHP's own names and order, so a person reads it
//! beside the PHP.
//!
//! How PHP's ways are written:
//! - every variable of a function is a `let mut x: Value` at its top (PHP has no blocks);
//! - a read is a copy (`x.clone()`: cheap, an array is shared until written), so no value is
//!   borrowed while another is written;
//! - `throw` and what may throw is `?`; inside `try` it is a `match` that keeps the exception
//!   and leaves the try's block (`'__tN`), then the catches test its class;
//! - `break 2`, `continue` in a `for` (its step still runs), a `switch` (its cases fall
//!   through) by labels;
//! - `$a['x'][] = v` writes in place (`rt::set_path`), into a property, a static property, a
//!   global or a function's `static`;
//! - a parameter by reference (`&$x`) is written back to the caller's place when the call
//!   returns, for the site's functions and methods and PHP's own that take one.
//!
//! What it cannot write is written as an exception naming it (the page that reaches it answers
//! 500 with it) and listed with its file, line and code: "จุดนี้ต้องดู" (the owner: "เอา code
//! มาแสดง เท่านั้นก็พอ").

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use crate::ast::*;
use crate::view::{lit, php_const, php_int};

/// A place the writer could not write as the PHP means it.
#[derive(Clone, Debug)]
pub struct Spot {
    pub file: String,
    pub line: u32,
    pub what: String,
    /// The PHP on that line (trimmed, at most 160 characters), for the person who fixes it.
    pub code: String,
}

/// PHP's functions this writer writes itself (they need the caller's own variables or class).
pub const WRITTEN_HERE: &[&str] = &["compact", "extract", "func_get_args", "func_num_args", "get_called_class", "get_class"];

/// Whether PHP's function `bare` (short, lowercase) is one phs::php does not have and this
/// writer does not write: a call to it throws when the site runs. The checker asks the same.
pub fn lacks(bare: &str) -> bool {
    !WRITTEN_HERE.contains(&bare) && phs::php::rt::own_function(bare).is_none() && !phs::php::f::knows(bare)
}

/// A call to a function phs::php does not have: the first seen, for a pattern's draft.
#[derive(Clone, Debug, PartialEq)]
pub struct FirstCall {
    pub file: String,
    pub line: u32,
    pub args: usize,
}

/// The site's code as Rust.
#[derive(Default)]
pub struct CodeOut {
    /// `code/<file>.rs` and `code/mod.rs`, with their text.
    pub files: Vec<(String, String)>,
    pub spots: Vec<Spot>,
    /// PHP's functions the code calls that phs::php does not have yet, and how often (ก4.2).
    pub missing: BTreeMap<String, usize>,
    /// Where each of those is first called (files in order, then lines).
    pub missing_at: BTreeMap<String, FirstCall>,
    /// Every call to one of those, with its PHP: the person is told each place, not only the first.
    pub missing_calls: BTreeMap<String, Vec<Spot>>,
    pub classes: usize,
    pub functions: usize,
    pub methods: usize,
    /// Short class name (lowercase) → full names; function name (lowercase, short) → full.
    pub class_names: HashMap<String, Vec<String>>,
    pub function_names: HashMap<String, String>,
}

/// What one file declares, learnt first so every file knows every other's.
#[derive(Default)]
struct Index {
    /// Full name (lowercase) → the class.
    classes: HashMap<String, ClassMeta>,
    /// Full name (lowercase) → the function.
    functions: HashMap<String, FnMeta>,
    /// Constants declared with `const X =` at the top of a file (full names).
    consts: HashSet<String>,
    /// A method name (lowercase) → the parameters by reference any class gives it.
    by_ref_methods: HashMap<String, BTreeSet<usize>>,
    /// Every name a function or method of the site says `global $x` of: in the file the web server
    /// runs first (its entry, [`write_entry`]) these are the global variables they read.
    globals: BTreeSet<String>,
}

#[derive(Clone)]
struct ClassMeta {
    full: String,
    parent: Option<String>,
    methods: HashMap<String, FnMeta>,
}

#[derive(Clone)]
struct FnMeta {
    /// The Rust path from a sibling module (`core_db::Db__run`), for a function.
    rust: String,
    params: Vec<Param>,
}

impl FnMeta {
    fn by_ref(&self) -> Vec<usize> {
        self.params.iter().enumerate().filter(|(_, p)| p.by_ref).map(|(i, _)| i).collect()
    }
}

/// PHP's functions that write into an argument, and which.
/// Whether a call of PHP's function with `given` arguments writes into one of them (`preg_match`'s
/// `$m`, `preg_replace`'s `$count` when it is passed): a page cannot call it by name alone.
pub(crate) fn writes_args(lower: &str, given: usize) -> bool {
    PHP_BY_REF.iter().any(|(n, at)| *n == lower && at.iter().any(|&i| i < given))
}

const PHP_BY_REF: &[(&str, &[usize])] = &[
    ("sort", &[0]),
    ("rsort", &[0]),
    ("usort", &[0]),
    ("uasort", &[0]),
    ("uksort", &[0]),
    ("ksort", &[0]),
    ("krsort", &[0]),
    ("asort", &[0]),
    ("arsort", &[0]),
    ("natsort", &[0]),
    ("natcasesort", &[0]),
    ("shuffle", &[0]),
    ("array_push", &[0]),
    ("array_pop", &[0]),
    ("array_shift", &[0]),
    ("array_unshift", &[0]),
    ("array_splice", &[0]),
    ("array_walk", &[0]),
    ("array_multisort", &[0]),
    ("preg_match", &[2]),
    ("mb_ereg", &[2]),
    ("mb_eregi", &[2]),
    ("proc_open", &[2]),
    ("stream_socket_client", &[1, 2]),
    ("openssl_pkcs12_read", &[1]),
    ("openssl_sign", &[1]),
    ("preg_match_all", &[2]),
    ("preg_replace", &[4]),
    ("preg_replace_callback", &[4]),
    ("str_replace", &[3]),
    ("str_ireplace", &[3]),
    ("settype", &[0]),
    ("parse_str", &[1]),
    ("openssl_sign", &[1]),
    ("openssl_public_encrypt", &[1]),
    ("openssl_private_decrypt", &[1]),
    ("exec", &[1, 2]),
    ("similar_text", &[2]),
    ("end", &[]),
    ("reset", &[]),
];

const SUPERGLOBALS: &[&str] = &["_GET", "_POST", "_SERVER", "_SESSION", "_COOKIE", "_FILES", "_REQUEST", "_ENV", "GLOBALS"];

/// Names Rust keeps, and the writer's own (`ctx`, `a_`).
const TAKEN: &[&str] = &[
    "as", "break", "const", "continue", "crate", "else", "enum", "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return", "self",
    "Self", "static", "struct", "super", "trait", "true", "type", "unsafe", "use", "where", "while", "async", "await", "dyn", "abstract", "become", "box", "do", "final", "macro", "override", "priv",
    "typeof", "unsized", "virtual", "yield", "try", "union", "gen", "ctx", "a_", "f", "v", "arr", "rt", "func", "func_r", "NULL", "Value", "Array", "Key", "Ctx", "Throw", "K", "R", "Ok", "Err",
    "Some", "None", "Option", "Vec", "String",
];

/// A string literal as a value: text, or the bytes `\x`/octal escapes made when they are not UTF-8.
pub(crate) fn str_value(s: &str) -> String {
    match crate::lex::raw_bytes(s) {
        None => format!("v({})", lit(s)),
        Some(b) => match String::from_utf8(b) {
            Ok(t) => format!("v({})", lit(&t)),
            Err(e) => format!("Value::from_bytes(vec!{:?})", e.into_bytes()),
        },
    }
}

fn ident(php: &str) -> String {
    let clean: String = php.chars().map(|c| if c.is_ascii_alphanumeric() || c == '_' { c } else { '_' }).collect();
    let clean = if clean.is_empty() || clean.starts_with(|c: char| c.is_ascii_digit()) { format!("_{clean}") } else { clean };
    if clean.chars().all(|c| c == '_') {
        // `$_`: a name Rust takes as "nothing"
        format!("u{clean}")
    } else if TAKEN.contains(&clean.as_str()) || clean.starts_with("__") {
        format!("{clean}_")
    } else {
        clean
    }
}

/// A file's module name: `src/Core/Db.php` → `src_core_db`.
fn module_name(rel: &str, taken: &mut HashSet<String>) -> String {
    let base = rel.trim_end_matches(".php").to_ascii_lowercase();
    let mut m: String = base.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
    if m.starts_with(|c: char| c.is_ascii_digit()) || TAKEN.contains(&m.as_str()) || m == "mod" {
        m = format!("m_{m}");
    }
    let mut name = m.clone();
    let mut n = 2;
    while !taken.insert(name.clone()) {
        name = format!("{m}_{n}");
        n += 1;
    }
    name
}

fn short(full: &str) -> &str {
    full.rsplit('\\').next().unwrap_or(full)
}

/// PHP's own classes `rt` has (their names as PHP gives them).
const BUILTIN_CLASSES: &[&str] = &[
    "Throwable", "Stringable", "JsonSerializable", "Countable", "ArrayAccess", "IteratorAggregate", "Traversable", "Exception", "Error", "ErrorException", "RuntimeException", "LogicException",
    "InvalidArgumentException", "DomainException", "LengthException", "OutOfRangeException", "BadFunctionCallException", "BadMethodCallException", "OutOfBoundsException", "OverflowException",
    "UnderflowException", "RangeException", "UnexpectedValueException", "JsonException", "PDOException", "TypeError", "ValueError", "ArithmeticError", "DivisionByZeroError", "ArgumentCountError",
    "UnhandledMatchError", "stdClass", "ArrayObject", "Closure", "ZipArchive",
];

/// One file's names: its namespace and its `use`s.
#[derive(Clone, Default)]
struct Names {
    ns: String,
    classes: HashMap<String, String>,
    functions: HashMap<String, String>,
    consts: HashMap<String, String>,
}

impl Names {
    fn qualify(&self, name: &str) -> String {
        if self.ns.is_empty() {
            name.to_string()
        } else {
            format!("{}\\{name}", self.ns)
        }
    }

    fn learn_use(&mut self, kind: UseKind, items: &[UseItem]) {
        for it in items {
            let full = it.name.trim_start_matches('\\').to_string();
            let alias = it.alias.clone().unwrap_or_else(|| short(&full).to_string()).to_ascii_lowercase();
            match kind {
                UseKind::Class => self.classes.insert(alias, full),
                UseKind::Function => self.functions.insert(alias, full),
                UseKind::Const => self.consts.insert(alias, full),
            };
        }
    }
}

/// Reads every file's declarations, then writes each as Rust. `files`: (path in the site,
/// statements); each is written, its classes and functions, and what runs when it is included
/// (`__file`, in `FILES` by its path).
pub fn write(files: &[(String, Vec<Stmt>)], src: &HashMap<String, String>) -> CodeOut {
    write_entry(files, src, None)
}

/// [`write`], with the file the web server runs first (`public/index.php`): what its top level
/// sets is PHP's global scope, so its variables that a function takes with `global $x` are the
/// global ones there (`rt::cell`), read by those functions while the file runs. Other files' top
/// levels stay the includer's scope (a file may be included inside a function).
pub fn write_entry(files: &[(String, Vec<Stmt>)], src: &HashMap<String, String>, entry: Option<&str>) -> CodeOut {
    let mut out = CodeOut::default();
    let mut index = Index::default();
    let mut modules: HashSet<String> = HashSet::new();
    let mut plan: Vec<(String, String, &Vec<Stmt>)> = Vec::new();
    for (rel, st) in files {
        let m = module_name(rel, &mut modules);
        let mut names = Names::default();
        learn_index(st, &mut names, &m, &mut index);
        global_names(st, false, &mut index.globals);
        plan.push((rel.clone(), m, st));
    }
    for c in index.classes.values() {
        out.class_names.entry(short(&c.full).to_ascii_lowercase()).or_default().push(c.full.clone());
        for (m, meta) in &c.methods {
            for i in meta.by_ref() {
                index.by_ref_methods.entry(m.clone()).or_default().insert(i);
            }
        }
    }
    for k in out.class_names.values_mut() {
        k.sort();
    }
    for f in index.functions.keys() {
        out.function_names.entry(short(f).to_string()).or_insert_with(|| f.clone());
    }
    let counter = Cell::new(0usize);
    let mut registry = Registry::default();
    for (rel, m, st) in &plan {
        let mut fw = FileWriter { rel: rel.clone(), module: m.clone(), index: &index, names: Names::default(), counter: &counter, out: String::new(), spots: Vec::new(), missing: BTreeMap::new(), missing_at: BTreeMap::new(), missing_calls: BTreeMap::new(), src: src.get(rel).map(|s| s.lines().map(String::from).collect()).unwrap_or_default(), reg: Registry::default(), top: Vec::new(), entry: entry == Some(rel.as_str()) };
        fw.file(st);
        out.spots.append(&mut fw.spots);
        for (k, f) in std::mem::take(&mut fw.missing_at) {
            out.missing_at.entry(k).or_insert(f);
        }
        for (k, mut v) in std::mem::take(&mut fw.missing_calls) {
            out.missing_calls.entry(k).or_default().append(&mut v);
        }
        for (k, n) in std::mem::take(&mut fw.missing) {
            *out.missing.entry(k).or_default() += n;
        }
        out.classes += fw.reg.classes.len();
        out.functions += fw.reg.functions.len();
        out.methods += fw.reg.methods;
        registry.classes.extend(fw.reg.classes.iter().map(|c| format!("{m}::{c}")));
        registry.functions.extend(fw.reg.functions.iter().map(|(n, r)| (n.clone(), format!("{m}::{r}"))));
        registry.consts.extend(fw.reg.consts.iter().map(|(n, r)| (n.clone(), format!("{m}::{r}"))));
        let head = format!(
            "//! {rel}, written as Rust by phs convert (Phai Studio's docs/phs_blueprint.md พ4 ก4): change the PHP and\n//! convert again, or take it as yours.\n#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, unused_assignments, unused_labels, unused_parens, unused_braces, unreachable_code, unused_imports, unused_comparisons, clippy::all)]\nuse phs::php::prelude::*;\nuse phs::php::rt::{{AttrInfo, ClassInfo, MethodInfo, ParamInfo, ABSTRACT, PRIVATE, PROTECTED, STATIC}};\n#[allow(unused_imports)]\nuse super::*;\n\n"
        );
        out.files.push((format!("code/{m}.rs"), head + &fw.out));
    }
    let mut modrs = String::from(
        "//! The site's code, written as Rust by phs convert from its PHP (Phai Studio's docs/phs_blueprint.md พ4 ก4):\n//! its classes, functions and constants, given to phs::php::rt once (`ready`).\n#![allow(non_snake_case, unused_imports, clippy::all)]\nuse phs::php::prelude::*;\nuse phs::php::rt::{ClassInfo, Method};\n\n",
    );
    for (_, m, _) in &plan {
        modrs.push_str(&format!("pub mod {m};\n"));
    }
    modrs.push_str("\n/// The site's classes.\npub static CLASSES: &[ClassInfo] = &[\n");
    for c in &registry.classes {
        modrs.push_str(&format!("    {c},\n"));
    }
    modrs.push_str("];\n\n/// The site's functions, by their names (lowercase).\npub static FUNCTIONS: &[(&str, Method)] = &[\n");
    for (n, r) in &registry.functions {
        modrs.push_str(&format!("    ({}, {r}),\n", lit(&n.to_ascii_lowercase())));
    }
    modrs.push_str("];\n\n/// The site's constants (`const X = ...` outside a class).\npub static CONSTS: &[(&str, fn() -> R)] = &[\n");
    for (n, r) in &registry.consts {
        modrs.push_str(&format!("    ({}, {r}),\n", lit(n)));
    }
    modrs.push_str("];\n\n/// The site's PHP files by their paths, each what runs when it is included (`require`).\npub static FILES: &[(&str, Method)] = &[\n");
    for (rel, m, _) in &plan {
        modrs.push_str(&format!("    ({}, {m}::__file),\n", lit(rel)));
    }
    modrs.push_str("];\n\n/// Gives the site's classes, functions, constants and files to phs::php (the first call; each later one is nothing).\npub fn ready() {\n    rt::register(CLASSES, FUNCTIONS, CONSTS);\n    phs::php::include::register_files(FILES);\n}\n");
    out.files.push(("code/mod.rs".into(), modrs));
    out
}

/// The names `global $x` gives in the functions and methods of `st` (`inside`: `st` is a
/// function's body), at any depth of blocks.
fn global_names(st: &[Stmt], inside: bool, out: &mut BTreeSet<String>) {
    for s in st {
        match &s.s {
            S::Global(names) if inside => out.extend(names.iter().cloned()),
            S::Function(f) => global_names(f.body.as_deref().unwrap_or_default(), true, out),
            S::Class(c) => {
                for m in &c.members {
                    if let Member::Method { func, .. } = m {
                        global_names(func.body.as_deref().unwrap_or_default(), true, out);
                    }
                }
            }
            S::Namespace { body: Some(b), .. } | S::Block(b) => global_names(b, inside, out),
            S::If { then, elifs, els, .. } => {
                global_names(then, inside, out);
                for (_, b) in elifs {
                    global_names(b, inside, out);
                }
                if let Some(b) = els {
                    global_names(b, inside, out);
                }
            }
            S::While { body, .. } | S::DoWhile { body, .. } | S::For { body, .. } | S::Foreach { body, .. } => global_names(body, inside, out),
            S::Switch { cases, .. } => {
                for c in cases {
                    global_names(&c.body, inside, out);
                }
            }
            S::Try { body, catches, finally } => {
                global_names(body, inside, out);
                for c in catches {
                    global_names(&c.body, inside, out);
                }
                if let Some(f) = finally {
                    global_names(f, inside, out);
                }
            }
            _ => {}
        }
    }
}

/// Whether a file declares a function or a class (one that only runs, as a front controller or
/// a config, is ก4.3's).
fn declares(st: &[Stmt]) -> bool {
    st.iter().any(|s| match &s.s {
        S::Function(_) | S::Class(_) => true,
        S::Namespace { body: Some(b), .. } | S::Block(b) => declares(b),
        S::If { then, elifs, els, .. } => declares(then) || elifs.iter().any(|(_, b)| declares(b)) || els.as_ref().is_some_and(|b| declares(b)),
        _ => false,
    })
}

fn learn_index(st: &[Stmt], names: &mut Names, module: &str, index: &mut Index) {
    for s in st {
        match &s.s {
            S::Namespace { name, body } => {
                names.ns = name.clone().unwrap_or_default().trim_start_matches('\\').to_string();
                names.classes.clear();
                names.functions.clear();
                names.consts.clear();
                if let Some(b) = body {
                    learn_index(b, names, module, index);
                }
            }
            S::Use { kind, items } => names.learn_use(*kind, items),
            S::Function(f) => {
                let full = names.qualify(&f.name);
                index.functions.insert(full.to_ascii_lowercase(), FnMeta { rust: format!("{module}::fn_{}", ident(&f.name)), params: f.params.clone() });
            }
            S::Class(c) if !c.name.is_empty() => {
                let full = names.qualify(&c.name);
                let parent = c.extends.first().map(|p| resolve_class_in(names, p, None));
                let mut methods = HashMap::new();
                for m in &c.members {
                    if let Member::Method { func, .. } = m {
                        methods.insert(func.name.to_ascii_lowercase(), FnMeta { rust: String::new(), params: func.params.clone() });
                    }
                }
                index.classes.insert(full.to_ascii_lowercase(), ClassMeta { full, parent, methods });
            }
            S::Const(items) => {
                for (n, _) in items {
                    index.consts.insert(names.qualify(n));
                }
            }
            S::If { then, elifs, els, .. } => {
                learn_index(then, names, module, index);
                for (_, b) in elifs {
                    learn_index(b, names, module, index);
                }
                if let Some(b) = els {
                    learn_index(b, names, module, index);
                }
            }
            S::Block(b) => learn_index(b, names, module, index),
            _ => {}
        }
    }
}

/// A class name as written → its full name (without the first `\`), by the file's names.
fn resolve_class_in(names: &Names, name: &str, index: Option<&Index>) -> String {
    if let Some(abs) = name.strip_prefix('\\') {
        return abs.to_string();
    }
    let (first, rest) = match name.split_once('\\') {
        Some((a, b)) => (a, Some(b)),
        None => (name, None),
    };
    if let Some(full) = names.classes.get(&first.to_ascii_lowercase()) {
        return match rest {
            Some(r) => format!("{full}\\{r}"),
            None => full.clone(),
        };
    }
    let q = names.qualify(name);
    // a name of PHP's own written without `\` in a namespace: PHP's (the code ran, so it is meant)
    if let Some(ix) = index {
        if !ix.classes.contains_key(&q.to_ascii_lowercase()) && rest.is_none() {
            if let Some(b) = BUILTIN_CLASSES.iter().find(|b| b.eq_ignore_ascii_case(name)) {
                return b.to_string();
            }
        }
    }
    q
}

#[derive(Default)]
struct Registry {
    /// `C_Name` consts of ClassInfo.
    classes: Vec<String>,
    /// (PHP full name, Rust name).
    functions: Vec<(String, String)>,
    consts: Vec<(String, String)>,
    methods: usize,
}

struct FileWriter<'a> {
    rel: String,
    module: String,
    index: &'a Index,
    names: Names,
    counter: &'a Cell<usize>,
    out: String,
    spots: Vec<Spot>,
    missing: BTreeMap<String, usize>,
    missing_at: BTreeMap<String, FirstCall>,
    missing_calls: BTreeMap<String, Vec<Spot>>,
    src: Vec<String>,
    reg: Registry,
    /// Statements outside functions and classes, with the names where they are: they run when
    /// the file is included (`__file`, ก4.3).
    top: Vec<(Stmt, Names)>,
    /// The file the web server runs first: its top level is PHP's global scope.
    entry: bool,
}

/// The class a method is written in.
#[derive(Clone)]
struct ClassCx {
    full: String,
    parent: Option<String>,
}

impl<'a> FileWriter<'a> {
    fn file(&mut self, st: &[Stmt]) {
        self.stmts_top(st);
        // what runs when the file is included: `__file(ctx, [scope])`, the includer's variables in
        // and out (phs::php::include), 1 when it returns nothing, as PHP
        let top = std::mem::take(&mut self.top);
        let names = self.names.clone();
        if let Some((s, n)) = top.iter().find(|(_, n)| top.first().is_some_and(|(_, f)| f.ns != n.ns)) {
            let line = s.line;
            let _ = n;
            self.spot(line, "คำสั่งนอก class อยู่ในหลาย namespace ของไฟล์เดียว: ใช้ชื่อของ namespace แรก / statements in more than one namespace: the first one's names are used".into());
        }
        // the names as they stand after the first namespace's last statement: a `use` below its
        // first statement (after a `declare`, or text before `<?php`) is in force for all of it
        if let Some((_, n)) = top.iter().take_while(|(_, n)| top.first().is_some_and(|(_, f)| f.ns == n.ns)).last() {
            self.names = n.clone();
        }
        let line = top.first().map_or(1, |(s, _)| s.line);
        let f = Func { name: String::new(), params: Vec::new(), ret: None, by_ref: false, body: Some(top.into_iter().map(|(s, _)| s).collect()), attrs: Vec::new(), line };
        let mut fx = Fx::new(self, None, format!("{}::(file)", self.rel));
        fx.file_scope = true;
        if fx.fw.entry {
            for n in &fx.fw.index.globals {
                fx.cells.insert(n.clone(), lit(n));
            }
        }
        let body = fx.function_body(&f);
        self.out.push_str(&format!("/// {} itself: what runs when it is included (`require`, `include`).\npub fn __file(ctx: &Ctx, a_: &mut [Value]) -> R {{\n{body}}}\n\n", self.rel));
        self.names = names;
    }

    /// A type as Reflection gives it: each class in it by its full name (`?Request` is
    /// `?Phai\\Core\\Http\\Request`), PHP's own types as written.
    fn type_full(&self, ty: &str) -> String {
        const OWN: &[&str] = &["int", "float", "string", "bool", "array", "mixed", "callable", "iterable", "object", "void", "null", "false", "true", "never", "self", "static", "parent"];
        let one = |t: &str| -> String {
            let (q, t) = match t.strip_prefix('?') {
                Some(t) => ("?", t),
                None => ("", t),
            };
            if OWN.contains(&t.to_ascii_lowercase().as_str()) {
                format!("{q}{}", t.to_ascii_lowercase())
            } else {
                format!("{q}{}", resolve_class_in(&self.names, t, Some(self.index)))
            }
        };
        ty.split('|').map(|t| t.split('&').map(|t| one(t.trim().trim_matches(['(', ')']))).collect::<Vec<_>>().join("&")).collect::<Vec<_>>().join("|")
    }

    /// `&[AttrInfo {..}]`: each attribute's class by its full name, its arguments made when asked.
    fn attrs_info(&mut self, attrs: &[Attr], cx: &ClassCx, key: &str, line: u32) -> String {
        if attrs.is_empty() {
            return "&[]".into();
        }
        let mut out = Vec::new();
        for a in attrs {
            let name = resolve_class_in(&self.names, &a.name, Some(self.index));
            let mut fx = Fx::new(self, Some(cx.clone()), format!("{key}#[{}]", a.name));
            fx.line = line;
            let parts: Vec<String> = a
                .args
                .iter()
                .map(|arg| {
                    let x = fx.expr(&arg.value);
                    match &arg.name {
                        Some(n) => format!("(Some(v({})), {x})", lit(n)),
                        None => format!("(None, {x})"),
                    }
                })
                .collect();
            out.push(format!("AttrInfo {{ name: {}, args: || -> R {{ let ctx = &Ctx {{ this: NULL, class: {} }}; Ok(arr([{}])) }} }}", lit(&name), lit(&cx.full), parts.join(", ")));
        }
        format!("&[{}]", out.join(", "))
    }

    /// `&[ParamInfo {..}]`: names, types, defaults (made when asked), attributes.
    fn params_info(&mut self, params: &[Param], cx: &ClassCx, key: &str, line: u32) -> String {
        if params.is_empty() {
            return "&[]".into();
        }
        let mut out = Vec::new();
        for p in params {
            let ty = p.ty.as_deref().map(|t| self.type_full(t)).unwrap_or_default();
            let default = match &p.default {
                Some(d) => {
                    let mut fx = Fx::new(self, Some(cx.clone()), format!("{key} ${}", p.name));
                    fx.line = line;
                    let x = fx.expr(d);
                    format!("Some(|| -> R {{ let ctx = &Ctx {{ this: NULL, class: {} }}; Ok({x}) }})", lit(&cx.full))
                }
                None => "None".into(),
            };
            let attrs = self.attrs_info(&p.attrs, cx, &format!("{key} ${}", p.name), line);
            out.push(format!("ParamInfo {{ name: {}, ty: {}, default: {default}, by_ref: {}, variadic: {}, attrs: {attrs} }}", lit(&p.name), lit(&ty), p.by_ref, p.variadic));
        }
        format!("&[{}]", out.join(", "))
    }

    fn spot(&mut self, line: u32, what: String) {
        // a remark where the Rust for it is written, so one sees it in the file too (the owner,
        // 2026-12-14: "ทำ remark ในไฟล์เลย"): a block comment, safe between any two pieces of
        // Rust; `/*` and `*/` taken out of it, as Rust's block comments nest
        let code = self.src.get((line as usize).wrapping_sub(1)).map(|l| l.trim()).unwrap_or("");
        let code: String = code.chars().take(160).collect();
        let clean = |t: &str| t.replace("*/", "* /").replace("/*", "/ *");
        self.out.push_str(&format!(" /* ⚠ phs convert: {}:{line}: {}{} */ ", self.rel, clean(&what), if code.is_empty() { String::new() } else { format!(" · {}", clean(&code)) }));
        self.spots.push(Spot { file: self.rel.clone(), line, what, code });
    }

    fn stmts_top(&mut self, st: &[Stmt]) {
        for s in st {
            match &s.s {
                S::Namespace { name, body } => {
                    self.names = Names { ns: name.clone().unwrap_or_default().trim_start_matches('\\').to_string(), ..Names::default() };
                    if let Some(b) = body {
                        self.stmts_top(b);
                    }
                }
                S::Use { kind, items } => self.names.learn_use(*kind, items),
                S::Declare(_) | S::Nop | S::Halt => {}
                // text outside <?php ?> is printed when the file is included, spaces too, as PHP
                S::Function(f) => self.function(f),
                S::Class(c) => self.class(c, s.line),
                S::Const(items) => {
                    for (n, e) in items {
                        let full = self.names.qualify(n);
                        let rust = format!("const_{}", ident(n));
                        let key = format!("{}::{n}", self.rel);
                        let mut fx = Fx::new(self, None, key);
                        fx.line = s.line;
                        let body = fx.expr(e);
                        self.out.push_str(&format!("pub fn {rust}() -> R {{\n    let ctx = &Ctx::NONE;\n    Ok({body})\n}}\n\n"));
                        self.reg.consts.push((full, rust));
                    }
                }
                // `if (!function_exists('e')) { function e() ... }`: the functions in it are the site's
                S::If { then, elifs, els, .. } if declares(std::slice::from_ref(s)) => {
                    self.stmts_top(then);
                    for (_, b) in elifs {
                        self.stmts_top(b);
                    }
                    if let Some(b) = els {
                        self.stmts_top(b);
                    }
                }
                S::Block(b) => self.stmts_top(b),
                _ => self.top.push((s.clone(), self.names.clone())),
            }
        }
    }

    fn function(&mut self, f: &Func) {
        let full = self.names.qualify(&f.name);
        let rust = format!("fn_{}", ident(&f.name));
        let key = format!("{}::{}", self.rel, f.name);
        let mut fx = Fx::new(self, None, key);
        fx.fn_name = f.name.clone();
        let body = fx.function_body(f);
        self.out.push_str(&format!("/// `{}()` ({}:{})\npub fn {rust}(ctx: &Ctx, a_: &mut [Value]) -> R {{\n{body}}}\n\n", f.name, self.rel, f.line));
        self.reg.functions.push((full, rust));
    }

    fn class(&mut self, c: &Class, line: u32) {
        if c.name.is_empty() {
            self.spot(line, "class ไม่มีชื่อ / an anonymous class".into());
            return;
        }
        if matches!(c.kind, ClassKind::Trait | ClassKind::Enum) {
            self.spot(line, format!("{:?} {}: ยังไม่ได้แปลง / not written yet", c.kind, c.name));
            return;
        }
        let full = self.names.qualify(&c.name);
        let parent = c.extends.first().map(|p| resolve_class_in(&self.names, p, Some(self.index)));
        let interface = c.kind == ClassKind::Interface;
        // an interface's `extends` are its interfaces
        let (parent, interfaces): (Option<String>, Vec<String>) = if interface {
            (None, c.extends.iter().map(|p| resolve_class_in(&self.names, p, Some(self.index))).collect())
        } else {
            (parent, c.implements.iter().map(|p| resolve_class_in(&self.names, p, Some(self.index))).collect())
        };
        let cx = ClassCx { full: full.clone(), parent: parent.clone() };
        let cn = ident(&c.name);
        let mut methods = Vec::new();
        let mut consts = Vec::new();
        let mut props = Vec::new();
        let mut statics = Vec::new();
        // private and protected properties, promoted ones too (json_encode leaves them out)
        let mut hidden: Vec<String> = Vec::new();
        let not_public = |mods: &[String]| mods.iter().any(|m| m.eq_ignore_ascii_case("private") || m.eq_ignore_ascii_case("protected"));
        for m in &c.members {
            match m {
                Member::Method { mods, func } => {
                    if func.name.eq_ignore_ascii_case("__construct") {
                        hidden.extend(func.params.iter().filter(|p| not_public(&p.promote)).map(|p| lit(&p.name)));
                    }
                    let Some(_) = &func.body else { continue };
                    let rust = format!("{cn}__{}", ident(&func.name));
                    let key = format!("{}::{}::{}", self.rel, c.name, func.name);
                    let mut fx = Fx::new(self, Some(cx.clone()), key);
                    fx.fn_name = func.name.clone();
                    let body = fx.function_body(func);
                    self.out.push_str(&format!("/// `{}::{}()` ({}:{})\npub fn {rust}(ctx: &Ctx, a_: &mut [Value]) -> R {{\n{body}}}\n\n", c.name, func.name, self.rel, func.line));
                    let mut flags = Vec::new();
                    for (m, f) in [("static", "STATIC"), ("abstract", "ABSTRACT"), ("private", "PRIVATE"), ("protected", "PROTECTED")] {
                        if mods.iter().any(|x| x.eq_ignore_ascii_case(m)) {
                            flags.push(f);
                        }
                    }
                    let flags = if flags.is_empty() { "0".to_string() } else { flags.join(" | ") };
                    let by_ref: Vec<String> = func.params.iter().enumerate().filter(|(_, p)| p.by_ref).map(|(i, _)| i.to_string()).collect();
                    let key = format!("{}::{}::{}()", self.rel, c.name, func.name);
                    let params = self.params_info(&func.params, &cx, &key, func.line);
                    let attrs = self.attrs_info(&func.attrs, &cx, &key, func.line);
                    methods.push(format!(
                        "        MethodInfo {{ lower: {}, name: {}, code: {rust}, flags: {flags}, by_ref: &[{}], params: {params}, attrs: {attrs} }},\n",
                        lit(&func.name.to_ascii_lowercase()),
                        lit(&func.name),
                        by_ref.join(", ")
                    ));
                    self.reg.methods += 1;
                }
                Member::Const { items, line, .. } => {
                    for (n, e) in items {
                        let mut fx = Fx::new(self, Some(cx.clone()), format!("{full}::{n}"));
                        fx.line = *line;
                        let v = fx.expr(e);
                        consts.push(format!("        {} => Some((|| -> R {{ Ok({v}) }})()),\n", lit(n)));
                    }
                }
                Member::Prop { mods, items, line, ty } => {
                    let is_static = mods.iter().any(|m| m.eq_ignore_ascii_case("static"));
                    if !is_static && not_public(mods) {
                        hidden.extend(items.iter().map(|(n, _)| lit(n)));
                    }
                    for (n, e) in items {
                        let mut fx = Fx::new(self, Some(cx.clone()), format!("{full}::${n}"));
                        fx.line = *line;
                        let v = match e {
                            Some(e) => Some(fx.expr(e)),
                            // a typed property without a value is not there until set; an untyped one is null
                            None if ty.is_some() => None,
                            None => Some("NULL".to_string()),
                        };
                        if is_static {
                            statics.push(format!("        {} => Some((|| -> R {{ Ok({}) }})()),\n", lit(n), v.unwrap_or_else(|| "NULL".into())));
                        } else if let Some(v) = v {
                            props.push(format!("    rt::set_prop(o, {}, {v})?;\n", lit(n)));
                        }
                    }
                }
                Member::TraitUse { line, .. } => self.spot(*line, format!("trait ใน {}: ยังไม่ได้แปลง / a trait: not written yet", c.name)),
                Member::Case { line, .. } => self.spot(*line, format!("enum case ใน {}: ยังไม่ได้แปลง / not written yet", c.name)),
            }
        }
        let consts_fn = format!("__consts_{cn}");
        self.out.push_str(&format!("fn {consts_fn}(n: &str) -> Option<R> {{\n    let ctx = &Ctx::NONE;\n    match n {{\n{}        _ => None,\n    }}\n}}\n\n", consts.concat()));
        let props_fn = format!("__props_{cn}");
        self.out.push_str(&format!("fn {props_fn}(o: &Value) -> R {{\n    let ctx = &Ctx::NONE;\n{}    Ok(NULL)\n}}\n\n", props.concat()));
        let statics_fn = format!("__statics_{cn}");
        self.out.push_str(&format!("fn {statics_fn}(n: &str) -> Option<R> {{\n    let ctx = &Ctx::NONE;\n    match n {{\n{}        _ => None,\n    }}\n}}\n\n", statics.concat()));
        let ifaces: Vec<String> = interfaces.iter().map(|i| lit(i)).collect();
        let class_attrs = self.attrs_info(&c.attrs, &cx, &format!("{}::{}", self.rel, c.name), line);
        self.out.push_str(&format!(
            "/// `{}` ({}:{line})\npub const C_{cn}: ClassInfo = ClassInfo {{\n    name: {},\n    parent: {},\n    interfaces: &[{}],\n    interface: {interface},\n    methods: &[\n{}    ],\n    consts: {consts_fn},\n    props: {props_fn},\n    statics: {statics_fn},\n    attrs: {class_attrs},\n    hidden: &[{}],\n}};\n\n",
            full,
            self.rel,
            lit(&full),
            parent.as_ref().map_or("None".to_string(), |p| format!("Some({})", lit(p))),
            ifaces.join(", "),
            methods.concat(),
            hidden.join(", ")
        ));
        self.reg.classes.push(format!("C_{cn}"));
    }
}

/// A loop or a switch: how `break` and `continue` leave it.
#[derive(Clone)]
struct LoopCx {
    brk: String,
    cont: String,
}

/// A try's block: where an exception goes.
#[derive(Clone)]
struct TryCx {
    label: String,
    var: String,
    /// A try with a `finally`: where a `return` inside keeps its value while the finally runs.
    ret: Option<String>,
}

/// A place written to: what is done first, how it is read, how a value is written into it
/// (`\u{1}` is the value).
struct Lv {
    setup: String,
    read: String,
    write: String,
}

/// One function (or method, or closure) being written.
struct Fx<'w, 'a> {
    fw: &'w mut FileWriter<'a>,
    class: Option<ClassCx>,
    /// Its variables (PHP names).
    locals: BTreeSet<String>,
    /// Variables that are cells (`global $x`, `static $x`): PHP name → the cell's key.
    cells: HashMap<String, String>,
    loops: Vec<LoopCx>,
    tries: Vec<TryCx>,
    key: String,
    fn_name: String,
    line: u32,
    /// Whether a `finally` is around (a `return` in it is a place to look at).
    in_finally_try: usize,
    /// Variables a closure here takes by reference (`use (&$x)`): each a box ([`rt::bx`]) the
    /// function and its closures share, read and written as a cell.
    boxes: BTreeSet<String>,
    /// `$h = &$a[$k]`: from here, `$h` is that place (`$a[key]`, the key worked out once, kept in a
    /// variable of its own), until `unset($h)` or another `=&`.
    aliases: HashMap<String, Expr>,
    /// Declarations the body needs at its top (an alias's key).
    extra_head: String,
    /// A file's own statements (`__file`): its variables are the includer's (`a_[0]`).
    file_scope: bool,
}

impl<'w, 'a> Fx<'w, 'a> {
    fn new(fw: &'w mut FileWriter<'a>, class: Option<ClassCx>, key: String) -> Self {
        Fx { fw, class, locals: BTreeSet::new(), cells: HashMap::new(), loops: Vec::new(), tries: Vec::new(), key, fn_name: String::new(), line: 0, in_finally_try: 0, file_scope: false, boxes: BTreeSet::new(), aliases: HashMap::new(), extra_head: String::new() }
    }

    fn tmp(&self, what: &str) -> String {
        let n = self.fw.counter.get() + 1;
        self.fw.counter.set(n);
        format!("__{what}{n}")
    }

    /// What cannot be written: an exception naming it, and the place in the report.
    fn todo(&mut self, what: &str) -> String {
        let code = self.fw.src.get(self.line.saturating_sub(1) as usize).map(|l| l.trim().to_string()).unwrap_or_default();
        self.fw.spot(self.line, format!("{what}: `{code}`"));
        self.q(&format!("Err::<Value, Throw>(rt::error(\"Error\", {}))", lit(&format!("phs convert: ยังไม่ได้แปลง / not converted: {what} ({}:{})", self.fw.rel, self.line))))
    }

    /// `x?`, or inside a try: the exception kept and the try's block left.
    fn q(&self, x: &str) -> String {
        match self.tries.last() {
            None => format!("{x}?"),
            Some(t) => format!("match {x} {{ Ok(v) => v, Err(e) => {{ {} = Some(e); break {}; }} }}", t.var, t.label),
        }
    }

    /// An expression rooted at an alias (`$h`, `$h['x'][...]`) as the place it names.
    fn unalias(&self, e: &Expr) -> Option<Expr> {
        if self.aliases.is_empty() {
            return None;
        }
        match e {
            Expr::Var(n) => self.aliases.get(n).cloned(),
            Expr::Index { base, index } => self.unalias(base).map(|b| Expr::Index { base: Box::new(b), index: index.clone() }),
            Expr::Prop { base, name, nullsafe } => self.unalias(base).map(|b| Expr::Prop { base: Box::new(b), name: name.clone(), nullsafe: *nullsafe }),
            _ => None,
        }
    }

    /// `return x`: out of the function, or, inside a try that has a finally, kept and the try left
    /// (the finally runs, then it returns).
    fn ret_code(&self, x: &str) -> String {
        match self.tries.iter().rev().find(|t| t.ret.is_some()) {
            Some(t) => format!("{{ {} = Some({x}); break {}; }}", t.ret.as_deref().unwrap_or_default(), t.label),
            None => format!("return Ok({x});"),
        }
    }

    /// An exception sent on (in a statement).
    fn rethrow(&self, e: &str) -> String {
        match self.tries.last() {
            None => format!("return Err({e});"),
            Some(t) => format!("{{ {} = Some({e}); break {}; }}", t.var, t.label),
        }
    }

    // ---- a function's body ---------------------------------------------------------------

    fn function_body(&mut self, f: &Func) -> String {
        let body = f.body.clone().unwrap_or_default();
        self.line = f.line;
        let params: Vec<String> = f.params.iter().map(|p| p.name.clone()).collect();
        self.find_cells(&body);
        self.find_boxes(&body);
        let mut vars = BTreeSet::new();
        vars_in_stmts(&body, &mut vars);
        let mut head = String::new();
        head.push_str(&self.params(&f.params));
        let mut own = Vec::new();
        for v in self.boxes.clone() {
            let id = ident(&v);
            if params.contains(&v) {
                head.push_str(&format!("    let mut {id}: Value = rt::bx({id}.clone());\n"));
            } else if self.file_scope {
                head.push_str(&format!("    let mut {id}: Value = rt::bx(a_.first().map(|s| s.at({})).unwrap_or_default());\n", lit(&v)));
                own.push(v.clone());
            } else {
                head.push_str(&format!("    let mut {id}: Value = rt::bx(NULL);\n"));
            }
        }
        for v in &vars {
            if !params.contains(v) && v != "this" && !SUPERGLOBALS.contains(&v.as_str()) && !self.cells.contains_key(v) {
                if self.file_scope {
                    head.push_str(&format!("    let mut {}: Value = a_.first().map(|s| s.at({})).unwrap_or_default();\n", ident(v), lit(v)));
                } else {
                    head.push_str(&format!("    let mut {}: Value = NULL;\n", ident(v)));
                }
                own.push(v.clone());
            }
        }
        self.locals = vars.into_iter().chain(params).collect();
        let mut b = String::new();
        self.stmts(&body, &mut b);
        head.push_str(&std::mem::take(&mut self.extra_head));
        if b.contains("__extra") {
            // what extract() gave that is not one of the function's own variables (for include)
            head.push_str("    let mut __extra: Array = Array::new();\n");
        }
        if self.file_scope {
            // the file's variables go back to the includer, however it ends
            let back: String = own.iter().map(|v| format!("        __s.set(Key::of_str({}), {});\n", lit(v), self.read_var(v))).collect();
            return format!("{head}    let __r = (|| -> R {{\n{b}    Ok(Value::Int(1))\n    }})();\n    if let Some(Value::Array(_)) = a_.first() {{\n        let mut __s = a_[0].as_array().cloned().unwrap_or_default();\n{back}        a_[0] = Value::from(__s);\n    }}\n    __r\n");
        }
        let by_ref: Vec<(usize, String)> = f.params.iter().enumerate().filter(|(_, p)| p.by_ref).map(|(i, p)| (i, ident(&p.name))).collect();
        if by_ref.is_empty() {
            format!("{head}{b}    Ok(NULL)\n")
        } else {
            // a parameter by reference: given back to the caller's place, however the body ends
            let back: String = by_ref.iter().map(|(i, n)| format!("    if let Some(__p) = a_.get_mut({i}) {{ *__p = {}; }}\n", if self.boxes.iter().any(|b| ident(b) == *n) { format!("rt::cell(&{n})") } else { n.clone() })).collect();
            format!("{head}    let __r = (|| -> R {{\n{b}    Ok(NULL)\n    }})();\n{back}    __r\n")
        }
    }

    fn params(&mut self, ps: &[Param]) -> String {
        let mut out = String::new();
        for (i, p) in ps.iter().enumerate() {
            let n = ident(&p.name);
            if p.variadic {
                out.push_str(&format!("    let mut {n}: Value = Value::from(Array::from_values(a_.get({i}..).map(|s| s.to_vec()).unwrap_or_default()));\n"));
                continue;
            }
            let default = match &p.default {
                Some(d) => self.expr(d),
                None => "NULL".to_string(),
            };
            out.push_str(&format!("    let mut {n}: Value = match a_.get({i}) {{ Some(x) => x.clone(), None => {default} }};\n"));
            if !p.promote.is_empty() {
                out.push_str(&format!("    {};\n", self.q(&format!("rt::set_prop(&ctx.this, {}, {n}.clone())", lit(&p.name)))));
            }
        }
        out
    }

    /// Variables a closure here takes by reference: boxes, read and written as cells (a
    /// `global`/`static` one is a cell already, shared as it is).
    fn find_boxes(&mut self, st: &[Stmt]) {
        for n in by_ref_uses(st) {
            if n != "this" && !SUPERGLOBALS.contains(&n.as_str()) && !self.cells.contains_key(&n) {
                self.cells.insert(n.clone(), format!("&{}", ident(&n)));
                self.boxes.insert(n);
            }
        }
    }

    /// `global $x`, `static $x`: their names become cells.
    fn find_cells(&mut self, st: &[Stmt]) {
        for s in st {
            match &s.s {
                S::Global(names) => {
                    for n in names {
                        self.cells.insert(n.clone(), lit(n));
                    }
                }
                S::StaticVar(items) => {
                    for (n, _) in items {
                        self.cells.insert(n.clone(), lit(&format!("{}::${n}", self.key)));
                    }
                }
                S::If { then, elifs, els, .. } => {
                    self.find_cells(then);
                    for (_, b) in elifs {
                        self.find_cells(b);
                    }
                    if let Some(b) = els {
                        self.find_cells(b);
                    }
                }
                S::While { body, .. } | S::DoWhile { body, .. } | S::For { body, .. } | S::Foreach { body, .. } | S::Block(body) => self.find_cells(body),
                S::Switch { cases, .. } => {
                    for c in cases {
                        self.find_cells(&c.body);
                    }
                }
                S::Try { body, catches, finally } => {
                    self.find_cells(body);
                    for c in catches {
                        self.find_cells(&c.body);
                    }
                    if let Some(f) = finally {
                        self.find_cells(f);
                    }
                }
                _ => {}
            }
        }
    }

    // ---- statements ----------------------------------------------------------------------

    fn stmts(&mut self, st: &[Stmt], out: &mut String) {
        for s in st {
            self.stmt(s, out);
        }
    }

    fn block(&mut self, st: &[Stmt]) -> String {
        // an alias (`$h = &$a[$k]`) made in a block is that block's: past it the name is the
        // variable again (a branch not taken never made it)
        let aliases = self.aliases.clone();
        let mut o = String::new();
        self.stmts(st, &mut o);
        self.aliases = aliases;
        o
    }

    fn stmt(&mut self, s: &Stmt, out: &mut String) {
        self.line = s.line;
        match &s.s {
            S::Html(h) => out.push_str(&format!("    rt::echo(&v({}));\n", lit(h))),
            S::Echo(es) => {
                for e in es {
                    let x = self.expr(e);
                    out.push_str(&format!("    rt::echo(&{x});\n"));
                }
            }
            S::Expr(e) => {
                let x = self.expr_stmt(e);
                out.push_str(&x);
            }
            S::If { cond, then, elifs, els } => {
                let c = self.expr(cond);
                let t = self.block(then);
                out.push_str(&format!("    if ({c}).truthy() {{\n{t}    }}"));
                for (c, b) in elifs {
                    self.line = s.line;
                    let c = self.expr(c);
                    let b = self.block(b);
                    out.push_str(&format!(" else if ({c}).truthy() {{\n{b}    }}"));
                }
                if let Some(b) = els {
                    let b = self.block(b);
                    out.push_str(&format!(" else {{\n{b}    }}"));
                }
                out.push('\n');
            }
            S::While { cond, body } => {
                let l = self.tmp("l");
                let c = self.expr(cond);
                self.loops.push(LoopCx { brk: format!("break '{l};"), cont: format!("continue '{l};") });
                let b = self.block(body);
                self.loops.pop();
                out.push_str(&format!("    '{l}: while ({c}).truthy() {{\n{b}    }}\n"));
            }
            S::DoWhile { body, cond } => {
                let l = self.tmp("l");
                let cl = self.tmp("c");
                self.loops.push(LoopCx { brk: format!("break '{l};"), cont: format!("break '{cl};") });
                let b = self.block(body);
                self.loops.pop();
                self.line = s.line;
                let c = self.expr(cond);
                out.push_str(&format!("    '{l}: loop {{\n    '{cl}: {{\n{b}    }}\n    if !({c}).truthy() {{ break '{l}; }}\n    }}\n"));
            }
            S::For { init, cond, step, body } => {
                let l = self.tmp("l");
                let cl = self.tmp("c");
                for e in init {
                    let x = self.expr_stmt(e);
                    out.push_str(&x);
                }
                let mut test = String::new();
                for (i, c) in cond.iter().enumerate() {
                    let x = self.expr(c);
                    if i + 1 == cond.len() {
                        test = format!("    if !({x}).truthy() {{ break '{l}; }}\n");
                    } else {
                        test.push_str(&format!("    let _ = {x};\n"));
                    }
                }
                let mut st = String::new();
                for e in step {
                    st.push_str(&self.expr_stmt(e));
                }
                self.loops.push(LoopCx { brk: format!("break '{l};"), cont: format!("break '{cl};") });
                let b = self.block(body);
                self.loops.pop();
                out.push_str(&format!("    '{l}: loop {{\n{test}    '{cl}: {{\n{b}    }}\n{st}    }}\n"));
            }
            S::Foreach { subject, key, value, by_ref, body } => self.foreach(subject, key.as_ref(), value, *by_ref, body, out),
            S::Switch { subject, cases } => {
                let l = self.tmp("s");
                let sv = self.tmp("sv");
                let iv = self.tmp("i");
                let x = self.expr(subject);
                let mut pick = String::new();
                let mut first = true;
                for (i, c) in cases.iter().enumerate() {
                    let Some(t) = &c.test else { continue };
                    let t = self.expr(t);
                    pick.push_str(&format!("{}if ({sv}).eq(&({t})) {{ {iv} = {i}; }}", if first { "    " } else { " else " }));
                    first = false;
                }
                let default = cases.iter().position(|c| c.test.is_none()).unwrap_or(cases.len());
                if first {
                    pick = format!("    {iv} = {default};\n");
                } else {
                    pick.push_str(&format!(" else {{ {iv} = {default}; }}\n"));
                }
                self.loops.push(LoopCx { brk: format!("break '{l};"), cont: format!("break '{l};") });
                let mut bodies = String::new();
                for (i, c) in cases.iter().enumerate() {
                    let b = self.block(&c.body);
                    if !b.is_empty() {
                        bodies.push_str(&format!("    if {iv} <= {i} {{\n{b}    }}\n"));
                    }
                }
                self.loops.pop();
                out.push_str(&format!("    '{l}: {{\n    let {sv} = {x};\n    let mut {iv}: usize = {};\n{pick}{bodies}    }}\n", cases.len()));
            }
            S::Break(n) | S::Continue(n) => {
                let depth = n.as_ref().and_then(|e| if let Expr::Int(t) = e { php_int(t) } else { None }).unwrap_or(1).max(1) as usize;
                let is_break = matches!(s.s, S::Break(_));
                match self.loops.len().checked_sub(depth).and_then(|i| self.loops.get(i)) {
                    Some(l) => out.push_str(&format!("    {}\n", if is_break { &l.brk } else { &l.cont })),
                    None => {
                        let x = self.todo("break/continue นอก loop / outside a loop");
                        out.push_str(&format!("    let _ = {x};\n"));
                    }
                }
            }
            S::Return(e) => {
                let x = e.as_ref().map(|e| self.expr(e)).unwrap_or_else(|| "NULL".into());
                let r = self.ret_code(&x);
                out.push_str(&format!("    {r}\n"));
            }
            S::Function(f) => {
                // a function declared inside another: the site's, as PHP makes it when this runs
                let x = self.todo(&format!("function {} ประกาศในฟังก์ชัน / declared inside a function", f.name));
                out.push_str(&format!("    let _ = {x};\n"));
            }
            S::Class(c) => {
                let x = self.todo(&format!("class {} ประกาศในฟังก์ชัน / declared inside a function", c.name));
                out.push_str(&format!("    let _ = {x};\n"));
            }
            S::Namespace { .. } | S::Use { .. } | S::Declare(_) | S::Nop | S::Label(_) => {}
            S::Const(_) => {
                let x = self.todo("const ในฟังก์ชัน / in a function");
                out.push_str(&format!("    let _ = {x};\n"));
            }
            S::Try { body, catches, finally } => self.try_stmt(body, catches, finally.as_ref(), out),
            S::Global(_) => {}
            S::StaticVar(items) => {
                for (n, init) in items {
                    let k = self.cells.get(n).cloned().unwrap_or_default();
                    let i = init.as_ref().map(|e| self.expr(e)).unwrap_or_else(|| "NULL".into());
                    out.push_str(&format!("    if !rt::cell_has({k}) {{ rt::cell_set({k}, {i}); }}\n"));
                }
            }
            S::Unset(es) => {
                for e in es {
                    let x = self.unset(e);
                    out.push_str(&x);
                }
            }
            S::Block(b) => self.stmts(b, out),
            S::Goto(_) => {
                let x = self.todo("goto");
                out.push_str(&format!("    let _ = {x};\n"));
            }
            S::Halt => {}
        }
    }

    fn foreach(&mut self, subject: &Expr, key: Option<&Expr>, value: &Expr, by_ref: bool, body: &[Stmt], out: &mut String) {
        let l = self.tmp("l");
        let k = self.tmp("k");
        let v = self.tmp("v");
        if by_ref {
            // `foreach ($a as &$v)`: each item read, the body run, the item written back
            let Expr::Var(vn) = value else {
                let x = self.todo("foreach by reference ที่ไม่ใช่ตัวแปร / not into a variable");
                out.push_str(&format!("    let _ = {x};\n"));
                return;
            };
            let Some(lv) = self.lvalue(&Expr::Index { base: Box::new(subject.clone()), index: Some(Box::new(Expr::Var(format!("\u{0}{k}")))) }) else {
                let x = self.todo("foreach by reference ของสิ่งที่เขียนกลับไม่ได้ / of what cannot be written back");
                out.push_str(&format!("    let _ = {x};\n"));
                return;
            };
            let read_all = self.expr(subject);
            let keys = self.q(&format!("rt::each(&{read_all})"));
            let cl = self.tmp("c");
            let set_v = self.assign_to_var(vn, &lv.read);
            let set_k = key.map(|ke| self.assign_expr_value(ke, &format!("{k}.clone()"))).unwrap_or_default();
            let back = format!("{}{}", lv.setup, lv.write.replace('\u{1}', &format!("{}.clone()", self.read_var(vn))));
            self.loops.push(LoopCx { brk: format!("{{ {back} break '{l}; }}"), cont: format!("break '{cl};") });
            let b = self.block(body);
            self.loops.pop();
            out.push_str(&format!("    '{l}: for ({k}, _) in {keys} {{\n{}{set_v}{set_k}    '{cl}: {{\n{b}    }}\n    {back}\n    }}\n", lv.setup));
            return;
        }
        let x = self.expr(subject);
        let items = self.q(&format!("rt::each(&{x})"));
        let set_k = key.map(|ke| self.assign_expr_value(ke, &k)).unwrap_or_default();
        let set_v = self.assign_expr_value(value, &v);
        self.loops.push(LoopCx { brk: format!("break '{l};"), cont: format!("continue '{l};") });
        let b = self.block(body);
        self.loops.pop();
        out.push_str(&format!("    '{l}: for ({k}, {v}) in {items} {{\n{set_k}{set_v}{b}    }}\n"));
    }

    fn try_stmt(&mut self, body: &[Stmt], catches: &[Catch], finally: Option<&Vec<Stmt>>, out: &mut String) {
        let label = self.tmp("t");
        let var = self.tmp("e");
        out.push_str(&format!("    let mut {var}: Option<Throw> = None;\n"));
        // a `return` inside, when there is a finally: its value kept here, the finally run, then returned
        let rv = finally.is_some().then(|| self.tmp("rv"));
        if let Some(rv) = &rv {
            out.push_str(&format!("    let mut {rv}: Option<Value> = None;\n"));
        }
        self.tries.push(TryCx { label: format!("'{label}"), var: var.clone(), ret: rv.clone() });
        if finally.is_some() {
            self.in_finally_try += 1;
        }
        let b = self.block(body);
        self.tries.pop();
        out.push_str(&format!("    '{label}: {{\n{b}    }}\n"));
        let caught = self.tmp("x");
        let mut chain = String::new();
        let fl = self.tmp("f");
        if finally.is_some() {
            // an exception in a catch still runs the finally first
            self.tries.push(TryCx { label: format!("'{fl}"), var: var.clone(), ret: rv.clone() });
        }
        for (i, c) in catches.iter().enumerate() {
            let tests: Vec<String> = c
                .types
                .iter()
                .map(|t| {
                    let full = resolve_class_in(&self.fw.names, t, Some(self.fw.index));
                    format!("rt::instance_of(&{caught}.0, {})", lit(&full))
                })
                .collect();
            let set = c.var.as_ref().map(|v| self.assign_to_var(v, &format!("{caught}.0.clone()"))).unwrap_or_default();
            let cb = self.block(&c.body);
            chain.push_str(&format!("{}if {} {{\n{set}{cb}    }}", if i == 0 { "    " } else { " else " }, tests.join(" || ")));
        }
        if finally.is_some() {
            self.tries.pop();
            self.in_finally_try -= 1;
        }
        let unmatched = if finally.is_some() { format!("{var} = Some({caught});") } else { self.rethrow(&caught) };
        if chain.is_empty() {
            chain = format!("    {unmatched}\n");
        } else {
            chain.push_str(&format!(" else {{ {unmatched} }}\n"));
        }
        match finally {
            None => out.push_str(&format!("    if let Some({caught}) = {var}.take() {{\n{chain}    }}\n")),
            Some(f) => {
                let fb = self.block(f);
                let again = self.tmp("x");
                out.push_str(&format!("    if let Some({caught}) = {var}.take() {{\n    '{fl}: {{\n{chain}    }}\n    }}\n{fb}    if let Some({again}) = {var}.take() {{ {} }}\n", self.rethrow(&again)));
                // a return the try or a catch made: now, past the finally (through an outer one too)
                if let Some(rv) = &rv {
                    let v = self.tmp("v");
                    out.push_str(&format!("    if let Some({v}) = {rv}.take() {{ {} }}\n", self.ret_code(&v)));
                }
            }
        }
    }

    fn unset(&mut self, e: &Expr) -> String {
        // `unset($h)` of an alias: the name lets go of the place, which stays
        if let Expr::Var(n) = e {
            if self.aliases.remove(n).is_some() {
                return String::new();
            }
        }
        if let Some(u) = self.unalias(e) {
            return self.unset(&u);
        }
        match e {
            Expr::Var(n) => match self.cells.get(n) {
                Some(k) => format!("    rt::cell_set({k}, NULL);\n"),
                None => format!("    {} = NULL;\n", ident(n)),
            },
            Expr::Prop { base, name, .. } => {
                let b = self.expr(base);
                let n = self.prop_name(name);
                format!("    rt::unset_prop(&{b}, {n});\n")
            }
            Expr::Index { .. } => {
                // the keys, then the place they are in
                let mut keys = Vec::new();
                let mut at = e;
                while let Expr::Index { base, index } = at {
                    match index {
                        Some(i) => keys.push(self.expr(i)),
                        None => return format!("    let _ = {};\n", self.todo("unset($a[])")),
                    }
                    at = base;
                }
                keys.reverse();
                let ks = keys.join(", ");
                match at {
                    Expr::Var(n) if self.cells.contains_key(n) || SUPERGLOBALS.contains(&n.as_str()) => {
                        let k = self.cells.get(n).cloned().unwrap_or_else(|| lit(n));
                        format!("    rt::cell_unset({k}, &[{ks}]);\n")
                    }
                    Expr::Var(n) if n != "this" => format!("    rt::unset_path(&mut {}, &[{ks}]);\n", ident(n)),
                    Expr::Prop { base, name, .. } => {
                        let b = self.expr(base);
                        let n = self.prop_name(name);
                        let u = self.tmp("u");
                        let set = self.q(&format!("rt::set_prop(&{u}o, {n}, {u})"));
                        format!("    {{ let {u}o = {b}; let mut {u} = {u}o.prop({n}); rt::unset_path(&mut {u}, &[{ks}]); {set}; }}\n")
                    }
                    Expr::StaticProp { class, name } => {
                        let c = self.class_ref(class);
                        let n = self.sprop_name(name);
                        let u = self.tmp("u");
                        let get = self.q(&format!("rt::sget({c}, {n})"));
                        let set = self.q(&format!("rt::sset({c}, {n}, {u})"));
                        format!("    {{ let mut {u} = {get}; rt::unset_path(&mut {u}, &[{ks}]); {set}; }}\n")
                    }
                    _ => {
                        let b = self.expr(at);
                        let u = self.tmp("u");
                        format!("    {{ let mut {u} = {b}; rt::unset_path(&mut {u}, &[{ks}]); }}\n")
                    }
                }
            }
            Expr::StaticProp { .. } => format!("    let _ = {};\n", self.todo("unset ของ static property")),
            _ => format!("    let _ = {};\n", self.todo("unset ของสิ่งนี้ / of this")),
        }
    }

    // ---- places written to ---------------------------------------------------------------

    fn read_var(&self, n: &str) -> String {
        if let Some(raw) = n.strip_prefix('\u{0}') {
            return format!("{raw}.clone()");
        }
        if n == "this" {
            return "ctx.this.clone()".into();
        }
        if let Some(k) = self.cells.get(n) {
            return format!("rt::cell({k})");
        }
        if SUPERGLOBALS.contains(&n) {
            return format!("rt::cell({})", lit(n));
        }
        format!("{}.clone()", ident(n))
    }

    fn prop_name(&mut self, name: &Expr) -> String {
        match name {
            Expr::Name(n) => lit(n),
            other => {
                let x = self.expr(other);
                format!("&({x}).string()")
            }
        }
    }

    /// `A::$name`: its name (the parser gives it as a variable), or a name from a value.
    fn sprop_name(&mut self, name: &Expr) -> String {
        match name {
            Expr::Var(n) => lit(n),
            other => {
                let x = self.expr(other);
                format!("&({x}).string()")
            }
        }
    }

    /// A place: a variable, an item of one (`$a['x'][]`), a property, a static property.
    fn lvalue(&mut self, e: &Expr) -> Option<Lv> {
        if let Some(u) = self.unalias(e) {
            return self.lvalue(&u);
        }
        match e {
            Expr::Var(n) if n == "this" => None,
            Expr::Var(n) => {
                let key = self.cells.get(n).cloned().or_else(|| SUPERGLOBALS.contains(&n.as_str()).then(|| lit(n)));
                Some(match key {
                    Some(k) => Lv { setup: String::new(), read: format!("rt::cell({k})"), write: format!("rt::cell_set({k}, \u{1});") },
                    None => Lv { setup: String::new(), read: format!("{}.clone()", ident(n)), write: format!("{} = \u{1};", ident(n)) },
                })
            }
            Expr::Prop { base, name, .. } => {
                let o = self.tmp("o");
                let b = self.expr(base);
                let n = self.prop_name(name);
                let set = self.q(&format!("rt::set_prop(&{o}, {n}, \u{1})"));
                Some(Lv { setup: format!("let {o} = {b}; "), read: format!("{o}.prop({n})"), write: format!("{set};") })
            }
            Expr::StaticProp { class, name } => {
                let c = self.class_ref(class);
                let n = self.sprop_name(name);
                let get = self.q(&format!("rt::sget({c}, {n})"));
                let set = self.q(&format!("rt::sset({c}, {n}, \u{1})"));
                Some(Lv { setup: String::new(), read: get, write: format!("{set};") })
            }
            Expr::Index { .. } => {
                // the keys (worked out once, first), then the place they are in
                let mut keys: Vec<Option<String>> = Vec::new();
                let mut at = e;
                while let Expr::Index { base, index } = at {
                    keys.push(index.as_ref().map(|i| self.expr(i)));
                    at = base;
                }
                keys.reverse();
                let mut setup = String::new();
                let mut path = Vec::new();
                let mut names = Vec::new();
                for k in &keys {
                    match k {
                        Some(x) => {
                            let t = self.tmp("k");
                            setup.push_str(&format!("let {t} = {x}; "));
                            path.push(format!("K::Key({t}.clone())"));
                            names.push(Some(t));
                        }
                        None => {
                            path.push("K::Push".into());
                            names.push(None);
                        }
                    }
                }
                let p = format!("&[{}]", path.join(", "));
                let (root_setup, root_read, write) = match at {
                    Expr::Var(n) if n == "this" => {
                        let w = self.tmp("w");
                        let set = self.q(&format!("rt::set_path(&mut ctx.this.clone(), {p}, {w})"));
                        (String::new(), "ctx.this.clone()".to_string(), format!("{{ let {w} = \u{1}; {set}; }}"))
                    }
                    Expr::Var(n) => {
                        let key = self.cells.get(n).cloned().or_else(|| SUPERGLOBALS.contains(&n.as_str()).then(|| lit(n)));
                        match key {
                            Some(k) => {
                                let set = self.q(&format!("rt::cell_path({k}, {p}, \u{1})"));
                                (String::new(), format!("rt::cell({k})"), format!("{set};"))
                            }
                            None => {
                                // the value worked out first: it may read the variable written into
                                let w = self.tmp("w");
                                let x = n.strip_prefix('\u{0}').map(String::from).unwrap_or_else(|| ident(n));
                                let set = self.q(&format!("rt::set_path(&mut {x}, {p}, {w})"));
                                (String::new(), format!("{x}.clone()"), format!("{{ let {w} = \u{1}; {set}; }}"))
                            }
                        }
                    }
                    Expr::Prop { base, name, .. } => {
                        let o = self.tmp("o");
                        let b = self.expr(base);
                        let n = self.prop_name(name);
                        let set = self.q(&format!("rt::set_prop_path(&{o}, {n}, {p}, \u{1})"));
                        (format!("let {o} = {b}; "), format!("{o}.prop({n})"), format!("{set};"))
                    }
                    Expr::StaticProp { class, name } => {
                        let c = self.class_ref(class);
                        let n = self.sprop_name(name);
                        let get = self.q(&format!("rt::sget({c}, {n})"));
                        let set = self.q(&format!("rt::sset_path({c}, {n}, {p}, \u{1})"));
                        (String::new(), get, format!("{set};"))
                    }
                    other => {
                        // an item of what a call gave: written into a copy (an object's offsetSet still runs)
                        let r = self.tmp("r");
                        let w = self.tmp("w");
                        let b = self.expr(other);
                        let set = self.q(&format!("rt::set_path(&mut {r}, {p}, {w})"));
                        (format!("let mut {r} = {b}; "), format!("{r}.clone()"), format!("{{ let {w} = \u{1}; {set}; }}"))
                    }
                };
                let mut read = root_read;
                for n in &names {
                    match n {
                        Some(t) => read = self.q(&format!("rt::idx(&{read}, &{t})")),
                        None => read = "NULL".into(),
                    }
                }
                Some(Lv { setup: format!("{root_setup}{setup}"), read, write })
            }
            _ => None,
        }
    }

    fn assign_to_var(&mut self, n: &str, value: &str) -> String {
        match self.lvalue(&Expr::Var(n.to_string())) {
            Some(lv) => format!("    {}{}\n", lv.setup, lv.write.replace('\u{1}', value)),
            None => String::new(),
        }
    }

    /// A value (a Rust expression, used once) written into a place, or taken apart into
    /// several (`[$a, 'k' => $b] = ...`).
    fn assign_expr_value(&mut self, target: &Expr, value: &str) -> String {
        match target {
            Expr::Array { items, .. } => {
                let d = self.tmp("d");
                let mut out = format!("    let {d} = {value};\n");
                let mut i = 0i64;
                for it in items {
                    // `[, $b] = ...`: a slot skipped, its place counted (as list() does)
                    if it.key.is_none() && matches!(&it.value, Expr::Name(n) if n.is_empty()) {
                        i += 1;
                        continue;
                    }
                    let key = match &it.key {
                        Some(k) => self.expr(k),
                        None => {
                            let k = format!("Value::Int({i})");
                            i += 1;
                            k
                        }
                    };
                    let item = self.q(&format!("rt::idx(&{d}, &{key})"));
                    out.push_str(&self.assign_expr_value(&it.value, &item));
                }
                out
            }
            Expr::List(items) => {
                let d = self.tmp("d");
                let mut out = format!("    let {d} = {value};\n");
                for (i, it) in items.iter().enumerate() {
                    let Some(it) = it else { continue };
                    let key = match &it.key {
                        Some(k) => self.expr(k),
                        None => format!("Value::Int({i})"),
                    };
                    let item = self.q(&format!("rt::idx(&{d}, &{key})"));
                    out.push_str(&self.assign_expr_value(&it.value, &item));
                }
                out
            }
            _ => match self.lvalue(target) {
                Some(lv) => format!("    {}{}\n", lv.setup, lv.write.replace('\u{1}', value)),
                None => format!("    let _ = {};\n", self.todo("เขียนค่าลงที่นี่ไม่ได้ / cannot write into this")),
            },
        }
    }

    /// An expression as a statement: an assignment written as one (no copy kept), the rest as a
    /// value let go.
    fn expr_stmt(&mut self, e: &Expr) -> String {
        match e {
            Expr::Assign { op: "=", target, value } => {
                let v = self.expr(value);
                self.assign_expr_value(target, &v)
            }
            Expr::IncDec { e: target, inc, .. } => match self.lvalue(target) {
                Some(lv) => {
                    let n = format!("({}).{}(&Value::Int(1))", lv.read, if *inc { "add" } else { "sub" });
                    format!("    {}{}\n", lv.setup, lv.write.replace('\u{1}', &n))
                }
                None => format!("    let _ = {};\n", self.todo("++/-- ของสิ่งนี้ / of this")),
            },
            _ => {
                let x = self.expr(e);
                format!("    let _ = {x};\n")
            }
        }
    }

    // ---- expressions ---------------------------------------------------------------------

    fn class_ref(&mut self, c: &Expr) -> String {
        match c {
            Expr::Name(n) => match n.to_ascii_lowercase().as_str() {
                "static" => "ctx.class".into(),
                "self" => lit(&self.class.as_ref().map(|c| c.full.clone()).unwrap_or_default()),
                "parent" => lit(&self.class.as_ref().and_then(|c| c.parent.clone()).unwrap_or_default()),
                _ => lit(&resolve_class_in(&self.fw.names, n, Some(self.fw.index))),
            },
            other => {
                let x = self.expr(other);
                format!("&rt::class_name_of(&{x})")
            }
        }
    }

    fn expr(&mut self, e: &Expr) -> String {
        if matches!(e, Expr::Var(_) | Expr::Index { .. } | Expr::Prop { .. }) {
            if let Some(u) = self.unalias(e) {
                return self.expr(&u);
            }
        }
        match e {
            Expr::Var(n) => self.read_var(n),
            Expr::VarVar(_) => self.todo("$$name ตัวแปรที่ชื่อมาจากค่า / a variable named by a value"),
            Expr::Int(t) => match php_int(t) {
                Some(n) => format!("Value::Int({n})"),
                None => format!("Value::Float({}f64)", t.replace('_', "").parse::<f64>().unwrap_or(0.0)),
            },
            Expr::Float(t) => {
                let x: f64 = t.replace('_', "").parse().unwrap_or(0.0);
                if x.is_finite() {
                    format!("Value::Float({x:?})")
                } else {
                    "Value::Float(f64::INFINITY)".into()
                }
            }
            Expr::Str(s) => str_value(s),
            Expr::Interp(parts) => {
                let items: Vec<String> = parts
                    .iter()
                    .map(|p| match p {
                        Part::Lit(s) => str_value(s),
                        Part::Expr(x) => self.expr(x),
                    })
                    .collect();
                format!("f::cat(&[{}])", items.join(", "))
            }
            Expr::Name(n) => self.constant(n),
            Expr::Array { items, .. } => self.array(items),
            Expr::List(_) => self.todo("list() เป็นค่า / as a value"),
            Expr::Index { base, index } => {
                let b = self.expr(base);
                match index {
                    Some(i) => {
                        let i = self.expr(i);
                        self.q(&format!("rt::idx(&{b}, &{i})"))
                    }
                    None => self.todo("$a[] อ่านค่า / read"),
                }
            }
            Expr::Prop { base, name, nullsafe } => {
                let b = self.expr(base);
                let n = self.prop_name(name);
                if *nullsafe {
                    let t = self.tmp("n");
                    format!("{{ let {t} = {b}; if {t}.is_null() {{ NULL }} else {{ {t}.prop({n}) }} }}")
                } else {
                    format!("({b}).prop({n})")
                }
            }
            Expr::StaticProp { class, name } => {
                let c = self.class_ref(class);
                let n = self.sprop_name(name);
                self.q(&format!("rt::sget({c}, {n})"))
            }
            Expr::ClassConst { class, name } => {
                if name.eq_ignore_ascii_case("class") {
                    return match &**class {
                        Expr::Name(n) if n.eq_ignore_ascii_case("static") => "Value::from(ctx.class)".into(),
                        Expr::Name(_) => {
                            let c = self.class_ref(class);
                            format!("v({c})")
                        }
                        other => {
                            let x = self.expr(other);
                            format!("rt::class_name(&{x})")
                        }
                    };
                }
                let c = self.class_ref(class);
                self.q(&format!("rt::cconst({c}, {})", lit(name)))
            }
            Expr::Call { func, args } => self.call(func, args),
            Expr::CallableRef(f) => match &**f {
                Expr::Name(n) => format!("v({})", lit(&self.function_name(n))),
                Expr::MethodCall { obj, name: m, .. } => {
                    let o = self.expr(obj);
                    let m = self.prop_name(m);
                    format!("arr([(None, {o}), (None, v({m}))])")
                }
                Expr::StaticCall { class, name, .. } if matches!(&**name, Expr::Name(_)) => {
                    let Expr::Name(m) = &**name else { unreachable!("matched above") };
                    let c = self.class_ref(class);
                    format!("f::cat(&[v({c}), v(\"::\"), v({})])", lit(m))
                }
                _ => self.todo("fn(...) ของสิ่งนี้ / of this"),
            },
            Expr::MethodCall { obj, name, args, nullsafe } => {
                let o = self.expr(obj);
                let (m, by_ref) = match &**name {
                    Expr::Name(n) => (lit(n), self.fw.index.by_ref_methods.get(&n.to_ascii_lowercase()).map(|s| s.iter().copied().collect()).unwrap_or_default()),
                    other => {
                        let x = self.expr(other);
                        (format!("&({x}).string()"), Vec::new())
                    }
                };
                let t = self.tmp("m");
                let call = self.with_args(args, &by_ref, None, |a| format!("rt::call(&{t}, {m}, {a})"));
                if *nullsafe {
                    format!("{{ let {t} = {o}; if {t}.is_null() {{ NULL }} else {{ {call} }} }}")
                } else {
                    format!("{{ let {t} = {o}; {call} }}")
                }
            }
            Expr::StaticCall { class, name, args } => {
                let c = self.class_ref(class);
                let (m, meta) = match &**name {
                    Expr::Name(n) => (lit(n), self.static_meta(class, n)),
                    other => {
                        let x = self.expr(other);
                        (format!("&({x}).string()"), None)
                    }
                };
                let by_ref = meta.as_ref().map(FnMeta::by_ref).unwrap_or_default();
                self.with_args(args, &by_ref, meta.as_ref().map(|m| m.params.clone()), |a| format!("rt::scall(ctx, {c}, {m}, {a})"))
            }
            Expr::New { class, args } => {
                let c = self.class_ref(class);
                let meta = match &**class {
                    Expr::Name(_) => self.static_meta(class, "__construct"),
                    _ => None,
                };
                let by_ref = meta.as_ref().map(FnMeta::by_ref).unwrap_or_default();
                self.with_args(args, &by_ref, meta.as_ref().map(|m| m.params.clone()), |a| format!("rt::new({c}, {a})"))
            }
            Expr::NewClass { .. } => self.todo("new class { } (class ไม่มีชื่อ / anonymous)"),
            Expr::Unary { op, e } => {
                let x = self.expr(e);
                match *op {
                    "!" => format!("Value::Bool(!({x}).truthy())"),
                    "-" => format!("({x}).neg()"),
                    "+" => format!("({x}).add(&Value::Int(0))"),
                    "~" => format!("Value::Int(!({x}).int())"),
                    _ => x,
                }
            }
            Expr::Binary { op, l, r } => self.binary(op, l, r),
            Expr::Assign { op, target, value } => self.assign(op, target, value),
            Expr::AssignRef { target, value } => {
                // `$h = &$a[$k]` (or `&$this->p[$k]`): `$h` names that place from here on
                if let (Expr::Var(h), Expr::Index { base, index: Some(ix) }) = (&**target, &**value) {
                    if h != "this" && !self.cells.contains_key(h) && matches!(&**base, Expr::Var(_) | Expr::Prop { .. } | Expr::StaticProp { .. } | Expr::Index { .. }) {
                        let base = self.unalias(base).unwrap_or_else(|| (**base).clone());
                        let k = self.tmp("ak");
                        self.extra_head.push_str(&format!("    let mut {k}: Value = NULL;\n"));
                        let kx = self.expr(ix);
                        let place = Expr::Index { base: Box::new(base), index: Some(Box::new(Expr::Var(format!("\u{0}{k}")))) };
                        self.aliases.insert(h.clone(), place.clone());
                        // PHP makes the element (null) when a reference to it is taken
                        let read = self.quiet(&place);
                        let make = match self.lvalue(&place) {
                            Some(lv) => format!("{}if ({read}).is_null() {{ {} }} ", lv.setup, lv.write.replace('\u{1}', "NULL")),
                            None => String::new(),
                        };
                        return format!("{{ {k} = {kx}; {make}{read} }}");
                    }
                }
                let code = self.fw.src.get(self.line.saturating_sub(1) as usize).map(|l| l.trim().to_string()).unwrap_or_default();
                self.fw.spot(self.line, format!("=& เขียนเป็นการคัดลอก (สองชื่อไม่ได้ชี้ที่เดียวกัน) / written as a copy: `{code}`"));
                self.assign("=", target, value)
            }
            Expr::IncDec { pre, inc, e } => match self.lvalue(e) {
                Some(lv) => {
                    let op = if *inc { "add" } else { "sub" };
                    let t = self.tmp("n");
                    if *pre {
                        format!("{{ {}let {t} = ({}).{op}(&Value::Int(1)); {} {t} }}", lv.setup, lv.read, lv.write.replace('\u{1}', &format!("{t}.clone()")))
                    } else {
                        format!("{{ {}let {t} = {}; {} {t} }}", lv.setup, lv.read, lv.write.replace('\u{1}', &format!("({t}).{op}(&Value::Int(1))")))
                    }
                }
                None => self.todo("++/-- ของสิ่งนี้ / of this"),
            },
            Expr::Ternary { cond, then, els } => {
                let c = self.expr(cond);
                let b = self.expr(els);
                match then {
                    Some(t) => {
                        let t = self.expr(t);
                        format!("(if ({c}).truthy() {{ {t} }} else {{ {b} }})")
                    }
                    None => {
                        let t = self.tmp("t");
                        format!("{{ let {t} = {c}; if {t}.truthy() {{ {t} }} else {{ {b} }} }}")
                    }
                }
            }
            Expr::Cast { ty, e } => {
                let x = self.expr(e);
                match ty.to_ascii_lowercase().as_str() {
                    "int" | "integer" => format!("Value::Int(({x}).int())"),
                    "float" | "double" | "real" => format!("Value::Float(({x}).float())"),
                    "string" | "binary" => format!("({x}).strval()"),
                    "bool" | "boolean" => format!("Value::Bool(({x}).truthy())"),
                    "array" => format!("rt::to_array(&{x})"),
                    "object" => self.q(&format!("rt::to_object(&{x})")),
                    _ => "NULL".into(),
                }
            }
            Expr::InstanceOf { e, class } => {
                let x = self.expr(e);
                let c = self.class_ref(class);
                format!("Value::Bool(rt::instance_of(&{x}, {c}))")
            }
            Expr::Isset(es) => {
                let tests: Vec<String> = es.iter().map(|e| self.isset(e)).collect();
                format!("Value::Bool({})", tests.join(" && "))
            }
            Expr::Empty(e) => {
                let x = self.quiet(e);
                format!("Value::Bool(!({x}).truthy())")
            }
            Expr::Exit(e) => {
                let x = e.as_ref().map(|e| self.expr(e)).unwrap_or_else(|| "NULL".into());
                self.q(&format!("rt::exit(&{x})"))
            }
            Expr::Print(e) => {
                let x = self.expr(e);
                format!("{{ rt::echo(&{x}); Value::Int(1) }}")
            }
            Expr::Include { kind, e } => {
                // the includer's variables go in, and come back as the file left them
                let path = self.expr(e);
                let own: Vec<String> = self.locals.iter().filter(|v| v.as_str() != "this" && !SUPERGLOBALS.contains(&v.as_str()) && !self.cells.contains_key(*v)).cloned().collect();
                let mut into = String::from("let mut __s = __extra.clone(); ");
                for v in &own {
                    into.push_str(&format!("__s.set(Key::of_str({}), {}.clone()); ", lit(v), ident(v)));
                }
                let mut back = String::new();
                for v in &own {
                    back.push_str(&format!("if let Some(x) = __s.get(&Key::of_str({})) {{ {} = x.clone(); }} ", lit(v), ident(v)));
                }
                let call = self.q(&format!("phs::php::include::include({}, &{path}, &mut __s)", lit(&kind.to_ascii_lowercase())));
                format!("{{ {into}let __r = {call}; {back}__r }}")
            }
            Expr::Clone(e) => {
                let x = self.expr(e);
                self.q(&format!("rt::clone(&{x})"))
            }
            Expr::Throw(e) => {
                let x = self.expr(e);
                self.q(&format!("Err::<Value, Throw>(Throw({x}))"))
            }
            Expr::Yield { .. } | Expr::YieldFrom(_) => self.todo("yield (generator)"),
            Expr::Closure { params, uses, body, .. } => self.closure(params, Some(uses), Body::Stmts(body)),
            Expr::ArrowFn { params, body, .. } => self.closure(params, None, Body::Expr(body)),
            Expr::Match { subject, arms } => {
                let m = self.tmp("m");
                let x = self.expr(subject);
                let mut chain = String::new();
                let mut default = None;
                for a in arms {
                    match &a.conds {
                        None => default = Some(self.expr(&a.body)),
                        Some(cs) => {
                            let tests: Vec<String> = cs.iter().map(|c| format!("{m}.same(&({}))", self.expr(c))).collect();
                            let b = self.expr(&a.body);
                            chain.push_str(&format!("if {} {{ {b} }} else ", tests.join(" || ")));
                        }
                    }
                }
                let last = default.unwrap_or_else(|| self.q(&format!("Err::<Value, Throw>(rt::error(\"UnhandledMatchError\", &format!(\"Unhandled match case {{}}\", f::json_encode(&[{m}.clone()]))))")));
                format!("{{ let {m} = {x}; {chain}{{ {last} }} }}")
            }
            Expr::Shell(_) => self.todo("`คำสั่ง shell` / a shell command"),
            Expr::Ref(e) => self.expr(e),
        }
    }

    /// A read that PHP lets be missing (`isset`, `empty`, `??`): what is not there is null.
    fn quiet(&mut self, e: &Expr) -> String {
        if let Some(u) = self.unalias(e) {
            return self.quiet(&u);
        }
        match e {
            Expr::StaticProp { class, name } => {
                let c = self.class_ref(class);
                let n = self.sprop_name(name);
                format!("rt::sget({c}, {n}).unwrap_or_default()")
            }
            other => self.expr(other),
        }
    }

    fn isset(&mut self, e: &Expr) -> String {
        let x = self.quiet(e);
        format!("!({x}).is_null()")
    }

    fn constant(&mut self, n: &str) -> String {
        let bare = n.trim_start_matches('\\');
        match bare {
            "__CLASS__" => return format!("v({})", lit(&self.class.as_ref().map(|c| c.full.clone()).unwrap_or_default())),
            "__FUNCTION__" => return format!("v({})", lit(&self.fn_name)),
            "__METHOD__" => {
                let m = match &self.class {
                    Some(c) => format!("{}::{}", c.full, self.fn_name),
                    None => self.fn_name.clone(),
                };
                return format!("v({})", lit(&m));
            }
            "__NAMESPACE__" => return format!("v({})", lit(&self.fw.names.ns)),
            "__LINE__" => return format!("Value::Int({})", self.line),
            "__DIR__" => {
                let dir = self.fw.rel.rsplit_once('/').map(|(d, _)| d.to_string()).unwrap_or_default();
                return format!("rt::site_path({})", lit(&dir));
            }
            "__FILE__" => return format!("rt::site_path({})", lit(&self.fw.rel)),
            _ => {}
        }
        if let Some(c) = php_const(bare) {
            return c;
        }
        // the site's (namespace first, then global), then PHP's
        let q = self.fw.names.qualify(bare);
        let name = if !n.starts_with('\\') && self.fw.index.consts.contains(&q) { q } else { self.fw.names.consts.get(&bare.to_ascii_lowercase()).cloned().unwrap_or_else(|| bare.to_string()) };
        self.q(&format!("rt::gconst({})", lit(&name)))
    }

    fn array(&mut self, items: &[Item]) -> String {
        if items.iter().any(|i| i.spread || i.by_ref) {
            let a = self.tmp("a");
            let mut out = format!("{{ let mut {a} = Array::new(); ");
            for it in items {
                let x = self.expr(&it.value);
                if it.by_ref {
                    let code = self.fw.src.get(self.line.saturating_sub(1) as usize).map(|l| l.trim().to_string()).unwrap_or_default();
                    self.fw.spot(self.line, format!("[&$x] เขียนเป็นการคัดลอก / written as a copy: `{code}`"));
                }
                if it.spread {
                    let each = self.q(&format!("rt::each(&{x})"));
                    out.push_str(&format!("for (k, x) in {each} {{ match Key::of(&k) {{ Key::Int(_) => {a}.push(x), s => {a}.set(s, x) }} }} "));
                } else {
                    match &it.key {
                        Some(k) => {
                            let k = self.expr(k);
                            out.push_str(&format!("{a}.set(Key::of(&{k}), {x}); "));
                        }
                        None => out.push_str(&format!("{a}.push({x}); ")),
                    }
                }
            }
            out.push_str(&format!("Value::from({a}) }}"));
            return out;
        }
        let parts: Vec<String> = items
            .iter()
            .map(|it| {
                let k = it.key.as_ref().map(|k| self.expr(k));
                let x = self.expr(&it.value);
                match k {
                    Some(k) => format!("(Some({k}), {x})"),
                    None => format!("(None, {x})"),
                }
            })
            .collect();
        format!("arr([{}])", parts.join(", "))
    }

    fn binary(&mut self, op: &str, l: &Expr, r: &Expr) -> String {
        if op == "??" {
            let a = self.quiet(l);
            let b = self.expr(r);
            let t = self.tmp("t");
            return format!("{{ let {t} = {a}; if {t}.is_null() {{ {b} }} else {{ {t} }} }}");
        }
        let a = self.expr(l);
        let b = self.expr(r);
        let m = |name: &str| format!("({a}).{name}(&({b}))");
        match op.to_ascii_lowercase().as_str() {
            "+" => m("add"),
            "-" => m("sub"),
            "*" => m("mul"),
            "/" => m("div"),
            "%" => m("rem"),
            "**" => m("pow"),
            "." => m("concat"),
            "==" => format!("Value::Bool({})", m("eq")),
            "!=" | "<>" => format!("Value::Bool(!{})", m("eq")),
            "===" => format!("Value::Bool({})", m("same")),
            "!==" => format!("Value::Bool(!{})", m("same")),
            "<" => format!("Value::Bool({})", m("lt")),
            ">" => format!("Value::Bool({})", m("gt")),
            "<=" => format!("Value::Bool({})", m("le")),
            ">=" => format!("Value::Bool({})", m("ge")),
            "<=>" => m("spaceship"),
            "&&" | "and" => format!("Value::Bool(({a}).truthy() && ({b}).truthy())"),
            "||" | "or" => format!("Value::Bool(({a}).truthy() || ({b}).truthy())"),
            "xor" => format!("Value::Bool(({a}).truthy() != ({b}).truthy())"),
            "&" => format!("Value::Int(({a}).int() & ({b}).int())"),
            "|" => format!("Value::Int(({a}).int() | ({b}).int())"),
            "^" => format!("Value::Int(({a}).int() ^ ({b}).int())"),
            "<<" => format!("Value::Int(({a}).int().wrapping_shl(({b}).int() as u32))"),
            ">>" => format!("Value::Int(({a}).int().wrapping_shr(({b}).int() as u32))"),
            _ => self.todo(&format!("ตัวดำเนินการ {op} / the operator {op}")),
        }
    }

    fn assign(&mut self, op: &str, target: &Expr, value: &Expr) -> String {
        if op == "=" && matches!(target, Expr::Array { .. } | Expr::List(_)) {
            let v = self.expr(value);
            let d = self.tmp("d");
            let parts = self.assign_expr_value(target, &format!("{d}.clone()"));
            return format!("{{ let {d} = {v}; {parts} {d} }}");
        }
        let Some(lv) = self.lvalue(target) else {
            return self.todo("เขียนค่าลงที่นี่ไม่ได้ / cannot write into this");
        };
        let t = self.tmp("v");
        if op == "??=" {
            let v = self.expr(value);
            return format!("{{ {}let {t} = {}; if {t}.is_null() {{ let {t} = {v}; {} {t} }} else {{ {t} }} }}", lv.setup, lv.read, lv.write.replace('\u{1}', &format!("{t}.clone()")));
        }
        let v = self.expr(value);
        // `$x .= y` on a variable of the function: grown in place (Value::append), not copied each
        // time (a loop that builds a string, PHP's way)
        if op == ".=" && lv.setup.is_empty() {
            if let Some(x) = lv.read.strip_suffix(".clone()") {
                if lv.write == format!("{x} = \u{1};") && x.chars().all(|c| c.is_alphanumeric() || c == '_') {
                    return format!("{{ let {t} = {v}; {x}.append(&{t}) }}");
                }
            }
        }
        let new = if op == "=" {
            v
        } else {
            let base = op.trim_end_matches('=');
            let cur = lv.read.clone();
            match base {
                "+" => format!("({cur}).add(&({v}))"),
                "-" => format!("({cur}).sub(&({v}))"),
                "*" => format!("({cur}).mul(&({v}))"),
                "/" => format!("({cur}).div(&({v}))"),
                "%" => format!("({cur}).rem(&({v}))"),
                "**" => format!("({cur}).pow(&({v}))"),
                "." => format!("({cur}).concat(&({v}))"),
                "&" => format!("Value::Int(({cur}).int() & ({v}).int())"),
                "|" => format!("Value::Int(({cur}).int() | ({v}).int())"),
                "^" => format!("Value::Int(({cur}).int() ^ ({v}).int())"),
                "<<" => format!("Value::Int(({cur}).int().wrapping_shl(({v}).int() as u32))"),
                ">>" => format!("Value::Int(({cur}).int().wrapping_shr(({v}).int() as u32))"),
                _ => return self.todo(op),
            }
        };
        format!("{{ {}let {t} = {new}; {} {t} }}", lv.setup, lv.write.replace('\u{1}', &format!("{t}.clone()")))
    }

    /// A static method's (or a constructor's) parameters, when its class is known here.
    fn static_meta(&self, class: &Expr, method: &str) -> Option<FnMeta> {
        let Expr::Name(n) = class else { return None };
        let full = match n.to_ascii_lowercase().as_str() {
            "self" | "static" => self.class.as_ref()?.full.clone(),
            "parent" => self.class.as_ref()?.parent.clone()?,
            _ => resolve_class_in(&self.fw.names, n, Some(self.fw.index)),
        };
        let mut at = self.fw.index.classes.get(&full.to_ascii_lowercase());
        let mut depth = 0;
        while let Some(c) = at {
            if let Some(m) = c.methods.get(&method.to_ascii_lowercase()) {
                return Some(m.clone());
            }
            depth += 1;
            if depth > 32 {
                break;
            }
            at = c.parent.as_ref().and_then(|p| self.fw.index.classes.get(&p.to_ascii_lowercase()));
        }
        None
    }

    /// A function's name as the site or PHP has it.
    fn function_name(&self, n: &str) -> String {
        if let Some(abs) = n.strip_prefix('\\') {
            return abs.to_string();
        }
        if let Some(full) = self.fw.names.functions.get(&n.to_ascii_lowercase()) {
            return full.clone();
        }
        let q = self.fw.names.qualify(n);
        if self.fw.index.functions.contains_key(&q.to_ascii_lowercase()) {
            return q;
        }
        n.to_string()
    }

    fn call(&mut self, func: &Expr, args: &[Arg]) -> String {
        let Expr::Name(n) = func else {
            let f = self.expr(func);
            let t = self.tmp("f");
            let call = self.with_args(args, &[], None, |a| format!("rt::invoke(&{t}, {a})"));
            return format!("{{ let {t} = {f}; {call} }}");
        };
        let name = self.function_name(n);
        let lower = name.to_ascii_lowercase();
        let bare = lower.rsplit('\\').next().unwrap_or(&lower).to_string();
        // the site's own
        if let Some(meta) = self.fw.index.functions.get(&lower).cloned() {
            let rust = if meta.rust.starts_with(&format!("{}::", self.fw.module)) { meta.rust.split_once("::").map(|(_, r)| r.to_string()).unwrap_or(meta.rust.clone()) } else { format!("super::{}", meta.rust) };
            return self.with_args(args, &meta.by_ref(), Some(meta.params.clone()), |a| format!("{rust}(&Ctx::NONE, {a})"));
        }
        // what needs the function's own variables
        match bare.as_str() {
            "compact" => {
                let mut items = Vec::new();
                for a in args {
                    match &a.value {
                        Expr::Str(s) => items.push(format!("(Some(v({})), {})", lit(s), self.read_var(s))),
                        _ => return self.todo("compact() ที่ชื่อมาจากค่า / with names from values"),
                    }
                }
                return format!("arr([{}])", items.join(", "));
            }
            "extract" => {
                // into the function's own variables by name; the rest kept for include (`__extra`);
                // EXTR_OVERWRITE (0) and EXTR_SKIP (1), the others refused when the page runs
                let Some(first) = args.first() else { return self.todo("extract() ไม่มีค่า / without a value") };
                let x = self.expr(&first.value);
                let flags = match args.get(1) {
                    Some(a) => self.expr(&a.value),
                    None => "Value::Int(0)".into(),
                };
                let own: Vec<String> = self.locals.iter().filter(|v| v.as_str() != "this" && !SUPERGLOBALS.contains(&v.as_str()) && !self.cells.contains_key(*v)).cloned().collect();
                let mut set = String::new();
                for v in &own {
                    set.push_str(&format!("if let Some(y) = __a.get(&Key::of_str({})) {{ if __f == 0 || {}.is_null() {{ {} = y.clone(); __n += 1; }} }} ", lit(v), ident(v), ident(v)));
                }
                let names: Vec<String> = own.iter().map(|v| lit(v)).collect();
                let rest = self.q(&format!("phs::php::include::extract_rest(&mut __extra, &__a, __f, &[{}])", names.join(", ")));
                return format!("{{ let __x = {x}; let __f = {flags}.int(); let __a = __x.as_array().cloned().unwrap_or_default(); let mut __n = 0i64; {set}__n += {rest}; Value::Int(__n) }}");
            }
            "func_get_args" => return "Value::from(Array::from_values(a_.to_vec()))".into(),
            "func_num_args" => return "Value::Int(a_.len() as i64)".into(),
            "get_called_class" => return "Value::from(ctx.class)".into(),
            "get_class" if args.is_empty() => return format!("v({})", lit(&self.class.as_ref().map(|c| c.full.clone()).unwrap_or_default())),
            _ => {}
        }
        let by_ref: Vec<usize> = PHP_BY_REF.iter().find(|(n, _)| *n == bare).map(|(_, r)| r.to_vec()).unwrap_or_default();
        let own = phs::php::rt::own_function(&bare).is_some();
        if let Some(path) = phs::php::f::rust_path(&bare).filter(|_| !own && by_ref.is_empty() && !args.iter().any(|a| a.spread || a.name.is_some())) {
            let a: Vec<String> = args.iter().map(|a| self.expr(&a.value)).collect();
            let call = format!("{path}(&[{}])", a.join(", "));
            return if phs::php::f::throws(&bare) { self.q(&call) } else { call };
        }
        if lacks(&bare) {
            *self.fw.missing.entry(bare.clone()).or_default() += 1;
            let (file, line) = (self.fw.rel.clone(), self.line);
            self.fw.missing_at.entry(bare.clone()).or_insert(FirstCall { file: file.clone(), line, args: args.len() });
            let code: String = self.fw.src.get((line as usize).wrapping_sub(1)).map(|l| l.trim()).unwrap_or("").chars().take(160).collect();
            let what = format!("phs ยังไม่มี {bare}() / phs has no {bare}()");
            self.fw.missing_calls.entry(bare.clone()).or_default().push(Spot { file, line, what, code });
        }
        self.with_args(args, &by_ref, None, |a| format!("rt::fcall({}, {a})", lit(&bare)))
    }

    /// A call with its arguments: `{a}` in `call` is `&mut [..]`; the arguments by reference
    /// are written back to their places after it; named ones put where the parameters are.
    fn with_args(&mut self, args: &[Arg], by_ref: &[usize], params: Option<Vec<Param>>, call: impl FnOnce(&str) -> String) -> String {
        // named arguments in the order of the parameters
        let mut ordered: Vec<Option<&Arg>> = Vec::new();
        let named = args.iter().any(|a| a.name.is_some());
        if named {
            match &params {
                Some(ps) => {
                    for a in args.iter().filter(|a| a.name.is_none()) {
                        ordered.push(Some(a));
                    }
                    for a in args.iter().filter(|a| a.name.is_some()) {
                        let n = a.name.as_deref().unwrap_or_default();
                        match ps.iter().position(|p| p.name == n) {
                            Some(i) => {
                                while ordered.len() <= i {
                                    ordered.push(None);
                                }
                                ordered[i] = Some(a);
                            }
                            None => {
                                let code = self.fw.src.get(self.line.saturating_sub(1) as usize).map(|l| l.trim().to_string()).unwrap_or_default();
                                self.fw.spot(self.line, format!("อาร์กิวเมนต์ชื่อ {n}: ไม่มี parameter ชื่อนี้ / no such parameter: `{code}`"));
                            }
                        }
                    }
                }
                None => {
                    let code = self.fw.src.get(self.line.saturating_sub(1) as usize).map(|l| l.trim().to_string()).unwrap_or_default();
                    self.fw.spot(self.line, format!("อาร์กิวเมนต์ที่มีชื่อ ส่งตามลำดับที่เขียน (ไม่รู้ parameter ของสิ่งที่เรียก) / named arguments passed in the order written: `{code}`"));
                    ordered = args.iter().map(Some).collect();
                }
            }
        } else {
            ordered = args.iter().map(Some).collect();
        }
        let mut setup = String::new();
        let mut items = Vec::new();
        let mut backs = Vec::new();
        let mut spread = None;
        for (i, a) in ordered.iter().enumerate() {
            let Some(a) = a else {
                // a parameter skipped by naming a later one: its default, when it is a plain one
                let d = params.as_ref().and_then(|ps| ps.get(i)).and_then(|p| p.default.clone());
                let x = match d {
                    Some(d @ (Expr::Int(_) | Expr::Float(_) | Expr::Str(_) | Expr::Name(_))) => self.expr(&d),
                    Some(Expr::Array { items, .. }) if items.is_empty() => "arr([])".into(),
                    _ => "NULL".into(),
                };
                items.push(x);
                continue;
            };
            if a.spread {
                let x = self.expr(&a.value);
                spread = Some(self.q(&format!("rt::each(&{x})")));
                continue;
            }
            if by_ref.contains(&i) {
                if let Some(lv) = self.lvalue(&a.value) {
                    setup.push_str(&lv.setup);
                    items.push(lv.read.clone());
                    backs.push((i, lv.write));
                    continue;
                }
            }
            items.push(self.expr(&a.value));
        }
        if backs.is_empty() && spread.is_none() {
            let x = call(&format!("&mut [{}]", items.join(", ")));
            let x = self.q(&x);
            return if setup.is_empty() { x } else { format!("{{ {setup}{x} }}") };
        }
        let a = self.tmp("a");
        let r = self.tmp("r");
        let mut out = format!("{{ {setup}let mut {a}: Vec<Value> = vec![{}]; ", items.join(", "));
        if let Some(s) = spread {
            out.push_str(&format!("{a}.extend({s}.into_iter().map(|(_, x)| x)); "));
        }
        let x = self.q(&call(&format!("&mut {a}")));
        out.push_str(&format!("let {r} = {x}; "));
        for (i, w) in backs {
            out.push_str(&format!("if let Some(__b) = {a}.get({i}) {{ {} }} ", w.replace('\u{1}', "__b.clone()")));
        }
        out.push_str(&format!("{r} }}"));
        out
    }

    fn closure(&mut self, params: &[Param], uses: Option<&Vec<(String, bool)>>, body: Body) -> String {
        let pnames: BTreeSet<String> = params.iter().map(|p| p.name.clone()).collect();
        // what it takes from here: its `use`, or (an arrow function) every name of here it reads
        let caps: Vec<String> = match uses {
            Some(u) => {
                for (n, by_ref) in u.iter() {
                    // a box here (find_boxes): the closure takes the box, so both see one variable
                    if *by_ref && !self.cells.get(n).is_some_and(|k| k.starts_with('&')) {
                        let code = self.fw.src.get(self.line.saturating_sub(1) as usize).map(|l| l.trim().to_string()).unwrap_or_default();
                        self.fw.spot(self.line, format!("use (&${n}) เขียนเป็นการคัดลอก: ค่าที่ closure เปลี่ยนไม่กลับมา / written as a copy: what the closure changes does not come back: `{code}`"));
                    }
                }
                u.iter().map(|(n, _)| n.clone()).collect()
            }
            None => {
                let mut seen = BTreeSet::new();
                if let Body::Expr(e) = &body {
                    vars_in_expr(e, &mut seen);
                }
                seen.into_iter().filter(|n| !pnames.contains(n) && n != "this" && self.locals.contains(n)).collect()
            }
        };
        let ctx_name = self.tmp("ctx");
        let by_ref_caps: BTreeSet<String> = uses.map(|u| u.iter().filter(|(n, r)| *r && self.cells.get(n).is_some_and(|k| k.starts_with('&'))).map(|(n, _)| n.clone()).collect()).unwrap_or_default();
        let mut outer = String::from("{ ");
        for c in &caps {
            if by_ref_caps.contains(c) {
                // the box itself (a handle)
                outer.push_str(&format!("let {} = {}.clone(); ", ident(c), ident(c)));
            } else {
                outer.push_str(&format!("let {} = {}; ", ident(c), self.read_var(c)));
            }
        }
        outer.push_str(&format!("let {ctx_name} = ctx.clone(); "));
        let key = format!("{}::{{closure}}", self.key);
        let class = self.class.clone();
        let line = self.line;
        let fn_name = self.fn_name.clone();
        let mut sub = Fx::new(self.fw, class, key);
        sub.line = line;
        sub.fn_name = fn_name;
        for c in &by_ref_caps {
            sub.cells.insert(c.clone(), format!("&{}", ident(c)));
        }
        let mut inner = format!("let ctx = &{ctx_name}; ");
        inner.push_str(&sub.params(params));
        for c in &caps {
            inner.push_str(&format!("let mut {} = {}.clone(); ", ident(c), ident(c)));
        }
        let body_code = match &body {
            Body::Stmts(st) => {
                sub.find_cells(st);
                sub.find_boxes(st);
                let mut vars = BTreeSet::new();
                vars_in_stmts(st, &mut vars);
                for v in &vars {
                    if !pnames.contains(v) && !caps.contains(v) && v != "this" && !SUPERGLOBALS.contains(&v.as_str()) && !sub.cells.contains_key(v) {
                        inner.push_str(&format!("let mut {}: Value = NULL; ", ident(v)));
                    }
                }
                // its own variables a closure inside takes by reference: boxes
                for v in sub.boxes.clone() {
                    let id = ident(&v);
                    if pnames.contains(&v) || caps.contains(&v) {
                        inner.push_str(&format!("let mut {id}: Value = rt::bx({id}.clone()); "));
                    } else {
                        inner.push_str(&format!("let mut {id}: Value = rt::bx(NULL); "));
                    }
                }
                sub.locals = vars.into_iter().chain(pnames.iter().cloned()).chain(caps.iter().cloned()).collect();
                let b = sub.block(st);
                inner.push_str(&std::mem::take(&mut sub.extra_head).replace('\n', " "));
                format!("\n{b}    Ok(NULL)")
            }
            Body::Expr(e) => {
                sub.locals = pnames.iter().cloned().chain(caps.iter().cloned()).collect();
                let x = sub.expr(e);
                format!("Ok({x})")
            }
        };
        // a parameter by reference (`function (&$v)`, as array_walk passes one): given back into
        // the caller's place however the body ends, as a function's is
        let by_ref: Vec<(usize, String)> = params.iter().enumerate().filter(|(_, p)| p.by_ref).map(|(i, p)| (i, ident(&p.name))).collect();
        let body_code = if by_ref.is_empty() {
            body_code
        } else {
            let back: String = params.iter().enumerate().filter(|(_, p)| p.by_ref).map(|(i, p)| format!("if let Some(__p) = a_.get_mut({i}) {{ *__p = {}; }} ", sub.read_var(&p.name))).collect();
            format!("let __r = (|| -> R {{ {body_code} }})(); {back}__r")
        };
        if body_code.contains("__extra") {
            // a closure's own: what extract() gave in it, for an include in it
            inner.push_str("let mut __extra: Array = Array::new(); ");
        }
        format!("{outer}func_r(move |a_: &mut [Value]| -> R {{ {inner}{body_code} }}) }}")
    }
}

enum Body<'b> {
    Stmts(&'b Vec<Stmt>),
    Expr(&'b Expr),
}

// ---- the variables a function has -----------------------------------------------------------

thread_local! {
    /// While [`by_ref_uses`] looks: the names closures take by reference.
    static BY_REF_USES: std::cell::RefCell<Option<BTreeSet<String>>> = const { std::cell::RefCell::new(None) };
}

/// The names the closures of these statements take by reference (`use (&$x)`), not counting
/// closures inside those closures (each of them looks at its own).
fn by_ref_uses(st: &[Stmt]) -> BTreeSet<String> {
    BY_REF_USES.with(|b| *b.borrow_mut() = Some(BTreeSet::new()));
    let mut all = BTreeSet::new();
    vars_in_stmts(st, &mut all);
    BY_REF_USES.with(|b| b.borrow_mut().take()).unwrap_or_default()
}

fn vars_in_stmts(st: &[Stmt], out: &mut BTreeSet<String>) {
    for s in st {
        match &s.s {
            S::Echo(es) | S::Unset(es) => es.iter().for_each(|e| vars_in_expr(e, out)),
            S::Expr(e) => vars_in_expr(e, out),
            S::If { cond, then, elifs, els } => {
                vars_in_expr(cond, out);
                vars_in_stmts(then, out);
                for (c, b) in elifs {
                    vars_in_expr(c, out);
                    vars_in_stmts(b, out);
                }
                if let Some(b) = els {
                    vars_in_stmts(b, out);
                }
            }
            S::While { cond, body } | S::DoWhile { body, cond } => {
                vars_in_expr(cond, out);
                vars_in_stmts(body, out);
            }
            S::For { init, cond, step, body } => {
                init.iter().chain(cond).chain(step).for_each(|e| vars_in_expr(e, out));
                vars_in_stmts(body, out);
            }
            S::Foreach { subject, key, value, body, .. } => {
                vars_in_expr(subject, out);
                if let Some(k) = key {
                    vars_in_expr(k, out);
                }
                vars_in_expr(value, out);
                vars_in_stmts(body, out);
            }
            S::Switch { subject, cases } => {
                vars_in_expr(subject, out);
                for c in cases {
                    if let Some(t) = &c.test {
                        vars_in_expr(t, out);
                    }
                    vars_in_stmts(&c.body, out);
                }
            }
            S::Break(Some(e)) | S::Continue(Some(e)) | S::Return(Some(e)) => vars_in_expr(e, out),
            S::Try { body, catches, finally } => {
                vars_in_stmts(body, out);
                for c in catches {
                    if let Some(v) = &c.var {
                        out.insert(v.clone());
                    }
                    vars_in_stmts(&c.body, out);
                }
                if let Some(f) = finally {
                    vars_in_stmts(f, out);
                }
            }
            S::Global(ns) => out.extend(ns.iter().cloned()),
            S::StaticVar(items) => {
                for (n, e) in items {
                    out.insert(n.clone());
                    if let Some(e) = e {
                        vars_in_expr(e, out);
                    }
                }
            }
            S::Block(b) => vars_in_stmts(b, out),
            _ => {}
        }
    }
}

fn vars_in_args(args: &[Arg], out: &mut BTreeSet<String>) {
    for a in args {
        vars_in_expr(&a.value, out);
    }
}

fn vars_in_expr(e: &Expr, out: &mut BTreeSet<String>) {
    match e {
        Expr::Var(n) => {
            out.insert(n.clone());
        }
        Expr::VarVar(e) | Expr::CallableRef(e) | Expr::Unary { e, .. } | Expr::Cast { e, .. } | Expr::Empty(e) | Expr::Print(e) | Expr::Include { e, .. } | Expr::Clone(e) | Expr::Throw(e) | Expr::YieldFrom(e) | Expr::Ref(e) => vars_in_expr(e, out),
        Expr::Interp(parts) => {
            for p in parts {
                if let Part::Expr(x) = p {
                    vars_in_expr(x, out);
                }
            }
        }
        Expr::Array { items, .. } => {
            for it in items {
                if let Some(k) = &it.key {
                    vars_in_expr(k, out);
                }
                vars_in_expr(&it.value, out);
            }
        }
        Expr::List(items) => {
            for it in items.iter().flatten() {
                if let Some(k) = &it.key {
                    vars_in_expr(k, out);
                }
                vars_in_expr(&it.value, out);
            }
        }
        Expr::Index { base, index } => {
            vars_in_expr(base, out);
            if let Some(i) = index {
                vars_in_expr(i, out);
            }
        }
        Expr::Prop { base, name, .. } => {
            vars_in_expr(base, out);
            vars_in_expr(name, out);
        }
        Expr::StaticProp { class, name } => {
            vars_in_expr(class, out);
            if !matches!(&**name, Expr::Var(_)) {
                vars_in_expr(name, out);
            }
        }
        Expr::ClassConst { class, .. } => vars_in_expr(class, out),
        Expr::Call { func, args } => {
            vars_in_expr(func, out);
            vars_in_args(args, out);
        }
        Expr::MethodCall { obj, name, args, .. } => {
            vars_in_expr(obj, out);
            vars_in_expr(name, out);
            vars_in_args(args, out);
        }
        Expr::StaticCall { class, name, args } => {
            vars_in_expr(class, out);
            vars_in_expr(name, out);
            vars_in_args(args, out);
        }
        Expr::New { class, args } => {
            vars_in_expr(class, out);
            vars_in_args(args, out);
        }
        Expr::NewClass { args, .. } => vars_in_args(args, out),
        Expr::Binary { l, r, .. } => {
            vars_in_expr(l, out);
            vars_in_expr(r, out);
        }
        Expr::Assign { target, value, .. } | Expr::AssignRef { target, value } => {
            vars_in_expr(target, out);
            vars_in_expr(value, out);
        }
        Expr::IncDec { e, .. } => vars_in_expr(e, out),
        Expr::Ternary { cond, then, els } => {
            vars_in_expr(cond, out);
            if let Some(t) = then {
                vars_in_expr(t, out);
            }
            vars_in_expr(els, out);
        }
        Expr::InstanceOf { e, class } => {
            vars_in_expr(e, out);
            vars_in_expr(class, out);
        }
        Expr::Isset(es) => es.iter().for_each(|e| vars_in_expr(e, out)),
        Expr::Exit(e) => {
            if let Some(e) = e {
                vars_in_expr(e, out);
            }
        }
        Expr::Yield { key, value } => {
            if let Some(k) = key {
                vars_in_expr(k, out);
            }
            if let Some(v) = value {
                vars_in_expr(v, out);
            }
        }
        // a closure's own variables are its; what it takes (`use`) is of here
        Expr::Closure { uses, .. } => {
            out.extend(uses.iter().map(|(n, _)| n.clone()));
            BY_REF_USES.with(|b| {
                if let Some(set) = b.borrow_mut().as_mut() {
                    set.extend(uses.iter().filter(|(_, r)| *r).map(|(n, _)| n.clone()));
                }
            });
        }
        // an arrow function reads names of here: they are this function's (its parameters are not)
        Expr::ArrowFn { params, body, .. } => {
            let mut inner = BTreeSet::new();
            vars_in_expr(body, &mut inner);
            for p in params {
                inner.remove(&p.name);
            }
            out.extend(inner);
        }
        Expr::Match { subject, arms } => {
            vars_in_expr(subject, out);
            for a in arms {
                for c in a.conds.iter().flatten() {
                    vars_in_expr(c, out);
                }
                vars_in_expr(&a.body, out);
            }
        }
        Expr::Int(_) | Expr::Float(_) | Expr::Str(_) | Expr::Name(_) | Expr::Shell(_) => {}
    }
}
