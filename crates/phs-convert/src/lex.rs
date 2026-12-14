//! PHP's words (the language's lexical grammar, PHP 8): the HTML around the code, `<?php`, `<?=` and
//! `?>`, variables, names (`\Phai\Core\Db`), numbers, strings - single-quoted, double-quoted and
//! heredoc with what is put into them (`"$a[0] {$b->c}"`), nowdoc - casts, and every operator.
//!
//! What if: a file that does not start with `<?php` (a template: HTML first); `?>` ends a `//`
//! comment; the newline right after `?>` is PHP's, not the page's; `#[` is an attribute, `#` alone a
//! comment; a heredoc's closing word indented (PHP 7.3: that much taken off every line); `<?xml` is
//! HTML (short tags are off); words in Thai or any UTF-8 in names; CRLF files; a file that ends inside
//! a string or a comment is said, with its line.

/// Something put into a double-quoted string or a heredoc.
#[derive(Clone, Debug, PartialEq)]
pub enum Part {
    /// Words as they are (escapes already undone).
    Lit(String),
    /// `$name`, `$name[0]`, `$name[key]`, `$name[$i]`, `$name->prop`.
    Var { name: String, then: Option<Simple> },
    /// `{$...}` or `${...}`: PHP code, read by the parser.
    Code { code: String, line: u32, dollar_brace: bool },
}

/// What may follow a variable put simply into a string.
#[derive(Clone, Debug, PartialEq)]
pub enum Simple {
    /// `[0]`, `[-1]`, `[key]` (a word: the string `key`).
    Key(String, bool),
    /// `[$i]`.
    VarKey(String),
    /// `->name`.
    Prop(String),
}

#[derive(Clone, Debug, PartialEq)]
pub enum T {
    /// HTML outside the code.
    Html(String),
    /// `<?=`.
    OpenEcho,
    /// `?>`: also the end of a statement.
    Close,
    /// `$name` (without the `$`).
    Var(String),
    /// A word or a name: `foreach`, `Db`, `\PDO`, `Phai\Core\App`, `namespace\x`.
    Name(String),
    Int(String),
    Float(String),
    /// A string without anything put into it.
    Str(String),
    /// A string with things put into it.
    Tmpl(Vec<Part>),
    /// `(int)`, `(string)`... the type in lower case, as PHP names it (`int`, `float`, `bool`, `string`,
    /// `array`, `object`, `unset`, `binary`).
    Cast(String),
    Op(&'static str),
    /// `` `command` ``.
    Shell(String),
    Eof,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Token {
    pub t: T,
    pub line: u32,
}

/// Where reading stopped, and why.
#[derive(Clone, Debug, PartialEq)]
pub struct Error {
    pub line: u32,
    pub msg: String,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "line {}: {}", self.line, self.msg)
    }
}

/// Operators, the longest first.
const OPS: &[&str] = &[
    "<=>", "**=", "...", "<<=", ">>=", "===", "!==", "??=", "?->", "++", "--", "->", "=>", "::", "==", "!=", "<>", "<=", ">=", "&&", "||", "??", "+=", "-=", "*=", "/=", ".=", "%=", "&=",
    "|=", "^=", "<<", ">>", "**", "#[", "+", "-", "*", "/", "%", "=", "<", ">", "!", ".", ",", ";", "(", ")", "[", "]", "{", "}", "?", ":", "&", "|", "^", "~", "@", "$", "\\",
];

const CASTS: &[(&str, &str)] = &[
    ("int", "int"),
    ("integer", "int"),
    ("bool", "bool"),
    ("boolean", "bool"),
    ("float", "float"),
    ("double", "float"),
    ("real", "float"),
    ("string", "string"),
    ("binary", "string"),
    ("array", "array"),
    ("object", "object"),
    ("unset", "unset"),
];

fn ident_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_' || b >= 0x80
}

fn ident_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b >= 0x80
}

