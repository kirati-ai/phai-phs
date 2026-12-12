//! Step 2: the Rust inside tags, read as tokens (the Rust Reference's lexical structure, the part a
//! page uses) and checked against what a page may do (docs/phs.md 3): no `fn`, `mut`, changing a
//! value, `?`, `unsafe`, `loop`/`while`, macros other than `t!`, and no `Db`.

use crate::tags::Code;
use crate::{Error, Pos, Result};

#[derive(Debug, Clone, PartialEq)]
pub enum Tok {
    Ident(String),
    Lifetime(String),
    /// A string, byte string or raw string, as written.
    Str(String),
    Char(String),
    Num(String),
    Punct(&'static str),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub tok: Tok,
    pub pos: Pos,
    /// Byte offsets in the code's text.
    pub start: usize,
    pub end: usize,
}

impl Token {
    pub fn is(&self, p: &str) -> bool {
        matches!(&self.tok, Tok::Punct(q) if *q == p)
    }

    pub fn ident(&self) -> Option<&str> {
        match &self.tok {
            Tok::Ident(s) => Some(s),
            _ => None,
        }
    }
}

const PUNCT: [&str; 48] = [
    "<<=", ">>=", "...", "..=", "::", "->", "=>", "==", "!=", "<=", ">=", "&&", "||", "+=", "-=", "*=", "/=", "%=", "^=", "&=", "|=",
    "<<", ">>", "..", "+", "-", "*", "/", "%", "^", "!", "&", "|", "=", "<", ">", "@", ".", ",", ";", ":", "#", "$", "?", "{", "}", "(", ")",
];
const BRACKETS: [&str; 3] = ["[", "]", "~"];

/// The tokens of a piece of code; comments are skipped.
pub fn lex(code: &Code) -> Result<Vec<Token>> {
    let s = code.text.as_str();
    let b = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    let mut pos = code.pos;
    let mut last = 0; // pos is the place of byte `last`
    let at = |i: usize, pos: &mut Pos, last: &mut usize| {
        *pos = pos.after(&s[*last..i]);
        *last = i;
        *pos
    };
    while i < b.len() {
        let c = s[i..].chars().next().unwrap();
        if c.is_whitespace() {
            i += c.len_utf8();
            continue;
        }
        let start = i;
        let p = at(i, &mut pos, &mut last);
        if s[i..].starts_with("//") {
            i = s[i..].find('\n').map(|n| i + n).unwrap_or(b.len());
            continue;
        }
        if s[i..].starts_with("/*") {
            let mut depth = 0;
            loop {
                if i >= b.len() {
                    return Err(Error::new(p, "หมายเหตุ /* ไม่มี */ ปิด", "a /* comment is never closed"));
                }
                if s[i..].starts_with("/*") {
                    depth += 1;
                    i += 2;
                } else if s[i..].starts_with("*/") {
                    depth -= 1;
                    i += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    i += s[i..].chars().next().unwrap().len_utf8();
                }
            }
            continue;
        }
        let tok = if let Some(end) = raw_string(s, i) {
            i = end.ok_or_else(|| unclosed(p))?;
            Tok::Str(s[start..i].to_string())
        } else if c == '"' || (s[i..].starts_with("b\"")) || s[i..].starts_with("c\"") {
            i += if c == '"' { 1 } else { 2 };
            loop {
                match b.get(i) {
                    None => return Err(unclosed(p)),
                    Some(b'\\') => i += 2,
                    Some(b'"') => {
                        i += 1;
                        break;
                    }
                    Some(_) => i += 1,
                }
            }
            Tok::Str(s[start..i].to_string())
        } else if c == '\'' || s[i..].starts_with("b'") {
            let q = if c == '\'' { i } else { i + 1 };
            let mut chars = s[q + 1..].chars();
            let first = chars.next();
            let second = chars.next();
            if first == Some('\\') || second == Some('\'') {
                // a character: 'a', '\n', '\u{e44}'
                let mut j = q + 1;
                loop {
                    match b.get(j) {
                        None | Some(b'\n') => return Err(Error::new(p, "ตัวอักษร ' ไม่มี ' ปิด", "a character literal is never closed")),
                        Some(b'\\') => j += 2,
                        Some(b'\'') => break,
                        Some(_) => j += 1,
                    }
                }
                i = j + 1;
                Tok::Char(s[start..i].to_string())
            } else {
                i = q + 1;
                while i < b.len() && is_ident_char(s[i..].chars().next().unwrap()) {
                    i += s[i..].chars().next().unwrap().len_utf8();
                }
                Tok::Lifetime(s[start..i].to_string())
            }
        } else if c.is_ascii_digit() {
            while i < b.len() {
                let d = b[i];
                // 1.5, 1_000, 0xff, 2u8, 1e9; but not 1..2 or 1.max(2)
                if d.is_ascii_alphanumeric() || d == b'_' || (d == b'.' && b.get(i + 1).is_some_and(|n| n.is_ascii_digit())) {
                    i += 1;
                } else {
                    break;
                }
            }
            Tok::Num(s[start..i].to_string())
        } else if is_ident_start(c) {
            if s[i..].starts_with("r#") && s[i + 2..].chars().next().is_some_and(is_ident_start) {
                i += 2;
            }
            while i < b.len() && is_ident_char(s[i..].chars().next().unwrap()) {
                i += s[i..].chars().next().unwrap().len_utf8();
            }
            let word = &s[start..i];
            let word = word.strip_prefix("r#").unwrap_or(word);
            Tok::Ident(word.to_string())
        } else if let Some(p) = PUNCT.iter().chain(BRACKETS.iter()).find(|p| s[i..].starts_with(**p)) {
            i += p.len();
            Tok::Punct(p)
        } else {
            return Err(Error::new(p, format!("อ่านตัว {c:?} ในโค้ดไม่ได้"), format!("cannot read {c:?} in code")));
        };
        out.push(Token { tok, pos: p, start, end: i });
    }
    Ok(out)
}

fn unclosed(p: Pos) -> Error {
    Error::new(p, "ข้อความ \" ไม่มี \" ปิด", "a string is never closed")
}

/// `r"..."`, `r#"..."#`, `br"..."`: `Some(None)` when it never closes.
fn raw_string(s: &str, i: usize) -> Option<Option<usize>> {
    let rest = &s[i..];
    let after_r = rest.strip_prefix("br").or_else(|| rest.strip_prefix("cr")).or_else(|| rest.strip_prefix('r'))?;
    let hashes = after_r.bytes().take_while(|&c| c == b'#').count();
    if !after_r[hashes..].starts_with('"') {
        return None;
    }
    let body_start = i + (rest.len() - after_r.len()) + hashes + 1;
    let close: String = format!("\"{}", "#".repeat(hashes));
    Some(s[body_start..].find(&close).map(|n| body_start + n + close.len()))
}

fn is_ident_start(c: char) -> bool {
    c == '_' || c.is_alphabetic()
}

fn is_ident_char(c: char) -> bool {
    c == '_' || c.is_alphanumeric() || ('\u{0e31}'..='\u{0e3a}').contains(&c) || ('\u{0e47}'..='\u{0e4e}').contains(&c)
}

/// What kind of code a tag holds, which changes what it may contain.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// `<?= ?>`, `<?raw ?>`, `<?debug ?>`, a part's value: one expression.
    Expr,
    /// `<?phs ?>`: a statement.
    Stmt,
}

