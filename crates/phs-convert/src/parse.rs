//! PHP 8's grammar read into `ast`: statements (with the `if (): endif;` way templates write
//! them), declarations (namespaces, `use`, classes, interfaces, traits, enums, attributes, promoted
//! constructor parameters, typed properties and constants), and expressions by PHP's own order of
//! operators (`!$a = f()`, `-2 ** 2`, `a ?: b`, `$x ?? $y = 1`, `fn`, `match`, `?->`, `static::`).
//!
//! What if: keywords in any case (`TRUE`, `Array()`, `FOREACH`); a keyword as a method's or a
//! property's name (`$q->list`, `function print()`); `?>` ends a statement; HTML between `<?php
//! if (): ?>` and `<?php endif ?>`; `[, $b] = $pair`; a trailing comma anywhere PHP allows one;
//! a file that stops in the middle - said with its line, never half read without a word.

use crate::ast::*;
use crate::lex::{self, Error, Token, T};

pub struct Parser {
    toks: Vec<Token>,
    i: usize,
    /// How deep statements and expressions are nested now.
    depth: u32,
}

/// The deepest nesting read: real code stays far below it; a file nested deeper (made to, or
/// broken) is said, never a crash for want of stack.
pub const MAX_DEPTH: u32 = 400;

/// The stack the reader runs on: [`MAX_DEPTH`] levels fit in it, even in a debug build, whatever
/// thread calls (Windows gives a program's first thread 1 MB).
pub const STACK: usize = 64 * 1024 * 1024;

/// A whole PHP file.
pub fn parse(src: &str) -> Result<Vec<Stmt>, Error> {
    let src = src.to_string();
    match std::thread::Builder::new().name("phs-convert reader".into()).stack_size(STACK).spawn(move || parse_here(&src)) {
        Ok(h) => h.join().unwrap_or_else(|_| Err(Error { line: 0, msg: "the reader stopped".into() })),
        // no thread to be had (the machine out of them): said, not read on a stack it may not fit
        Err(e) => Err(Error { line: 0, msg: format!("no thread for the reader: {e}") }),
    }
}

fn parse_here(src: &str) -> Result<Vec<Stmt>, Error> {
    let mut p = Parser { toks: lex::lex(src)?, i: 0, depth: 0 };
    let mut out = Vec::new();
    while !p.at_eof() {
        let s = p.stmt()?;
        let halt = s.s == S::Halt;
        out.push(s);
        if halt {
            break;
        }
    }
    Ok(out)
}

/// One expression of PHP code (inside `{$...}` in a string).
pub fn parse_expr(code: &str, line: u32) -> Result<Expr, Error> {
    let mut p = Parser { toks: lex::lex_code(code, line)?, i: 0, depth: 0 };
    let e = p.expr()?;
    if !p.at_eof() {
        return p.unexpected("the end of what is put in the string");
    }
    Ok(e)
}

const ASSIGN: &[&str] = &["=", "+=", "-=", "*=", "/=", ".=", "%=", "**=", "&=", "|=", "^=", "<<=", ">>=", "??="];

/// Where a word may only be a statement's keyword.
const END_WORDS: &[&str] = &["endif", "endwhile", "endfor", "endforeach", "endswitch", "enddeclare", "else", "elseif"];

fn lvalue(e: &Expr) -> bool {
    matches!(e, Expr::Var(_) | Expr::VarVar(_) | Expr::Index { .. } | Expr::Prop { .. } | Expr::StaticProp { .. } | Expr::Array { .. } | Expr::List(_))
}

/// An infix operator: its binding power, its name, whether it binds to the right.
fn infix(t: &T) -> Option<(u8, &'static str, bool)> {
    Some(match t {
        T::Name(n) => match n.to_ascii_lowercase().as_str() {
            "or" => (1, "or", false),
            "xor" => (2, "xor", false),
            "and" => (3, "and", false),
            "instanceof" => (20, "instanceof", false),
            _ => return None,
        },
        T::Op(op) => match *op {
            "?" => (5, "?", false),
            "??" => (7, "??", true),
            "||" => (8, "||", false),
            "&&" => (9, "&&", false),
            "|" => (10, "|", false),
            "^" => (11, "^", false),
            "&" => (12, "&", false),
            "==" | "!=" | "===" | "!==" | "<>" | "<=>" => (13, op, false),
            "<" | "<=" | ">" | ">=" => (14, op, false),
            "." => (15, ".", false),
            "<<" | ">>" => (16, op, false),
            "+" | "-" => (17, op, false),
            "*" | "/" | "%" => (18, op, false),
            "**" => (22, "**", true),
            _ => return None,
        },
        _ => return None,
    })
}

impl Parser {
    fn peek(&self) -> &T {
        &self.toks[self.i.min(self.toks.len() - 1)].t
    }

    fn peek_at(&self, n: usize) -> &T {
        &self.toks[(self.i + n).min(self.toks.len() - 1)].t
    }

    fn line(&self) -> u32 {
        self.toks[self.i.min(self.toks.len() - 1)].line
    }

    fn bump(&mut self) -> T {
        let t = self.peek().clone();
        if self.i < self.toks.len() - 1 {
            self.i += 1;
        }
        t
    }

    fn at_eof(&self) -> bool {
        matches!(self.peek(), T::Eof)
    }

    fn is_op(&self, op: &str) -> bool {
        matches!(self.peek(), T::Op(o) if *o == op)
    }

    fn is_op_at(&self, n: usize, op: &str) -> bool {
        matches!(self.peek_at(n), T::Op(o) if *o == op)
    }

    fn eat_op(&mut self, op: &str) -> bool {
        if self.is_op(op) {
            self.bump();
            true
        } else {
            false
        }
    }

    /// A keyword: a word alone (no `\`), any case.
    fn is_kw(&self, kw: &str) -> bool {
        kw_of(self.peek()).is_some_and(|w| w == kw)
    }

    fn is_kw_at(&self, n: usize, kw: &str) -> bool {
        kw_of(self.peek_at(n)).is_some_and(|w| w == kw)
    }

    fn eat_kw(&mut self, kw: &str) -> bool {
        if self.is_kw(kw) {
            self.bump();
            true
        } else {
            false
        }
    }