struct Lexer<'a> {
    s: &'a str,
    b: &'a [u8],
    i: usize,
    line: u32,
    out: Vec<Token>,
}

/// A whole file's words: it starts in HTML, as PHP reads a file.
pub fn lex(src: &str) -> Result<Vec<Token>, Error> {
    // `#!/usr/bin/env php` on the first line (a command-line script): PHP's CLI skips it, so it is
    // never sent out (its line break too); what follows keeps its line numbers
    if let Some(rest) = src.strip_prefix("#!") {
        if let Some(nl) = rest.find('\n') {
            return lex_from(&rest[nl + 1..], true, 2);
        }
        return Ok(Vec::new());
    }
    lex_from(src, true, 1)
}

/// PHP code alone (what is inside `{$...}` of a string), from `line`.
pub fn lex_code(src: &str, line: u32) -> Result<Vec<Token>, Error> {
    lex_from(src, false, line)
}

fn lex_from(src: &str, html_first: bool, line: u32) -> Result<Vec<Token>, Error> {
    // a byte-order mark is not the page's
    let src = src.strip_prefix('\u{feff}').unwrap_or(src);
    let mut l = Lexer { s: src, b: src.as_bytes(), i: 0, line, out: Vec::new() };
    if html_first {
        l.html()?;
    }
    while l.i < l.b.len() {
        if l.code()? {
            l.html()?;
        }
    }
    l.out.push(Token { t: T::Eof, line: l.line });
    Ok(l.out)
}

impl<'a> Lexer<'a> {
    fn err<X>(&self, msg: impl Into<String>) -> Result<X, Error> {
        Err(Error { line: self.line, msg: msg.into() })
    }

    fn push(&mut self, t: T, line: u32) {
        self.out.push(Token { t, line });
    }

    fn lines_in(&mut self, from: usize, to: usize) {
        self.line += self.b[from..to].iter().filter(|c| **c == b'\n').count() as u32;
    }

    fn starts_ci(&self, at: usize, word: &str) -> bool {
        self.b.len() >= at + word.len() && self.b[at..at + word.len()].eq_ignore_ascii_case(word.as_bytes())
    }

    /// HTML up to `<?php` or `<?=`; then the code's mode.
    fn html(&mut self) -> Result<(), Error> {
        let start = self.i;
        let line = self.line;
        let mut j = self.i;
        loop {
            let Some(k) = self.s[j..].find("<?") else {
                j = self.b.len();
                break;
            };
            let at = j + k;
            if self.starts_ci(at, "<?php") && self.b.get(at + 5).is_none_or(|c| c.is_ascii_whitespace()) {
                self.flush_html(start, at, line);
                self.i = at + 5;
                // the one whitespace after <?php is the tag's
                if self.b.get(self.i) == Some(&b'\r') && self.b.get(self.i + 1) == Some(&b'\n') {
                    self.i += 2;
                    self.line += 1;
                } else if let Some(c) = self.b.get(self.i).filter(|c| c.is_ascii_whitespace()) {
                    if *c == b'\n' {
                        self.line += 1;
                    }
                    self.i += 1;
                }
                return Ok(());
            }
            if self.b.get(at + 2) == Some(&b'=') {
                self.flush_html(start, at, line);
                self.i = at + 3;
                let l = self.line;
                self.push(T::OpenEcho, l);
                return Ok(());
            }
            j = at + 2;
        }
        self.flush_html(start, j, line);
        self.i = j;
        Ok(())
    }

    fn flush_html(&mut self, from: usize, to: usize, line: u32) {
        if to > from {
            let text = self.s[from..to].to_string();
            self.lines_in(from, to);
            self.push(T::Html(text), line);
        }
    }

