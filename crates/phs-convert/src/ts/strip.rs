//! TypeScript made JavaScript, the way TypeScript itself emits it, before anything else reads
//! the file: types, interfaces, `type` aliases, generics, `as`, `satisfies`, `!`, `declare`,
//! overloads, access modifiers and `import type` are erased (written over with spaces, so every
//! byte and every line stays where it was); `enum`, `namespace`, parameter properties,
//! `experimentalDecorators` and JSX are lowered to plain JavaScript, on the lines they stood on
//! (the line breaks of what they replaced are kept after them). The JavaScript is then read by
//! phai-javascript's parser as it is, so the converter and its messages see the lines of the
//! TypeScript file.
//!
//! Written from the TypeScript handbook (types, classes, enums, namespaces, decorators, JSX) and
//! ECMA-262; how much it accepts is measured against TypeScript's own syntax tests (blueprint
//! 10.7, PHS-ท1), which are downloaded only with the owner's word.
//!
//! Where it cannot be sure (a type it cannot read), it erases nothing there: the parser then
//! stops at that line and the converter reports it, so nothing wrong is ever written silently.

use std::collections::BTreeSet;

use super::jsx;
use super::lex::{skip_balanced, Lexer, Tok, K};

#[derive(Clone, Debug)]
pub struct Options {
    /// The file is TypeScript (`.ts`, `.mts`, `.cts`, `.tsx`); off for JavaScript.
    pub ts: bool,
    /// JSX is allowed (`.tsx`, `.jsx`); `<T>expr` is then not a type assertion.
    pub jsx: bool,
    /// tsconfig `experimentalDecorators`: decorators lowered to `__decorate` calls.
    pub experimental_decorators: bool,
    /// tsconfig `emitDecoratorMetadata`: `__metadata("design:...")` with them.
    pub decorator_metadata: bool,
    /// tsconfig `jsxFactory` / `jsxFragmentFactory`.
    pub jsx_factory: String,
    pub jsx_fragment: String,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            ts: true,
            jsx: false,
            experimental_decorators: false,
            decorator_metadata: false,
            jsx_factory: "React.createElement".into(),
            jsx_fragment: "React.Fragment".into(),
        }
    }
}

impl Options {
    /// The options of a file by its extension, on top of the project's.
    pub fn for_file(&self, path: &std::path::Path) -> Options {
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
        let mut o = self.clone();
        o.ts = matches!(ext.as_str(), "ts" | "mts" | "cts" | "tsx");
        o.jsx = matches!(ext.as_str(), "tsx" | "jsx");
        o
    }
}

/// A place the eraser could not make plain JavaScript of by itself.
#[derive(Clone, Debug)]
pub struct Note {
    pub line: usize,
    pub what: String,
    pub code: String,
}

pub struct Stripped {
    pub js: String,
    pub notes: Vec<Note>,
    /// The helpers the lowered code calls (`__decorate`, `__param`, `__metadata`): the runtime
    /// gives them.
    pub helpers: BTreeSet<&'static str>,
}

/// The file `src` as JavaScript.
pub fn strip(src: &str, o: &Options) -> Stripped {
    let mut w = W::new(src, o);
    w.walk_top();
    Stripped { js: w.out.finish(), notes: w.notes, helpers: w.helpers }
}

/// An expression (inside JSX braces, a decorator, an enum member) as JavaScript.
pub fn strip_expr(src: &str, o: &Options) -> String {
    let mut w = W::new(src, o);
    w.prev = Prev::Op;
    w.walk_top();
    w.out.finish()
}

// ------------------------------------------------------------------------------------------
// The text written
// ------------------------------------------------------------------------------------------

/// The JavaScript as it is made: copied from the source up to each change, the changes in the
/// order of the source.
struct Out<'a> {
    src: &'a str,
    buf: String,
    at: usize,
}

impl<'a> Out<'a> {
    fn copy_to(&mut self, pos: usize) {
        if pos > self.at {
            self.buf.push_str(&self.src[self.at..pos]);
            self.at = pos;
        }
    }

    /// `src[a..b]` written over with spaces (one per byte), its line breaks kept.
    fn blank(&mut self, a: usize, b: usize) {
        self.copy_to(a);
        let a = a.max(self.at);
        if b <= a {
            return;
        }
        for ch in self.src[a..b].chars() {
            match ch {
                '\n' | '\r' | '\u{2028}' | '\u{2029}' => self.buf.push(ch),
                c => {
                    for _ in 0..c.len_utf8() {
                        self.buf.push(' ');
                    }
                }
            }
        }
        self.at = b;
    }

    /// `src[a..b]` replaced by `text`, followed by the line breaks of `src[a..b]` that `text`
    /// does not have (so the lines after it stay where they were).
    fn replace(&mut self, a: usize, b: usize, text: &str) {
        self.copy_to(a);
        let a = a.max(self.at);
        let b = b.max(a);
        self.buf.push_str(text);
        let had = self.src[a..b].matches('\n').count();
        let has = text.matches('\n').count();
        for _ in has..had {
            self.buf.push('\n');
        }
        self.at = b;
    }

    fn insert(&mut self, pos: usize, text: &str) {
        self.copy_to(pos);
        self.buf.push_str(text);
    }

    fn finish(mut self) -> String {
        self.copy_to(self.src.len());
        self.buf
    }
}

// ------------------------------------------------------------------------------------------
// The walker
// ------------------------------------------------------------------------------------------

/// What the last token leaves: whether an expression may start here (`Start`, `Op`) and
/// whether a `{` opens a block (`Start`, after `)`) or an object (`Op`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Prev {
    /// A statement may start.
    Start,
    /// An expression has ended.
    Expr,
    /// An operator: an expression follows.
    Op,
    /// A `)` (a call, or a group).
    Paren,
    /// The `}` of a block.
    Block,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stop {
    /// Only at the closing bracket of the group.
    Close,
    /// At `,` too (an argument, a parameter's default, an object's value).
    Comma,
    /// At `,`, `;` or the end of a line that ends the statement (a declarator's initialiser).
    Decl,
    /// At `;` or the end of the line (a class field's initialiser).
    Field,
    /// At a `:` that is not a conditional's (`case x:`).
    Colon,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ExportMode {
    None,
    Named,
    /// `export default`, from this offset.
    Default(usize),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum MemberKind {
    Method,
    Accessor,
    Field,
}

struct Member {
    /// The key as a JavaScript expression (a string literal, or a computed key's expression).
    key: String,
    is_static: bool,
    kind: MemberKind,
    decos: Vec<String>,
    param_decos: Vec<(usize, String)>,
    param_types: Vec<String>,
    ret: String,
    field_type: String,
    is_ctor: bool,
}

#[derive(Default)]
struct ParamsInfo {
    types: Vec<String>,
    props: Vec<String>,
    decos: Vec<(usize, String)>,
}

#[derive(Clone)]
struct Save<'a> {
    lx: Lexer<'a>,
    tok: Tok,
    prev: Prev,
    last_end: usize,
    ctrl: bool,
}

/// Words after which an expression starts.
const OP_WORDS: &[&str] = &[
    "return", "typeof", "instanceof", "in", "of", "new", "delete", "void", "throw", "case", "yield", "await",
    "extends",
];

/// Words after which a statement starts (and a `{` is a block).
const START_WORDS: &[&str] = &["else", "do", "try", "finally"];

/// Words whose `(` is a head, not a call: after its `)` a statement starts.
const CTRL_WORDS: &[&str] = &["if", "while", "for", "with", "switch", "catch"];

const RESERVED: &[&str] = &[
    "break", "case", "catch", "class", "const", "continue", "debugger", "default", "delete", "do", "else", "export",
    "extends", "finally", "for", "function", "if", "import", "in", "instanceof", "new", "return", "super", "switch",
    "this", "throw", "try", "typeof", "var", "void", "while", "with", "null", "true", "false",
];

const MAX_DEPTH: usize = 400;

struct W<'a> {
    src: &'a str,
    o: &'a Options,
    lx: Lexer<'a>,
    tok: Tok,
    prev: Prev,
    /// The last token read was a word of `CTRL_WORDS`.
    ctrl: bool,
    last_end: usize,
    out: Out<'a>,
    notes: Vec<Note>,
    helpers: BTreeSet<&'static str>,
    /// `this.x = x;` of a derived class's parameter properties, written after its `super(...)`.
    pending_super: Option<String>,
    /// Inside `namespace N { }`: N, the object its exports go on.
    ns: Option<String>,
    depth: usize,
}

impl<'a> W<'a> {
    fn new(src: &'a str, o: &'a Options) -> Self {
        let mut lx = Lexer::new(src);
        let tok = lx.next();
        W {
            src,
            o,
            lx,
            tok,
            prev: Prev::Start,
            ctrl: false,
            last_end: 0,
            out: Out { src, buf: String::with_capacity(src.len() + 64), at: 0 },
            notes: Vec::new(),
            helpers: BTreeSet::new(),
            pending_super: None,
            ns: None,
            depth: 0,
        }
    }

    // --------------------------------------------------------------------------------------
    // Tokens
    // --------------------------------------------------------------------------------------

