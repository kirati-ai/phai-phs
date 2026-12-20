//! A small lexer of TypeScript and JavaScript for the eraser (strip.rs) and the JSX lowering
//! (jsx.rs): words, numbers, strings, templates, regular expressions, punctuators and comments,
//! by byte offsets into the source. It decides between a regular expression and a division from
//! its own last token (ECMA-262 12.1's two goal symbols, chosen the way every tool that reads
//! JavaScript without a full parser does), so two lexers started at the same place always see the
//! same tokens: lookahead is a clone of the lexer, never a second set of rules.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum K {
    Eof,
    /// An IdentifierName, keywords included.
    Word,
    /// `#name`
    Private,
    Num,
    Str,
    Regex,
    /// A template without substitutions: `` `...` ``
    TplFull,
    /// `` `...${ ``
    TplHead,
    /// `}...${` (read by `template_continue`)
    TplMid,
    /// `` }...` `` (read by `template_continue`)
    TplTail,
    Punct,
}

#[derive(Clone, Copy, Debug)]
pub struct Tok {
    pub k: K,
    pub start: usize,
    pub end: usize,
    /// A line break between this token and the one before it.
    pub nl: bool,
}

impl Tok {
    pub fn text<'a>(&self, src: &'a str) -> &'a str {
        &src[self.start..self.end]
    }
}

/// Keywords after which an expression (so a regular expression) may start.
const EXPR_WORDS: &[&str] = &[
    "return", "typeof", "instanceof", "in", "of", "new", "delete", "void", "throw", "case", "do", "else", "yield",
    "await", "extends",
];

#[derive(Clone)]
pub struct Lexer<'a> {
    pub src: &'a str,
    b: &'a [u8],
    pub pos: usize,
    /// The kind and text range of the last token read (for the regex rule).
    last: (K, usize, usize),
    /// Set by the caller when it has read something the lexer did not (a JSX element): an
    /// expression has just ended.
    forced_expr_end: bool,
}

/// Punctuators, longest first.
const PUNCTS: &[&str] = &[
    ">>>=", "...", "===", "!==", "**=", "<<=", ">>=", ">>>", "&&=", "||=", "??=", "=>", "==", "!=", "<=", ">=", "&&",
    "||", "??", "?.", "++", "--", "+=", "-=", "*=", "/=", "%=", "&=", "|=", "^=", "<<", ">>", "**", "{", "}", "(",
    ")", "[", "]", ";", ",", "<", ">", "+", "-", "*", "/", "%", "&", "|", "^", "!", "~", "?", ":", "=", ".", "@", "#",
];

impl<'a> Lexer<'a> {
    pub fn new(src: &'a str) -> Self {
        let mut lx = Lexer { src, b: src.as_bytes(), pos: 0, last: (K::Eof, 0, 0), forced_expr_end: false };
        // A hashbang line is a comment.
        if src.starts_with("#!") {
            lx.pos = src.find('\n').unwrap_or(src.len());
        }
        lx
    }

    /// The last token ended an expression: what follows is an operator, not an operand.
    pub fn after_expr(&self) -> bool {
        if self.forced_expr_end {
            return true;
        }
        let (k, s, e) = self.last;
        match k {
            K::Eof => false,
            K::Word => !EXPR_WORDS.contains(&&self.src[s..e]),
            K::Private | K::Num | K::Str | K::Regex | K::TplFull | K::TplTail => true,
            K::TplHead | K::TplMid => false,
            K::Punct => matches!(&self.src[s..e], ")" | "]" | "}"),
        }
    }

    /// Marks that an expression the lexer did not read (JSX) has just ended.
    pub fn set_expr_end(&mut self) {
        self.forced_expr_end = true;
    }

