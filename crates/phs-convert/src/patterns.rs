//! Patterns: "PHP written like this, we convert it like that" (docs/convert-blueprint.md 4), kept
//! as data, not as one more case in `code.rs`. Each is a `when` and a `then`, both PHP: a call the
//! site makes (`ereg($p, $s)`) and the call it becomes (`preg_match(...)`), each `$name` in `when`
//! a slot that takes whatever the site wrote there, `...$rest` the arguments left.
//!
//! The converter's own list is `patterns/php.json`; a site may bring its own beside its code,
//! `phs-patterns.json`, read first (the first that fits is used). The checker (`lib.rs`) and the
//! writer (`out.rs`) both change the tree with the same list before they look at it, so what one
//! says and what the other writes never part.
//!
//! What it bears: a wrong file says its file and line and nothing is converted (never skipped
//! without a word); a function the site declares itself under the same name is left alone (an
//! `if (!function_exists('split')) { function split() }` stand-in); a slot `then` uses twice, not
//! at all or in another order is filled only when the site's code there has no side effect, else
//! it would run twice or not at all; what a pattern wrote is not matched again (no loops), the
//! site's code inside the slots is. Work grows with the size of the tree times the patterns whose
//! name fits (patterns are found by the name they call, not tried one by one).

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;

use crate::platform::Platform;

use crate::ast::{Arg, Class, Expr, Func, Item, Member, Part, Stmt, S};

/// The converter's own patterns for PHP.
pub const PHP_JSON: &str = include_str!("../patterns/php.json");

/// The file a site's own patterns are in, at the top of the site.
pub const SITE_FILE: &str = "phs-patterns.json";

/// Each framework's patterns: the calls of its API that say what PHP and phs already have. Not
/// WordPress, Drupal, Joomla: their content is moved, their code is not converted (blueprint 9).
pub const FRAMEWORK_FILES: &[(Platform, &str, &str)] = &[
    (Platform::Yii, "patterns/yii.json", include_str!("../patterns/yii.json")),
    (Platform::Laravel, "patterns/laravel.json", include_str!("../patterns/laravel.json")),
    (Platform::CodeIgniter, "patterns/codeigniter.json", include_str!("../patterns/codeigniter.json")),
];

/// The framework's own pattern file, when the converter has one.
pub fn framework_file(p: Platform) -> Option<(&'static str, &'static str)> {
    FRAMEWORK_FILES.iter().find(|(q, _, _)| *q == p).map(|(_, n, t)| (*n, *t))
}

/// PHP's superglobals: `then` may use them as they are (they are never slots).
const SUPERGLOBALS: &[&str] = &["GLOBALS", "_SERVER", "_GET", "_POST", "_FILES", "_COOKIE", "_SESSION", "_REQUEST", "_ENV"];

/// How a pattern's example is checked: the statements of a `function main()` and what PHP
/// printed when they ran (`out`), from the PHP that still had the function.
#[derive(Clone, Debug, PartialEq)]
pub struct Example {
    pub php: String,
    pub out: String,
}

/// One pattern, read and checked.
#[derive(Clone, Debug)]
pub struct Pattern {
    pub id: String,
    pub when: Expr,
    pub then: Expr,
    pub why: String,
    pub example: Option<Example>,
    /// Where it was written: `phs-patterns.json:12`.
    pub at: String,
    /// The slots, in the order `when` has them; `then` reads them in the same order once each.
    in_order: bool,
}

impl Pattern {
    /// The name the pattern is found by: the function, the class (`new`), `Class::method`, or
    /// `->method` (lowercase, no leading `\`).
    fn key(&self) -> String {
        key_of(&self.when).unwrap_or_default()
    }
}

/// Patterns ready to use: the site's first, then the converter's.
#[derive(Clone, Debug, Default)]
pub struct Patterns {
    pub list: Vec<Pattern>,
    by_key: HashMap<String, Vec<usize>>,
}

impl Patterns {
    pub fn new(list: Vec<Pattern>) -> Patterns {
        let mut by_key: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, p) in list.iter().enumerate() {
            by_key.entry(p.key()).or_default().push(i);
        }
        Patterns { list, by_key }
    }

    /// The converter's own (`patterns/php.json`).
    pub fn builtin() -> Patterns {
        Patterns::new(read("patterns/php.json", PHP_JSON).expect("patterns/php.json is checked by its test"))
    }

    /// For a site: its `phs-patterns.json` when it has one, then its framework's
    /// (`patterns/yii.json`...), then PHP's own.
    pub fn for_site(root: &Path, platform: Platform) -> Result<Patterns, String> {
        let mut list = Vec::new();
        let file = root.join(SITE_FILE);
        if file.is_file() {
            let text = std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
            list = read(SITE_FILE, &text)?;
        }
        if let Some((name, text)) = framework_file(platform) {
            list.extend(read(name, text).map_err(|e| format!("{e} (the converter's own: report it)"))?);
        }
        list.extend(Patterns::builtin().list);
        Ok(Patterns::new(list))
    }

    /// Changes a file's code where a pattern fits. `declared`: the functions the site declares
    /// itself (lowercase, short names), never replaced. `used`: each pattern's id, how often.
    pub fn apply(&self, stmts: &mut [Stmt], declared: &HashSet<String>, used: &mut BTreeMap<String, usize>) {
        if self.list.is_empty() {
            return;
        }
        let mut w = Rewriter { p: self, declared, used };
        walk_stmts(stmts, &mut |e| w.expr(e));
    }
}

/// The functions a site declares (anywhere, in an `if` too), lowercase and short.
pub fn declared_functions<'a>(files: impl IntoIterator<Item = &'a [Stmt]>) -> HashSet<String> {
    fn stmts(list: &[Stmt], out: &mut HashSet<String>) {
        for s in list {
            match &s.s {
                S::Function(f) => {
                    out.insert(short(&f.name));
                    if let Some(b) = &f.body {
                        stmts(b, out);
                    }
                }
                S::If { then, elifs, els, .. } => {
                    stmts(then, out);
                    elifs.iter().for_each(|(_, b)| stmts(b, out));
                    if let Some(b) = els {
                        stmts(b, out);
                    }
                }
                S::While { body, .. } | S::DoWhile { body, .. } | S::For { body, .. } | S::Foreach { body, .. } | S::Block(body) => stmts(body, out),
                S::Namespace { body: Some(b), .. } => stmts(b, out),
                S::Try { body, catches, finally } => {
                    stmts(body, out);
                    catches.iter().for_each(|c| stmts(&c.body, out));
                    if let Some(b) = finally {
                        stmts(b, out);
                    }
                }
                S::Switch { cases, .. } => cases.iter().for_each(|c| stmts(&c.body, out)),
                _ => {}
            }
        }
    }
    let mut out = HashSet::new();
    for f in files {
        stmts(f, &mut out);
    }
    out
}

/// A name as PHP compares it: no leading `\`, lowercase.
fn norm(n: &str) -> String {
    n.trim_start_matches('\\').to_ascii_lowercase()
}

/// The last part of a name, lowercase: `App\split` is `split`.
fn short(n: &str) -> String {
    norm(n).rsplit('\\').next().unwrap_or_default().to_string()
}