    /// Code up to `?>` (true: HTML follows) or the end.
    fn code(&mut self) -> Result<bool, Error> {
        while self.i < self.b.len() {
            let c = self.b[self.i];
            let line = self.line;
            match c {
                b'\n' => {
                    self.line += 1;
                    self.i += 1;
                }
                b' ' | b'\t' | b'\r' | 0x0b | 0x0c => self.i += 1,
                b'?' if self.b.get(self.i + 1) == Some(&b'>') => {
                    self.i += 2;
                    // the newline right after ?> is PHP's
                    if self.b.get(self.i) == Some(&b'\n') {
                        self.i += 1;
                        self.line += 1;
                    } else if self.b.get(self.i) == Some(&b'\r') && self.b.get(self.i + 1) == Some(&b'\n') {
                        self.i += 2;
                        self.line += 1;
                    }
                    self.push(T::Close, line);
                    return Ok(true);
                }
                b'#' if self.b.get(self.i + 1) == Some(&b'[') => {
                    self.i += 2;
                    self.push(T::Op("#["), line);
                }
                b'#' => self.line_comment(),
                b'/' if self.b.get(self.i + 1) == Some(&b'/') => self.line_comment(),
                b'/' if self.b.get(self.i + 1) == Some(&b'*') => {
                    let Some(end) = self.s[self.i + 2..].find("*/") else { return self.err("a /* comment that never ends") };
                    let to = self.i + 2 + end + 2;
                    self.lines_in(self.i, to);
                    self.i = to;
                }
                b'$' if self.b.get(self.i + 1).is_some_and(|c| ident_start(*c)) => {
                    let from = self.i + 1;
                    let mut j = from;
                    while j < self.b.len() && ident_char(self.b[j]) {
                        j += 1;
                    }
                    self.push(T::Var(self.s[from..j].to_string()), line);
                    self.i = j;
                }
                b'\'' => {
                    let s = self.single()?;
                    self.push(T::Str(s), line);
                }
                b'"' => {
                    self.i += 1;
                    let parts = self.template(Some(b'"'))?;
                    self.push(tmpl(parts), line);
                }
                b'`' => {
                    let Some(end) = self.s[self.i + 1..].find('`') else { return self.err("a ` that never ends") };
                    let text = self.s[self.i + 1..self.i + 1 + end].to_string();
                    let to = self.i + end + 2;
                    self.lines_in(self.i, to);
                    self.i = to;
                    self.push(T::Shell(text), line);
                }
                b'<' if self.s[self.i..].starts_with("<<<") => self.heredoc()?,
                b'0'..=b'9' => self.number(),
                b'.' if self.b.get(self.i + 1).is_some_and(|c| c.is_ascii_digit()) => self.number(),
                b'(' if self.cast() => {}
                b'\\' if self.b.get(self.i + 1).is_some_and(|c| ident_start(*c)) => self.name(),
                c if ident_start(c) => self.name(),
                _ => {
                    let rest = &self.s[self.i..];
                    match OPS.iter().find(|o| rest.starts_with(**o)) {
                        Some(op) => {
                            self.i += op.len();
                            self.push(T::Op(op), line);
                        }
                        None => {
                            let ch = rest.chars().next().unwrap_or(' ');
                            return self.err(format!("{ch:?} is not PHP"));
                        }
                    }
                }
            }
        }
        Ok(false)
    }

    /// `//` or `#` to the end of the line, or to `?>`.
    fn line_comment(&mut self) {
        while self.i < self.b.len() {
            match self.b[self.i] {
                b'\n' => return,
                b'?' if self.b.get(self.i + 1) == Some(&b'>') => return,
                _ => self.i += 1,
            }
        }
    }

    /// A word or a qualified name.
    fn name(&mut self) {
        let line = self.line;
        let from = self.i;
        let mut j = self.i;
        if self.b[j] == b'\\' {
            j += 1;
        }
        loop {
            while j < self.b.len() && ident_char(self.b[j]) {
                j += 1;
            }
            if self.b.get(j) == Some(&b'\\') && self.b.get(j + 1).is_some_and(|c| ident_start(*c)) {
                j += 1;
                continue;
            }
            break;
        }
        self.push(T::Name(self.s[from..j].to_string()), line);
        self.i = j;
    }