    fn skip_space(&mut self) -> bool {
        let mut nl = false;
        while self.pos < self.b.len() {
            let c = self.b[self.pos];
            match c {
                b'\n' | b'\r' => {
                    nl = true;
                    self.pos += 1;
                }
                b' ' | b'\t' | 0x0b | 0x0c => self.pos += 1,
                b'/' if self.b.get(self.pos + 1) == Some(&b'/') => {
                    while self.pos < self.b.len() && self.b[self.pos] != b'\n' && self.b[self.pos] != b'\r' {
                        self.pos += 1;
                    }
                }
                b'/' if self.b.get(self.pos + 1) == Some(&b'*') => {
                    let end = self.src[self.pos + 2..].find("*/").map(|i| self.pos + 2 + i + 2).unwrap_or(self.b.len());
                    if self.src[self.pos..end].contains(['\n', '\r']) {
                        nl = true;
                    }
                    self.pos = end;
                }
                0x80.. => {
                    let ch = self.src[self.pos..].chars().next().unwrap();
                    if ch == '\u{2028}' || ch == '\u{2029}' {
                        nl = true;
                        self.pos += ch.len_utf8();
                    } else if ch.is_whitespace() || ch == '\u{feff}' {
                        self.pos += ch.len_utf8();
                    } else {
                        break;
                    }
                }
                _ => break,
            }
        }
        nl
    }

    fn word_char(ch: char) -> bool {
        ch.is_alphanumeric() || ch == '_' || ch == '$' || ch == '\\' || ch == '\u{200c}' || ch == '\u{200d}'
    }

    fn word_start(ch: char) -> bool {
        ch.is_alphabetic() || ch == '_' || ch == '$' || ch == '\\'
    }

    fn read_word(&mut self) {
        while self.pos < self.b.len() {
            let ch = self.src[self.pos..].chars().next().unwrap();
            if Self::word_char(ch) {
                self.pos += ch.len_utf8();
                if ch == '\\' && self.pos < self.b.len() {
                    // \uXXXX or \u{...}: the escape is part of the word.
                    let ch2 = self.src[self.pos..].chars().next().unwrap();
                    self.pos += ch2.len_utf8();
                }
            } else {
                break;
            }
        }
    }

    /// Reads the next token.
    pub fn next(&mut self) -> Tok {
        let nl = self.skip_space();
        let regex_ok = !self.after_expr();
        self.forced_expr_end = false;
        let start = self.pos;
        if self.pos >= self.b.len() {
            self.last = (K::Eof, start, start);
            return Tok { k: K::Eof, start, end: start, nl };
        }
        let c = self.b[self.pos];
        let ch = self.src[self.pos..].chars().next().unwrap();
        let k = if Self::word_start(ch) {
            self.read_word();
            K::Word
        } else if c.is_ascii_digit() || (c == b'.' && self.b.get(self.pos + 1).is_some_and(|d| d.is_ascii_digit())) {
            self.read_number();
            K::Num
        } else if c == b'"' || c == b'\'' {
            self.read_string(c);
            K::Str
        } else if c == b'`' {
            self.pos += 1;
            self.read_template_part()
        } else if c == b'#' && self.src[self.pos + 1..].chars().next().is_some_and(Self::word_start) {
            self.pos += 1;
            self.read_word();
            K::Private
        } else if c == b'/' && regex_ok {
            self.read_regex();
            K::Regex
        } else {
            let rest = &self.src[self.pos..];
            let p = PUNCTS.iter().find(|p| rest.starts_with(**p)).copied().unwrap_or("");
            if p == "?." && rest.as_bytes().get(2).is_some_and(|d| d.is_ascii_digit()) {
                self.pos += 1;
            } else if p.is_empty() {
                // A character no token starts with: one token of its own, so nothing loops.
                self.pos += ch.len_utf8();
            } else {
                self.pos += p.len();
            }
            K::Punct
        };
        self.last = (k, start, self.pos);
        Tok { k, start, end: self.pos, nl }
    }

    fn read_number(&mut self) {
        let b = self.b;
        if b[self.pos] == b'0' && matches!(b.get(self.pos + 1), Some(b'x' | b'X' | b'o' | b'O' | b'b' | b'B')) {
            self.pos += 2;
            while self.pos < b.len() && (b[self.pos].is_ascii_hexdigit() || b[self.pos] == b'_') {
                self.pos += 1;
            }
        } else {
            while self.pos < b.len() && (b[self.pos].is_ascii_digit() || b[self.pos] == b'_' || b[self.pos] == b'.') {
                self.pos += 1;
            }
            if self.pos < b.len() && (b[self.pos] == b'e' || b[self.pos] == b'E') {
                self.pos += 1;
                if self.pos < b.len() && (b[self.pos] == b'+' || b[self.pos] == b'-') {
                    self.pos += 1;
                }
                while self.pos < b.len() && (b[self.pos].is_ascii_digit() || b[self.pos] == b'_') {
                    self.pos += 1;
                }
            }
        }
        if self.pos < b.len() && b[self.pos] == b'n' {
            self.pos += 1;
        }
    }