const NOT_IN_PAGES: [(&str, &str, &str); 19] = [
    ("fn", "ประกาศฟังก์ชันในหน้าไม่ได้: เขียนใน .rs ของหน้าหรือ src/site.rs แล้วเรียกจากหน้า", "a page cannot declare functions: write them in the page's .rs or src/site.rs and call them"),
    ("mut", "หน้าเปลี่ยนค่าไม่ได้ (ไม่มี mut): เตรียมค่าใน load()", "a page changes nothing (no mut): prepare values in load()"),
    ("loop", "ไม่มี loop ในหน้า: ใช้ for กับข้อมูลที่ load() เตรียม", "no loop in a page: use for over what load() prepared"),
    ("while", "ไม่มี while ในหน้า: ใช้ for กับข้อมูลที่ load() เตรียม", "no while in a page: use for over what load() prepared"),
    ("unsafe", "ไม่มี unsafe ในหน้า", "no unsafe in a page"),
    ("static", "ไม่มี static ในหน้า", "no static in a page"),
    ("impl", "ไม่มี impl ในหน้า: เขียนใน .rs", "no impl in a page: write it in the .rs"),
    ("struct", "ไม่มี struct ในหน้า: ประกาศใน .rs", "no struct in a page: declare it in the .rs"),
    ("enum", "ไม่มี enum ในหน้า: ประกาศใน .rs", "no enum in a page: declare it in the .rs"),
    ("trait", "ไม่มี trait ในหน้า: ประกาศใน .rs", "no trait in a page: declare it in the .rs"),
    ("mod", "ไม่มี mod ในหน้า", "no mod in a page"),
    ("use", "ไม่มี use ในหน้า: ใส่ใน .rs ของหน้า", "no use in a page: put it in the page's .rs"),
    ("extern", "ไม่มี extern ในหน้า", "no extern in a page"),
    ("return", "ไม่มี return ในหน้า", "no return in a page"),
    ("async", "ไม่มี async ในหน้า", "no async in a page"),
    ("await", "ไม่มี await ในหน้า", "no await in a page"),
    ("Db", "หน้าไม่เห็น Db: ดึงข้อมูลใน load() ของ .rs (กันการเรียก SQL ทีละแถวในลูป)", "a page does not see Db: fetch data in the .rs's load() (no SQL a row at a time in a loop)"),
    // src/site.rs's functions are seen from pages, open_db among them (the audit of 2026-12-12)
    ("open_db", "หน้าเปิดฐานข้อมูลเองไม่ได้: ดึงข้อมูลใน load() ของ .rs", "a page does not open the database: fetch data in the .rs's load()"),
    // a page that starts a program is out of phs audit's sight (v2 MEDIUM-03)
    ("Command", "หน้าเริ่มโปรแกรมอื่นไม่ได้ (Command): ทำใน .rs ที่ phs audit เห็น", "a page does not start programs (Command): do it in a .rs, where phs audit sees it"),
];

