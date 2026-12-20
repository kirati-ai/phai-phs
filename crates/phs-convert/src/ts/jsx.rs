//! JSX (`.tsx`, `.jsx`) lowered to calls of the factory, as the classic JSX transform does:
//! `<a href={u}>x</a>` is `React.createElement("a", { href: u }, "x")`. Written from the JSX
//! specification (facebook.github.io/jsx) and React's rules for text children (lines trimmed,
//! blank lines dropped, joined by one space) and character references.

use super::lex::{skip_balanced, Lexer, K};

struct Cur<'a> {
    src: &'a str,
    b: &'a [u8],
    pos: usize,
}

impl<'a> Cur<'a> {
    fn space(&mut self) {
        loop {
            while self.pos < self.b.len() && (self.b[self.pos] as char).is_ascii_whitespace() {
                self.pos += 1;
            }
            // Comments are allowed between attributes.
            if self.src[self.pos..].starts_with("//") {
                self.pos = self.src[self.pos..].find('\n').map(|i| self.pos + i).unwrap_or(self.b.len());
            } else if self.src[self.pos..].starts_with("/*") {
                self.pos = self.src[self.pos + 2..].find("*/").map(|i| self.pos + 2 + i + 2).unwrap_or(self.b.len());
            } else {
                break;
            }
        }
    }

    fn peek(&self) -> Option<u8> {
        self.b.get(self.pos).copied()
    }

    fn eat(&mut self, c: u8) -> bool {
        if self.peek() == Some(c) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    /// A JSX identifier: an IdentifierName that may hold `-`.
    fn ident(&mut self) -> Option<&'a str> {
        let start = self.pos;
        while self.pos < self.b.len() {
            let ch = self.src[self.pos..].chars().next().unwrap();
            if ch.is_alphanumeric() || ch == '_' || ch == '$' || ch == '-' {
                self.pos += ch.len_utf8();
            } else {
                break;
            }
        }
        (self.pos > start).then(|| &self.src[start..self.pos])
    }

    /// An element name: `a`, `a-b`, `ns:a`, `A.B.C`.
    fn name(&mut self) -> Option<String> {
        let mut s = self.ident()?.to_string();
        if self.peek() == Some(b':') {
            self.pos += 1;
            s.push(':');
            s.push_str(self.ident()?);
            return Some(s);
        }
        while self.peek() == Some(b'.') {
            self.pos += 1;
            s.push('.');
            s.push_str(self.ident()?);
        }
        Some(s)
    }

    /// `{ ... }` starting at the `{`: the range inside the braces, read with the lexer.
    fn braces(&mut self) -> Option<(usize, usize)> {
        let open_at = self.pos;
        let mut lx = Lexer::new(self.src);
        lx.reset_to(open_at);
        let open = lx.next();
        if open.k != K::Punct || open.text(self.src) != "{" {
            return None;
        }
        let close = skip_balanced(&mut lx, open, true)?;
        self.pos = close.end;
        Some((open_at + 1, close.start))
    }
}

/// What a lowered element becomes, given the factory names and the way to make the JavaScript
/// of an expression written in braces (the eraser, which may meet JSX again inside).
pub struct Lower<'f> {
    pub factory: &'f str,
    pub fragment: &'f str,
    pub expr: &'f dyn Fn(&str) -> String,
}

/// The end of the element that starts at `pos` (a `<`), or `None` when it is not one.
pub fn skip_element(src: &str, pos: usize) -> Option<usize> {
    let mut c = Cur { src, b: src.as_bytes(), pos };
    element(&mut c, None).map(|_| c.pos)
}

/// The element at `pos` as JavaScript, and where it ends.
pub fn lower_element(src: &str, pos: usize, l: &Lower) -> Option<(usize, String)> {
    let mut c = Cur { src, b: src.as_bytes(), pos };
    let js = element(&mut c, Some(l))?;
    Some((c.pos, js))
}