    fn number(&mut self) {
        let line = self.line;
        let from = self.i;
        let b = self.b;
        let mut j = self.i;
        let radix = if b[j] == b'0' && matches!(b.get(j + 1), Some(b'x' | b'X' | b'b' | b'B' | b'o' | b'O')) { Some(b[j + 1].to_ascii_lowercase()) } else { None };
        if radix.is_some() {
            j += 2;
            while j < b.len() && (b[j].is_ascii_hexdigit() || b[j] == b'_') {
                j += 1;
            }
            self.i = j;
            self.push(T::Int(self.s[from..j].to_string()), line);
            return;
        }
        let mut float = false;
        while j < b.len() && (b[j].is_ascii_digit() || b[j] == b'_') {
            j += 1;
        }
        if b.get(j) == Some(&b'.') && b.get(j + 1).is_none_or(|c| c.is_ascii_digit() || !(*c == b'.')) && !(b.get(j + 1).is_some_and(|c| ident_start(*c))) {
            // `1.` and `1.5` are numbers; `1..` is not PHP; `1.e3` is
            float = true;
            j += 1;
            while j < b.len() && (b[j].is_ascii_digit() || b[j] == b'_') {
                j += 1;
            }
        }
        if matches!(b.get(j), Some(b'e' | b'E')) {
            let mut k = j + 1;
            if matches!(b.get(k), Some(b'+' | b'-')) {
                k += 1;
            }
            if b.get(k).is_some_and(|c| c.is_ascii_digit()) {
                float = true;
                j = k;
                while j < b.len() && (b[j].is_ascii_digit() || b[j] == b'_') {
                    j += 1;
                }
            }
        }
        self.i = j;
        let text = self.s[from..j].to_string();
        self.push(if float { T::Float(text) } else { T::Int(text) }, line);
    }

    /// `(int)`, `( string )`... a cast; anything else is a parenthesis.
    fn cast(&mut self) -> bool {
        let b = self.b;
        let mut j = self.i + 1;
        while matches!(b.get(j), Some(b' ' | b'\t')) {
            j += 1;
        }
        let from = j;
        while b.get(j).is_some_and(|c| c.is_ascii_alphabetic()) {
            j += 1;
        }
        let word = self.s[from..j].to_ascii_lowercase();
        while matches!(b.get(j), Some(b' ' | b'\t')) {
            j += 1;
        }
        if b.get(j) != Some(&b')') {
            return false;
        }
        let Some((_, t)) = CASTS.iter().find(|(w, _)| *w == word) else { return false };
        let line = self.line;
        self.i = j + 1;
        self.push(T::Cast(t.to_string()), line);
        true
    }

    /// `'...'`: only `\\` and `\'` are escapes.
    fn single(&mut self) -> Result<String, Error> {
        let mut out = String::new();
        let mut j = self.i + 1;
        let mut from = j;
        while j < self.b.len() {
            match self.b[j] {
                b'\\' if matches!(self.b.get(j + 1), Some(b'\\' | b'\'')) => {
                    out.push_str(&self.s[from..j]);
                    out.push(self.b[j + 1] as char);
                    j += 2;
                    from = j;
                }
                b'\'' => {
                    out.push_str(&self.s[from..j]);
                    self.lines_in(self.i, j);
                    self.i = j + 1;
                    return Ok(out);
                }
                _ => j += 1,
            }
        }
        self.err("a ' string that never ends")
    }