    fn save(&self) -> Save<'a> {
        Save { lx: self.lx.clone(), tok: self.tok, prev: self.prev, last_end: self.last_end, ctrl: self.ctrl }
    }

    fn restore(&mut self, s: Save<'a>) {
        self.lx = s.lx;
        self.tok = s.tok;
        self.prev = s.prev;
        self.last_end = s.last_end;
        self.ctrl = s.ctrl;
    }

    fn text(&self) -> &'a str {
        self.tok.text(self.src)
    }

    fn word(&self) -> &'a str {
        if self.tok.k == K::Word {
            self.text()
        } else {
            ""
        }
    }

    fn is_p(&self, p: &str) -> bool {
        self.tok.k == K::Punct && self.text() == p
    }

    fn eof(&self) -> bool {
        self.tok.k == K::Eof
    }

    fn peek(&self) -> Tok {
        self.lx.clone().next()
    }

    fn peek2(&self) -> (Tok, Tok) {
        let mut l = self.lx.clone();
        let a = l.next();
        let b = l.next();
        (a, b)
    }

    fn tok_is(&self, t: &Tok, p: &str) -> bool {
        matches!(t.k, K::Punct | K::Word) && t.text(self.src) == p
    }

    fn classify(&self, t: &Tok) -> Prev {
        let s = t.text(self.src);
        match t.k {
            K::Word => {
                if OP_WORDS.contains(&s) {
                    Prev::Op
                } else if START_WORDS.contains(&s) {
                    Prev::Start
                } else {
                    Prev::Expr
                }
            }
            K::Num | K::Str | K::Regex | K::TplFull | K::TplTail | K::Private => Prev::Expr,
            K::TplHead | K::TplMid => Prev::Op,
            K::Eof => Prev::Start,
            K::Punct => match s {
                ")" => Prev::Paren,
                "]" | "}" => Prev::Expr,
                ";" | "=>" => Prev::Start,
                _ => Prev::Op,
            },
        }
    }

    fn bump(&mut self) {
        let t = self.tok;
        let was_dot = self.prev == Prev::Op && self.src[..t.start].trim_end().ends_with('.');
        self.prev = self.classify(&t);
        self.ctrl = !was_dot && t.k == K::Word && CTRL_WORDS.contains(&t.text(self.src));
        self.last_end = t.end;
        self.tok = self.lx.next();
    }

    fn expect(&mut self, p: &str) {
        if self.is_p(p) {
            self.bump();
        }
    }

    /// Skips the group that opens at the current `(`, `[` or `{`, writing nothing.
    fn skip_group(&mut self) {
        let open = self.tok;
        match skip_balanced(&mut self.lx, open, false) {
            Some(c) => {
                self.last_end = c.end;
                self.prev = Prev::Expr;
                self.ctrl = false;
                self.tok = self.lx.next();
            }
            None => self.to_end(),
        }
    }

    fn to_end(&mut self) {
        let n = self.src.len();
        self.last_end = n;
        self.tok = Tok { k: K::Eof, start: n, end: n, nl: false };
    }

    fn expr_pos(&self) -> bool {
        matches!(self.prev, Prev::Start | Prev::Op)
    }

    fn at_stmt_start(&self) -> bool {
        matches!(self.prev, Prev::Start | Prev::Block)
            || (self.tok.nl && matches!(self.prev, Prev::Expr | Prev::Paren))
    }

    /// The statement ends before this token by automatic semicolon insertion.
    fn asi_end(&self) -> bool {
        if !self.tok.nl || !matches!(self.prev, Prev::Expr | Prev::Paren) {
            return false;
        }
        match self.tok.k {
            K::Word => !matches!(self.text(), "in" | "instanceof" | "as" | "satisfies" | "of"),
            K::Num | K::Str | K::Private => true,
            K::Punct => matches!(self.text(), "@" | "++" | "--" | "!" | "#"),
            _ => false,
        }
    }

    fn line_of(&self, pos: usize) -> usize {
        self.src[..pos.min(self.src.len())].matches('\n').count() + 1
    }

    fn note(&mut self, pos: usize, what: &str) {
        let line_start = self.src[..pos].rfind('\n').map(|i| i + 1).unwrap_or(0);
        let line_end = self.src[pos..].find('\n').map(|i| pos + i).unwrap_or(self.src.len());
        let mut code: String = self.src[line_start..line_end].trim().chars().take(160).collect();
        if code.is_empty() {
            code = self.src[pos..line_end].chars().take(160).collect();
        }
        self.notes.push(Note { line: self.line_of(pos), what: what.to_string(), code });
    }

    // --------------------------------------------------------------------------------------
    // Statements and expressions
    // --------------------------------------------------------------------------------------

    fn walk_top(&mut self) {
        loop {
            self.walk(Stop::Close);
            if self.eof() {
                break;
            }
            // A closing bracket with no opening one: past it, and on.
            self.bump();
            self.prev = Prev::Start;
        }
    }

    /// Tokens up to the closing bracket of the group (not read) or `stop`.
    fn walk(&mut self, stop: Stop) {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            // Too deep to follow: what is left of the group is copied as it is.
            let at = self.tok.start;
            self.note(at, "ซ้อนลึกเกินกว่าที่ตัวแปลงตามได้ / nested too deeply to follow");
            while !self.eof() && !matches!(self.text(), ")" | "]" | "}") {
                if matches!(self.text(), "(" | "[" | "{") && self.tok.k == K::Punct {
                    self.skip_group();
                } else {
                    self.bump();
                }
            }
            self.depth -= 1;
            return;
        }
        let mut tern = 0usize;
        loop {
            if self.eof() {
                break;
            }
            if self.tok.k == K::Punct {
                match self.text() {
                    ")" | "]" | "}" => break,
                    "," if matches!(stop, Stop::Comma | Stop::Decl) => break,
                    ";" if stop != Stop::Close => break,
                    ":" if stop == Stop::Colon && tern == 0 => break,
                    _ => {}
                }
            }
            if matches!(stop, Stop::Decl | Stop::Field) && self.asi_end() {
                break;
            }
            if self.tok.k == K::Punct {
                match self.text() {
                    "?" => tern += 1,
                    ":" => tern = tern.saturating_sub(1),
                    _ => {}
                }
            }
            let before = (self.tok.start, self.tok.k);
            self.step();
            if (self.tok.start, self.tok.k) == before && !self.eof() {
                self.bump();
            }
        }
        self.depth -= 1;
    }

    fn step(&mut self) {
        match self.tok.k {
            K::Punct => self.step_punct(),
            K::Word => self.step_word(),
            K::TplHead => self.template(),
            _ => self.bump(),
        }
    }

    fn template(&mut self) {
        loop {
            self.bump();
            self.prev = Prev::Op;
            self.walk(Stop::Close);
            if self.is_p("}") {
                let part = self.lx.template_continue(self.tok.start);
                self.tok = part;
                if part.k != K::TplMid {
                    self.bump();
                    return;
                }
            } else {
                return;
            }
        }
    }

    fn block(&mut self) {
        self.bump();
        self.prev = Prev::Start;
        self.walk(Stop::Close);
        self.expect("}");
        self.prev = Prev::Block;
    }

    fn step_punct(&mut self) {
        let t = self.tok;
        match self.text() {
            "(" => {
                if self.expr_pos() && self.arrow_ahead() {
                    self.arrow_params();
                } else {
                    let head = self.ctrl;
                    self.bump();
                    self.prev = Prev::Op;
                    self.walk(Stop::Close);
                    self.expect(")");
                    self.prev = if head { Prev::Start } else { Prev::Paren };
                }
            }
            "[" => {
                self.bump();
                self.prev = Prev::Op;
                self.walk(Stop::Close);
                self.expect("]");
                self.prev = Prev::Expr;
            }
            "{" => {
                if self.prev == Prev::Op {
                    self.object_lit();
                } else {
                    self.block();
                }
            }
            "<" => self.angle(),
            "!" if self.o.ts && matches!(self.prev, Prev::Expr | Prev::Paren) && !t.nl => {
                // x! : a non-null assertion. Keep the lexer in expression-end mode so a following `/` is division.
                self.out.blank(t.start, t.end);
                self.lx.set_expr_end();
                self.bump();
                self.prev = Prev::Expr;
            }
            "@" => self.decorated(ExportMode::None),
            _ => self.bump(),
        }
    }

    fn step_word(&mut self) {
        let t = self.tok;
        let w = self.text();
        let stmt = self.at_stmt_start();
        if self.o.ts && stmt && self.ts_declaration(t.start, ExportMode::None) {
            return;
        }
        let p = self.peek();
        let ps = p.text(self.src);
        match w {
            "import" if stmt && !matches!(ps, "(" | ".") => self.import_decl(),
            "export" if stmt => self.export_decl(),
            "var" | "const" => {
                self.var_decl();
            }
            "let" if matches!(p.k, K::Word) || matches!(ps, "[" | "{") => {
                self.var_decl();
            }
            "function" => self.function(stmt, t.start),
            "async" if p.k == K::Word && ps == "function" && !p.nl => {
                self.bump();
                self.function(stmt, t.start);
            }
            "async" if ps == "(" && !p.nl && self.expr_pos() => {
                let s = self.save();
                self.bump();
                if self.arrow_ahead() {
                    self.arrow_params();
                } else {
                    self.restore(s);
                    self.bump();
                }
            }
            "async" if ps == "<" && !p.nl && self.o.ts && self.expr_pos() => {
                self.bump();
                let start = self.tok.start;
                if self.skip_angle(true) {
                    self.out.blank(start, self.last_end);
                }
                self.prev = Prev::Op;
            }
            "class" => self.class(stmt, Vec::new(), ExportMode::None),
            "case" => {
                self.bump();
                self.prev = Prev::Op;
                self.walk(Stop::Colon);
                self.expect(":");
                self.prev = Prev::Start;
            }
            "default" if ps == ":" => {
                self.bump();
                self.bump();
                self.prev = Prev::Start;
            }
            "catch" if !self.src[..t.start].trim_end().ends_with('.') => {
                self.bump();
                if self.is_p("(") {
                    self.bump();
                    self.prev = Prev::Op;
                    if self.is_p("{") {
                        self.object_lit();
                    } else if self.is_p("[") {
                        self.step_punct();
                    } else if self.tok.k == K::Word {
                        self.bump();
                    }
                    if self.o.ts && self.is_p(":") {
                        self.erase_type();
                    }
                    self.expect(")");
                    self.prev = Prev::Start;
                }
            }
            "super" if self.pending_super.is_some() && ps == "(" => {
                self.bump();
                self.bump();
                self.prev = Prev::Op;
                self.walk(Stop::Close);
                self.expect(")");
                self.prev = Prev::Paren;
                if self.is_p(";") {
                    self.bump();
                }
                let text = self.pending_super.take().unwrap_or_default();
                self.out.insert(self.last_end, &format!(" {text}"));
                self.prev = Prev::Start;
            }
            "as" | "satisfies"
                if self.o.ts
                    && matches!(self.prev, Prev::Expr | Prev::Paren)
                    && !(p.k == K::Punct && matches!(ps, "=" | "," | ")" | ";" | ":" | "]" | "}" | "." | "=>"))
                    && p.k != K::Eof =>
            {
                let start = t.start;
                self.bump();
                if self.word() == "const" {
                    self.bump();
                } else {
                    self.skip_type();
                }
                self.out.blank(start, self.last_end);
                self.prev = Prev::Expr;
            }
            _ if stmt && ps == ":" && p.k == K::Punct && !RESERVED.contains(&w) => {
                // A label.
                self.bump();
                self.bump();
                self.prev = Prev::Start;
            }
            _ => self.bump(),
        }
    }

    /// `<` : type arguments of a call, a generic arrow, a type assertion, or JSX.
    fn angle(&mut self) {
        let t = self.tok;
        if matches!(self.prev, Prev::Expr | Prev::Paren) {
            if self.o.ts {
                let s = self.save();
                if self.skip_angle(false) && (self.is_p("(") || matches!(self.tok.k, K::TplFull | K::TplHead)) {
                    self.out.blank(t.start, self.last_end);
                    self.prev = Prev::Expr;
                    return;
                }
                self.restore(s);
            }
            self.bump();
            return;
        }
        if self.o.ts && self.generic_arrow_ahead() {
            self.skip_angle(true);
            self.out.blank(t.start, self.last_end);
            self.prev = Prev::Op;
            return;
        }
        if self.o.jsx {
            let o = self.o;
            let expr = |s: &str| strip_expr(s, o);
            let lower = jsx::Lower { factory: &o.jsx_factory, fragment: &o.jsx_fragment, expr: &expr };
            match jsx::lower_element(self.src, t.start, &lower) {
                Some((end, js)) => {
                    self.out.replace(t.start, end, &js);
                    self.lx.reset_to(end);
                    self.lx.set_expr_end();
                    self.last_end = end;
                    self.prev = Prev::Expr;
                    self.ctrl = false;
                    self.tok = self.lx.next();
                }
                None => {
                    self.note(t.start, "อ่าน JSX ตรงนี้ไม่ได้ / JSX here could not be read");
                    self.bump();
                }
            }
            return;
        }
        if self.o.ts {
            // <T>expr: a type assertion.
            let s = self.save();
            if self.skip_angle(false) {
                self.out.blank(t.start, self.last_end);
                self.prev = Prev::Op;
                return;
            }
            self.restore(s);
        }
        self.bump();
    }

    /// `<T, U>(...) =>` from here.
    fn generic_arrow_ahead(&mut self) -> bool {
        let s = self.save();
        let ok = self.skip_angle(true) && self.is_p("(") && self.arrow_ahead();
        self.restore(s);
        ok
    }

    /// The `(` here opens an arrow function's parameters: `(...) =>` or `(...): T =>`.
    fn arrow_ahead(&mut self) -> bool {
        let s = self.save();
        let open = self.tok;
        let r = match skip_balanced(&mut self.lx, open, self.o.jsx) {
            None => false,
            Some(close) => {
                self.last_end = close.end;
                self.tok = self.lx.next();
                if self.is_p("=>") && !self.tok.nl {
                    true
                } else if self.o.ts && self.is_p(":") {
                    self.bump();
                    self.skip_type() && self.is_p("=>")
                } else {
                    false
                }
            }
        };
        self.restore(s);
        r
    }

    fn arrow_params(&mut self) {
        self.params(false);
        if self.o.ts && self.is_p(":") {
            self.erase_type();
        }
        self.prev = Prev::Op;
    }

    fn object_lit(&mut self) {
        self.bump();
        self.prev = Prev::Op;
        loop {
            if self.eof() || self.is_p("}") {
                break;
            }
            let before = self.tok.start;
            if self.is_p(",") {
                self.bump();
                self.prev = Prev::Op;
                continue;
            }
            if self.is_p("...") {
                self.bump();
                self.prev = Prev::Op;
                self.walk(Stop::Comma);
                continue;
            }
            loop {
                let w = self.word();
                if matches!(w, "get" | "set" | "async") {
                    let p = self.peek();
                    if !p.nl && (matches!(p.k, K::Word | K::Str | K::Num | K::Private) || self.tok_is(&p, "[") || self.tok_is(&p, "*")) {
                        self.bump();
                        continue;
                    }
                }
                if self.is_p("*") {
                    self.bump();
                    continue;
                }
                break;
            }
            match self.tok.k {
                K::Word | K::Str | K::Num | K::Private => self.bump(),
                K::Punct if self.text() == "[" => {
                    self.bump();
                    self.prev = Prev::Op;
                    self.walk(Stop::Close);
                    self.expect("]");
                }
                _ => {}
            }
            if self.o.ts && self.is_p("?") && self.tok_is(&self.peek(), "(") {
                let q = self.tok;
                self.out.blank(q.start, q.end);
                self.bump();
            }
            if self.is_p("(") || (self.o.ts && self.is_p("<")) {
                self.method_rest(None);
                self.prev = Prev::Op;
                continue;
            }
            if self.is_p(":") || self.is_p("=") {
                self.bump();
                self.prev = Prev::Op;
                self.walk(Stop::Comma);
                continue;
            }
            if self.tok.start == before {
                self.bump();
            }
        }
        self.expect("}");
        self.prev = Prev::Expr;
    }

    /// `let`/`const`/`var` declarations; the plain names they bind.
    fn var_decl(&mut self) -> Vec<String> {
        let mut names = Vec::new();
        self.bump();
        self.prev = Prev::Op;
        loop {
            match self.tok.k {
                K::Word => {
                    names.push(self.text().to_string());
                    self.bump();
                }
                K::Punct if self.text() == "{" => self.object_lit(),
                K::Punct if self.text() == "[" => self.step_punct(),
                _ => return names,
            }
            if self.o.ts && self.is_p("!") && self.tok_is(&self.peek(), ":") {
                let t = self.tok;
                self.out.blank(t.start, t.end);
                self.bump();
            }
            if self.o.ts && self.is_p(":") {
                self.erase_type();
            }
            if self.is_p("=") {
                self.bump();
                self.prev = Prev::Op;
                self.walk(Stop::Decl);
            }
            if self.is_p(",") {
                self.bump();
                self.prev = Prev::Op;
                continue;
            }
            return names;
        }
    }

    /// A function declaration or expression at `function` (`start`: where an overload's
    /// erasure starts: `async`, `export`).
    fn function(&mut self, decl: bool, start: usize) {
        if self.o.ts && decl && !self.function_has_body() {
            self.skip_signature_after_function();
            self.out.blank(start, self.last_end);
            self.prev = Prev::Start;
            return;
        }
        self.bump();
        if self.is_p("*") {
            self.bump();
        }
        if self.tok.k == K::Word && !self.is_p("(") {
            self.bump();
        }
        self.method_rest(None);
        self.prev = if decl { Prev::Block } else { Prev::Expr };
    }

    fn function_has_body(&mut self) -> bool {
        let s = self.save();
        self.skip_signature_after_function();
        let r = self.last_end > 0 && self.src[..self.last_end].ends_with('}');
        self.restore(s);
        r
    }

    /// From `function` over the signature; a body is skipped too (then `last_end` ends at `}`).
    fn skip_signature_after_function(&mut self) {
        self.bump();
        if self.is_p("*") {
            self.bump();
        }
        if self.tok.k == K::Word {
            self.bump();
        }
        if self.is_p("<") {
            self.skip_angle(true);
        }
        if self.is_p("(") {
            self.skip_group();
        }
        if self.is_p(":") {
            self.bump();
            self.skip_type();
        }
        if self.is_p("{") {
            self.skip_group();
        } else if self.is_p(";") {
            self.bump();
        }
    }

    /// After a method's or function's name: type parameters, parameters, return type, body.
    /// `ctor`: a constructor, with whether its class is derived.
    fn method_rest(&mut self, ctor: Option<bool>) -> (ParamsInfo, String) {
        if self.o.ts && self.is_p("<") {
            let start = self.tok.start;
            if self.skip_angle(true) {
                self.out.blank(start, self.last_end);
            }
        }
        let info = if self.is_p("(") { self.params(ctor.is_some()) } else { ParamsInfo::default() };
        let ret = if self.o.ts && self.is_p(":") { self.erase_type() } else { String::new() };
        if self.is_p("{") {
            self.bump();
            self.prev = Prev::Start;
            let saved = self.pending_super.take();
            if let Some(derived) = ctor {
                if !info.props.is_empty() {
                    let assigns: String = info.props.iter().map(|n| format!("this.{n} = {n}; ")).collect();
                    if derived {
                        self.pending_super = Some(assigns.trim_end().to_string());
                    } else {
                        self.out.insert(self.last_end, &format!(" {}", assigns.trim_end()));
                    }
                }
            }
            self.walk(Stop::Close);
            if self.pending_super.take().is_some() && ctor == Some(true) {
                let at = self.tok.start;
                self.note(at, "parameter property ในคลาสลูกที่ไม่มี super(...) / parameter properties without super(...)");
            }
            self.pending_super = saved;
            self.expect("}");
        }
        self.prev = Prev::Start;
        (info, ret)
    }

    fn params(&mut self, ctor: bool) -> ParamsInfo {
        let mut info = ParamsInfo::default();
        self.bump();
        self.prev = Prev::Op;
        let mut i = 0usize;
        loop {
            if self.eof() || self.is_p(")") {
                break;
            }
            let before = self.tok.start;
            while self.is_p("@") {
                let d = self.decorator();
                info.decos.push((i, d));
            }
            let mut prop = false;
            while self.o.ts && matches!(self.word(), "public" | "private" | "protected" | "readonly" | "override") {
                let p = self.peek();
                if !(p.k == K::Word || self.tok_is(&p, "{") || self.tok_is(&p, "[") || self.tok_is(&p, "...")) {
                    break;
                }
                let t = self.tok;
                self.out.blank(t.start, t.end);
                self.bump();
                prop = true;
            }
            if prop && !ctor {
                let at = self.tok.start;
                self.note(at, "parameter property นอก constructor / a parameter property outside a constructor");
            }
            if self.o.ts && self.word() == "this" && self.tok_is(&self.peek(), ":") {
                let start = self.tok.start;
                self.out.blank(self.tok.start, self.tok.end);
                self.bump();
                self.erase_type();
                if self.is_p(",") {
                    self.bump();
                }
                self.out.blank(start, self.last_end);
                self.prev = Prev::Op;
                continue;
            }
            if self.is_p("...") {
                self.bump();
            }
            let mut name = None;
            match self.tok.k {
                K::Word => {
                    name = Some(self.text().to_string());
                    self.bump();
                }
                K::Punct if self.text() == "{" => self.object_lit(),
                K::Punct if self.text() == "[" => {
                    self.bump();
                    self.prev = Prev::Op;
                    self.walk(Stop::Close);
                    self.expect("]");
                }
                _ => {}
            }
            if self.o.ts && self.is_p("?") {
                let t = self.tok;
                self.out.blank(t.start, t.end);
                self.bump();
            }
            let ty = if self.o.ts && self.is_p(":") { self.erase_type() } else { String::new() };
            info.types.push(ty);
            if self.is_p("=") {
                self.bump();
                self.prev = Prev::Op;
                self.walk(Stop::Comma);
            }
            if prop && ctor {
                if let Some(n) = name {
                    info.props.push(n);
                }
            }
            if self.is_p(",") {
                self.bump();
                self.prev = Prev::Op;
                i += 1;
            }
            if self.tok.start == before && !self.eof() {
                self.bump();
            }
        }
        self.expect(")");
        self.prev = Prev::Paren;
        info
    }

    // --------------------------------------------------------------------------------------
    // Types: read to find where they end, never written
    // --------------------------------------------------------------------------------------

    /// At `:`: the type after it erased (the colon too); returns the type's text.
    fn erase_type(&mut self) -> String {
        let colon = self.tok.start;
        self.bump();
        let a = self.tok.start;
        self.skip_type();
        let b = self.last_end;
        let text = if b > a { self.src[a..b].trim().to_string() } else { String::new() };
        self.out.blank(colon, self.last_end.max(colon + 1));
        self.prev = Prev::Expr;
        text
    }

    fn skip_type(&mut self) -> bool {
        self.depth += 1;
        let r = self.depth < MAX_DEPTH && self.skip_type_inner();
        self.depth -= 1;
        r
    }

    fn skip_type_inner(&mut self) -> bool {
        // Function and constructor types.
        if self.word() == "abstract" && self.tok_is(&self.peek(), "new") {
            self.bump();
        }
        if self.word() == "new" {
            self.bump();
            if self.is_p("<") {
                self.skip_angle(true);
            }
            if self.is_p("(") {
                self.skip_group();
            }
            if self.is_p("=>") {
                self.bump();
                return self.skip_type();
            }
            return false;
        }
        if self.is_p("<") {
            if !self.skip_angle(true) {
                return false;
            }
            if self.is_p("(") {
                self.skip_group();
            }
            if self.is_p("=>") {
                self.bump();
                return self.skip_type();
            }
            return false;
        }
        if self.is_p("(") && self.paren_is_function_type() && !self.tok_is(&self.peek(), "(") {
            self.skip_group();
            self.bump(); // =>
            return self.skip_type();
        }
        if !self.type_operand() {
            return false;
        }
        while self.is_p("|") || self.is_p("&") {
            self.bump();
            if !self.type_operand() {
                return false;
            }
        }
        // A conditional type.
        if self.word() == "extends" && !self.tok.nl {
            let s = self.save();
            self.bump();
            if self.type_operand() {
                while self.is_p("|") || self.is_p("&") {
                    self.bump();
                    self.type_operand();
                }
                if self.is_p("?") {
                    self.bump();
                    self.skip_type();
                    if self.is_p(":") {
                        self.bump();
                        return self.skip_type();
                    }
                }
            }
            self.restore(s);
        }
        true
    }

    fn paren_is_function_type(&mut self) -> bool {
        let s = self.save();
        self.skip_group();
        let r = self.is_p("=>");
        self.restore(s);
        r
    }

    fn type_operand(&mut self) -> bool {
        if self.is_p("|") || self.is_p("&") {
            self.bump();
        }
        loop {
            let w = self.word();
            if matches!(w, "keyof" | "unique" | "readonly" | "infer") {
                let p = self.peek();
                let ends = p.k == K::Eof
                    || (p.k == K::Punct && matches!(p.text(self.src), "," | ")" | "]" | ">" | ";" | "=" | "|" | "&" | "}" | "?" | ":"));
                if !ends {
                    self.bump();
                    if w == "infer" && self.tok.k == K::Word {
                        self.bump();
                        if self.word() == "extends" {
                            let s = self.save();
                            self.bump();
                            if !self.type_operand() || self.is_p("?") {
                                self.restore(s);
                            }
                        }
                        return true;
                    }
                    continue;
                }
            }
            break;
        }
        if !self.type_primary() {
            return false;
        }
        while self.is_p("[") && !self.tok.nl {
            self.skip_group();
        }
        true
    }

    fn type_primary(&mut self) -> bool {
        match self.tok.k {
            K::Punct => match self.text() {
                "(" | "{" | "[" => {
                    self.skip_group();
                    true
                }
                "-" if self.peek().k == K::Num => {
                    self.bump();
                    self.bump();
                    true
                }
                _ => false,
            },
            K::Str | K::Num | K::TplFull => {
                self.bump();
                true
            }
            K::TplHead => {
                loop {
                    self.bump();
                    self.skip_type();
                    if self.is_p("}") {
                        let part = self.lx.template_continue(self.tok.start);
                        self.tok = part;
                        if part.k != K::TplMid {
                            self.bump();
                            return true;
                        }
                    } else {
                        return false;
                    }
                }
            }
            K::Word => {
                let w = self.text();
                if w == "typeof" {
                    self.bump();
                    if self.word() == "import" {
                        self.bump();
                        if self.is_p("(") {
                            self.skip_group();
                        }
                    } else {
                        self.bump();
                    }
                    self.entity_rest();
                    return true;
                }
                if w == "import" {
                    self.bump();
                    if self.is_p("(") {
                        self.skip_group();
                    }
                    self.entity_rest();
                    return true;
                }
                if w == "asserts" {
                    let p = self.peek();
                    if p.k == K::Word && !p.nl {
                        self.bump();
                        self.bump();
                        if self.word() == "is" && !self.tok.nl {
                            self.bump();
                            self.skip_type();
                        }
                        return true;
                    }
                }
                self.bump();
                if self.word() == "is" && !self.tok.nl {
                    self.bump();
                    return self.skip_type();
                }
                self.entity_rest();
                true
            }
            _ => false,
        }
    }

    /// `.b.c<T>` after the first name of an entity.
    fn entity_rest(&mut self) {
        while self.is_p(".") {
            self.bump();
            if matches!(self.tok.k, K::Word | K::Private) {
                self.bump();
            }
        }
        if self.is_p("<") && !self.tok.nl {
            let s = self.save();
            if !self.skip_angle(false) {
                self.restore(s);
            }
        }
    }

    /// At `<`: a type parameter or argument list, to its `>` (a `>>` is split). `params`: `=`
    /// defaults are allowed. False (nothing promised read) when it is not one.
    fn skip_angle(&mut self, params: bool) -> bool {
        let mut depth = 0i32;
        loop {
            let t = self.tok;
            match t.k {
                K::Eof => return false,
                K::Punct => {
                    let s = t.text(self.src);
                    let angles = !s.is_empty()
                        && s.bytes().all(|c| c == b'<' || c == b'>' || c == b'=')
                        && s.bytes().any(|c| c == b'<' || c == b'>')
                        && s != "=>";
                    if angles {
                        for (i, c) in s.bytes().enumerate() {
                            match c {
                                b'<' => depth += 1,
                                b'>' => {
                                    depth -= 1;
                                    if depth == 0 {
                                        let cut = t.start + i + 1;
                                        if cut < t.end {
                                            self.lx.reset_to(cut);
                                            self.last_end = cut;
                                            self.prev = Prev::Op;
                                            self.tok = self.lx.next();
                                        } else {
                                            self.bump();
                                        }
                                        return true;
                                    }
                                }
                                _ => {
                                    if !params {
                                        return false;
                                    }
                                }
                            }
                        }
                        self.bump();
                        continue;
                    }
                    match s {
                        "(" | "[" | "{" => self.skip_group(),
                        "," | "." | "|" | "&" | "?" | ":" | "=>" | "..." | "-" => self.bump(),
                        "=" if params => self.bump(),
                        _ => return false,
                    }
                }
                K::TplHead => {
                    if !self.type_primary() {
                        return false;
                    }
                }
                K::Regex => return false,
                _ => self.bump(),
            }
        }
    }

    // --------------------------------------------------------------------------------------
    // TypeScript's own declarations
    // --------------------------------------------------------------------------------------

    /// At a statement's first word: an `interface`, `type`, `declare`, `enum`, `namespace`
    /// or `abstract class`, handled whole (erased or lowered) from `start`. False when it is
    /// none of them.
    fn ts_declaration(&mut self, start: usize, export: ExportMode) -> bool {
        let w = self.word();
        let (p, p2) = self.peek2();
        let ps = p.text(self.src);
        let p2s = p2.text(self.src);
        match w {
            "interface" if p.k == K::Word && !p.nl => {
                self.bump();
                while !self.eof() && !self.is_p("{") {
                    if self.is_p("<") {
                        if !self.skip_angle(true) {
                            self.bump();
                        }
                    } else if self.is_p("(") || self.is_p("[") {
                        self.skip_group();
                    } else {
                        self.bump();
                    }
                }
                if self.is_p("{") {
                    self.skip_group();
                }
                self.out.blank(start, self.last_end);
                self.prev = Prev::Start;
                true
            }
            "type" if p.k == K::Word && !p.nl && (p2s == "=" || p2s == "<") => {
                self.bump();
                self.bump();
                if self.is_p("<") {
                    self.skip_angle(true);
                }
                self.expect("=");
                self.skip_type();
                if self.is_p(";") {
                    self.bump();
                }
                self.out.blank(start, self.last_end);
                self.prev = Prev::Start;
                true
            }
            "declare" if p.k == K::Word && !p.nl => {
                self.bump();
                let kind = self.word();
                let block = matches!(kind, "global" | "module" | "namespace" | "enum" | "class" | "interface" | "abstract")
                    || (kind == "const" && p2s == "enum");
                self.skip_to_end(block);
                self.out.blank(start, self.last_end);
                self.prev = Prev::Start;
                true
            }
            "enum" if p.k == K::Word => {
                self.enum_decl(start, export);
                true
            }
            "const" if p.k == K::Word && ps == "enum" => {
                self.bump();
                self.enum_decl(start, export);
                true
            }
            "namespace" | "module" if p.k == K::Word && !p.nl && (p2s == "{" || p2s == ".") => {
                self.namespace(start, export);
                true
            }
            "module" if p.k == K::Str => {
                self.bump();
                self.skip_to_end(true);
                self.out.blank(start, self.last_end);
                self.prev = Prev::Start;
                true
            }
            "abstract" if ps == "class" && !p.nl => {
                let t = self.tok;
                self.out.blank(t.start, t.end);
                self.bump();
                self.prev = Prev::Start;
                self.class(true, Vec::new(), export);
                true
            }
            _ => false,
        }
    }

    /// Over a declaration that is erased whole: to its `;`, the end of its line, or (`block`)
    /// past its `{ }`.
    fn skip_to_end(&mut self, block: bool) {
        let mut any = false;
        loop {
            if self.eof() || self.is_p("}") {
                return;
            }
            if any && self.tok.nl && matches!(self.prev, Prev::Expr | Prev::Paren) && self.tok.k == K::Word {
                if !matches!(self.text(), "extends" | "implements" | "is" | "keyof" | "typeof") {
                    return;
                }
            }
            any = true;
            match self.text() {
                ";" if self.tok.k == K::Punct => {
                    self.bump();
                    return;
                }
                "{" | "(" | "[" if self.tok.k == K::Punct => {
                    let curly = self.text() == "{";
                    self.skip_group();
                    if curly && block {
                        return;
                    }
                }
                "<" if self.tok.k == K::Punct => {
                    let s = self.save();
                    if !self.skip_angle(true) {
                        self.restore(s);
                        self.bump();
                    }
                }
                _ => self.bump(),
            }
        }
    }

    /// `enum E { A, B = 2, C = "c" }` as TypeScript emits it, from `start`.
    fn enum_decl(&mut self, start: usize, export: ExportMode) {
        self.bump(); // enum
        let name = self.text().to_string();
        self.bump();
        if !self.is_p("{") {
            let at = self.tok.start;
            self.note(at, "อ่าน enum ไม่ได้ / enum not read");
            return;
        }
        self.bump();
        let mut members: Vec<(String, Option<String>)> = Vec::new();
        loop {
            if self.eof() || self.is_p("}") {
                break;
            }
            let before = self.tok.start;
            let m = match self.tok.k {
                K::Str => {
                    let t = self.text();
                    t[1..t.len().saturating_sub(1).max(1)].to_string()
                }
                _ => self.text().to_string(),
            };
            self.bump();
            let init = if self.is_p("=") {
                self.bump();
                let a = self.tok.start;
                while !self.eof() && !self.is_p(",") && !self.is_p("}") {
                    if self.tok.k == K::Punct && matches!(self.text(), "(" | "[" | "{") {
                        self.skip_group();
                    } else {
                        self.bump();
                    }
                }
                Some(self.src[a..self.last_end.max(a)].to_string())
            } else {
                None
            };
            members.push((m, init));
            if self.is_p(",") {
                self.bump();
            }
            if self.tok.start == before && !self.eof() {
                self.bump();
            }
        }
        let end = self.tok.end;
        let names: Vec<String> = members.iter().map(|(m, _)| m.clone()).collect();
        let n = &name;
        let mut body = String::new();
        // What the member before gave: a number, an expression, or a string.
        enum Last {
            Num(f64),
            Expr(String),
            Str,
        }
        let mut last = Last::Num(-1.0);
        for (m, init) in &members {
            let key = jsx::js_string(m);
            match init {
                None => match &last {
                    Last::Num(v) => {
                        let v = v + 1.0;
                        body.push_str(&format!("{n}[{n}[{key}] = {}] = {key}; ", num_text(v)));
                        last = Last::Num(v);
                    }
                    Last::Expr(prev) => {
                        body.push_str(&format!("{n}[{n}[{key}] = {n}[{}] + 1] = {key}; ", jsx::js_string(prev)));
                        last = Last::Expr(m.clone());
                    }
                    Last::Str => {
                        body.push_str(&format!("{n}[{key}] = void 0; "));
                        last = Last::Str;
                    }
                },
                Some(e) => {
                    let e = strip_expr(e, self.o).trim().to_string();
                    let is_str = (e.starts_with('"') || e.starts_with('\'') || (e.starts_with('`') && !e.contains("${")))
                        && e.len() >= 2;
                    if is_str {
                        body.push_str(&format!("{n}[{key}] = {e}; "));
                        last = Last::Str;
                    } else if let Some(v) = parse_number(&e) {
                        body.push_str(&format!("{n}[{n}[{key}] = {}] = {key}; ", num_text(v)));
                        last = Last::Num(v);
                    } else {
                        let e = qualify_members(&e, n, &names);
                        body.push_str(&format!("{n}[{n}[{key}] = {e}] = {key}; "));
                        last = Last::Expr(m.clone());
                    }
                }
            }
        }
        let decl = if export == ExportMode::Named && self.ns.is_none() { "export var" } else { "var" };
        let mut js = format!("{decl} {n}; (function ({n}) {{ {body}}})({n} || ({n} = {{}}));");
        if let (Some(ns), true) = (&self.ns, export == ExportMode::Named) {
            js.push_str(&format!(" {ns}.{n} = {n};"));
        }
        self.out.replace(start, end, &js);
        self.bump(); // }
        self.prev = Prev::Start;
    }

    /// `namespace A.B { ... }` as TypeScript emits it: each name an object filled by a function.
    fn namespace(&mut self, start: usize, export: ExportMode) {
        self.bump(); // namespace / module
        let mut names = Vec::new();
        loop {
            if self.tok.k != K::Word {
                break;
            }
            names.push(self.text().to_string());
            self.bump();
            if self.is_p(".") {
                self.bump();
            } else {
                break;
            }
        }
        if names.is_empty() || !self.is_p("{") {
            let at = self.tok.start;
            self.note(at, "อ่าน namespace ไม่ได้ / namespace not read");
            return;
        }
        let open = self.tok;
        let mut head = String::new();
        if export == ExportMode::Named && self.ns.is_none() {
            head.push_str("export ");
        }
        for (i, n) in names.iter().enumerate() {
            let decl = if i == 0 { "var" } else { "let" };
            head.push_str(&format!("{decl} {n}; (function ({n}) {{ "));
        }
        let mut tail = String::new();
        for i in (0..names.len()).rev() {
            let n = &names[i];
            let arg = if i == 0 {
                format!("{n} || ({n} = {{}})")
            } else {
                let p = &names[i - 1];
                format!("{n} = {p}.{n} || ({p}.{n} = {{}})")
            };
            tail.push_str(&format!(" }})({arg});"));
        }
        if let (Some(ns), true) = (&self.ns, export == ExportMode::Named) {
            tail.push_str(&format!(" {ns}.{0} = {0};", names[0]));
        }
        self.out.replace(start, open.end, &head);
        self.bump();
        let saved = self.ns.replace(names.last().cloned().unwrap_or_default());
        self.prev = Prev::Start;
        self.walk(Stop::Close);
        self.ns = saved;
        if self.is_p("}") {
            let close = self.tok;
            self.out.replace(close.start, close.end, &tail);
            self.bump();
        }
        self.prev = Prev::Start;
    }

    // --------------------------------------------------------------------------------------
    // Modules
    // --------------------------------------------------------------------------------------

    fn import_decl(&mut self) {
        let start = self.tok.start;
        self.bump();
        let ts = self.o.ts;
        // import type ... : erased whole.
        if ts && self.word() == "type" {
            let p = self.peek();
            let default_named_type = self.tok_is(&p, "from") || self.tok_is(&p, ",");
            if !default_named_type {
                self.skip_stmt();
                self.out.blank(start, self.last_end);
                self.prev = Prev::Start;
                return;
            }
        }
        // import x = require("m") / import x = A.B
        if ts && self.tok.k == K::Word && self.tok_is(&self.peek(), "=") {
            self.out.replace(start, start + "import".len(), "const ");
            self.bump();
            self.bump();
            self.prev = Prev::Op;
            self.walk(Stop::Decl);
            if self.is_p(";") {
                self.bump();
            }
            self.prev = Prev::Start;
            return;
        }
        // The clause, read first; written after (the output goes only forwards).
        let mut kept_other = false;
        let mut named = 0usize;
        let mut type_specs: Vec<(usize, usize)> = Vec::new();
        if self.tok.k == K::Str {
            kept_other = true;
        }
        if self.tok.k == K::Word && self.word() != "from" {
            kept_other = true;
            self.bump();
            if self.is_p(",") {
                self.bump();
            }
        }
        if self.is_p("*") {
            kept_other = true;
            self.bump();
            if self.word() == "as" {
                self.bump();
                self.bump();
            }
        }
        if self.is_p("{") {
            self.bump();
            loop {
                if self.eof() || self.is_p("}") {
                    break;
                }
                let before = self.tok.start;
                let sstart = self.tok.start;
                let is_type = ts && self.word() == "type" && self.spec_type_modifier();
                if is_type {
                    self.bump();
                }
                self.bump();
                if self.word() == "as" {
                    self.bump();
                    self.bump();
                }
                if self.is_p(",") {
                    self.bump();
                }
                named += 1;
                if is_type {
                    type_specs.push((sstart, self.last_end));
                }
                if self.tok.start == before && !self.eof() {
                    self.bump();
                }
            }
            self.expect("}");
        }
        if self.word() == "from" {
            self.bump();
        }
        if self.tok.k == K::Str {
            self.bump();
        }
        if matches!(self.word(), "with" | "assert") && self.tok_is(&self.peek(), "{") && !self.tok.nl {
            self.bump();
            self.skip_group();
        }
        if self.is_p(";") {
            self.bump();
        }
        if ts && !kept_other && named > 0 && type_specs.len() == named {
            self.out.blank(start, self.last_end);
        } else {
            for (a, b) in type_specs {
                self.out.blank(a, b);
            }
        }
        self.prev = Prev::Start;
    }

    /// At `type` in `{ type A }` / `{ type A as B }`: the word is a modifier (not the name
    /// `type` itself, as in `{ type }`, `{ type as t }`).
    fn spec_type_modifier(&self) -> bool {
        let (p, p2) = self.peek2();
        if !matches!(p.k, K::Word | K::Str) {
            return false;
        }
        if self.tok_is(&p, "as") {
            // `type as x` names `type`; `type as as x` is a type-only `as`.
            return !(p2.k == K::Punct || self.tok_is(&p2, "from"));
        }
        true
    }

    /// Over the rest of a statement: to `;` (read), a `}` (not read) or the end of the line.
    fn skip_stmt(&mut self) {
        let mut any = false;
        loop {
            if self.eof() || self.is_p("}") {
                return;
            }
            if self.is_p(";") {
                self.bump();
                return;
            }
            if any && self.asi_end() {
                return;
            }
            any = true;
            if self.tok.k == K::Punct && matches!(self.text(), "(" | "[" | "{") {
                self.skip_group();
            } else {
                self.bump();
            }
        }
    }

    fn export_decl(&mut self) {
        let start = self.tok.start;
        let (p, p2) = self.peek2();
        let ps = p.text(self.src);
        let p2s = p2.text(self.src);
        let ts = self.o.ts;
        if ts {
            match ps {
                "type" if matches!(p2s, "{" | "*") => {
                    self.skip_stmt();
                    self.out.blank(start, self.last_end);
                    self.prev = Prev::Start;
                    return;
                }
                "interface" | "declare" | "type" | "enum" | "const" | "namespace" | "module" | "abstract" => {
                    let s = self.save();
                    self.bump();
                    if ps == "abstract" || ps == "enum" || ps == "namespace" || ps == "module" || ps == "const" {
                        // Kept exported: only what TypeScript adds is changed.
                        let erase_from = self.tok.start;
                        let mode = ExportMode::Named;
                        let handled = if matches!(ps, "enum" | "namespace" | "module") || (ps == "const" && p2s == "enum") {
                            self.ts_declaration(start, mode)
                        } else if ps == "abstract" {
                            self.ts_declaration(erase_from, mode)
                        } else {
                            false
                        };
                        if handled {
                            return;
                        }
                    } else if self.ts_declaration(start, ExportMode::Named) {
                        return;
                    }
                    self.restore(s);
                }
                "=" => {
                    self.out.replace(start, p.end, "module.exports =");
                    self.bump();
                    self.bump();
                    self.prev = Prev::Op;
                    self.walk(Stop::Decl);
                    self.prev = Prev::Start;
                    return;
                }
                "import" if p2.k == K::Word => {
                    self.out.replace(start, p.end, "export const");
                    self.bump();
                    self.bump();
                    self.bump();
                    self.expect("=");
                    self.prev = Prev::Op;
                    self.walk(Stop::Decl);
                    self.prev = Prev::Start;
                    return;
                }
                "as" if p2s == "namespace" => {
                    self.skip_stmt();
                    self.out.blank(start, self.last_end);
                    self.prev = Prev::Start;
                    return;
                }
                "default" if p2s == "interface" => {
                    self.bump();
                    self.bump();
                    self.skip_to_end(true);
                    self.out.blank(start, self.last_end);
                    self.prev = Prev::Start;
                    return;
                }
                "function" => {
                    let s = self.save();
                    self.bump(); // export
                    if !self.function_has_body() {
                        self.skip_signature_after_function();
                        self.out.blank(start, self.last_end);
                        self.prev = Prev::Start;
                        return;
                    }
                    self.restore(s);
                }
                "async" if p2s == "function" => {
                    let s = self.save();
                    self.bump(); // export
                    self.bump(); // async
                    if !self.function_has_body() {
                        self.skip_signature_after_function();
                        self.out.blank(start, self.last_end);
                        self.prev = Prev::Start;
                        return;
                    }
                    self.restore(s);
                }
                _ => {}
            }
        }
        // Inside a namespace: the declaration stays local and goes on the namespace's object.
        if let Some(ns) = self.ns.clone() {
            let t = self.tok;
            self.out.blank(t.start, t.end);
            self.bump();
            self.prev = Prev::Start;
            let w = self.word();
            let p = self.peek();
            match w {
                "const" if self.tok_is(&p, "enum") => {
                    let s = self.tok.start;
                    self.ts_declaration(s, ExportMode::Named);
                }
                "var" | "let" | "const" => {
                    let names = self.var_decl();
                    if self.is_p(";") {
                        self.bump();
                    }
                    let a: String = names.iter().map(|x| format!(" {ns}.{x} = {x};")).collect();
                    self.out.insert(self.last_end, &format!(";{a}"));
                    self.prev = Prev::Start;
                }
                "function" | "class" | "async" | "abstract" => {
                    let name = {
                        let mut l = self.lx.clone();
                        let mut t = p;
                        while t.k == K::Word && matches!(t.text(self.src), "function" | "class" | "async" | "abstract") {
                            t = l.next();
                        }
                        if self.tok_is(&t, "*") {
                            t = l.next();
                        }
                        (t.k == K::Word).then(|| t.text(self.src).to_string())
                    };
                    let start = self.tok.start;
                    if w == "abstract" {
                        let t = self.tok;
                        self.out.blank(t.start, t.end);
                        self.bump();
                    }
                    if self.word() == "async" {
                        self.bump();
                    }
                    if self.word() == "function" {
                        self.function(true, start);
                    } else if self.word() == "class" {
                        self.class(true, Vec::new(), ExportMode::None);
                    }
                    if let Some(n) = name {
                        self.out.insert(self.last_end, &format!(" {ns}.{n} = {n};"));
                    }
                    self.prev = Prev::Start;
                }
                "enum" | "namespace" | "module" => {
                    let s = self.tok.start;
                    if !self.ts_declaration(s, ExportMode::Named) {
                        self.bump();
                    }
                }
                _ => {
                    let at = self.tok.start;
                    self.note(at, "export นี้ใน namespace ยังไม่แปลง / this export inside a namespace is not converted");
                }
            }
            return;
        }
        self.bump(); // export
        if self.word() == "default" {
            self.bump();
            let w = self.word();
            if self.is_p("@") {
                if self.o.experimental_decorators {
                    // `export default` comes back after the class, as `export default Name;`.
                    self.out.blank(start, self.last_end);
                }
                self.decorated(ExportMode::Default(start));
                return;
            }
            if w == "abstract" && ts {
                let t = self.tok;
                self.out.blank(t.start, t.end);
                self.bump();
            }
            if self.word() == "class" {
                self.class(true, Vec::new(), ExportMode::Default(start));
                return;
            }
            self.prev = if matches!(self.word(), "function" | "async") { Prev::Start } else { Prev::Op };
            return;
        }
        if self.is_p("@") {
            self.decorated(ExportMode::Named);
            return;
        }
        if self.word() == "class" {
            self.class(true, Vec::new(), ExportMode::Named);
            return;
        }
        if ts && self.is_p("{") {
            // export { a, type B } (from "m")?
            self.bump();
            let mut type_specs = Vec::new();
            let mut named = 0;
            loop {
                if self.eof() || self.is_p("}") {
                    break;
                }
                let before = self.tok.start;
                let sstart = self.tok.start;
                let is_type = self.word() == "type" && self.spec_type_modifier();
                if is_type {
                    self.bump();
                }
                self.bump();
                if self.word() == "as" {
                    self.bump();
                    self.bump();
                }
                if self.is_p(",") {
                    self.bump();
                }
                named += 1;
                if is_type {
                    type_specs.push((sstart, self.last_end));
                }
                if self.tok.start == before && !self.eof() {
                    self.bump();
                }
            }
            self.expect("}");
            if self.word() == "from" {
                self.bump();
                if self.tok.k == K::Str {
                    self.bump();
                }
            }
            if self.is_p(";") {
                self.bump();
            }
            if named > 0 && type_specs.len() == named {
                self.out.blank(start, self.last_end);
            } else {
                for (a, b) in type_specs {
                    self.out.blank(a, b);
                }
            }
            self.prev = Prev::Start;
            return;
        }
        self.prev = Prev::Start;
    }

    // --------------------------------------------------------------------------------------
    // Classes and decorators
    // --------------------------------------------------------------------------------------

    /// At `@`: the decorator's expression as JavaScript; the decorator erased.
    fn decorator(&mut self) -> String {
        let start = self.tok.start;
        self.bump();
        let a = self.tok.start;
        if self.is_p("(") {
            self.skip_group();
        } else {
            if matches!(self.tok.k, K::Word) {
                self.bump();
            }
            loop {
                if self.is_p(".") {
                    self.bump();
                    if matches!(self.tok.k, K::Word | K::Private) {
                        self.bump();
                    }
                } else if self.is_p("<") && self.o.ts {
                    let s = self.save();
                    if !self.skip_angle(false) {
                        self.restore(s);
                        break;
                    }
                } else if self.is_p("(") && !self.tok.nl {
                    self.skip_group();
                } else {
                    break;
                }
            }
        }
        let end = self.last_end.max(a);
        let js = strip_expr(&self.src[a..end], self.o);
        self.out.blank(start, end);
        self.prev = Prev::Start;
        js.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    /// At `@` before a class (or `export`): the decorators, then what they decorate.
    fn decorated(&mut self, mut export: ExportMode) {
        let mut decos = Vec::new();
        let first = self.tok.start;
        while self.is_p("@") {
            decos.push(self.decorator());
        }
        if self.word() == "export" && export == ExportMode::None {
            let start = self.tok.start;
            self.bump();
            if self.word() == "default" {
                self.bump();
                export = ExportMode::Default(start);
            } else {
                export = ExportMode::Named;
            }
        }
        if self.word() == "abstract" && self.o.ts {
            let t = self.tok;
            self.out.blank(t.start, t.end);
            self.bump();
        }
        if self.word() == "class" {
            self.class(true, decos, export);
        } else {
            self.note(first, "decorator นอก class / a decorator not on a class");
        }
    }

    /// Whether the class body ahead (from `class`) holds a `@`.
    fn class_body_has_decorator(&self) -> bool {
        let mut l = self.lx.clone();
        loop {
            let t = l.next();
            match t.k {
                K::Eof => return false,
                K::Punct => match t.text(self.src) {
                    "(" | "[" => {
                        if skip_balanced(&mut l, t, false).is_none() {
                            return false;
                        }
                    }
                    "{" => {
                        let mut found = false;
                        let mut depth = 1usize;
                        let mut tpl: Vec<usize> = Vec::new();
                        loop {
                            let u = l.next();
                            match u.k {
                                K::Eof => return found,
                                K::TplHead => tpl.push(depth),
                                K::Punct => match u.text(self.src) {
                                    "@" => found = true,
                                    "{" | "(" | "[" => depth += 1,
                                    "}" if tpl.last() == Some(&depth) => {
                                        let part = l.template_continue(u.start);
                                        if part.k == K::TplTail {
                                            tpl.pop();
                                        }
                                    }
                                    "}" | ")" | "]" => {
                                        depth -= 1;
                                        if depth == 0 {
                                            return found;
                                        }
                                    }
                                    _ => {}
                                },
                                _ => {}
                            }
                        }
                    }
                    _ => {}
                },
                _ => {}
            }
        }
    }

    fn class(&mut self, decl: bool, decos: Vec<String>, export: ExportMode) {
        let class_tok = self.tok;
        let any_deco = !decos.is_empty() || self.class_body_has_decorator();
        let lower = any_deco && self.o.experimental_decorators;
        self.bump(); // class
        let name = if self.tok.k == K::Word && !matches!(self.word(), "extends" | "implements") {
            let n = self.text().to_string();
            self.bump();
            Some(n)
        } else {
            None
        };
        let cname = name.clone().unwrap_or_else(|| "_default".to_string());
        let prefix = lower && decl && (!decos.is_empty() || matches!(export, ExportMode::Default(_)));
        if any_deco && !self.o.experimental_decorators {
            self.note(
                class_tok.start,
                "decorator แบบมาตรฐาน (ไม่มี experimentalDecorators ใน tsconfig) ยังไม่แปลง / standard decorators are not converted yet",
            );
        }
        if prefix {
            if let ExportMode::Default(s) = export {
                self.out.blank(s, class_tok.start);
            }
            self.out.insert(class_tok.start, &format!("let {cname} = "));
        }
        if self.o.ts && self.is_p("<") {
            let start = self.tok.start;
            if self.skip_angle(true) {
                self.out.blank(start, self.last_end);
            }
        }
        let mut derived = false;
        if self.word() == "extends" {
            derived = true;
            self.bump();
            self.prev = Prev::Op;
            self.heritage();
        }
        if self.o.ts && self.word() == "implements" {
            let start = self.tok.start;
            self.bump();
            loop {
                self.skip_type();
                if self.is_p(",") {
                    self.bump();
                } else {
                    break;
                }
            }
            self.out.blank(start, self.last_end);
        }
        let mut members = Vec::new();
        if self.is_p("{") {
            self.class_body(derived, &mut members);
        }
        self.prev = if decl { Prev::Block } else { Prev::Expr };
        if !lower {
            return;
        }
        if !decl {
            self.note(class_tok.start, "decorator บน class expression ยังไม่แปลง / decorators on a class expression are not converted");
            return;
        }
        if name.is_none() && !prefix {
            self.note(class_tok.start, "decorator บน class ที่ไม่มีชื่อ / decorators on a class without a name");
            return;
        }
        self.helpers.insert("__decorate");
        let meta = self.o.decorator_metadata;
        let mut tail = String::new();
        let mut ctor_param_decos = Vec::new();
        let mut ctor_types = Vec::new();
        for m in &members {
            if m.is_ctor {
                ctor_param_decos = m.param_decos.clone();
                ctor_types = m.param_types.clone();
                continue;
            }
            if m.decos.is_empty() && m.param_decos.is_empty() {
                continue;
            }
            let target = if m.is_static { cname.clone() } else { format!("{cname}.prototype") };
            let mut list = m.decos.clone();
            for (i, d) in &m.param_decos {
                self.helpers.insert("__param");
                list.push(format!("__param({i}, {d})"));
            }
            if meta {
                self.helpers.insert("__metadata");
                match m.kind {
                    MemberKind::Field => list.push(format!("__metadata(\"design:type\", {})", meta_type(&m.field_type))),
                    MemberKind::Method => {
                        list.push("__metadata(\"design:type\", Function)".to_string());
                        let ps: Vec<String> = m.param_types.iter().map(|t| meta_type(t)).collect();
                        list.push(format!("__metadata(\"design:paramtypes\", [{}])", ps.join(", ")));
                        list.push(format!("__metadata(\"design:returntype\", {})", meta_type(&m.ret)));
                    }
                    MemberKind::Accessor => {
                        let t = if !m.ret.is_empty() { m.ret.clone() } else { m.param_types.first().cloned().unwrap_or_default() };
                        list.push(format!("__metadata(\"design:type\", {})", meta_type(&t)));
                    }
                }
            }
            let desc = if m.kind == MemberKind::Field { "void 0" } else { "null" };
            tail.push_str(&format!(" __decorate([{}], {target}, {}, {desc});", list.join(", "), m.key));
        }
        if !decos.is_empty() || !ctor_param_decos.is_empty() {
            let mut list = decos.clone();
            for (i, d) in &ctor_param_decos {
                self.helpers.insert("__param");
                list.push(format!("__param({i}, {d})"));
            }
            if meta {
                self.helpers.insert("__metadata");
                let ps: Vec<String> = ctor_types.iter().map(|t| meta_type(t)).collect();
                list.push(format!("__metadata(\"design:paramtypes\", [{}])", ps.join(", ")));
            }
            if prefix {
                tail.push_str(&format!(" {cname} = __decorate([{}], {cname});", list.join(", ")));
            } else {
                self.note(class_tok.start, "decorator ของ constructor ใน class ที่ประกาศไว้แล้ว / constructor parameter decorators here are not converted");
            }
        }
        if prefix {
            if let ExportMode::Default(_) = export {
                tail.push_str(&format!(" export default {cname};"));
            }
        }
        if !tail.is_empty() {
            self.out.insert(self.last_end, &format!(";{tail}"));
        }
    }

    /// The expression after `extends`, its type arguments erased, to the class body.
    fn heritage(&mut self) {
        loop {
            if self.eof() || self.is_p("{") || self.word() == "implements" {
                return;
            }
            if self.o.ts && self.is_p("<") && matches!(self.prev, Prev::Expr | Prev::Paren) {
                let start = self.tok.start;
                let s = self.save();
                if self.skip_angle(false) {
                    self.out.blank(start, self.last_end);
                    self.prev = Prev::Expr;
                    continue;
                }
                self.restore(s);
                self.bump();
                continue;
            }
            let before = (self.tok.start, self.tok.k);
            self.step();
            if (self.tok.start, self.tok.k) == before && !self.eof() {
                self.bump();
            }
        }
    }

    fn class_body(&mut self, derived: bool, members: &mut Vec<Member>) {
        self.bump(); // {
        self.prev = Prev::Start;
        loop {
            if self.eof() || self.is_p("}") {
                break;
            }
            let before = self.tok.start;
            if self.is_p(";") {
                self.bump();
                continue;
            }
            let mut decos = Vec::new();
            while self.is_p("@") {
                decos.push(self.decorator());
            }
            let mstart = self.tok.start;
            let mut is_static = false;
            let mut drop = false;
            loop {
                let w = self.word();
                if !matches!(
                    w,
                    "public" | "private" | "protected" | "readonly" | "override" | "declare" | "abstract" | "static" | "accessor"
                ) {
                    break;
                }
                let p = self.peek();
                if p.k == K::Eof || (p.k == K::Punct && matches!(p.text(self.src), "(" | "=" | ";" | ":" | "?" | "!" | "}" | "<"))
                {
                    break;
                }
                if w == "static" {
                    if self.tok_is(&p, "{") {
                        break;
                    }
                    is_static = true;
                    self.bump();
                    continue;
                }
                if w == "declare" || w == "abstract" {
                    drop = true;
                    self.bump();
                    continue;
                }
                if w == "accessor" {
                    self.bump();
                    continue;
                }
                if self.o.ts {
                    let t = self.tok;
                    self.out.blank(t.start, t.end);
                }
                self.bump();
            }
            if self.word() == "static" && self.tok_is(&self.peek(), "{") {
                self.bump();
                self.block();
                self.prev = Prev::Start;
                continue;
            }
            if self.o.ts && (drop || (self.is_p("[") && self.index_signature_ahead()) || self.member_is_overload()) {
                self.skip_member();
                self.out.blank(mstart, self.last_end);
                self.prev = Prev::Start;
                continue;
            }
            let mut kind = MemberKind::Method;
            loop {
                let w = self.word();
                if matches!(w, "get" | "set" | "async") {
                    let p = self.peek();
                    if !p.nl && (matches!(p.k, K::Word | K::Str | K::Num | K::Private) || self.tok_is(&p, "[") || self.tok_is(&p, "*")) {
                        if w != "async" {
                            kind = MemberKind::Accessor;
                        }
                        self.bump();
                        continue;
                    }
                }
                if self.is_p("*") {
                    self.bump();
                    continue;
                }
                break;
            }
            let key = match self.tok.k {
                K::Word | K::Private => {
                    let k = jsx::js_string(self.text());
                    self.bump();
                    k
                }
                K::Str => {
                    let k = self.text().to_string();
                    self.bump();
                    k
                }
                K::Num => {
                    let k = jsx::js_string(self.text());
                    self.bump();
                    k
                }
                K::Punct if self.text() == "[" => {
                    let a = self.tok.end;
                    self.bump();
                    self.prev = Prev::Op;
                    self.walk(Stop::Close);
                    let b = self.tok.start;
                    self.expect("]");
                    strip_expr(&self.src[a..b.max(a)], self.o).trim().to_string()
                }
                _ => String::new(),
            };
            let is_ctor = key == "\"constructor\"" && !is_static;
            if self.o.ts && (self.is_p("?") || self.is_p("!")) {
                let t = self.tok;
                self.out.blank(t.start, t.end);
                self.bump();
            }
            let mut member = Member {
                key,
                is_static,
                kind,
                decos,
                param_decos: Vec::new(),
                param_types: Vec::new(),
                ret: String::new(),
                field_type: String::new(),
                is_ctor,
            };
            if self.is_p("(") || (self.o.ts && self.is_p("<")) {
                let (info, ret) = self.method_rest(if is_ctor { Some(derived) } else { None });
                member.param_decos = info.decos;
                member.param_types = info.types;
                member.ret = ret;
            } else {
                member.kind = MemberKind::Field;
                if self.o.ts && self.is_p(":") {
                    member.field_type = self.erase_type();
                }
                if self.is_p("=") {
                    self.bump();
                    self.prev = Prev::Op;
                    self.walk(Stop::Field);
                }
                if self.is_p(";") {
                    self.bump();
                }
            }
            members.push(member);
            self.prev = Prev::Start;
            if self.tok.start == before && !self.eof() {
                self.bump();
            }
        }
        self.expect("}");
    }

    /// `[key: string]: T` here.
    fn index_signature_ahead(&self) -> bool {
        let (p, p2) = self.peek2();
        p.k == K::Word && self.tok_is(&p2, ":")
    }

    /// The member ahead is a method signature without a body (an overload, or `foo?(): T;`).
    fn member_is_overload(&mut self) -> bool {
        let s = self.save();
        loop {
            let w = self.word();
            if matches!(w, "get" | "set" | "async") {
                let p = self.peek();
                if !p.nl && (matches!(p.k, K::Word | K::Str | K::Num | K::Private) || self.tok_is(&p, "[")) {
                    self.bump();
                    continue;
                }
            }
            if self.is_p("*") {
                self.bump();
                continue;
            }
            break;
        }
        match self.tok.k {
            K::Word | K::Str | K::Num | K::Private => self.bump(),
            K::Punct if self.text() == "[" => self.skip_group(),
            _ => {
                self.restore(s);
                return false;
            }
        }
        if self.is_p("?") {
            self.bump();
        }
        if self.is_p("<") && !self.skip_angle(true) {
            self.restore(s);
            return false;
        }
        if !self.is_p("(") {
            self.restore(s);
            return false;
        }
        self.skip_group();
        if self.is_p(":") {
            self.bump();
            self.skip_type();
        }
        let r = !self.is_p("{");
        self.restore(s);
        r
    }

    /// Over a member that is erased whole (to its `;`, or the end of its line).
    fn skip_member(&mut self) {
        let mut any = false;
        loop {
            if self.eof() || self.is_p("}") {
                return;
            }
            if self.is_p(";") {
                self.bump();
                return;
            }
            if any && self.tok.nl && matches!(self.prev, Prev::Expr | Prev::Paren) {
                let starts = matches!(self.tok.k, K::Word | K::Private | K::Str) || self.is_p("[") || self.is_p("@") || self.is_p("*");
                if starts && !matches!(self.text(), "extends" | "is" | "keyof" | "typeof") {
                    return;
                }
            }
            any = true;
            if self.tok.k == K::Punct && matches!(self.text(), "(" | "[" | "{") {
                self.skip_group();
            } else if self.is_p("<") {
                let s = self.save();
                if !self.skip_angle(true) {
                    self.restore(s);
                    self.bump();
                }
            } else if self.is_p(":") {
                self.bump();
                self.skip_type();
            } else {
                self.bump();
            }
        }
    }
}