fn key_of(e: &Expr) -> Option<String> {
    let name = |e: &Expr| match e {
        Expr::Name(n) => Some(norm(n)),
        _ => None,
    };
    match e {
        Expr::Call { func, .. } => name(func).map(|n| short(&n)),
        Expr::New { class, .. } => name(class).map(|n| format!("new {}", short(&n))),
        Expr::StaticCall { class, name: m, .. } => Some(format!("{}::{}", short(&name(class)?), name(m)?)),
        Expr::MethodCall { name: m, .. } => Some(format!("->{}", name(m)?)),
        // a property read (`Yii::$app->request->isPost`): `.name`, apart from `->name()`
        Expr::Prop { name: m, .. } => Some(format!(".{}", name(m)?)),
        _ => None,
    }
}

// ---------------------------------------------------------------- reading the file

/// A JSON value with the line it starts on.
#[derive(Debug)]
enum Json {
    Str(String),
    /// a number, true, false or null: not used by a pattern
    Other,
    Arr(Vec<(u32, Json)>),
    Obj(Vec<(String, u32, Json)>),
}

struct JsonReader<'a> {
    b: &'a [u8],
    i: usize,
    line: u32,
    depth: usize,
    /// Where the top object's `"patterns": [...]` closes (its `]`), for drafts added to it.
    patterns_close: Option<usize>,
}

impl JsonReader<'_> {
    fn err<T>(&self, msg: &str) -> Result<T, (u32, String)> {
        Err((self.line, msg.to_string()))
    }

    fn space(&mut self) {
        while let Some(&c) = self.b.get(self.i) {
            match c {
                b'\n' => self.line += 1,
                b' ' | b'\t' | b'\r' => {}
                _ => break,
            }
            self.i += 1;
        }
    }

    fn value(&mut self) -> Result<(u32, Json), (u32, String)> {
        self.space();
        let line = self.line;
        // a file of patterns is shallow; deeper is not one (and would run the stack out)
        if self.depth > 64 {
            return self.err("ซ้อนลึกเกิน / nested too deep");
        }
        let v = match self.b.get(self.i) {
            Some(b'"') => Json::Str(self.string()?),
            Some(b'[') => {
                self.i += 1;
                self.depth += 1;
                let mut items = Vec::new();
                self.space();
                if self.b.get(self.i) == Some(&b']') {
                    self.i += 1;
                } else {
                    loop {
                        items.push(self.value()?);
                        self.space();
                        match self.b.get(self.i) {
                            Some(b',') => self.i += 1,
                            Some(b']') => {
                                self.i += 1;
                                break;
                            }
                            _ => return self.err("ต้องมี , หรือ ] / a , or ] expected"),
                        }
                    }
                }
                self.depth -= 1;
                Json::Arr(items)
            }
            Some(b'{') => {
                let top = self.depth == 0;
                self.i += 1;
                self.depth += 1;
                let mut items: Vec<(String, u32, Json)> = Vec::new();
                self.space();
                if self.b.get(self.i) == Some(&b'}') {
                    self.i += 1;
                } else {
                    loop {
                        self.space();
                        let kline = self.line;
                        if self.b.get(self.i) != Some(&b'"') {
                            return self.err("ต้องมีชื่อในเครื่องหมายคำพูด / a name in quotes expected");
                        }
                        let k = self.string()?;
                        if items.iter().any(|(n, ..)| *n == k) {
                            return Err((kline, format!("\"{k}\" ซ้ำ / twice")));
                        }
                        self.space();
                        if self.b.get(self.i) != Some(&b':') {
                            return self.err("ต้องมี : / a : expected");
                        }
                        self.i += 1;
                        let (vline, v) = self.value()?;
                        if top && k == "patterns" && matches!(v, Json::Arr(_)) {
                            self.patterns_close = Some(self.i - 1);
                        }
                        items.push((k, vline, v));
                        self.space();
                        match self.b.get(self.i) {
                            Some(b',') => self.i += 1,
                            Some(b'}') => {
                                self.i += 1;
                                break;
                            }
                            _ => return self.err("ต้องมี , หรือ } / a , or } expected"),
                        }
                    }
                }
                self.depth -= 1;
                Json::Obj(items)
            }
            Some(_) => {
                for w in ["true", "false", "null"] {
                    if self.b[self.i..].starts_with(w.as_bytes()) {
                        self.i += w.len();
                        return Ok((line, Json::Other));
                    }
                }
                let start = self.i;
                while matches!(self.b.get(self.i), Some(b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9')) {
                    self.i += 1;
                }
                if self.i == start {
                    return self.err("ไม่ใช่ JSON / not JSON");
                }
                Json::Other
            }
            None => return self.err("ไฟล์จบก่อน / the file ends too soon"),
        };
        Ok((line, v))
    }

    fn string(&mut self) -> Result<String, (u32, String)> {
        self.i += 1;
        let mut out: Vec<u8> = Vec::new();
        loop {
            let Some(&c) = self.b.get(self.i) else { return self.err("สตริงไม่มีตัวปิด / a string not closed") };
            self.i += 1;
            match c {
                b'"' => break,
                b'\n' => return self.err("ขึ้นบรรทัดใหม่ในสตริง ใช้ \\n / a new line in a string: write \\n"),
                b'\\' => {
                    let Some(&e) = self.b.get(self.i) else { return self.err("สตริงไม่มีตัวปิด / a string not closed") };
                    self.i += 1;
                    match e {
                        b'"' | b'\\' | b'/' => out.push(e),
                        b'n' => out.push(b'\n'),
                        b't' => out.push(b'\t'),
                        b'r' => out.push(b'\r'),
                        b'b' => out.push(8),
                        b'f' => out.push(12),
                        b'u' => {
                            let mut code = self.hex4()?;
                            // a pair of halves is one character
                            if (0xD800..0xDC00).contains(&code) && self.b.get(self.i..self.i + 2) == Some(b"\\u") {
                                self.i += 2;
                                let low = self.hex4()?;
                                if !(0xDC00..0xE000).contains(&low) {
                                    return self.err("\\u ครึ่งหลังผิด / a broken \\u pair");
                                }
                                code = 0x10000 + ((code - 0xD800) << 10) + (low - 0xDC00);
                            }
                            let Some(ch) = char::from_u32(code) else { return self.err("\\u ผิด / a broken \\u") };
                            let mut buf = [0u8; 4];
                            out.extend_from_slice(ch.encode_utf8(&mut buf).as_bytes());
                        }
                        _ => return self.err("\\ ที่ JSON ไม่มี / an escape JSON does not have"),
                    }
                }
                c if c < 0x20 => return self.err("ตัวควบคุมในสตริง / a control character in a string"),
                c => out.push(c),
            }
        }
        String::from_utf8(out).or_else(|_| self.err("ไม่ใช่ UTF-8 / not UTF-8"))
    }

    fn hex4(&mut self) -> Result<u32, (u32, String)> {
        let h = self.b.get(self.i..self.i + 4).and_then(|h| std::str::from_utf8(h).ok()).and_then(|h| u32::from_str_radix(h, 16).ok());
        match h {
            Some(v) => {
                self.i += 4;
                Ok(v)
            }
            None => self.err("\\u ต้องมีเลขฐานสิบหก 4 ตัว / \\u needs four hex digits"),
        }
    }
}