    /// A double-quoted string's or a heredoc's inside, to `end` (`"`), or all of `self.s` when None.
    fn template(&mut self, end: Option<u8>) -> Result<Vec<Part>, Error> {
        let mut parts = Vec::new();
        let mut lit = String::new();
        let b = self.b;
        while self.i < b.len() {
            let c = b[self.i];
            if Some(c) == end {
                self.i += 1;
                if !lit.is_empty() {
                    parts.push(Part::Lit(lit));
                }
                return Ok(parts);
            }
            match c {
                b'\\' => {
                    self.i += 1;
                    let Some(&e) = b.get(self.i) else { break };
                    self.i += 1;
                    match e {
                        b'n' => lit.push('\n'),
                        b't' => lit.push('\t'),
                        b'r' => lit.push('\r'),
                        b'v' => lit.push('\x0b'),
                        b'e' => lit.push('\x1b'),
                        b'f' => lit.push('\x0c'),
                        b'\\' => lit.push('\\'),
                        b'$' => lit.push('$'),
                        b'"' if end == Some(b'"') => lit.push('"'),
                        b'0'..=b'7' => {
                            let mut v = (e - b'0') as u32;
                            for _ in 0..2 {
                                match b.get(self.i) {
                                    Some(d @ b'0'..=b'7') => {
                                        v = v * 8 + (d - b'0') as u32;
                                        self.i += 1;
                                    }
                                    _ => break,
                                }
                            }
                            push_byte(&mut lit, (v & 0xff) as u8);
                        }
                        b'x' if b.get(self.i).is_some_and(|d| d.is_ascii_hexdigit()) => {
                            let mut v = 0u32;
                            for _ in 0..2 {
                                match b.get(self.i).and_then(|d| (*d as char).to_digit(16)) {
                                    Some(d) => {
                                        v = v * 16 + d;
                                        self.i += 1;
                                    }
                                    None => break,
                                }
                            }
                            push_byte(&mut lit, v as u8);
                        }
                        b'u' if b.get(self.i) == Some(&b'{') => {
                            let Some(close) = self.s[self.i..].find('}') else { return self.err("\\u{ that never ends") };
                            let hex = &self.s[self.i + 1..self.i + close];
                            match u32::from_str_radix(hex, 16).ok().and_then(char::from_u32) {
                                Some(ch) => lit.push(ch),
                                None => return self.err(format!("\\u{{{hex}}} is not a character")),
                            }
                            self.i += close + 1;
                        }
                        _ => {
                            // not an escape: both stay
                            lit.push('\\');
                            self.i -= 1;
                        }
                    }
                }
                b'$' if b.get(self.i + 1).is_some_and(|c| ident_start(*c)) => {
                    if !lit.is_empty() {
                        parts.push(Part::Lit(std::mem::take(&mut lit)));
                    }
                    parts.push(self.simple_var()?);
                }
                b'$' if b.get(self.i + 1) == Some(&b'{') => {
                    if !lit.is_empty() {
                        parts.push(Part::Lit(std::mem::take(&mut lit)));
                    }
                    let line = self.line;
                    let code = self.braced(self.i + 1)?;
                    parts.push(Part::Code { code, line, dollar_brace: true });
                }
                b'{' if b.get(self.i + 1) == Some(&b'$') => {
                    if !lit.is_empty() {
                        parts.push(Part::Lit(std::mem::take(&mut lit)));
                    }
                    let line = self.line;
                    let code = self.braced(self.i)?;
                    parts.push(Part::Code { code, line, dollar_brace: false });
                }
                _ => {
                    // a whole character, as written
                    let ch_len = utf8_len(c);
                    let to = (self.i + ch_len).min(b.len());
                    if c == b'\n' {
                        self.line += 1;
                    }
                    lit.push_str(&self.s[self.i..to]);
                    self.i = to;
                }
            }
        }
        if end.is_some() {
            return self.err("a \" string that never ends");
        }
        if !lit.is_empty() {
            parts.push(Part::Lit(lit));
        }
        Ok(parts)
    }