/// Reads one element (at `<`). With `l`, returns its JavaScript; without, only checks it.
fn element(c: &mut Cur, l: Option<&Lower>) -> Option<String> {
    if !c.eat(b'<') {
        return None;
    }
    c.space();
    // A fragment: <> ... </>
    if c.eat(b'>') {
        let children = children(c, l, None)?;
        let tag = l.map(|l| l.fragment.to_string()).unwrap_or_default();
        return Some(make(l, &tag, None, &children));
    }
    let name = c.name()?;
    let mut props: Vec<String> = Vec::new();
    loop {
        c.space();
        match c.peek()? {
            b'/' => {
                c.pos += 1;
                c.space();
                if !c.eat(b'>') {
                    return None;
                }
                return Some(make(l, &tag_of(&name), Some(&props), &[]));
            }
            b'>' => {
                c.pos += 1;
                let children = children(c, l, Some(&name))?;
                return Some(make(l, &tag_of(&name), Some(&props), &children));
            }
            b'{' => {
                // {...spread}
                let (a, b) = c.braces()?;
                let inner = c.src[a..b].trim_start();
                let rest = inner.strip_prefix("...")?;
                if let Some(l) = l {
                    props.push(format!("...{}", (l.expr)(rest)));
                }
            }
            _ => {
                let attr = {
                    let mut s = c.ident()?.to_string();
                    if c.peek() == Some(b':') {
                        c.pos += 1;
                        s.push(':');
                        s.push_str(c.ident()?);
                    }
                    s
                };
                c.space();
                let value = if c.eat(b'=') {
                    c.space();
                    match c.peek()? {
                        q @ (b'"' | b'\'') => {
                            c.pos += 1;
                            let start = c.pos;
                            let end = c.src[start..].find(q as char).map(|i| start + i)?;
                            c.pos = end + 1;
                            js_string(&decode_entities(&c.src[start..end]))
                        }
                        b'{' => {
                            let (a, b) = c.braces()?;
                            match l {
                                Some(l) => (l.expr)(&c.src[a..b]),
                                None => String::new(),
                            }
                        }
                        b'<' => element(c, l)?,
                        _ => return None,
                    }
                } else {
                    "true".to_string()
                };
                if l.is_some() {
                    props.push(format!("{}: {}", prop_key(&attr), value));
                }
            }
        }
    }
}

/// Children up to the closing tag (`</name>` or `</>`).
fn children(c: &mut Cur, l: Option<&Lower>, name: Option<&str>) -> Option<Vec<String>> {
    let mut out = Vec::new();
    loop {
        let start = c.pos;
        while c.pos < c.b.len() && c.b[c.pos] != b'<' && c.b[c.pos] != b'{' {
            c.pos += 1;
        }
        if c.pos > start {
            let t = clean_text(&c.src[start..c.pos]);
            if !t.is_empty() {
                out.push(js_string(&decode_entities(&t)));
            }
        }
        match c.peek()? {
            b'{' => {
                let (a, b) = c.braces()?;
                let inner = &c.src[a..b];
                if !is_empty_expression(inner) {
                    if let Some(l) = l {
                        let inner = inner.trim_start();
                        if let Some(rest) = inner.strip_prefix("...") {
                            out.push(format!("...{}", (l.expr)(rest)));
                        } else {
                            out.push((l.expr)(inner));
                        }
                    }
                }
            }
            b'<' => {
                let save = c.pos;
                c.pos += 1;
                c.space();
                if c.eat(b'/') {
                    c.space();
                    match name {
                        None => {}
                        Some(n) => {
                            let got = c.name()?;
                            if got != n {
                                return None;
                            }
                        }
                    }
                    c.space();
                    if !c.eat(b'>') {
                        return None;
                    }
                    return Some(out);
                }
                c.pos = save;
                out.push(element(c, l)?);
            }
            _ => return None,
        }
    }
}

/// `{}` or `{/* a comment */}`: no child.
fn is_empty_expression(s: &str) -> bool {
    let mut lx = Lexer::new(s);
    lx.next().k == K::Eof
}

fn tag_of(name: &str) -> String {
    let first = name.chars().next().unwrap_or('a');
    if name.contains(':') || name.contains('-') || (first.is_lowercase() && !name.contains('.')) {
        js_string(name)
    } else {
        name.to_string()
    }
}