/// Reads a file of patterns (`file` is its name, for what is said). Any fault says its file and
/// line, and none of the file is used.
pub fn read(file: &str, text: &str) -> Result<Vec<Pattern>, String> {
    let at = |line: u32, msg: &str| format!("{file}:{line}: {msg}");
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut r = JsonReader { b: text.as_bytes(), i: 0, line: 1, depth: 0, patterns_close: None };
    let (_, top) = r.value().map_err(|(l, m)| at(l, &m))?;
    r.space();
    if r.i != r.b.len() {
        return Err(at(r.line, "มีของต่อท้าย / more after the end"));
    }
    let Json::Obj(top) = top else { return Err(at(1, "ต้องเป็น { \"patterns\": [...] } / must be { \"patterns\": [...] }")) };
    let mut items = None;
    for (k, line, v) in top {
        match (k.as_str(), v) {
            ("language", Json::Str(l)) if l == "php" => {}
            ("language", _) => return Err(at(line, "language: ตอนนี้มีแต่ \"php\" / only \"php\" today")),
            ("about", Json::Str(_)) => {}
            ("patterns", Json::Arr(a)) => items = Some(a),
            (k, _) => return Err(at(line, &format!("\"{k}\": ไม่รู้จัก (language, about, patterns) / not known"))),
        }
    }
    let Some(items) = items else { return Err(at(1, "ไม่มี \"patterns\" / no \"patterns\"")) };
    let mut out: Vec<Pattern> = Vec::new();
    for (line, item) in items {
        let Json::Obj(fields) = item else { return Err(at(line, "pattern ต้องเป็น { } / a pattern is an object")) };
        let mut id = None;
        let mut when = None;
        let mut then = None;
        let mut why = String::new();
        let mut example = None;
        for (k, kline, v) in fields {
            let text = |v: Json| match v {
                Json::Str(s) => Ok(s),
                _ => Err(at(kline, &format!("\"{k}\" ต้องเป็นสตริง / must be a string"))),
            };
            match k.as_str() {
                "id" => id = Some(text(v)?),
                "when" => when = Some((kline, text(v)?)),
                "then" => then = Some((kline, text(v)?)),
                "why" => why = text(v)?,
                "example" => {
                    let Json::Obj(ex) = v else { return Err(at(kline, "\"example\" ต้องเป็น { \"php\": ..., \"out\": ... } / must be an object")) };
                    let (mut php, mut printed) = (None, None);
                    for (ek, eline, ev) in ex {
                        let Json::Str(s) = ev else { return Err(at(eline, &format!("\"{ek}\" ต้องเป็นสตริง / must be a string"))) };
                        match ek.as_str() {
                            "php" => php = Some(s),
                            "out" => printed = Some(s),
                            _ => return Err(at(eline, &format!("\"{ek}\": ไม่รู้จัก (php, out) / not known"))),
                        }
                    }
                    match (php, printed) {
                        (Some(php), Some(out)) => example = Some(Example { php, out }),
                        _ => return Err(at(kline, "\"example\" ต้องมีทั้ง php และ out / needs both php and out")),
                    }
                }
                _ => return Err(at(kline, &format!("\"{k}\": ไม่รู้จัก (id, when, then, why, example) / not known"))),
            }
        }
        let id = id.filter(|s| !s.trim().is_empty()).ok_or_else(|| at(line, "ไม่มี \"id\" / no \"id\""))?;
        if out.iter().any(|p| p.id == id) {
            return Err(at(line, &format!("id \"{id}\" ซ้ำ / twice")));
        }
        let (wline, when) = when.ok_or_else(|| at(line, &format!("{id}: ไม่มี \"when\" / no \"when\"")))?;
        let (tline, then) = then.ok_or_else(|| at(line, &format!("{id}: ไม่มี \"then\" / no \"then\"")))?;
        if then.trim().is_empty() {
            return Err(at(tline, &format!("{id}: \"then\" ว่าง: เติม PHP ที่ phs มีที่จะใช้แทน / \"then\" is empty: fill in what it becomes")));
        }
        let when = crate::parse::parse_expr(&when, 1).map_err(|e| at(wline, &format!("{id}: when: {}", e.msg)))?;
        let then = crate::parse::parse_expr(&then, 1).map_err(|e| at(tline, &format!("{id}: then: {}", e.msg)))?;
        let in_order = check(&when, &then).map_err(|m| at(wline, &format!("{id}: {m}")))?;
        out.push(Pattern { id, when, then, why, example, at: format!("{file}:{line}"), in_order });
    }
    Ok(out)
}

/// A pattern to be written for a function phs lacks: its name, how many arguments the site's
/// call gives, and where it is (`index.php:6`).
#[derive(Clone, Debug, PartialEq)]
pub struct Draft {
    pub name: String,
    pub args: usize,
    pub at: String,
}