    fn read_string(&mut self, q: u8) {
        self.pos += 1;
        while self.pos < self.b.len() {
            let c = self.b[self.pos];
            if c == b'\\' {
                self.pos += 2;
                continue;
            }
            self.pos += 1;
            if c == q || c == b'\n' {
                break;
            }
        }
        self.pos = self.pos.min(self.b.len());
    }

    /// After a `` ` `` or a `}` that closes a substitution: up to the closing `` ` `` or `${`.
    fn read_template_part(&mut self) -> K {
        let head = self.b.get(self.pos.wrapping_sub(1)) == Some(&b'`');
        while self.pos < self.b.len() {
            let c = self.b[self.pos];
            if c == b'\\' {
                self.pos += 2;
                continue;
            }
            if c == b'`' {
                self.pos += 1;
                return if head { K::TplFull } else { K::TplTail };
            }
            if c == b'$' && self.b.get(self.pos + 1) == Some(&b'{') {
                self.pos += 2;
                return if head { K::TplHead } else { K::TplMid };
            }
            self.pos += 1;
        }
        self.pos = self.b.len();
        if head {
            K::TplFull
        } else {
            K::TplTail
        }
    }

    /// At the `}` that ends a template substitution (`self.pos` on it): the next part.
    pub fn template_continue(&mut self, brace: usize) -> Tok {
        self.pos = brace + 1;
        let k = self.read_template_part();
        self.forced_expr_end = false;
        self.last = (k, brace, self.pos);
        Tok { k, start: brace, end: self.pos, nl: false }
    }

    fn read_regex(&mut self) {
        self.pos += 1;
        let mut class = false;
        while self.pos < self.b.len() {
            let c = self.b[self.pos];
            match c {
                b'\\' => {
                    self.pos += 2;
                    continue;
                }
                b'[' => class = true,
                b']' => class = false,
                b'/' if !class => {
                    self.pos += 1;
                    break;
                }
                b'\n' | b'\r' => break,
                _ => {}
            }
            self.pos += 1;
        }
        self.pos = self.pos.min(self.b.len());
        while self.pos < self.b.len() {
            let ch = self.src[self.pos..].chars().next().unwrap();
            if Self::word_char(ch) {
                self.pos += ch.len_utf8();
            } else {
                break;
            }
        }
    }

    /// Restarts reading at `pos` (inside a token that was split, as `>>` closing two type
    /// argument lists), as if an operator had come before it.
    pub fn reset_to(&mut self, pos: usize) {
        self.pos = pos;
        self.last = (K::Punct, pos, pos);
        self.forced_expr_end = false;
    }
}

/// The token is the punctuator `p`.
pub fn is(t: &Tok, src: &str, p: &str) -> bool {
    (t.k == K::Punct || t.k == K::Word) && t.text(src) == p
}

/// From the token after an opening `(`, `[` or `{` (already read as `open`): the token that
/// closes it, reading nested groups, templates and (when `jsx`) JSX elements. `None` at the end
/// of the text.
pub fn skip_balanced(lx: &mut Lexer, open: Tok, jsx: bool) -> Option<Tok> {
    let src = lx.src;
    let mut stack: Vec<u8> = vec![match open.text(src) {
        "(" => b')',
        "[" => b']',
        _ => b'}',
    }];
    // Depth of template substitutions: a `}` at this depth continues the template.
    let mut tpl: Vec<usize> = Vec::new();
    loop {
        let before_expr = !lx.after_expr();
        let t = lx.next();
        match t.k {
            K::Eof => return None,
            K::TplHead => tpl.push(stack.len()),
            K::Punct => {
                let s = t.text(src);
                match s {
                    "(" => stack.push(b')'),
                    "[" => stack.push(b']'),
                    "{" => stack.push(b'}'),
                    ")" | "]" | "}" => {
                        if s == "}" && tpl.last() == Some(&stack.len()) {
                            let part = lx.template_continue(t.start);
                            if part.k == K::TplTail {
                                tpl.pop();
                            }
                            continue;
                        }
                        stack.pop();
                        if stack.is_empty() {
                            return Some(t);
                        }
                    }
                    "<" if jsx && before_expr => {
                        if let Some(end) = crate::ts::jsx::skip_element(src, t.start) {
                            lx.pos = end;
                            lx.set_expr_end();
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
}