    fn unexpected<X>(&self, wanted: &str) -> Result<X, Error> {
        let found = match self.peek() {
            T::Eof => "the end of the file".to_string(),
            T::Html(_) => "HTML".to_string(),
            T::Close => "?>".to_string(),
            T::OpenEcho => "<?=".to_string(),
            T::Op(o) => format!("`{o}`"),
            T::Name(n) => format!("`{n}`"),
            T::Var(v) => format!("`${v}`"),
            T::Str(_) | T::Tmpl(_) => "a string".to_string(),
            T::Int(n) | T::Float(n) => format!("`{n}`"),
            T::Cast(c) => format!("`({c})`"),
            T::Shell(_) => "a `command`".to_string(),
        };
        Err(Error { line: self.line(), msg: format!("{wanted} was wanted, {found} was found") })
    }

    fn expect_op(&mut self, op: &str) -> Result<(), Error> {
        if self.eat_op(op) {
            Ok(())
        } else {
            self.unexpected(&format!("`{op}`"))
        }
    }

    fn expect_kw(&mut self, kw: &str) -> Result<(), Error> {
        if self.eat_kw(kw) {
            Ok(())
        } else {
            self.unexpected(&format!("`{kw}`"))
        }
    }

    /// `;`, or `?>` which ends a statement too.
    fn semi(&mut self) -> Result<(), Error> {
        if self.eat_op(";") || matches!(self.peek(), T::Close) && {
            self.bump();
            true
        } {
            Ok(())
        } else if self.at_eof() {
            // the last statement of a file that ends without ?> nor ;
            Ok(())
        } else {
            self.unexpected("`;`")
        }
    }

    /// A word: a name, or a keyword used as one (a method's name, a constant's after `::`).
    fn word(&mut self) -> Result<String, Error> {
        match self.bump() {
            T::Name(n) => Ok(n),
            _ => {
                self.i -= 1;
                self.unexpected("a name")
            }
        }
    }

    fn var_name(&mut self) -> Result<String, Error> {
        match self.bump() {
            T::Var(n) => Ok(n),
            _ => {
                self.i -= 1;
                self.unexpected("a $variable")
            }
        }
    }

    // ---------------------------------------------------------------- statements

    fn stmt(&mut self) -> Result<Stmt, Error> {
        let line = self.line();
        self.deeper()?;
        let s = self.stmt_kind();
        self.depth -= 1;
        Ok(Stmt { line, s: s? })
    }