fn json_str(s: &str) -> String {
    let mut o = String::from('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

/// The site's `phs-patterns.json` (`existing`, or none yet) with a pattern added for each draft
/// whose id is not there: `then` left empty for the person to fill (until then the file says
/// so with its line, and the converter stops on it). What is in the file stays as written.
/// Gives the new text and how many were added; a file that is not JSON is not touched.
pub fn add_drafts(existing: Option<&str>, drafts: &[Draft]) -> Result<(String, usize), String> {
    let entry = |d: &Draft| {
        let slots: Vec<String> = (1..=d.args.min(32)).map(|i| format!("$a{i}")).collect();
        format!(
            "    {{\n      \"id\": {},\n      \"when\": {},\n      \"then\": \"\",\n      \"why\": {}\n    }}",
            json_str(&d.name),
            json_str(&format!("{}({})", d.name, slots.join(", "))),
            json_str(&d.at)
        )
    };
    let Some(text) = existing.filter(|t| !t.trim().is_empty()) else {
        let mut seen: Vec<&str> = Vec::new();
        let list: Vec<String> = drafts.iter().filter(|d| !seen.contains(&d.name.as_str()) && { seen.push(&d.name); true }).map(entry).collect();
        let n = list.len();
        return Ok((format!("{{\n  \"language\": \"php\",\n  \"patterns\": [\n{}\n  ]\n}}\n", list.join(",\n")), n));
    };
    let body = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut r = JsonReader { b: body.as_bytes(), i: 0, line: 1, depth: 0, patterns_close: None };
    let (_, top) = r.value().map_err(|(l, m)| format!("{SITE_FILE}:{l}: {m}"))?;
    let (Json::Obj(fields), Some(close)) = (top, r.patterns_close) else {
        return Err(format!("{SITE_FILE}: ไม่มี \"patterns\": [...] / no \"patterns\": [...]"));
    };
    let mut ids: Vec<String> = Vec::new();
    let mut had = 0;
    for (k, _, v) in fields {
        if let (true, Json::Arr(items)) = (k == "patterns", v) {
            had = items.len();
            for (_, it) in items {
                if let Json::Obj(f) = it {
                    for (k, _, v) in f {
                        if let (true, Json::Str(id)) = (k == "id", v) {
                            ids.push(id);
                        }
                    }
                }
            }
        }
    }
    let mut list = Vec::new();
    for d in drafts {
        if !ids.contains(&d.name) {
            ids.push(d.name.clone());
            list.push(entry(d));
        }
    }
    if list.is_empty() {
        return Ok((text.to_string(), 0));
    }
    let skip = text.len() - body.len();
    let at = skip + close;
    // the new ones after the last item, before the `]`
    let before = text[..at].trim_end();
    let sep = if had > 0 { "," } else { "" };
    let out = format!("{before}{sep}\n{}\n  {}", list.join(",\n"), &text[at..]);
    Ok((out, list.len()))
}

/// The slots `when` has (one and rest), in order; checks the pattern's shape. Ok(true): `then`
/// reads every slot once, in the same order.
fn check(when: &Expr, then: &Expr) -> Result<bool, String> {
    if key_of(when).is_none() {
        return Err("when: ต้องเป็นการเรียกฟังก์ชัน, new, Class::method(), ->method() หรือ ->property ที่เขียนชื่อไว้ / must be a call or a property by name".into());
    }
    let mut slots = Vec::new();
    let mut rest = Vec::new();
    slots_of(when, &mut slots, &mut rest)?;
    if rest.iter().any(|n| n == "this") {
        return Err("...$this เป็นช่องไม่ได้ / ...$this cannot be a slot".into());
    }
    let mut used = Vec::new();
    uses_of(then, &rest, &mut used)?;
    // PHP's superglobals are everyone's, never a slot: `then` may keep what it needs in $GLOBALS
    // (mysql_* keeps its connection there) or read $_SESSION.
    // `$__name`: then's own (a closure's parameter or local), never the site's
    used.retain(|n| !SUPERGLOBALS.contains(&n.as_str()) && !n.starts_with("__"));
    for n in &used {
        if !slots.contains(n) && !rest.contains(n) {
            return Err(format!("then: ${n} ไม่มีใน when / ${n} is not in when"));
        }
    }
    let mut order: Vec<String> = Vec::new();
    collect_order(when, &mut order);
    // `$this` and a static property's name are as written, not slots
    order.retain(|n| slots.contains(n) || rest.contains(n));
    Ok(used == order)
}

/// `$name` slots of `when`, and `...$rest` (the last argument only).
fn slots_of(e: &Expr, one: &mut Vec<String>, rest: &mut Vec<String>) -> Result<(), String> {
    // `Yii::$app`: `$app` is the property's name, never a slot
    let mut names: Vec<*const Expr> = Vec::new();
    visit(e, &mut |x, _| {
        if let Expr::StaticProp { name, .. } = x {
            names.push(&**name as *const Expr);
        }
    });
    let mut fault = None;
    let mut f = |e: &Expr, args: Option<&[Arg]>| {
        if let Some(args) = args {
            for (i, a) in args.iter().enumerate() {
                if a.name.is_some() {
                    fault = Some("when: ไม่รับอาร์กิวเมนต์แบบมีชื่อ / no named arguments".to_string());
                }
                if a.spread {
                    match &a.value {
                        Expr::Var(n) if i + 1 == args.len() => rest.push(n.clone()),
                        _ => fault = Some("when: ...$ชื่อ ได้เฉพาะตัวสุดท้าย / ...$name only last".to_string()),
                    }
                }
            }
        }
        if let Expr::Var(n) = e {
            // `$this` in when is the site's `$this` as written (`$this->input->post($k)`)
            if names.contains(&(e as *const Expr)) || n == "this" {
                return;
            }
            if !one.contains(n) && !rest.contains(n) {
                one.push(n.clone());
            }
        }
    };
    visit(e, &mut f);
    match fault {
        Some(m) => Err(m),
        None => {
            one.retain(|n| !rest.contains(n));
            Ok(())
        }
    }
}

/// The slots `then` reads, in order (a rest slot only as `...$rest` in a call).
fn uses_of(e: &Expr, rest: &[String], used: &mut Vec<String>) -> Result<(), String> {
    visit(e, &mut |e: &Expr, _| {
        if let Expr::Var(n) = e {
            used.push(n.clone());
        }
    });
    // a rest slot outside `...` would be an array PHP never had
    let mut bad = None;
    visit(e, &mut |_, args| {
        for a in args.unwrap_or_default() {
            if let Expr::Var(n) = &a.value {
                if rest.contains(n) && !a.spread {
                    bad = Some(format!("then: ${n} ต้องเขียน ...${n} / write ...${n}"));
                }
            }
        }
    });
    match bad {
        Some(m) => Err(m),
        None => Ok(()),
    }
}

fn collect_order(e: &Expr, out: &mut Vec<String>) {
    visit(e, &mut |e: &Expr, _| {
        if let Expr::Var(n) = e {
            out.push(n.clone());
        }
    });
}

/// Every expression of `e`, outer first, left to right; calls get their argument list too.
fn visit(e: &Expr, f: &mut dyn FnMut(&Expr, Option<&[Arg]>)) {
    let args = match e {
        Expr::Call { args, .. } | Expr::New { args, .. } | Expr::StaticCall { args, .. } | Expr::MethodCall { args, .. } => Some(args.as_slice()),
        _ => None,
    };
    f(e, args);
    let mut kids: Vec<&Expr> = Vec::new();
    children(e, &mut kids);
    for k in kids {
        visit(k, f);
    }
}

/// The expressions right inside `e`, in the order PHP runs them (left to right). Statements
/// inside (a closure's body) are not here: a pattern's own code has none.
fn children<'a>(e: &'a Expr, out: &mut Vec<&'a Expr>) {
    match e {
        Expr::Var(_) | Expr::Int(_) | Expr::Float(_) | Expr::Str(_) | Expr::Name(_) | Expr::Shell(_) | Expr::Closure { .. } | Expr::NewClass { .. } => {}
        Expr::VarVar(x) | Expr::CallableRef(x) | Expr::Unary { e: x, .. } | Expr::IncDec { e: x, .. } | Expr::Cast { e: x, .. } | Expr::Empty(x) | Expr::Print(x) | Expr::Include { e: x, .. } | Expr::Clone(x) | Expr::Throw(x) | Expr::YieldFrom(x) | Expr::Ref(x) => out.push(x),
        Expr::Interp(parts) => parts.iter().for_each(|p| {
            if let Part::Expr(x) = p {
                out.push(x)
            }
        }),
        Expr::Array { items, .. } => items.iter().for_each(|i| item(i, out)),
        Expr::List(items) => items.iter().flatten().for_each(|i| item(i, out)),
        Expr::Index { base, index } => {
            out.push(base);
            if let Some(i) = index {
                out.push(i);
            }
        }
        Expr::Prop { base, name, .. } => {
            out.push(base);
            out.push(name);
        }
        Expr::StaticProp { class, name } => {
            out.push(class);
            out.push(name);
        }
        Expr::ClassConst { class, .. } => out.push(class),
        Expr::Call { func, args } => {
            out.push(func);
            args.iter().for_each(|a| out.push(&a.value));
        }
        Expr::MethodCall { obj, name, args, .. } => {
            out.push(obj);
            out.push(name);
            args.iter().for_each(|a| out.push(&a.value));
        }
        Expr::StaticCall { class, name, args } => {
            out.push(class);
            out.push(name);
            args.iter().for_each(|a| out.push(&a.value));
        }
        Expr::New { class, args } => {
            out.push(class);
            args.iter().for_each(|a| out.push(&a.value));
        }
        Expr::Binary { l, r, .. } => {
            out.push(l);
            out.push(r);
        }
        Expr::Assign { target, value, .. } | Expr::AssignRef { target, value } => {
            out.push(target);
            out.push(value);
        }
        Expr::Ternary { cond, then, els } => {
            out.push(cond);
            if let Some(t) = then {
                out.push(t);
            }
            out.push(els);
        }
        Expr::InstanceOf { e, class } => {
            out.push(e);
            out.push(class);
        }
        Expr::Isset(es) => es.iter().for_each(|x| out.push(x)),
        Expr::Exit(x) => {
            if let Some(x) = x {
                out.push(x);
            }
        }
        Expr::Yield { key, value } => {
            if let Some(k) = key {
                out.push(k);
            }
            if let Some(v) = value {
                out.push(v);
            }
        }
        Expr::ArrowFn { body, .. } => out.push(body),
        Expr::Match { subject, arms } => {
            out.push(subject);
            for a in arms {
                if let Some(c) = &a.conds {
                    c.iter().for_each(|x| out.push(x));
                }
                out.push(&a.body);
            }
        }
    }
}

fn item<'a>(i: &'a Item, out: &mut Vec<&'a Expr>) {
    if let Some(k) = &i.key {
        out.push(k);
    }
    out.push(&i.value);
}