/// A number written the way JavaScript prints it (integers without `.0`).
fn num_text(v: f64) -> String {
    if v.fract() == 0.0 && v.abs() < 1e15 {
        format!("{}", v as i64)
    } else {
        format!("{v}")
    }
}

fn parse_number(e: &str) -> Option<f64> {
    let s = e.trim();
    let (neg, s) = match s.strip_prefix('-') {
        Some(r) => (true, r.trim()),
        None => (false, s),
    };
    let s = s.replace('_', "");
    let v = if let Some(h) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        i64::from_str_radix(h, 16).ok()? as f64
    } else if let Some(b) = s.strip_prefix("0b").or_else(|| s.strip_prefix("0B")) {
        i64::from_str_radix(b, 2).ok()? as f64
    } else if let Some(o) = s.strip_prefix("0o").or_else(|| s.strip_prefix("0O")) {
        i64::from_str_radix(o, 8).ok()? as f64
    } else {
        if s.is_empty() || !s.bytes().all(|c| c.is_ascii_digit() || c == b'.' || c == b'e' || c == b'E' || c == b'+' || c == b'-') {
            return None;
        }
        s.parse::<f64>().ok()?
    };
    Some(if neg { -v } else { v })
}

/// Names of earlier members inside an enum member's initialiser read as `E.name`.
fn qualify_members(e: &str, enum_name: &str, members: &[String]) -> String {
    let mut lx = Lexer::new(e);
    let mut out = String::new();
    let mut at = 0;
    let mut after_dot = false;
    loop {
        let t = lx.next();
        if t.k == K::Eof {
            break;
        }
        let s = t.text(e);
        if t.k == K::Word && !after_dot && members.iter().any(|m| m == s) {
            out.push_str(&e[at..t.start]);
            out.push_str(&format!("{enum_name}.{s}"));
            at = t.end;
        }
        after_dot = t.k == K::Punct && (s == "." || s == "?.");
    }
    out.push_str(&e[at..]);
    out
}