    /// `$name` and what may follow it simply.
    fn simple_var(&mut self) -> Result<Part, Error> {
        let b = self.b;
        let from = self.i + 1;
        let mut j = from;
        while j < b.len() && ident_char(b[j]) {
            j += 1;
        }
        let name = self.s[from..j].to_string();
        self.i = j;
        let mut then = None;
        if b.get(j) == Some(&b'[') {
            let mut k = j + 1;
            let neg = b.get(k) == Some(&b'-');
            if neg {
                k += 1;
            }
            let start = k;
            if b.get(k) == Some(&b'$') {
                k += 1;
                let vs = k;
                while k < b.len() && ident_char(b[k]) {
                    k += 1;
                }
                if b.get(k) == Some(&b']') && k > vs {
                    then = Some(Simple::VarKey(self.s[vs..k].to_string()));
                    self.i = k + 1;
                }
            } else {
                while k < b.len() && ident_char(b[k]) {
                    k += 1;
                }
                if b.get(k) == Some(&b']') && k > start {
                    let key = &self.s[start..k];
                    let number = key.bytes().all(|c| c.is_ascii_digit());
                    let key = if neg { format!("-{key}") } else { key.to_string() };
                    then = Some(Simple::Key(key, number));
                    self.i = k + 1;
                }
            }
        } else if b.get(j) == Some(&b'-') && b.get(j + 1) == Some(&b'>') && b.get(j + 2).is_some_and(|c| ident_start(*c)) {
            let mut k = j + 2;
            let start = k;
            while k < b.len() && ident_char(b[k]) {
                k += 1;
            }
            then = Some(Simple::Prop(self.s[start..k].to_string()));
            self.i = k;
        }
        Ok(Part::Var { name, then })
    }

    /// From the `{` at `open` to its `}`: the code between (strings inside skipped whole).
    fn braced(&mut self, open: usize) -> Result<String, Error> {
        let b = self.b;
        let mut depth = 0usize;
        let mut j = open;
        while j < b.len() {
            match b[j] {
                b'{' => depth += 1,
                b'}' => {
                    depth -= 1;
                    if depth == 0 {
                        let code = self.s[open + 1..j].to_string();
                        self.lines_in(self.i, j);
                        self.i = j + 1;
                        return Ok(code);
                    }
                }
                q @ (b'\'' | b'"') => {
                    j += 1;
                    while j < b.len() && b[j] != q {
                        if b[j] == b'\\' {
                            j += 1;
                        }
                        j += 1;
                    }
                }
                _ => {}
            }
            j += 1;
        }
        self.err("a { in a string that never ends")
    }

    /// `<<<ID` (heredoc) or `<<<'ID'` (nowdoc) to the line that closes it.
    fn heredoc(&mut self) -> Result<(), Error> {
        let line = self.line;
        let b = self.b;
        let mut j = self.i + 3;
        while matches!(b.get(j), Some(b' ' | b'\t')) {
            j += 1;
        }
        let quote = match b.get(j) {
            Some(q @ (b'\'' | b'"')) => {
                j += 1;
                Some(*q)
            }
            _ => None,
        };
        let from = j;
        while j < b.len() && ident_char(b[j]) {
            j += 1;
        }
        let id = self.s[from..j].to_string();
        if id.is_empty() {
            return self.err("<<< without its name");
        }
        if quote.is_some() {
            j += 1;
        }
        // the rest of the line
        if b.get(j) == Some(&b'\r') {
            j += 1;
        }
        if b.get(j) != Some(&b'\n') {
            return self.err(format!("<<<{id} must end its line"));
        }
        j += 1;
        let body_start = j;
        // the closing line: spaces, the name, then not a name's letter
        let mut k = body_start;
        let (body_end, close_end, indent) = loop {
            if k > b.len() {
                return self.err(format!("<<<{id} never closed"));
            }
            let line_end = self.s[k..].find('\n').map(|e| k + e).unwrap_or(b.len());
            let text = &self.s[k..line_end];
            let trimmed = text.trim_start_matches([' ', '\t']);
            if trimmed.starts_with(id.as_str()) && trimmed.as_bytes().get(id.len()).is_none_or(|c| !ident_char(*c)) {
                let indent = text.len() - trimmed.len();
                let end = if k > body_start { k - 1 } else { k };
                // CRLF: its \r is not the text's
                let end = if end > body_start && b[end - 1] == b'\r' { end - 1 } else { end };
                break (end, k + indent + id.len(), indent);
            }
            if line_end >= b.len() {
                return self.err(format!("<<<{id} never closed"));
            }
            k = line_end + 1;
        };
        let raw = if body_end > body_start { &self.s[body_start..body_end] } else { "" };
        // the closing word's indentation taken off every line
        let body: String = if indent > 0 { raw.split('\n').map(|l| l.get(indent.min(l.len() - l.trim_start_matches([' ', '\t']).len())..).unwrap_or("")).collect::<Vec<_>>().join("\n") } else { raw.to_string() };
        let t = if quote == Some(b'\'') {
            T::Str(body)
        } else {
            let mut sub = Lexer { s: &body, b: body.as_bytes(), i: 0, line: line + 1, out: Vec::new() };
            tmpl(sub.template(None)?)
        };
        self.lines_in(self.i, close_end);
        self.i = close_end;
        self.push(t, line);
        Ok(())
    }
}