// ---------------------------------------------------------------- walking the site's code

/// Calls `f` on every expression at the top of a statement, everywhere in `list` (functions,
/// classes, closures inside too: `f` goes down into each expression itself, and calls
/// [`walk_expr`] for what is below).
fn walk_stmts(list: &mut [Stmt], f: &mut dyn FnMut(&mut Expr)) {
    for s in list {
        walk_stmt(s, f);
    }
}

fn walk_func(func: &mut Func, f: &mut dyn FnMut(&mut Expr)) {
    for p in &mut func.params {
        if let Some(d) = &mut p.default {
            f(d);
        }
    }
    if let Some(b) = &mut func.body {
        walk_stmts(b, f);
    }
}

fn walk_class(c: &mut Class, f: &mut dyn FnMut(&mut Expr)) {
    for m in &mut c.members {
        match m {
            Member::Const { items, .. } => items.iter_mut().for_each(|(_, e)| f(e)),
            Member::Prop { items, .. } => items.iter_mut().for_each(|(_, e)| {
                if let Some(e) = e {
                    f(e)
                }
            }),
            Member::Method { func, .. } => walk_func(func, f),
            Member::Case { value: Some(e), .. } => f(e),
            Member::Case { .. } | Member::TraitUse { .. } => {}
        }
    }
}

fn walk_stmt(s: &mut Stmt, f: &mut dyn FnMut(&mut Expr)) {
    match &mut s.s {
        S::Html(_) | S::Function(_) | S::Class(_) | S::Use { .. } | S::Global(_) | S::Label(_) | S::Goto(_) | S::Halt | S::Nop => {}
        S::Echo(es) => es.iter_mut().for_each(|e| f(e)),
        // what `unset` takes away is a place: only what is inside it is changed
        S::Unset(es) => es.iter_mut().for_each(|e| walk_expr(e, f)),
        S::Expr(e) => f(e),
        S::If { cond, then, elifs, els } => {
            f(cond);
            walk_stmts(then, f);
            for (c, b) in elifs {
                f(c);
                walk_stmts(b, f);
            }
            if let Some(b) = els {
                walk_stmts(b, f);
            }
        }
        S::While { cond, body } | S::DoWhile { body, cond } => {
            f(cond);
            walk_stmts(body, f);
        }
        S::For { init, cond, step, body } => {
            init.iter_mut().chain(cond.iter_mut()).chain(step.iter_mut()).for_each(|e| f(e));
            walk_stmts(body, f);
        }
        S::Foreach { subject, key, value, body, .. } => {
            f(subject);
            if let Some(k) = key {
                f(k);
            }
            f(value);
            walk_stmts(body, f);
        }
        S::Switch { subject, cases } => {
            f(subject);
            for c in cases {
                if let Some(t) = &mut c.test {
                    f(t);
                }
                walk_stmts(&mut c.body, f);
            }
        }
        S::Break(e) | S::Continue(e) | S::Return(e) => {
            if let Some(e) = e {
                f(e);
            }
        }
        S::Namespace { body, .. } => {
            if let Some(b) = body {
                walk_stmts(b, f);
            }
        }
        S::Const(items) | S::Declare(items) => items.iter_mut().for_each(|(_, e)| f(e)),
        S::Try { body, catches, finally } => {
            walk_stmts(body, f);
            for c in catches {
                walk_stmts(&mut c.body, f);
            }
            if let Some(b) = finally {
                walk_stmts(b, f);
            }
        }
        S::StaticVar(items) => items.iter_mut().for_each(|(_, e)| {
            if let Some(e) = e {
                f(e)
            }
        }),
        S::Block(b) => walk_stmts(b, f),
    }
    // declarations: walked here, after the match, so the borrows above are done
    match &mut s.s {
        S::Function(func) => walk_func(func, f),
        S::Class(c) => walk_class(c, f),
        _ => {}
    }
}