    fn deeper(&mut self) -> Result<(), Error> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            self.depth -= 1;
            return Err(Error { line: self.line(), msg: format!("nested more than {MAX_DEPTH} deep") });
        }
        Ok(())
    }

    fn block(&mut self) -> Result<Vec<Stmt>, Error> {
        self.expect_op("{")?;
        let mut out = Vec::new();
        while !self.is_op("}") {
            if self.at_eof() {
                return self.unexpected("`}`");
            }
            out.push(self.stmt()?);
        }
        self.bump();
        Ok(out)
    }

    /// Statements up to one of `ends` (not taken).
    fn until(&mut self, ends: &[&str]) -> Result<Vec<Stmt>, Error> {
        let mut out = Vec::new();
        while !ends.iter().any(|e| self.is_kw(e)) {
            if self.at_eof() {
                return self.unexpected(&format!("`{}`", ends.join("` or `")));
            }
            out.push(self.stmt()?);
        }
        Ok(out)
    }

    /// A loop's or an `if`'s body: a block, or one statement.
    fn body(&mut self) -> Result<Vec<Stmt>, Error> {
        if self.is_op("{") {
            self.block()
        } else {
            Ok(vec![self.stmt()?])
        }
    }

    fn paren_expr(&mut self) -> Result<Expr, Error> {
        self.expect_op("(")?;
        let e = self.expr()?;
        self.expect_op(")")?;
        Ok(e)
    }

    fn stmt_kind(&mut self) -> Result<S, Error> {
        match self.peek().clone() {
            T::Html(h) => {
                self.bump();
                return Ok(S::Html(h));
            }
            T::OpenEcho => {
                self.bump();
                let list = self.expr_list()?;
                self.semi()?;
                return Ok(S::Echo(list));
            }
            T::Close => {
                self.bump();
                return Ok(S::Nop);
            }
            T::Op(";") => {
                self.bump();
                return Ok(S::Nop);
            }
            T::Op("{") => return Ok(S::Block(self.block()?)),
            T::Op("#[") => {
                let attrs = self.attrs()?;
                return self.declaration(attrs);
            }
            _ => {}
        }
        let Some(kw) = kw_of(self.peek()) else { return self.expr_stmt() };
        // a word followed by `::`, `(` (most), `->`... is an expression
        let call_like = self.is_op_at(1, "::") || self.is_op_at(1, "->");
        if call_like {
            return self.expr_stmt();
        }
        match kw.as_str() {
            "if" => self.if_stmt(),
            "while" => {
                self.bump();
                let cond = self.paren_expr()?;
                let body = if self.eat_op(":") {
                    let b = self.until(&["endwhile"])?;
                    self.bump();
                    self.semi()?;
                    b
                } else {
                    self.body()?
                };
                Ok(S::While { cond, body })
            }
            "do" => {
                self.bump();
                let body = self.body()?;
                self.expect_kw("while")?;
                let cond = self.paren_expr()?;
                self.semi()?;
                Ok(S::DoWhile { body, cond })
            }
            "for" => {
                self.bump();
                self.expect_op("(")?;
                let init = self.opt_list(";")?;
                self.expect_op(";")?;
                let cond = self.opt_list(";")?;
                self.expect_op(";")?;
                let step = self.opt_list(")")?;
                self.expect_op(")")?;
                let body = if self.eat_op(":") {
                    let b = self.until(&["endfor"])?;
                    self.bump();
                    self.semi()?;
                    b
                } else {
                    self.body()?
                };
                Ok(S::For { init, cond, step, body })
            }
            "foreach" => self.foreach(),
            "switch" => self.switch(),
            "break" | "continue" => {
                self.bump();
                let level = if self.is_op(";") || matches!(self.peek(), T::Close) { None } else { Some(self.expr()?) };
                self.semi()?;
                Ok(if kw == "break" { S::Break(level) } else { S::Continue(level) })
            }
            "return" => {
                self.bump();
                let v = if self.is_op(";") || matches!(self.peek(), T::Close | T::Eof) { None } else { Some(self.expr()?) };
                self.semi()?;
                Ok(S::Return(v))
            }
            "function" if matches!(self.peek_at(1), T::Name(_)) || self.is_op_at(1, "&") && matches!(self.peek_at(2), T::Name(_)) => {
                let f = self.function(Vec::new())?;
                Ok(S::Function(f))
            }
            "abstract" | "final" | "readonly" | "class" | "interface" | "trait" if self.class_ahead() => self.declaration(Vec::new()),
            "enum" if matches!(self.peek_at(1), T::Name(_)) => self.declaration(Vec::new()),
            "namespace" if !self.is_op_at(1, "\\") => {
                self.bump();
                let name = if let T::Name(_) = self.peek() { Some(self.word()?) } else { None };
                if self.is_op("{") {
                    let body = self.block()?;
                    Ok(S::Namespace { name, body: Some(body) })
                } else {
                    self.semi()?;
                    Ok(S::Namespace { name, body: None })
                }
            }
            "use" => self.use_stmt(),
            "const" => {
                self.bump();
                let mut items = Vec::new();
                loop {
                    let n = self.word()?;
                    self.expect_op("=")?;
                    items.push((n, self.expr()?));
                    if !self.eat_op(",") {
                        break;
                    }
                }
                self.semi()?;
                Ok(S::Const(items))
            }
            "declare" => {
                self.bump();
                self.expect_op("(")?;
                let mut items = Vec::new();
                while !self.is_op(")") {
                    let n = self.word()?;
                    self.expect_op("=")?;
                    items.push((n, self.expr()?));
                    if !self.eat_op(",") {
                        break;
                    }
                }
                self.expect_op(")")?;
                if self.is_op("{") {
                    let _ = self.block()?;
                } else if self.eat_op(":") {
                    let _ = self.until(&["enddeclare"])?;
                    self.bump();
                    self.semi()?;
                } else {
                    self.semi()?;
                }
                Ok(S::Declare(items))
            }
            "try" => self.try_stmt(),
            "global" => {
                self.bump();
                let mut names = vec![self.var_name()?];
                while self.eat_op(",") {
                    names.push(self.var_name()?);
                }
                self.semi()?;
                Ok(S::Global(names))
            }
            "static" if matches!(self.peek_at(1), T::Var(_)) => {
                self.bump();
                let mut items = Vec::new();
                loop {
                    let n = self.var_name()?;
                    let v = if self.eat_op("=") { Some(self.expr()?) } else { None };
                    items.push((n, v));
                    if !self.eat_op(",") {
                        break;
                    }
                }
                self.semi()?;
                Ok(S::StaticVar(items))
            }
            "unset" if self.is_op_at(1, "(") => {
                self.bump();
                self.bump();
                let mut list = Vec::new();
                while !self.is_op(")") {
                    list.push(self.expr()?);
                    if !self.eat_op(",") {
                        break;
                    }
                }
                self.expect_op(")")?;
                self.semi()?;
                Ok(S::Unset(list))
            }
            "echo" => {
                self.bump();
                let list = self.expr_list()?;
                self.semi()?;
                Ok(S::Echo(list))
            }
            "goto" => {
                self.bump();
                let l = self.word()?;
                self.semi()?;
                Ok(S::Goto(l))
            }
            "__halt_compiler" => {
                self.i = self.toks.len() - 1;
                Ok(S::Halt)
            }
            w if self.is_op_at(1, ":") && !END_WORDS.contains(&w) && !matches!(w, "default" | "case" | "else") => {
                self.bump();
                self.bump();
                Ok(S::Label(w.to_string()))
            }
            _ => self.expr_stmt(),
        }
    }

    /// `abstract`/`final`/`readonly` ... then `class`, `interface` or `trait` and its name.
    fn class_ahead(&self) -> bool {
        let mut n = 0;
        while ["abstract", "final", "readonly"].iter().any(|m| self.is_kw_at(n, m)) {
            n += 1;
        }
        ["class", "interface", "trait"].iter().any(|k| self.is_kw_at(n, k)) && matches!(self.peek_at(n + 1), T::Name(_))
    }

    fn expr_stmt(&mut self) -> Result<S, Error> {
        let e = self.expr()?;
        self.semi()?;
        Ok(S::Expr(e))
    }

    fn expr_list(&mut self) -> Result<Vec<Expr>, Error> {
        let mut list = vec![self.expr()?];
        while self.eat_op(",") {
            list.push(self.expr()?);
        }
        Ok(list)
    }

    /// Expressions with commas, none before `end`.
    fn opt_list(&mut self, end: &str) -> Result<Vec<Expr>, Error> {
        if self.is_op(end) {
            return Ok(Vec::new());
        }
        self.expr_list()
    }

    fn if_stmt(&mut self) -> Result<S, Error> {
        self.bump();
        let cond = self.paren_expr()?;
        if self.eat_op(":") {
            // if (): ... elseif (): ... else: ... endif;
            let then = self.until(&["elseif", "else", "endif"])?;
            let mut elifs = Vec::new();
            let mut els = None;
            loop {
                if self.eat_kw("elseif") {
                    let c = self.paren_expr()?;
                    self.expect_op(":")?;
                    elifs.push((c, self.until(&["elseif", "else", "endif"])?));
                } else if self.eat_kw("else") {
                    if self.is_kw("if") {
                        // `else if (...):` is not PHP; read it as elseif
                        self.bump();
                        let c = self.paren_expr()?;
                        self.expect_op(":")?;
                        elifs.push((c, self.until(&["elseif", "else", "endif"])?));
                        continue;
                    }
                    self.expect_op(":")?;
                    els = Some(self.until(&["endif"])?);
                } else {
                    self.expect_kw("endif")?;
                    self.semi()?;
                    break;
                }
            }
            return Ok(S::If { cond, then, elifs, els });
        }
        let then = self.body()?;
        let mut elifs = Vec::new();
        let mut els = None;
        loop {
            if self.eat_kw("elseif") {
                let c = self.paren_expr()?;
                elifs.push((c, self.body()?));
            } else if self.is_kw("else") && self.is_kw_at(1, "if") {
                self.bump();
                self.bump();
                let c = self.paren_expr()?;
                elifs.push((c, self.body()?));
            } else if self.eat_kw("else") {
                els = Some(self.body()?);
                break;
            } else {
                break;
            }
        }
        Ok(S::If { cond, then, elifs, els })
    }

    fn foreach(&mut self) -> Result<S, Error> {
        self.bump();
        self.expect_op("(")?;
        let subject = self.expr()?;
        self.expect_kw("as")?;
        let mut by_ref = self.eat_op("&");
        let first = self.expr()?;
        let (key, value) = if self.eat_op("=>") {
            by_ref = self.eat_op("&");
            (Some(first), self.expr()?)
        } else {
            (None, first)
        };
        self.expect_op(")")?;
        let body = if self.eat_op(":") {
            let b = self.until(&["endforeach"])?;
            self.bump();
            self.semi()?;
            b
        } else {
            self.body()?
        };
        Ok(S::Foreach { subject, key, value, by_ref, body })
    }

    fn switch(&mut self) -> Result<S, Error> {
        self.bump();
        let subject = self.paren_expr()?;
        let alt = if self.eat_op(":") {
            true
        } else {
            self.expect_op("{")?;
            false
        };
        // HTML or ;between switch and its first case
        while self.eat_op(";") || matches!(self.peek(), T::Close | T::Html(_)) && {
            self.bump();
            true
        } {}
        let mut cases = Vec::new();
        loop {
            if alt && self.eat_kw("endswitch") {
                self.semi()?;
                break;
            }
            if !alt && self.eat_op("}") {
                break;
            }
            let test = if self.eat_kw("default") {
                None
            } else {
                self.expect_kw("case")?;
                Some(self.expr()?)
            };
            if !self.eat_op(":") {
                self.expect_op(";")?;
            }
            let mut body = Vec::new();
            while !(self.is_kw("case") || self.is_kw("default") && (self.is_op_at(1, ":") || self.is_op_at(1, ";")) || self.is_op("}") && !alt || alt && self.is_kw("endswitch")) {
                if self.at_eof() {
                    return self.unexpected("the end of the switch");
                }
                body.push(self.stmt()?);
            }
            cases.push(Case { test, body });
        }
        Ok(S::Switch { subject, cases })
    }

    fn try_stmt(&mut self) -> Result<S, Error> {
        self.bump();
        let body = self.block()?;
        let mut catches = Vec::new();
        while self.eat_kw("catch") {
            self.expect_op("(")?;
            let mut types = vec![self.word()?];
            while self.eat_op("|") {
                types.push(self.word()?);
            }
            let var = if let T::Var(_) = self.peek() { Some(self.var_name()?) } else { None };
            self.expect_op(")")?;
            catches.push(Catch { types, var, body: self.block()? });
        }
        let finally = if self.eat_kw("finally") { Some(self.block()?) } else { None };
        Ok(S::Try { body, catches, finally })
    }

    fn use_stmt(&mut self) -> Result<S, Error> {
        self.bump();
        let kind = if self.eat_kw("function") {
            UseKind::Function
        } else if self.eat_kw("const") {
            UseKind::Const
        } else {
            UseKind::Class
        };
        let mut items = Vec::new();
        loop {
            let name = self.word()?;
            if self.is_op("\\") && self.is_op_at(1, "{") {
                // use A\B\{C, D as E, function f};
                self.bump();
                self.bump();
                while !self.is_op("}") {
                    let k = if self.eat_kw("function") {
                        UseKind::Function
                    } else if self.eat_kw("const") {
                        UseKind::Const
                    } else {
                        kind
                    };
                    let n = self.word()?;
                    let alias = if self.eat_kw("as") { Some(self.word()?) } else { None };
                    items.push(UseItem { name: format!("{name}\\{n}"), alias, kind: k });
                    if !self.eat_op(",") {
                        break;
                    }
                }
                self.expect_op("}")?;
            } else {
                let alias = if self.eat_kw("as") { Some(self.word()?) } else { None };
                items.push(UseItem { name, alias, kind });
            }
            if !self.eat_op(",") {
                break;
            }
        }
        self.semi()?;
        Ok(S::Use { kind, items })
    }

    /// `#[A, B(1)] #[C]`.
    fn attrs(&mut self) -> Result<Vec<Attr>, Error> {
        let mut out = Vec::new();
        while self.eat_op("#[") {
            while !self.is_op("]") {
                let name = self.word()?;
                let args = if self.is_op("(") { self.args()?.0 } else { Vec::new() };
                out.push(Attr { name, args });
                if !self.eat_op(",") {
                    break;
                }
            }
            self.expect_op("]")?;
        }
        Ok(out)
    }

    /// What follows attributes: a function, a class... or an expression (`#[A] fn() => 1;`).
    fn declaration(&mut self, attrs: Vec<Attr>) -> Result<S, Error> {
        if self.is_kw("function") && (matches!(self.peek_at(1), T::Name(_)) || self.is_op_at(1, "&") && matches!(self.peek_at(2), T::Name(_))) {
            return Ok(S::Function(self.function(attrs)?));
        }
        if self.class_ahead() || self.is_kw("enum") && matches!(self.peek_at(1), T::Name(_)) {
            let mut c = self.class_decl()?;
            c.attrs = attrs;
            return Ok(S::Class(c));
        }
        self.expr_stmt()
    }

    // ---------------------------------------------------------------- functions and classes

    fn function(&mut self, attrs: Vec<Attr>) -> Result<Func, Error> {
        let line = self.line();
        self.expect_kw("function")?;
        let by_ref = self.eat_op("&");
        let name = self.word()?;
        let params = self.params()?;
        let ret = if self.eat_op(":") { Some(self.ty()?) } else { None };
        let body = if self.is_op("{") {
            Some(self.block()?)
        } else {
            self.semi()?;
            None
        };
        Ok(Func { name, params, ret, by_ref, body, attrs, line })
    }

    /// A type: `?int`, `int|string|null`, `A&B`, `(A&B)|null`, `static`.
    fn ty(&mut self) -> Result<String, Error> {
        let mut out = String::new();
        if self.eat_op("?") {
            out.push('?');
        }
        loop {
            if self.eat_op("(") {
                out.push('(');
                out.push_str(&self.ty()?);
                self.expect_op(")")?;
                out.push(')');
            } else {
                out.push_str(&self.word()?);
            }
            if self.is_op("|") {
                self.bump();
                out.push('|');
            } else if self.is_op("&") && (matches!(self.peek_at(1), T::Name(_)) || self.is_op_at(1, "(")) {
                self.bump();
                out.push('&');
            } else {
                return Ok(out);
            }
        }
    }

    fn params(&mut self) -> Result<Vec<Param>, Error> {
        self.expect_op("(")?;
        let mut out = Vec::new();
        while !self.is_op(")") {
            let attrs = self.attrs()?;
            let mut promote = Vec::new();
            while ["public", "protected", "private", "readonly"].iter().any(|m| self.is_kw(m)) && !matches!(self.peek_at(1), T::Op("(")) {
                promote.push(self.word()?.to_ascii_lowercase());
            }
            let ty = if matches!(self.peek(), T::Var(_)) || self.is_op("&") || self.is_op("...") { None } else { Some(self.ty()?) };
            let by_ref = self.eat_op("&");
            let variadic = self.eat_op("...");
            let name = self.var_name()?;
            let default = if self.eat_op("=") { Some(self.expr()?) } else { None };
            out.push(Param { name, ty, default, by_ref, variadic, promote, attrs });
            if !self.eat_op(",") {
                break;
            }
        }
        self.expect_op(")")?;
        Ok(out)
    }

    fn names(&mut self) -> Result<Vec<String>, Error> {
        let mut out = vec![self.word()?];
        while self.eat_op(",") {
            out.push(self.word()?);
        }
        Ok(out)
    }

    fn class_decl(&mut self) -> Result<Class, Error> {
        let line = self.line();
        let mut mods = Vec::new();
        while ["abstract", "final", "readonly"].iter().any(|m| self.is_kw(m)) {
            mods.push(self.word()?.to_ascii_lowercase());
        }
        let kind = match kw_of(&self.bump()).as_deref() {
            Some("class") => ClassKind::Class,
            Some("interface") => ClassKind::Interface,
            Some("trait") => ClassKind::Trait,
            Some("enum") => ClassKind::Enum,
            _ => {
                self.i -= 1;
                return self.unexpected("`class`");
            }
        };
        let name = self.word()?;
        let backed = if kind == ClassKind::Enum && self.eat_op(":") { Some(self.ty()?) } else { None };
        self.class_rest(kind, name, mods, backed, line)
    }

    /// From `extends` on: also an anonymous class's.
    fn class_rest(&mut self, kind: ClassKind, name: String, mods: Vec<String>, backed: Option<String>, line: u32) -> Result<Class, Error> {
        let extends = if self.eat_kw("extends") { self.names()? } else { Vec::new() };
        let implements = if self.eat_kw("implements") { self.names()? } else { Vec::new() };
        self.expect_op("{")?;
        let mut members = Vec::new();
        while !self.eat_op("}") {
            if self.at_eof() {
                return self.unexpected("`}`");
            }
            if self.eat_op(";") {
                continue;
            }
            members.push(self.member()?);
        }
        Ok(Class { kind, name, mods, extends, implements, backed, members, attrs: Vec::new(), line })
    }

    fn member(&mut self) -> Result<Member, Error> {
        let line = self.line();
        let attrs = self.attrs()?;
        if self.eat_kw("use") {
            let names = self.names()?;
            let mut rules = Vec::new();
            if self.eat_op("{") {
                // A::x insteadof B; y as protected z;
                let mut rule = String::new();
                while !self.eat_op("}") {
                    match self.bump() {
                        T::Op(";") => rules.push(std::mem::take(&mut rule).trim().to_string()),
                        T::Eof => return self.unexpected("`}`"),
                        T::Name(n) => {
                            rule.push_str(&n);
                            rule.push(' ');
                        }
                        T::Op(o) => rule.push_str(o),
                        _ => {}
                    }
                }
            } else {
                self.semi()?;
            }
            return Ok(Member::TraitUse { names, rules, line });
        }
        if self.eat_kw("case") {
            let name = self.word()?;
            let value = if self.eat_op("=") { Some(self.expr()?) } else { None };
            self.semi()?;
            return Ok(Member::Case { name, value, line });
        }
        let mut mods = Vec::new();
        while ["public", "protected", "private", "static", "abstract", "final", "readonly", "var"].iter().any(|m| self.is_kw(m)) && !self.is_op_at(1, "(") {
            mods.push(self.word()?.to_ascii_lowercase());
        }
        if self.is_kw("const") {
            self.bump();
            // `const TYPE NAME = ...` (8.3) or `const NAME = ...`
            let ty = if matches!(self.peek_at(1), T::Name(_)) || self.is_op_at(1, "|") || self.is_op("?") { Some(self.ty()?) } else { None };
            let mut items = Vec::new();
            loop {
                let n = self.word()?;
                self.expect_op("=")?;
                items.push((n, self.expr()?));
                if !self.eat_op(",") {
                    break;
                }
            }
            self.semi()?;
            return Ok(Member::Const { mods, ty, items, line });
        }
        if self.is_kw("function") {
            let mut func = self.function(attrs)?;
            func.line = line;
            return Ok(Member::Method { mods, func });
        }
        let ty = if matches!(self.peek(), T::Var(_)) { None } else { Some(self.ty()?) };
        let mut items = Vec::new();
        loop {
            let n = self.var_name()?;
            let v = if self.eat_op("=") { Some(self.expr()?) } else { None };
            items.push((n, v));
            if !self.eat_op(",") {
                break;
            }
        }
        if self.is_op("{") {
            return self.unexpected("`;` (a property's hooks, PHP 8.4, are not read yet)");
        }
        self.semi()?;
        Ok(Member::Prop { mods, ty, items, line })
    }

    // ---------------------------------------------------------------- expressions

    pub fn expr(&mut self) -> Result<Expr, Error> {
        self.expr_bp(0)
    }

    fn expr_bp(&mut self, min: u8) -> Result<Expr, Error> {
        self.deeper()?;
        let e = self.expr_bp_in(min);
        self.depth -= 1;
        e
    }

    fn expr_bp_in(&mut self, min: u8) -> Result<Expr, Error> {
        let mut left = self.operand()?;
        while let Some((bp, op, right)) = infix(self.peek()) {
            if bp <= min {
                break;
            }
            self.bump();
            left = match op {
                "?" => {
                    if self.eat_op(":") {
                        let els = self.expr_bp(5)?;
                        Expr::Ternary { cond: Box::new(left), then: None, els: Box::new(els) }
                    } else {
                        let then = self.expr_bp(0)?;
                        self.expect_op(":")?;
                        let els = self.expr_bp(5)?;
                        Expr::Ternary { cond: Box::new(left), then: Some(Box::new(then)), els: Box::new(els) }
                    }
                }
                "instanceof" => {
                    let class = self.postfix_of()?;
                    Expr::InstanceOf { e: Box::new(left), class: Box::new(class) }
                }
                _ => {
                    let r = self.expr_bp(if right { bp - 1 } else { bp })?;
                    Expr::Binary { op, l: Box::new(left), r: Box::new(r) }
                }
            };
        }
        Ok(left)
    }

    /// A prefix operator and what it takes, or a value with what follows it; then `=` when it can
    /// be assigned to (so `!$a = f()` is `!($a = f())`, as in PHP).
    fn operand(&mut self) -> Result<Expr, Error> {
        let e = match self.peek().clone() {
            T::Op("!") => {
                self.bump();
                Expr::Unary { op: "!", e: Box::new(self.expr_bp(19)?) }
            }
            T::Op(op @ ("-" | "+" | "~" | "@")) => {
                self.bump();
                Expr::Unary { op, e: Box::new(self.expr_bp(20)?) }
            }
            T::Op(op @ ("++" | "--")) => {
                self.bump();
                Expr::IncDec { pre: true, inc: op == "++", e: Box::new(self.expr_bp(20)?) }
            }
            T::Op("&") => {
                self.bump();
                Expr::Ref(Box::new(self.expr_bp(20)?))
            }
            T::Cast(ty) => {
                self.bump();
                Expr::Cast { ty, e: Box::new(self.expr_bp(20)?) }
            }
            T::Name(_) => match kw_of(self.peek()).as_deref() {
                Some("new") => {
                    let n = self.new_expr()?;
                    self.postfix(n)?
                }
                Some("clone") => {
                    self.bump();
                    Expr::Clone(Box::new(self.expr_bp(21)?))
                }
                Some("print") => {
                    self.bump();
                    Expr::Print(Box::new(self.expr_bp(3)?))
                }
                Some(k @ ("include" | "include_once" | "require" | "require_once")) => {
                    self.bump();
                    Expr::Include { kind: k.to_string(), e: Box::new(self.expr_bp(3)?) }
                }
                Some("throw") => {
                    self.bump();
                    Expr::Throw(Box::new(self.expr_bp(0)?))
                }
                Some("yield") => {
                    self.bump();
                    if self.eat_kw("from") {
                        Expr::YieldFrom(Box::new(self.expr_bp(3)?))
                    } else if self.is_op(";") || self.is_op(")") || self.is_op(",") || self.is_op("]") || matches!(self.peek(), T::Close) {
                        Expr::Yield { key: None, value: None }
                    } else {
                        let v = self.expr_bp(3)?;
                        if self.eat_op("=>") {
                            let value = self.expr_bp(3)?;
                            Expr::Yield { key: Some(Box::new(v)), value: Some(Box::new(value)) }
                        } else {
                            Expr::Yield { key: None, value: Some(Box::new(v)) }
                        }
                    }
                }
                _ => {
                    let p = self.primary()?;
                    self.postfix(p)?
                }
            },
            _ => {
                let p = self.primary()?;
                self.postfix(p)?
            }
        };
        // assignment: to what can be assigned to, the rest of the expression to the right
        if let T::Op(op) = self.peek().clone() {
            if ASSIGN.contains(&op) && lvalue(&e) {
                self.bump();
                if op == "=" && self.eat_op("&") {
                    let v = self.expr_bp(3)?;
                    return Ok(Expr::AssignRef { target: Box::new(e), value: Box::new(v) });
                }
                let v = self.expr_bp(3)?;
                return Ok(Expr::Assign { op, target: Box::new(e), value: Box::new(v) });
            }
        }
        Ok(e)
    }

    /// A value and what follows it, nothing assigned (the right of `instanceof`).
    fn postfix_of(&mut self) -> Result<Expr, Error> {
        let p = self.primary()?;
        self.postfix(p)
    }

    fn primary(&mut self) -> Result<Expr, Error> {
        let line = self.line();
        match self.bump() {
            T::Var(v) => Ok(Expr::Var(v)),
            T::Op("$") => {
                // $$x, ${expr}
                if self.eat_op("{") {
                    let e = self.expr()?;
                    self.expect_op("}")?;
                    Ok(Expr::VarVar(Box::new(e)))
                } else {
                    let inner = self.primary()?;
                    Ok(Expr::VarVar(Box::new(inner)))
                }
            }
            T::Int(n) => Ok(Expr::Int(n)),
            T::Float(n) => Ok(Expr::Float(n)),
            T::Str(s) => Ok(Expr::Str(s)),
            T::Tmpl(parts) => Ok(Expr::Interp(self.interp(parts)?)),
            T::Shell(s) => Ok(Expr::Shell(s)),
            T::Op("[") => {
                let items = self.items("]")?;
                Ok(Expr::Array { items, short: true })
            }
            T::Op("(") => {
                let e = self.expr()?;
                self.expect_op(")")?;
                Ok(e)
            }
            T::Op("#[") => {
                self.i -= 1;
                let _ = self.attrs()?;
                self.operand()
            }
            T::Name(n) => {
                let lower = if n.contains('\\') { String::new() } else { n.to_ascii_lowercase() };
                match lower.as_str() {
                    "array" if self.is_op("(") => {
                        self.bump();
                        Ok(Expr::Array { items: self.items(")")?, short: false })
                    }
                    "list" if self.is_op("(") => {
                        self.bump();
                        let items = self.items(")")?;
                        Ok(Expr::List(items.into_iter().map(|i| if matches!(&i.value, Expr::Name(n) if n.is_empty()) { None } else { Some(i) }).collect()))
                    }
                    "isset" if self.is_op("(") => {
                        self.bump();
                        let mut list = Vec::new();
                        while !self.is_op(")") {
                            list.push(self.expr()?);
                            if !self.eat_op(",") {
                                break;
                            }
                        }
                        self.expect_op(")")?;
                        Ok(Expr::Isset(list))
                    }
                    "empty" if self.is_op("(") => Ok(Expr::Empty(Box::new(self.paren_expr()?))),
                    "exit" | "die" => {
                        if self.eat_op("(") {
                            if self.eat_op(")") {
                                return Ok(Expr::Exit(None));
                            }
                            let e = self.expr()?;
                            self.expect_op(")")?;
                            Ok(Expr::Exit(Some(Box::new(e))))
                        } else {
                            Ok(Expr::Exit(None))
                        }
                    }
                    "function" => self.closure(false),
                    "fn" if self.is_op("(") || self.is_op("&") => self.arrow(false),
                    "static" if self.is_kw("function") => {
                        self.bump();
                        self.closure(true)
                    }
                    "static" if self.is_kw("fn") => {
                        self.bump();
                        self.arrow(true)
                    }
                    "match" if self.is_op("(") => self.match_expr(),
                    _ => Ok(Expr::Name(n)),
                }
            }
            _ => {
                self.i -= 1;
                let _ = line;
                self.unexpected("a value")
            }
        }
    }

    /// What is put into a string, each `{$...}` read as PHP.
    fn interp(&mut self, parts: Vec<lex::Part>) -> Result<Vec<Part>, Error> {
        let mut out = Vec::new();
        for p in parts {
            out.push(match p {
                lex::Part::Lit(s) => Part::Lit(s),
                lex::Part::Var { name, then } => {
                    let base = Box::new(Expr::Var(name));
                    Part::Expr(match then {
                        None => *base,
                        Some(lex::Simple::Key(k, number)) => Expr::Index { base, index: Some(Box::new(if number || k.starts_with('-') { Expr::Int(k) } else { Expr::Str(k) })) },
                        Some(lex::Simple::VarKey(v)) => Expr::Index { base, index: Some(Box::new(Expr::Var(v))) },
                        Some(lex::Simple::Prop(p)) => Expr::Prop { base, name: Box::new(Expr::Name(p)), nullsafe: false },
                    })
                }
                lex::Part::Code { code, line, dollar_brace } => {
                    if dollar_brace {
                        // "${name}" is $name, "${name[1]}" is $name[1], "${expr}" the variable it names
                        let ident = code.bytes().take_while(|c| c.is_ascii_alphanumeric() || *c == b'_' || *c >= 0x80).count();
                        if ident == code.len() && ident > 0 {
                            Part::Expr(Expr::Var(code))
                        } else if ident > 0 && code.as_bytes()[ident] == b'[' {
                            Part::Expr(parse_expr(&format!("${code}"), line)?)
                        } else {
                            Part::Expr(Expr::VarVar(Box::new(parse_expr(&code, line)?)))
                        }
                    } else {
                        Part::Expr(parse_expr(&code, line)?)
                    }
                }
            });
        }
        Ok(out)
    }

    /// An array's items to `end`: `k => v`, `&$v`, `...$a`, a place left out (`[, $b]`).
    fn items(&mut self, end: &str) -> Result<Vec<Item>, Error> {
        let mut out = Vec::new();
        loop {
            if self.eat_op(end) {
                return Ok(out);
            }
            if self.is_op(",") {
                self.bump();
                out.push(Item { key: None, value: Expr::Name(String::new()), by_ref: false, spread: false });
                continue;
            }
            if self.eat_op("...") {
                out.push(Item { key: None, value: self.expr()?, by_ref: false, spread: true });
            } else if self.eat_op("&") {
                out.push(Item { key: None, value: self.expr_bp(20)?, by_ref: true, spread: false });
            } else {
                let first = self.expr()?;
                if self.eat_op("=>") {
                    let by_ref = self.eat_op("&");
                    let value = if by_ref { self.expr_bp(20)? } else { self.expr()? };
                    out.push(Item { key: Some(first), value, by_ref, spread: false });
                } else {
                    out.push(Item { key: None, value: first, by_ref: false, spread: false });
                }
            }
            if !self.eat_op(",") {
                self.expect_op(end)?;
                return Ok(out);
            }
        }
    }

    /// A call's arguments; true when it is `f(...)`, the function as a value.
    fn args(&mut self) -> Result<(Vec<Arg>, bool), Error> {
        self.expect_op("(")?;
        if self.is_op("...") && self.is_op_at(1, ")") {
            self.bump();
            self.bump();
            return Ok((Vec::new(), true));
        }
        let mut out = Vec::new();
        while !self.is_op(")") {
            if self.eat_op("...") {
                out.push(Arg { name: None, value: self.expr()?, spread: true });
            } else if matches!(self.peek(), T::Name(n) if !n.contains('\\')) && self.is_op_at(1, ":") && !self.is_op_at(1, "::") {
                let name = self.word()?;
                self.bump();
                out.push(Arg { name: Some(name), value: self.expr()?, spread: false });
            } else {
                out.push(Arg { name: None, value: self.expr()?, spread: false });
            }
            if !self.eat_op(",") {
                break;
            }
        }
        self.expect_op(")")?;
        Ok((out, false))
    }

    fn call(&mut self, func: Expr) -> Result<Expr, Error> {
        let (args, callable) = self.args()?;
        Ok(if callable { Expr::CallableRef(Box::new(func)) } else { Expr::Call { func: Box::new(func), args } })
    }

    /// A member's name after `->` or `::`: a word, `$var`, `{expr}`.
    fn member_name(&mut self) -> Result<Expr, Error> {
        match self.peek().clone() {
            T::Name(n) => {
                self.bump();
                Ok(Expr::Name(n))
            }
            T::Var(v) => {
                self.bump();
                Ok(Expr::Var(v))
            }
            T::Op("{") => {
                self.bump();
                let e = self.expr()?;
                self.expect_op("}")?;
                Ok(e)
            }
            T::Op("$") => self.primary(),
            _ => self.unexpected("a member's name"),
        }
    }

    fn postfix(&mut self, mut e: Expr) -> Result<Expr, Error> {
        loop {
            match self.peek() {
                T::Op("[") => {
                    self.bump();
                    let index = if self.is_op("]") { None } else { Some(Box::new(self.expr()?)) };
                    self.expect_op("]")?;
                    e = Expr::Index { base: Box::new(e), index };
                }
                // `$s{0}`: PHP 7's way to a string's letter (gone in PHP 8, still in older sites)
                T::Op("{") if matches!(e, Expr::Var(_) | Expr::Index { .. } | Expr::Prop { .. } | Expr::StaticProp { .. }) => {
                    self.bump();
                    let index = self.expr()?;
                    self.expect_op("}")?;
                    e = Expr::Index { base: Box::new(e), index: Some(Box::new(index)) };
                }
                T::Op(op @ ("->" | "?->")) => {
                    let nullsafe = *op == "?->";
                    self.bump();
                    let name = self.member_name()?;
                    if self.is_op("(") {
                        let (args, callable) = self.args()?;
                        let m = Expr::MethodCall { obj: Box::new(e), name: Box::new(name), args, nullsafe };
                        e = if callable { Expr::CallableRef(Box::new(m)) } else { m };
                    } else {
                        e = Expr::Prop { base: Box::new(e), name: Box::new(name), nullsafe };
                    }
                }
                T::Op("::") => {
                    self.bump();
                    match self.peek().clone() {
                        T::Var(v) => {
                            self.bump();
                            let sp = Expr::StaticProp { class: Box::new(e), name: Box::new(Expr::Var(v)) };
                            // A::$fn() calls the function the property holds
                            e = if self.is_op("(") { self.call(sp)? } else { sp };
                        }
                        T::Op("$") => {
                            let name = self.primary()?;
                            e = Expr::StaticProp { class: Box::new(e), name: Box::new(name) };
                        }
                        T::Op("{") => {
                            let name = self.member_name()?;
                            let (args, _) = self.args()?;
                            e = Expr::StaticCall { class: Box::new(e), name: Box::new(name), args };
                        }
                        T::Name(n) => {
                            self.bump();
                            if self.is_op("(") {
                                let (args, callable) = self.args()?;
                                let c = Expr::StaticCall { class: Box::new(e), name: Box::new(Expr::Name(n)), args };
                                e = if callable { Expr::CallableRef(Box::new(c)) } else { c };
                            } else {
                                e = Expr::ClassConst { class: Box::new(e), name: n };
                            }
                        }
                        _ => return self.unexpected("a name after ::"),
                    }
                }
                T::Op("(") => {
                    e = self.call(e)?;
                }
                T::Op(op @ ("++" | "--")) if lvalue(&e) => {
                    let inc = *op == "++";
                    self.bump();
                    e = Expr::IncDec { pre: false, inc, e: Box::new(e) };
                }
                _ => return Ok(e),
            }
        }
    }

    /// `new Foo(...)`, `new $cls`, `new static`, `new (expr)`, `new class(...) extends A { }`.
    fn new_expr(&mut self) -> Result<Expr, Error> {
        let line = self.line();
        self.bump();
        let attrs = self.attrs()?;
        if self.is_kw("class") {
            self.bump();
            let args = if self.is_op("(") { self.args()?.0 } else { Vec::new() };
            let mut c = self.class_rest(ClassKind::Class, String::new(), Vec::new(), None, line)?;
            c.attrs = attrs;
            return Ok(Expr::NewClass { class: Box::new(c), args });
        }
        let class = match self.peek().clone() {
            T::Name(n) => {
                self.bump();
                Expr::Name(n)
            }
            T::Op("(") => self.paren_expr()?,
            T::Var(_) | T::Op("$") => {
                // a variable and its properties, not a call: `new $this->classes['x']`
                let mut e = self.primary()?;
                loop {
                    if self.is_op("[") {
                        self.bump();
                        let i = self.expr()?;
                        self.expect_op("]")?;
                        e = Expr::Index { base: Box::new(e), index: Some(Box::new(i)) };
                    } else if self.is_op("->") || self.is_op("?->") {
                        let nullsafe = self.is_op("?->");
                        self.bump();
                        let name = self.member_name()?;
                        e = Expr::Prop { base: Box::new(e), name: Box::new(name), nullsafe };
                    } else if self.is_op("::") && matches!(self.peek_at(1), T::Var(_)) {
                        self.bump();
                        let name = self.member_name()?;
                        e = Expr::StaticProp { class: Box::new(e), name: Box::new(name) };
                    } else {
                        break;
                    }
                }
                e
            }
            _ => return self.unexpected("a class after new"),
        };
        let args = if self.is_op("(") { self.args()?.0 } else { Vec::new() };
        Ok(Expr::New { class: Box::new(class), args })
    }

    fn closure(&mut self, is_static: bool) -> Result<Expr, Error> {
        let by_ref = self.eat_op("&");
        let params = self.params()?;
        let mut uses = Vec::new();
        if self.eat_kw("use") {
            self.expect_op("(")?;
            while !self.is_op(")") {
                let r = self.eat_op("&");
                uses.push((self.var_name()?, r));
                if !self.eat_op(",") {
                    break;
                }
            }
            self.expect_op(")")?;
        }
        let ret = if self.eat_op(":") { Some(self.ty()?) } else { None };
        let body = self.block()?;
        Ok(Expr::Closure { params, uses, ret, by_ref, is_static, body })
    }

    fn arrow(&mut self, is_static: bool) -> Result<Expr, Error> {
        let by_ref = self.eat_op("&");
        let params = self.params()?;
        let ret = if self.eat_op(":") { Some(self.ty()?) } else { None };
        self.expect_op("=>")?;
        let body = self.expr_bp(3)?;
        Ok(Expr::ArrowFn { params, ret, by_ref, is_static, body: Box::new(body) })
    }

    fn match_expr(&mut self) -> Result<Expr, Error> {
        let subject = self.paren_expr()?;
        self.expect_op("{")?;
        let mut arms = Vec::new();
        while !self.eat_op("}") {
            let conds = if self.is_kw("default") && (self.is_op_at(1, "=>") || self.is_op_at(1, ",")) {
                self.bump();
                self.eat_op(",");
                None
            } else {
                let mut c = vec![self.expr()?];
                while self.eat_op(",") {
                    if self.is_op("=>") {
                        break;
                    }
                    c.push(self.expr()?);
                }
                Some(c)
            };
            self.expect_op("=>")?;
            let body = self.expr()?;
            arms.push(MatchArm { conds, body });
            if !self.eat_op(",") {
                self.expect_op("}")?;
                break;
            }
        }
        Ok(Expr::Match { subject: Box::new(subject), arms })
    }
}

/// A token as a keyword: a word alone, in lower case.
fn kw_of(t: &T) -> Option<String> {
    match t {
        T::Name(n) if !n.contains('\\') => Some(n.to_ascii_lowercase()),
        _ => None,
    }
}