/// A type as TypeScript's `emitDecoratorMetadata` writes it: the constructor that stands for
/// it at run time.
fn meta_type(t: &str) -> String {
    let t = t.trim();
    let t = t.strip_prefix("readonly ").unwrap_or(t).trim();
    if t.is_empty() {
        return "Object".into();
    }
    if t.ends_with("[]") || t.starts_with("Array<") || t.starts_with("ReadonlyArray<") || t.starts_with('[') {
        return "Array".into();
    }
    match t {
        "string" => return "String".into(),
        "number" => return "Number".into(),
        "boolean" => return "Boolean".into(),
        "bigint" => return "BigInt".into(),
        "symbol" => return "Symbol".into(),
        "void" | "undefined" | "null" | "never" => return "void 0".into(),
        "any" | "unknown" | "object" => return "Object".into(),
        "true" | "false" => return "Boolean".into(),
        _ => {}
    }
    if t.starts_with('"') || t.starts_with('\'') || t.starts_with('`') {
        return "String".into();
    }
    if parse_number(t).is_some() {
        return "Number".into();
    }
    if t.contains("=>") {
        return "Function".into();
    }
    if t.contains('|') || t.contains('&') || t.starts_with('{') || t.starts_with('(') {
        return "Object".into();
    }
    let base = t.split('<').next().unwrap_or(t).trim();
    if !base.is_empty() && base.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '$' || c == '.') {
        let root = base.split('.').next().unwrap_or(base);
        return format!("(typeof {root} === \"undefined\" ? Object : {base})");
    }
    "Object".into()
}