/// Calls `f` on each expression right inside `e`, and walks the statements of closures and
/// anonymous classes in it.
fn walk_expr(e: &mut Expr, f: &mut dyn FnMut(&mut Expr)) {
    fn items(list: &mut [Item], f: &mut dyn FnMut(&mut Expr)) {
        for i in list {
            if let Some(k) = &mut i.key {
                f(k);
            }
            f(&mut i.value);
        }
    }
    fn args(list: &mut [Arg], f: &mut dyn FnMut(&mut Expr)) {
        list.iter_mut().for_each(|a| f(&mut a.value));
    }
    match e {
        Expr::Var(_) | Expr::Int(_) | Expr::Float(_) | Expr::Str(_) | Expr::Name(_) | Expr::Shell(_) => {}
        Expr::VarVar(x) | Expr::CallableRef(x) | Expr::Unary { e: x, .. } | Expr::IncDec { e: x, .. } | Expr::Cast { e: x, .. } | Expr::Empty(x) | Expr::Print(x) | Expr::Include { e: x, .. } | Expr::Clone(x) | Expr::Throw(x) | Expr::YieldFrom(x) | Expr::Ref(x) => f(x),
        Expr::Interp(parts) => parts.iter_mut().for_each(|p| {
            if let Part::Expr(x) = p {
                f(x)
            }
        }),
        Expr::Array { items: list, .. } => items(list, f),
        Expr::List(list) => list.iter_mut().flatten().for_each(|i| {
            if let Some(k) = &mut i.key {
                f(k);
            }
            f(&mut i.value);
        }),
        Expr::Index { base, index } => {
            f(base);
            if let Some(i) = index {
                f(i);
            }
        }
        Expr::Prop { base, name, .. } => {
            f(base);
            f(name);
        }
        Expr::StaticProp { class, name } => {
            f(class);
            f(name);
        }
        Expr::ClassConst { class, .. } => f(class),
        Expr::Call { func, args: a } => {
            f(func);
            args(a, f);
        }
        Expr::MethodCall { obj, name, args: a, .. } => {
            f(obj);
            f(name);
            args(a, f);
        }
        Expr::StaticCall { class, name, args: a } => {
            f(class);
            f(name);
            args(a, f);
        }
        Expr::New { class, args: a } => {
            f(class);
            args(a, f);
        }
        Expr::NewClass { class, args: a } => {
            args(a, f);
            walk_class(class, f);
        }
        Expr::Binary { l, r, .. } => {
            f(l);
            f(r);
        }
        Expr::Assign { target, value, .. } | Expr::AssignRef { target, value } => {
            f(target);
            f(value);
        }
        Expr::Ternary { cond, then, els } => {
            f(cond);
            if let Some(t) = then {
                f(t);
            }
            f(els);
        }
        Expr::InstanceOf { e, class } => {
            f(e);
            f(class);
        }
        Expr::Isset(es) => es.iter_mut().for_each(|x| f(x)),
        Expr::Exit(x) => {
            if let Some(x) = x {
                f(x);
            }
        }
        Expr::Yield { key, value } => {
            if let Some(k) = key {
                f(k);
            }
            if let Some(v) = value {
                f(v);
            }
        }
        Expr::Closure { params, body, .. } => {
            for p in params {
                if let Some(d) = &mut p.default {
                    f(d);
                }
            }
            walk_stmts(body, f);
        }
        Expr::ArrowFn { params, body, .. } => {
            for p in params {
                if let Some(d) = &mut p.default {
                    f(d);
                }
            }
            f(body);
        }
        Expr::Match { subject, arms } => {
            f(subject);
            for a in arms {
                if let Some(c) = &mut a.conds {
                    c.iter_mut().for_each(|x| f(x));
                }
                f(&mut a.body);
            }
        }
    }
}

// ---------------------------------------------------------------- matching and replacing

#[derive(Default)]
struct Binds {
    one: HashMap<String, Expr>,
    rest: HashMap<String, Vec<Arg>>,
}

struct Rewriter<'a> {
    p: &'a Patterns,
    declared: &'a HashSet<String>,
    used: &'a mut BTreeMap<String, usize>,
}

impl Rewriter<'_> {
    fn expr(&mut self, e: &mut Expr) {
        match e {
            Expr::Assign { target, value, .. } | Expr::AssignRef { target, value } => {
                self.target(target);
                self.expr(value);
                return;
            }
            Expr::Isset(list) => {
                list.iter_mut().for_each(|t| self.target(t));
                return;
            }
            _ => {}
        }
        if let Some(new) = self.replace(e) {
            *e = new;
            return;
        }
        walk_expr(e, &mut |c| self.expr(c));
    }

    /// A place written to (`=`, `isset`, `unset`, a list): a property pattern never takes its
    /// place (a value cannot be written to); what is inside it is changed as anywhere.
    fn target(&mut self, t: &mut Expr) {
        if matches!(t, Expr::Prop { .. } | Expr::StaticProp { .. } | Expr::Index { .. } | Expr::Var(_) | Expr::List(_) | Expr::Array { .. }) {
            walk_expr(t, &mut |c| self.target_part(c));
        } else {
            self.expr(t);
        }
    }

    /// Inside a place written to: the base of a property or an index stays a place; a key, an
    /// argument, a method's call are values.
    fn target_part(&mut self, c: &mut Expr) {
        if matches!(c, Expr::Prop { .. }) {
            self.target(c);
        } else {
            self.expr(c);
        }
    }

    /// What `e` becomes, when a pattern fits it.
    fn replace(&mut self, e: &Expr) -> Option<Expr> {
        let key = key_of(e)?;
        let idx = self.p.by_key.get(&key)?;
        // a function the site declares itself is the site's, never ours to change
        if matches!(e, Expr::Call { .. }) && self.declared.contains(&key) {
            return None;
        }
        for &i in idx {
            let pat = &self.p.list[i];
            let mut b = Binds::default();
            if !matches(&pat.when, e, &mut b) {
                continue;
            }
            if !pat.in_order && !(b.one.values().all(pure) && b.rest.values().flatten().all(|a| pure(&a.value))) {
                continue;
            }
            // the site's code in the slots: its own patterns too
            for v in b.one.values_mut() {
                self.expr(v);
            }
            for list in b.rest.values_mut() {
                for a in list {
                    self.expr(&mut a.value);
                }
            }
            let mut out = pat.then.clone();
            fill(&mut out, &b);
            *self.used.entry(pat.id.clone()).or_default() += 1;
            return Some(out);
        }
        None
    }
}

/// Code with no effect: reading it twice, or not at all, changes nothing.
fn pure(e: &Expr) -> bool {
    match e {
        Expr::Var(_) | Expr::Int(_) | Expr::Float(_) | Expr::Str(_) | Expr::Name(_) => true,
        Expr::ClassConst { class, .. } => matches!(**class, Expr::Name(_)),
        Expr::Unary { op, e } => matches!(*op, "-" | "+" | "!") && pure(e),
        Expr::Array { items, .. } => items.iter().all(|i| !i.by_ref && !i.spread && i.key.as_ref().is_none_or(pure) && pure(&i.value)),
        _ => false,
    }
}

fn names_equal(a: &str, b: &str) -> bool {
    norm(a) == norm(b)
}

fn matches(p: &Expr, e: &Expr, b: &mut Binds) -> bool {
    match (p, e) {
        (Expr::Var(n), _) if n == "this" => p == e,
        (Expr::Var(n), _) => match b.one.get(n) {
            Some(prev) => prev == e,
            None => {
                b.one.insert(n.clone(), e.clone());
                true
            }
        },
        (Expr::Name(a), Expr::Name(c)) => names_equal(a, c),
        (Expr::Call { func: pf, args: pa }, Expr::Call { func, args }) => matches(pf, func, b) && args_match(pa, args, b),
        (Expr::New { class: pc, args: pa }, Expr::New { class, args }) => matches(pc, class, b) && args_match(pa, args, b),
        (Expr::StaticCall { class: pc, name: pn, args: pa }, Expr::StaticCall { class, name, args }) => matches(pc, class, b) && matches(pn, name, b) && args_match(pa, args, b),
        (Expr::MethodCall { obj: po, name: pn, args: pa, nullsafe: ps }, Expr::MethodCall { obj, name, args, nullsafe }) => ps == nullsafe && matches(po, obj, b) && matches(pn, name, b) && args_match(pa, args, b),
        (Expr::Prop { base: pb, name: pn, nullsafe: ps }, Expr::Prop { base, name, nullsafe }) => ps == nullsafe && matches(pb, base, b) && matches(pn, name, b),
        (Expr::ClassConst { class: pc, name: pn }, Expr::ClassConst { class, name }) => pn == name && matches(pc, class, b),
        (Expr::StaticProp { class: pc, name: pn }, Expr::StaticProp { class, name }) => pn == name && matches(pc, class, b),
        (Expr::Index { base: pb, index: pi }, Expr::Index { base, index }) => {
            matches(pb, base, b)
                && match (pi, index) {
                    (Some(x), Some(y)) => matches(x, y, b),
                    (None, None) => true,
                    _ => false,
                }
        }
        (Expr::Unary { op: po, e: pe }, Expr::Unary { op, e }) => po == op && matches(pe, e, b),
        (Expr::Binary { op: po, l: pl, r: pr }, Expr::Binary { op, l, r }) => po == op && matches(pl, l, b) && matches(pr, r, b),
        (Expr::Array { items: pi, .. }, Expr::Array { items, .. }) => {
            pi.len() == items.len()
                && pi.iter().zip(items).all(|(x, y)| {
                    x.by_ref == y.by_ref
                        && x.spread == y.spread
                        && match (&x.key, &y.key) {
                            (Some(k), Some(l)) => matches(k, l, b),
                            (None, None) => true,
                            _ => false,
                        }
                        && matches(&x.value, &y.value, b)
                })
        }
        _ => p == e,
    }
}