fn tmpl(parts: Vec<Part>) -> T {
    match parts.as_slice() {
        [] => T::Str(String::new()),
        [Part::Lit(s)] => T::Str(s.clone()),
        _ => T::Tmpl(parts),
    }
}

/// A byte from `\x..` or `\0..`: as the character when it is ASCII; above that, PHP's string is
/// bytes and ours is text, so the Latin-1 character stands for it (rare in a web site's code).
/// A byte an escape gave (`\xff`, `\377`): ASCII as it is, any other as a character of its own in
/// Unicode's last private-use plane (U+10FF00 + byte), which no PHP source holds, so the code writer
/// puts the bytes back together ([`raw_bytes`]): UTF-8 they spell is text (`"\xe0\xb8\x81"` is ก,
/// as in PHP), else a string of bytes.
fn push_byte(s: &mut String, v: u8) {
    if v < 0x80 {
        s.push(v as char);
    } else {
        s.push(char::from_u32(RAW + v as u32).unwrap_or('\u{fffd}'));
    }
}

const RAW: u32 = 0x10_FF00;

/// The bytes of a literal the lexer read: `Some` when it holds bytes an escape gave
/// ([`push_byte`]), its characters as UTF-8 and those bytes as themselves.
pub fn raw_bytes(s: &str) -> Option<Vec<u8>> {
    if !s.chars().any(|c| (RAW + 0x80..=RAW + 0xff).contains(&(c as u32))) {
        return None;
    }
    let mut out = Vec::with_capacity(s.len());
    for c in s.chars() {
        match c as u32 {
            n @ 0x10_FF80..=0x10_FFFF => out.push((n - RAW) as u8),
            _ => out.extend_from_slice(c.encode_utf8(&mut [0; 4]).as_bytes()),
        }
    }
    Some(out)
}