fn prop_key(attr: &str) -> String {
    let plain = attr.chars().enumerate().all(|(i, ch)| ch.is_alphanumeric() && !(i == 0 && ch.is_ascii_digit()) || ch == '_' || ch == '$');
    if plain {
        attr.to_string()
    } else {
        js_string(attr)
    }
}

fn make(l: Option<&Lower>, tag: &str, props: Option<&[String]>, children: &[String]) -> String {
    let Some(l) = l else { return String::new() };
    let mut s = format!("{}({}, ", l.factory, tag);
    match props {
        Some(p) if !p.is_empty() => {
            s.push_str("{ ");
            s.push_str(&p.join(", "));
            s.push_str(" }");
        }
        _ => s.push_str("null"),
    }
    for ch in children {
        s.push_str(", ");
        s.push_str(ch);
    }
    s.push(')');
    s
}

/// React's rule for text between tags: each line trimmed (the first only at its end, the last
/// only at its start), lines with nothing left dropped, the rest joined by one space.
fn clean_text(text: &str) -> String {
    let lines: Vec<&str> = text.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l)).collect();
    let last_non_empty = lines.iter().rposition(|l| !l.trim().is_empty());
    let mut s = String::new();
    for (i, line) in lines.iter().enumerate() {
        let line = line.replace('\t', " ");
        let mut t: &str = &line;
        if i != 0 {
            t = t.trim_start_matches(' ');
        }
        if i != lines.len() - 1 {
            t = t.trim_end_matches(' ');
        }
        if !t.is_empty() {
            s.push_str(t);
            if Some(i) != last_non_empty {
                s.push(' ');
            }
        }
    }
    s
}

/// HTML character references in JSX text and attribute strings.
fn decode_entities(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    const NAMED: &[(&str, char)] = &[
        ("amp", '&'),
        ("lt", '<'),
        ("gt", '>'),
        ("quot", '"'),
        ("apos", '\''),
        ("nbsp", '\u{a0}'),
        ("copy", '©'),
        ("reg", '®'),
        ("trade", '™'),
        ("hellip", '…'),
        ("mdash", '—'),
        ("ndash", '–'),
        ("laquo", '«'),
        ("raquo", '»'),
        ("lsquo", '‘'),
        ("rsquo", '’'),
        ("ldquo", '“'),
        ("rdquo", '”'),
        ("bull", '•'),
        ("middot", '·'),
        ("times", '×'),
        ("divide", '÷'),
        ("deg", '°'),
        ("plusmn", '±'),
        ("euro", '€'),
        ("pound", '£'),
        ("yen", '¥'),
        ("cent", '¢'),
        ("sect", '§'),
        ("para", '¶'),
        ("larr", '←'),
        ("rarr", '→'),
        ("uarr", '↑'),
        ("darr", '↓'),
        ("check", '✓'),
        ("zwj", '\u{200d}'),
        ("zwnj", '\u{200c}'),
        ("shy", '\u{ad}'),
    ];
    let mut out = String::new();
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        let after = &rest[i + 1..];
        let decoded = after.find(';').filter(|&j| j > 0 && j <= 10).and_then(|j| {
            let name = &after[..j];
            let ch = if let Some(num) = name.strip_prefix('#') {
                let n = if let Some(h) = num.strip_prefix('x').or_else(|| num.strip_prefix('X')) {
                    u32::from_str_radix(h, 16).ok()
                } else {
                    num.parse::<u32>().ok()
                };
                n.and_then(char::from_u32)
            } else {
                NAMED.iter().find(|(n, _)| *n == name).map(|(_, c)| *c)
            };
            ch.map(|ch| (ch, j))
        });
        match decoded {
            Some((ch, j)) => {
                out.push(ch);
                rest = &after[j + 1..];
            }
            None => {
                out.push('&');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// A JavaScript string literal of `s`.
pub fn js_string(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for ch in s.chars() {
        match ch {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            '\u{2028}' => o.push_str("\\u2028"),
            '\u{2029}' => o.push_str("\\u2029"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\x{:02x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}