fn args_match(pa: &[Arg], args: &[Arg], b: &mut Binds) -> bool {
    // the site's named or spread arguments: which slot each is cannot be known here
    if args.iter().any(|a| a.name.is_some() || a.spread) {
        return false;
    }
    let rest = match pa.last() {
        Some(Arg { spread: true, value: Expr::Var(n), .. }) => Some(n),
        _ => None,
    };
    let fixed = if rest.is_some() { pa.len() - 1 } else { pa.len() };
    if args.len() < fixed || (rest.is_none() && args.len() != fixed) {
        return false;
    }
    for (p, a) in pa[..fixed].iter().zip(args) {
        if !matches(&p.value, &a.value, b) {
            return false;
        }
    }
    if let Some(n) = rest {
        b.rest.insert(n.clone(), args[fixed..].to_vec());
    }
    true
}

/// Puts the site's code into the slots of a copy of `then`.
fn fill(e: &mut Expr, b: &Binds) {
    if let Expr::Var(n) = e {
        if let Some(v) = b.one.get(n) {
            *e = v.clone();
            return;
        }
    }
    if let Expr::Call { args, .. } | Expr::New { args, .. } | Expr::StaticCall { args, .. } | Expr::MethodCall { args, .. } = e {
        let mut out = Vec::with_capacity(args.len());
        for a in args.drain(..) {
            match (&a.value, a.spread) {
                (Expr::Var(n), true) if b.rest.contains_key(n) => out.extend(b.rest[n].iter().cloned()),
                _ => out.push(a),
            }
        }
        *args = out;
    }
    walk_expr(e, &mut |c| fill(c, b));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::parse;

    fn pats(json: &str) -> Patterns {
        Patterns::new(read("t.json", json).unwrap_or_else(|e| panic!("{e}")))
    }

    fn rewrite(p: &Patterns, php: &str) -> (Vec<Stmt>, BTreeMap<String, usize>) {
        let mut st = parse(php).unwrap();
        let declared = declared_functions([st.as_slice()]);
        let mut used = BTreeMap::new();
        p.apply(&mut st, &declared, &mut used);
        (st, used)
    }

    fn same(a: &str, b: &str) {
        let pa = Patterns::builtin();
        let (got, _) = rewrite(&pa, a);
        assert_eq!(got, parse(b).unwrap(), "{a}");
    }

    #[test]
    fn the_converters_own_file_reads() {
        let p = Patterns::builtin();
        assert!(p.list.len() >= 10, "{}", p.list.len());
        for x in &p.list {
            assert!(!x.why.is_empty() && x.example.is_some(), "{}: why and example", x.id);
        }
    }

    /// Patterns are for what phs::php does not have: a name it has is phs's to run as PHP does;
    /// and what `then` calls, phs must have, or the converted site stops there.
    #[test]
    fn each_replaces_what_phs_lacks_with_what_it_has() {
        for x in &Patterns::builtin().list {
            let Expr::Call { func, .. } = &x.when else { continue };
            let Expr::Name(n) = &**func else { continue };
            assert!(!phs::php::f::knows(n) && phs::php::rt::own_function(&norm(n)).is_none(), "{}: phs has {n} already", x.id);
            visit(&x.then, &mut |e, _| {
                if let Expr::Call { func, .. } = e {
                    if let Expr::Name(c) = &**func {
                        assert!(phs::php::f::knows(c) || phs::php::rt::own_function(&norm(c)).is_some(), "{}: then calls {c}, which phs does not have", x.id);
                    }
                }
            });
        }
    }

    /// Each example is caught by its own pattern (not another's, not by none).
    #[test]
    fn each_example_is_its_own() {
        let p = Patterns::builtin();
        for x in &p.list {
            let ex = x.example.as_ref().unwrap();
            let (_, used) = rewrite(&p, &format!("<?php function main() {{\n{}\n}}", ex.php));
            assert!(used.get(&x.id).copied().unwrap_or(0) >= 1, "{}: its example is not caught by it ({used:?})", x.id);
        }
    }

    #[test]
    fn slots_take_the_sites_code() {
        same("<?php $a = ereg('^[0-9]+$', $s);", "<?php $a = preg_match(\"\\x01\" . '^[0-9]+$' . \"\\x01\", $s) ? 1 : false;");
        // the case of the name, a leading \, nested calls
        same("<?php \\EREG(trim($p), split(',', $s)[0]);", "<?php preg_match(\"\\x01\" . trim($p) . \"\\x01\", preg_split(\"\\x01\" . ',' . \"\\x01\", $s)[0]) ? 1 : false;");
        // the rest of the arguments
        same("<?php split(',', $s, 3);", "<?php preg_split(\"\\x01\" . ',' . \"\\x01\", $s, 3);");
        // in a closure, a class, a default value
        same(
            "<?php class A { const X = 1; function f($x = 1) { return function () use ($s) { return is_real($s); }; } }",
            "<?php class A { const X = 1; function f($x = 1) { return function () use ($s) { return is_float($s); }; } }",
        );
    }

    #[test]
    fn a_function_the_site_declares_is_left_alone() {
        let php = "<?php if (!function_exists('split')) { function split($p, $s) { return explode($p, $s); } }\n$a = split(',', $s);";
        let (got, used) = rewrite(&Patterns::builtin(), php);
        assert_eq!(got, parse(php).unwrap());
        assert!(used.is_empty());
    }

    #[test]
    fn a_slot_read_twice_takes_only_code_without_effects() {
        let p = pats(r#"{"patterns": [{"id": "sq", "when": "sq($x)", "then": "$x * $x"}]}"#);
        let (got, used) = rewrite(&p, "<?php $a = sq($b); $c = sq(f());");
        assert_eq!(got, parse("<?php $a = $b * $b; $c = sq(f());").unwrap());
        assert_eq!(used.get("sq"), Some(&1));
        // swapped: the same
        let p = pats(r#"{"patterns": [{"id": "sw", "when": "sw($a, $b)", "then": "g($b, $a)"}]}"#);
        let (got, _) = rewrite(&p, "<?php sw(1, $x); sw(f(), 2);");
        assert_eq!(got, parse("<?php g($x, 1); sw(f(), 2);").unwrap());
    }

    #[test]
    fn what_a_pattern_wrote_is_not_matched_again() {
        let p = pats(r#"{"patterns": [{"id": "loop", "when": "f($x)", "then": "f(f($x))"}]}"#);
        let (got, used) = rewrite(&p, "<?php f(1);");
        assert_eq!(got, parse("<?php f(f(1));").unwrap());
        assert_eq!(used.get("loop"), Some(&1));
    }

    #[test]
    fn named_or_spread_arguments_of_the_site_are_not_guessed() {
        let (got, used) = rewrite(&Patterns::builtin(), "<?php split(...$a); split(pattern: ',', string: $s);");
        assert_eq!(got, parse("<?php split(...$a); split(pattern: ',', string: $s);").unwrap());
        assert!(used.is_empty());
    }

    #[test]
    fn a_site_pattern_comes_first() {
        let dir = std::env::temp_dir().join(format!("phs-patterns-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(SITE_FILE), r#"{"patterns": [{"id": "mine", "when": "is_real($x)", "then": "is_numeric($x)"}]}"#).unwrap();
        let p = Patterns::for_site(&dir, Platform::Pure).unwrap();
        let (got, used) = rewrite(&p, "<?php is_real($a);");
        assert_eq!(got, parse("<?php is_numeric($a);").unwrap());
        assert_eq!(used.get("mine"), Some(&1));
        std::fs::write(dir.join(SITE_FILE), "{\n  \"patterns\": [\n    {\"id\": \"x\", \"when\": \"f(\"}\n  ]\n}").unwrap();
        let e = Patterns::for_site(&dir, Platform::Pure).unwrap_err();
        assert!(e.starts_with("phs-patterns.json:3:"), "{e}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_wrong_file_says_where() {
        let cases = [
            ("{\"patterns\": [\n{\"id\": \"a\", \"when\": \"f()\", \"then\": \"\"}]}", "t.json:2: a: \"then\" ว่าง"),
            ("{\"patterns\": [\n{\"id\": \"a\", \"when\": \"f($x)\", \"then\": \"g($y)\"}]}", "t.json:2: a: then: $y ไม่มีใน when"),
            ("{\"patterns\": [\n{\"id\": \"a\", \"when\": \"$x + 1\", \"then\": \"g($x)\"}]}", "t.json:2: a: when: ต้องเป็นการเรียก"),
            ("{\"patterns\": [\n{\"id\": \"a\", \"when\": \"f(...$r, $x)\", \"then\": \"g($x)\"}]}", "t.json:2: a: when: ...$ชื่อ ได้เฉพาะตัวสุดท้าย"),
            ("{\"patterns\": [\n{\"id\": \"a\", \"when\": \"f(...$r)\", \"then\": \"g($r)\"}]}", "t.json:2: a: then: $r ต้องเขียน ...$r"),
            ("{\"patterns\": [\n{\"id\": \"a\", \"wen\": \"f()\"}]}", "t.json:2: \"wen\": ไม่รู้จัก"),
            ("{\"patterns\": [{\"id\": \"a\", \"when\": \"f()\", \"then\": \"g()\"},\n{\"id\": \"a\", \"when\": \"f()\", \"then\": \"g()\"}]}", "t.json:2: id \"a\" ซ้ำ"),
            ("{\"patterns\": [\n\n  {\"id\": \"a\",, }]}", "t.json:3: ต้องมีชื่อในเครื่องหมายคำพูด"),
            ("{\"patterns\": []} x", "t.json:1: มีของต่อท้าย"),
            ("[]", "t.json:1: ต้องเป็น {"),
        ];
        for (json, want) in cases {
            let e = read("t.json", json).unwrap_err();
            assert!(e.starts_with(want), "{json}\n  said: {e}\n  want: {want}");
        }
        // deep nesting is refused, not a stack overflow
        let deep = format!("{{\"about\": {}{}}}", "[".repeat(10_000), "]".repeat(10_000));
        assert!(read("t.json", &deep).unwrap_err().contains("ลึกเกิน"));
    }

    #[test]
    fn drafts_go_into_the_sites_file() {
        let d = |n: &str, a: usize, at: &str| Draft { name: n.into(), args: a, at: at.into() };
        // a new file: each name once; readable, and then says the empty `then` with its line
        let (t, n) = add_drafts(None, &[d("mysql_query", 2, "index.php:6"), d("mysql_query", 1, "a.php:1"), d("each", 1, "b\\\"x.php:2")]).unwrap();
        assert_eq!(n, 2);
        let e = read(SITE_FILE, &t).unwrap_err();
        assert!(e.starts_with("phs-patterns.json:7: mysql_query: \"then\" ว่าง"), "{e}\n{t}");
        // filled in, it is used
        let filled = t.replacen("\"then\": \"\"", "\"then\": \"is_null($a1)\"", 2);
        let list = read(SITE_FILE, &filled).unwrap();
        assert_eq!(list.iter().map(|p| p.id.as_str()).collect::<Vec<_>>(), ["mysql_query", "each"]);
        assert_eq!(list[1].why, "b\\\"x.php:2");
        // added to it again: only what is not there, what the person wrote kept
        let (t2, n) = add_drafts(Some(&filled), &[d("mysql_query", 2, "c.php:1"), d("ereg_x", 0, "c.php:2")]).unwrap();
        assert_eq!(n, 1);
        assert!(t2.starts_with(&filled[..filled.rfind(']').unwrap() - 4]), "{t2}");
        assert!(t2.contains("\"when\": \"ereg_x()\"") && t2.contains("is_null($a1)"));
        let (t3, n) = add_drafts(Some(&t2), &[d("ereg_x", 0, "c.php:2")]).unwrap();
        assert_eq!((n, t3.as_str()), (0, t2.as_str()));
        // an empty list, a BOM, other keys kept
        let (t4, _) = add_drafts(Some("\u{feff}{\"about\": \"x\", \"patterns\": []}"), &[d("f", 1, "a:1")]).unwrap();
        assert!(t4.starts_with("\u{feff}{\"about\": \"x\", \"patterns\": [\n    {"), "{t4}");
        assert!(read(SITE_FILE, &t4).unwrap_err().contains("\"then\" ว่าง"));
        // not JSON, or no list: not touched, said where
        assert!(add_drafts(Some("{\n\"patterns\": [,]}"), &[d("f", 0, "")]).unwrap_err().starts_with("phs-patterns.json:2:"));
        assert!(add_drafts(Some("{\"x\": 1}"), &[d("f", 0, "")]).unwrap_err().contains("ไม่มี \"patterns\""));
    }

    #[test]
    fn a_big_site_is_one_pass() {
        // 20,000 calls, 1,000 nested deep in concatenation: once each, quickly
        let mut php = String::from("<?php\n");
        for i in 0..20_000 {
            php.push_str(&format!("$a{i} = is_real($b{i});\n"));
        }
        php.push_str("$x = ");
        for _ in 0..1_000 {
            php.push_str("is_real($y) . ");
        }
        php.push_str("'';\n");
        let t = std::time::Instant::now();
        let (_, used) = rewrite(&Patterns::builtin(), &php);
        assert_eq!(used.get("is_real"), Some(&21_000));
        assert!(t.elapsed().as_secs() < 5, "{:?}", t.elapsed());
    }
}