fn utf8_len(first: u8) -> usize {
    match first {
        0x00..=0x7f => 1,
        0xc0..=0xdf => 2,
        0xe0..=0xef => 3,
        0xf0..=0xf7 => 4,
        _ => 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ts(src: &str) -> Vec<T> {
        lex(src).unwrap().into_iter().map(|t| t.t).collect()
    }

    #[test]
    fn html_code_and_echo() {
        let t = ts("<p>a</p>\n<?= e($x) ?>\n<b>\r\n<?php if ($y): ?>ok<?php endif ?>");
        assert_eq!(t[0], T::Html("<p>a</p>\n".into()));
        assert_eq!(t[1], T::OpenEcho);
        assert_eq!(t[2], T::Name("e".into()));
        assert_eq!(t[5], T::Op(")"));
        assert_eq!(t[6], T::Close);
        assert_eq!(t[7], T::Html("<b>\r\n".into()), "the newline after ?> is PHP's");
        assert!(t.contains(&T::Html("ok".into())) && t.contains(&T::Name("endif".into())));
        assert_eq!(ts("<?xml version?>"), vec![T::Html("<?xml version?>".into()), T::Eof], "short tags are off");
    }

    #[test]
    fn words_of_code() {
        let t = ts("<?php\n$a = \\Phai\\Core\\Db::one('x\\'y\\\\z') ?? (int) $b ?-> c; # note ?>\n<?php #[Attr] // c\n0x1F 1_000 1.5e3 .5 1.");
        assert!(t.contains(&T::Name("\\Phai\\Core\\Db".into())));
        assert!(t.contains(&T::Str("x'y\\z".into())));
        assert!(t.contains(&T::Cast("int".into())) && t.contains(&T::Op("?->")));
        assert!(t.contains(&T::Close), "?> ends a # comment");
        assert!(t.contains(&T::Op("#[")));
        for n in ["0x1F", "1_000"] {
            assert!(t.contains(&T::Int(n.into())), "{n}");
        }
        for n in ["1.5e3", ".5", "1."] {
            assert!(t.contains(&T::Float(n.into())), "{n}");
        }
        assert_eq!(ts("<?php ( string )$x (a)")[0], T::Cast("string".into()));
    }

    #[test]
    fn strings_with_things_put_in() {
        let t = ts(r#"<?php "a $b[0] $c[key] $d[$i] $e->f {$g['h']} ${i} \$j \x41\u{0E01}\101 \q""#);
        let T::Tmpl(parts) = &t[0] else { panic!("{t:?}") };
        assert_eq!(parts[0], Part::Lit("a ".into()));
        assert_eq!(parts[1], Part::Var { name: "b".into(), then: Some(Simple::Key("0".into(), true)) });
        assert_eq!(parts[3], Part::Var { name: "c".into(), then: Some(Simple::Key("key".into(), false)) });
        assert_eq!(parts[5], Part::Var { name: "d".into(), then: Some(Simple::VarKey("i".into())) });
        assert_eq!(parts[7], Part::Var { name: "e".into(), then: Some(Simple::Prop("f".into())) });
        assert_eq!(parts[9], Part::Code { code: "$g['h']".into(), line: 1, dollar_brace: false });
        assert_eq!(parts[11], Part::Code { code: "i".into(), line: 1, dollar_brace: true });
        assert_eq!(parts[12], Part::Lit(" $j AกA \\q".into()));
        assert_eq!(ts("<?php \"ไทย\\n\""), vec![T::Str("ไทย\n".into()), T::Eof]);
    }

    #[test]
    fn heredoc_and_nowdoc() {
        let t = ts("<?php\n$x = <<<SQL\n    SELECT $a\n      FROM t\n    SQL;\n$y = <<<'N'\nraw $b\nN;\n");
        assert_eq!(t[2], T::Tmpl(vec![Part::Lit("SELECT ".into()), Part::Var { name: "a".into(), then: None }, Part::Lit("\n  FROM t".into())]), "{t:?}");
        assert_eq!(t[6], T::Str("raw $b".into()));
        let lines: Vec<u32> = lex("<?php\n$x = <<<A\n1\n2\nA;\n$z;").unwrap().iter().map(|t| t.line).collect();
        assert_eq!(*lines.iter().rev().nth(2).unwrap(), 6, "lines counted through a heredoc: {lines:?}");
    }

    #[test]
    fn what_never_ends_is_said() {
        assert_eq!(lex("<?php\n\n'abc").unwrap_err().line, 3);
        assert!(lex("<?php /* x").is_err());
        assert!(lex("<?php \"abc").is_err());
        assert!(lex("<?php <<<A\nx\n").is_err());
    }
}