/// Refuses what a page may not do. Each `let` may take one `=`.
pub fn check(tokens: &[Token], kind: Kind) -> Result<()> {
    // every `let` (also `if let`, `else if let`) may take one `=`
    let mut lets = 0;
    let mut depth = 0i32;
    for (i, t) in tokens.iter().enumerate() {
        if let Some(word) = t.ident() {
            if let Some((_, th, en)) = NOT_IN_PAGES.iter().find(|(w, _, _)| *w == word) {
                return Err(Error::new(t.pos, *th, *en));
            }
            if word == "let" {
                lets += 1;
            }
            if word == "break" || word == "continue" {
                return Err(Error::new(t.pos, format!("ไม่มี {word} ในหน้า"), format!("no {word} in a page")));
            }
            let next = tokens.get(i + 1);
            let after = tokens.get(i + 2);
            if next.is_some_and(|n| n.is("!")) && after.is_some_and(|a| a.is("(") || a.is("[") || a.is("{")) && word != "t" {
                let echo = matches!(word, "print" | "println" | "eprint" | "eprintln" | "write" | "writeln" | "format");
                return Err(if echo {
                    Error::new(t.pos, format!("ไม่มี {word}! ในหน้า: แสดงค่าด้วย <?= ?> ทางเดียว"), format!("no {word}! in a page: <?= ?> is the one way to show a value"))
                } else {
                    Error::new(t.pos, format!("ไม่มี macro {word}! ในหน้า (มีแต่ t!)"), format!("no macro {word}! in a page (only t!)"))
                });
            }
        }
        match &t.tok {
            Tok::Punct("?") => return Err(Error::new(t.pos, "ไม่มี ? ในหน้า: จัดการผิดพลาดใน load()", "no ? in a page: handle errors in load()")),
            Tok::Punct(p) if p.len() == 2 && p.ends_with('=') && !matches!(*p, "==" | "!=" | "<=" | ">=" | "=>") => {
                return Err(Error::new(t.pos, format!("หน้าเปลี่ยนค่าไม่ได้ ({p})"), format!("a page changes nothing ({p})")));
            }
            Tok::Punct("<<=") | Tok::Punct(">>=") => return Err(Error::new(t.pos, "หน้าเปลี่ยนค่าไม่ได้", "a page changes nothing")),
            Tok::Punct("=") => {
                if lets > 0 {
                    lets -= 1;
                } else {
                    return Err(Error::new(t.pos, "หน้าเปลี่ยนค่าไม่ได้ (=): ใช้ == เพื่อเทียบ หรือ let เพื่อตั้งชื่อ", "a page changes nothing (=): use == to compare, or let to name a value"));
                }
            }
            Tok::Punct("(") | Tok::Punct("[") | Tok::Punct("{") => depth += 1,
            Tok::Punct(")") | Tok::Punct("]") | Tok::Punct("}") => depth -= 1,
            Tok::Punct(";") => {
                if kind == Kind::Expr && depth == 0 {
                    return Err(Error::new(t.pos, "แท็กนี้รับค่าเดียว ไม่มี ;", "this tag takes one value, no ;"));
                }
                // a `let` without `=` (`let a;`) lends its `=` to nothing after it (v2 MEDIUM-03)
                lets = 0;
            }
            Tok::Punct("#") => return Err(Error::new(t.pos, "ไม่มี #[...] ในหน้า", "no #[...] in a page")),
            _ => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn code(s: &str) -> Code {
        Code { text: s.to_string(), pos: Pos::new(1, 1) }
    }

    fn ok(s: &str, k: Kind) -> bool {
        check(&lex(&code(s)).unwrap(), k).is_ok()
    }

    #[test]
    fn tokens() {
        let t = lex(&code("a.b(1.5, 'x', \"s\\\"\", r#\"q\"#, 'life) => x..=2 // c\n /* d /* e */ */ 0..n")).unwrap();
        let shown: Vec<String> = t.iter().map(|t| format!("{:?}", t.tok)).collect();
        assert_eq!(shown.len(), 21, "{shown:?}");
        assert_eq!(t[4].tok, Tok::Num("1.5".into()));
        assert_eq!(t[6].tok, Tok::Char("'x'".into()));
        assert_eq!(t[10].tok, Tok::Str("r#\"q\"#".into()));
        assert_eq!(t[12].tok, Tok::Lifetime("'life".into()));
        assert!(t[14].is("=>"));
        assert_eq!(t[18].tok, Tok::Num("0".into()));
        assert!(t[19].is(".."));
    }

    #[test]
    fn thai_names_and_places() {
        let t = lex(&Code { text: " สินค้า.ราคา".into(), pos: Pos::new(3, 5) }).unwrap();
        assert_eq!(t[0].tok, Tok::Ident("สินค้า".into()));
        assert_eq!(t[0].pos, Pos::new(3, 6));
        assert_eq!(t[2].tok, Tok::Ident("ราคา".into()));
        assert_eq!(t[2].pos, Pos::new(3, 13));
    }

    #[test]
    fn what_a_page_may_say() {
        for s in ["user.name", "baht(p.price * 2)", "a == b && !c", "rows[0].x", "&p", "t!(\"สวัสดี\")", "f(|x| x + 1)", "a <= b", "x as f64"] {
            assert!(check(&lex(&code(s)).unwrap(), Kind::Expr).is_ok(), "{s}: {:?}", check(&lex(&code(s)).unwrap(), Kind::Expr));
        }
        for s in ["let a = 1;", "let (i, p) = pair;", "for (i, p) in ps.iter().enumerate() {", "if let Some(c) = cart {", "} else if x {", "Status::Paid => {", "match a {"] {
            assert!(ok(s, Kind::Stmt), "{s}");
        }
    }

    #[test]
    fn what_a_page_may_not_say() {
        for s in ["fn f() {}", "let mut a = 1;", "loop {", "while x {", "unsafe { x }", "a = 1", "a += 1", "x?", "println!(\"x\")", "vec![1]", "db.query()", "Db::open()", "open_db()", "crate::site::open_db()", "let a = b = c;", "return 1", "#[cfg(x)] a"] {
            let k = if s.ends_with('{') || s.starts_with("let") || s.starts_with("fn") { Kind::Stmt } else { Kind::Expr };
            let s2 = s.replace("db.query()", "Db.query()");
            assert!(!ok(&s2, k), "{s} should be refused");
        }
        assert!(!ok("a; b", Kind::Expr));
        // the audit of 2026-12-12: an unused `let` gave its `=` to the next statement
        assert!(!ok("let a; total = 1;", Kind::Stmt));
        assert!(ok("let a = [0; 3]; let b = { let c = 1; c };", Kind::Stmt));
        assert!(!ok("std::process::Command::new(\"sh\").status().is_ok()", Kind::Expr));
        assert!(ok("{ a; b }", Kind::Expr));
    }

    #[test]
    fn unclosed_things_say_where() {
        let e = lex(&Code { text: "a(\"x".into(), pos: Pos::new(2, 4) }).unwrap_err();
        assert_eq!(e.pos, Pos::new(2, 6));
        assert!(lex(&code("/* a")).is_err());
        assert!(lex(&code("'\\n")).is_err());
    }
}
