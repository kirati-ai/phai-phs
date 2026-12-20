//! What the converter cannot make by itself in a TypeScript or JavaScript file (blueprint 10.4,
//! 10.6), read from phai-javascript's syntax tree of the erased file: `eval`, `new Function`,
//! `with`, `import()`/`require()` of a name made at run time, Node modules that open the machine
//! (`child_process`, `worker_threads`, `vm`, `net`, `dgram`, `cluster`), native addons, WebSocket
//! servers and databases phs has no driver for. And every module the file imports, with its
//! line, for the report of packages.

use phai_javascript::ast::*;

/// A module named by `import`, `export ... from`, `require` or `import()`.
#[derive(Clone, Debug)]
pub struct ModUse {
    pub spec: String,
    pub at: u32,
}

#[derive(Default)]
pub struct Found {
    /// Where (a byte offset into the JavaScript) and what.
    pub hard: Vec<(u32, String)>,
    pub modules: Vec<ModUse>,
}

/// Node's modules the converted site does not get (they open the machine to the page).
const NODE_HARD: &[(&str, &str)] = &[
    ("child_process", "รันโปรแกรมอื่นบนเครื่อง / runs other programs"),
    ("worker_threads", "thread ของ JavaScript / JavaScript threads"),
    ("vm", "รันโค้ดที่ได้ตอนรัน / runs code made at run time"),
    ("net", "เปิดพอร์ตเอง / opens its own port"),
    ("dgram", "เปิดพอร์ต UDP เอง / opens its own UDP port"),
    ("cluster", "แยก process เอง (phs ใช้ js-agents แทน) / forks processes (phs has js-agents)"),
    ("inspector", "ตัวดีบักของ Node / Node's debugger"),
    ("repl", "หน้าจอพิมพ์คำสั่ง / an interactive prompt"),
];

/// Packages that are a point to look at, not a package to replace.
const PKG_HARD: &[(&str, &str)] = &[
    ("ws", "WebSocket: phs ยังไม่มี / phs has no WebSocket yet"),
    ("socket.io", "WebSocket: phs ยังไม่มี / phs has no WebSocket yet"),
    ("mongodb", "MongoDB: ไม่มีตัวต่อใน phs ย้ายข้อมูลเองไป Phai SQL / no driver in phs"),
    ("mongoose", "MongoDB: ไม่มีตัวต่อใน phs ย้ายข้อมูลเองไป Phai SQL / no driver in phs"),
    ("redis", "Redis: ไม่มีตัวต่อใน phs / no driver in phs"),
    ("ioredis", "Redis: ไม่มีตัวต่อใน phs / no driver in phs"),
    ("puppeteer", "เปิดเบราว์เซอร์บนเครื่อง / runs a browser on the machine"),
    ("sharp", "native addon (libvips)"),
    ("canvas", "native addon (cairo)"),
];

pub fn look(p: &Program) -> Found {
    let mut v = V { f: Found::default(), depth: 0 };
    for s in &p.body {
        v.stmt(s);
    }
    v.f
}

struct V {
    f: Found,
    depth: usize,
}

fn js(s: &[u16]) -> String {
    String::from_utf16_lossy(s)
}

impl V {
    fn module(&mut self, spec: String, at: u32) {
        let bare = spec.strip_prefix("node:").unwrap_or(&spec);
        let first = bare.split('/').next().unwrap_or(bare);
        if let Some((_, why)) = NODE_HARD.iter().find(|(m, _)| *m == first) {
            self.f.hard.push((at, format!("{bare}: {why}")));
        }
        let pkg = if first.starts_with('@') { bare.splitn(3, '/').take(2).collect::<Vec<_>>().join("/") } else { first.to_string() };
        if let Some((_, why)) = PKG_HARD.iter().find(|(m, _)| *m == pkg) {
            self.f.hard.push((at, format!("{pkg}: {why}")));
        }
        if spec.ends_with(".node") {
            self.f.hard.push((at, format!("{spec}: native addon (โค้ดเครื่องที่ build มา / compiled machine code)")));
        }
        self.f.modules.push(ModUse { spec, at });
    }

    fn stmts(&mut self, v: &[Stmt]) {
        for s in v {
            self.stmt(s);
        }
    }

    fn stmt(&mut self, s: &Stmt) {
        self.depth += 1;
        if self.depth > 3000 {
            self.depth -= 1;
            return;
        }
        match &s.kind {
            StmtKind::Block(b) => self.stmts(b),
            StmtKind::Empty | StmtKind::Debugger | StmtKind::Continue(_) | StmtKind::Break(_) => {}
            StmtKind::Expr { expr, .. } => self.expr(expr),
            StmtKind::If { test, cons, alt } => {
                self.expr(test);
                self.stmt(cons);
                if let Some(a) = alt {
                    self.stmt(a);
                }
            }
            StmtKind::For { init, test, update, body } => {
                match init {
                    Some(ForInit::Var(d)) => self.var(d),
                    Some(ForInit::Expr(e)) => self.expr(e),
                    None => {}
                }
                if let Some(t) = test {
                    self.expr(t);
                }
                if let Some(u) = update {
                    self.expr(u);
                }
                self.stmt(body);
            }
            StmtKind::ForIn { left, right, body } | StmtKind::ForOf { left, right, body, .. } => {
                match left {
                    ForHead::Var(d) => self.var(d),
                    ForHead::Pattern(p) => self.pat(p),
                }
                self.expr(right);
                self.stmt(body);
            }
            StmtKind::While { test, body } | StmtKind::DoWhile { body, test } => {
                self.expr(test);
                self.stmt(body);
            }
            StmtKind::Return(e) => {
                if let Some(e) = e {
                    self.expr(e);
                }
            }
            StmtKind::With { object, body } => {
                self.f.hard.push((s.span.start, "with: ชื่อตัวแปรรู้ได้ตอนรันเท่านั้น / names known only at run time".into()));
                self.expr(object);
                self.stmt(body);
            }
            StmtKind::Switch { discriminant, cases } => {
                self.expr(discriminant);
                for c in cases {
                    if let Some(t) = &c.test {
                        self.expr(t);
                    }
                    self.stmts(&c.body);
                }
            }
            StmtKind::Labeled { body, .. } => self.stmt(body),
            StmtKind::Throw(e) => self.expr(e),
            StmtKind::Try { block, handler, finalizer } => {
                self.stmts(block);
                if let Some(h) = handler {
                    if let Some(p) = &h.param {
                        self.pat(p);
                    }
                    self.stmts(&h.body);
                }
                if let Some(f) = finalizer {
                    self.stmts(f);
                }
            }
            StmtKind::Var(d) => self.var(d),
            StmtKind::Function(f) => self.func(f),
            StmtKind::Class(c) => self.class(c),
            StmtKind::Import(i) => self.module(js(&i.source.0), i.source.1.start),
            StmtKind::Export(e) => match &**e {
                ExportDecl::Named { source: Some(src), .. } => self.module(js(&src.0), src.1.start),
                ExportDecl::Named { .. } => {}
                ExportDecl::All { source, .. } => self.module(js(&source.0), source.1.start),
                ExportDecl::Default(s) | ExportDecl::Decl(s) => self.stmt(s),
            },
        }
        self.depth -= 1;
    }

    fn var(&mut self, d: &VarDecl) {
        for x in &d.decls {
            self.pat(&x.target);
            if let Some(i) = &x.init {
                self.expr(i);
            }
        }
    }

    fn func(&mut self, f: &Function) {
        self.params(&f.params);
        self.stmts(&f.body);
    }

    fn params(&mut self, p: &Params) {
        for x in &p.items {
            self.pat(x);
        }
        if let Some(r) = &p.rest {
            self.pat(r);
        }
    }

    fn class(&mut self, c: &Class) {
        if let Some(s) = &c.super_class {
            self.expr(s);
        }
        for el in &c.body {
            match el {
                ClassElement::Method { key, func, .. } => {
                    self.key(key);
                    self.func(func);
                }
                ClassElement::Field { key, value, .. } => {
                    self.key(key);
                    if let Some(v) = value {
                        self.expr(v);
                    }
                }
                ClassElement::StaticBlock { body, .. } => self.stmts(body),
            }
        }
    }

    fn key(&mut self, k: &PropKey) {
        if let PropKey::Computed(e) = k {
            self.expr(e);
        }
    }

    fn pat(&mut self, p: &Pattern) {
        match &p.kind {
            PatKind::Ident(_) => {}
            PatKind::Object { props, rest } => {
                for pp in props {
                    self.key(&pp.key);
                    self.pat(&pp.value);
                }
                if let Some(r) = rest {
                    self.pat(r);
                }
            }
            PatKind::Array { elems, rest } => {
                for e in elems.iter().flatten() {
                    self.pat(e);
                }
                if let Some(r) = rest {
                    self.pat(r);
                }
            }
            PatKind::Assign { target, default } => {
                self.pat(target);
                self.expr(default);
            }
            PatKind::Expr(e) => self.expr(e),
        }
    }

    fn args(&mut self, a: &[Arg]) {
        for x in a {
            match x {
                Arg::Expr(e) | Arg::Spread(e) => self.expr(e),
            }
        }
    }

    /// The text of a string literal (or a template without substitutions).
    fn lit(e: &Expr) -> Option<String> {
        match &e.kind {
            ExprKind::Str(s) => Some(js(s)),
            ExprKind::Template(t) if t.exprs.is_empty() => t.quasis.first().and_then(|q| q.cooked.as_ref()).map(|c| js(c)),
            ExprKind::Paren(inner) => Self::lit(inner),
            _ => None,
        }
    }

    fn expr(&mut self, e: &Expr) {
        // Long chains (`a + b + c ...`) are walked by a loop on the left side, so they do not
        // need a frame each.
        let mut e = e;
        loop {
            match &e.kind {
                ExprKind::Binary { left, right, .. } | ExprKind::Logical { left, right, .. } => {
                    self.expr(right);
                    e = left;
                    continue;
                }
                _ => break,
            }
        }
        self.depth += 1;
        if self.depth > 3000 {
            self.depth -= 1;
            return;
        }
        match &e.kind {
            ExprKind::Ident(_)
            | ExprKind::This
            | ExprKind::Null
            | ExprKind::Bool(_)
            | ExprKind::Num(_)
            | ExprKind::BigInt(..)
            | ExprKind::Str(_)
            | ExprKind::RegExp { .. }
            | ExprKind::Meta(_) => {}
            ExprKind::Template(t) => {
                for x in &t.exprs {
                    self.expr(x);
                }
            }
            ExprKind::TaggedTemplate { tag, quasi } => {
                self.expr(tag);
                for x in &quasi.exprs {
                    self.expr(x);
                }
            }
            ExprKind::Array(v) => {
                for x in v.iter().flatten() {
                    match x {
                        ArrayElement::Expr(e) | ArrayElement::Spread(e) => self.expr(e),
                    }
                }
            }
            ExprKind::Object(props) => {
                for p in props {
                    match p {
                        ObjProp::KeyValue { key, value, .. } => {
                            self.key(key);
                            self.expr(value);
                        }
                        ObjProp::Method { key, func, .. } => {
                            self.key(key);
                            self.func(func);
                        }
                        ObjProp::Spread(e) => self.expr(e),
                    }
                }
            }
            ExprKind::Function(f) => self.func(f),
            ExprKind::Arrow(a) => {
                self.params(&a.params);
                match &a.body {
                    ArrowBody::Expr(e) => self.expr(e),
                    ArrowBody::Block(b) => self.stmts(b),
                }
            }
            ExprKind::Class(c) => self.class(c),
            ExprKind::Unary { arg, .. } | ExprKind::Update { arg, .. } => self.expr(arg),
            ExprKind::Binary { .. } | ExprKind::Logical { .. } => {}
            ExprKind::PrivateIn { right, .. } => self.expr(right),
            ExprKind::Assign { target, value, .. } => {
                self.pat(target);
                self.expr(value);
            }
            ExprKind::Cond { test, cons, alt } => {
                self.expr(test);
                self.expr(cons);
                self.expr(alt);
            }
            ExprKind::Seq(v) => {
                for x in v {
                    self.expr(x);
                }
            }
            ExprKind::Member { object, prop, .. } => {
                self.expr(object);
                if let MemberProp::Computed(p) = prop {
                    self.expr(p);
                }
            }
            ExprKind::SuperMember(prop) => {
                if let MemberProp::Computed(p) = prop {
                    self.expr(p);
                }
            }
            ExprKind::Call { callee, args, .. } => {
                if let ExprKind::Ident(id) = &callee.kind {
                    match &*id.name {
                        "eval" => self.f.hard.push((e.span.start, "eval: โค้ดที่ได้ตอนรัน / code made at run time".into())),
                        "Function" => self.f.hard.push((e.span.start, "Function(...): โค้ดที่ได้ตอนรัน / code made at run time".into())),
                        "require" => match args.first() {
                            Some(Arg::Expr(a)) => match Self::lit(a) {
                                Some(spec) => self.module(spec, a.span.start),
                                None => self.f.hard.push((
                                    e.span.start,
                                    "require(ชื่อที่ได้ตอนรัน) / require of a name made at run time".into(),
                                )),
                            },
                            _ => {}
                        },
                        _ => {}
                    }
                }
                self.expr(callee);
                self.args(args);
            }
            ExprKind::SuperCall(args) => self.args(args),
            ExprKind::New { callee, args } => {
                if let ExprKind::Ident(id) = &callee.kind {
                    if &*id.name == "Function" {
                        self.f.hard.push((e.span.start, "new Function: โค้ดที่ได้ตอนรัน / code made at run time".into()));
                    }
                }
                self.expr(callee);
                self.args(args);
            }
            ExprKind::OptionalChain(x) | ExprKind::Paren(x) | ExprKind::Await(x) => self.expr(x),
            ExprKind::Import { source, options, .. } => {
                match Self::lit(source) {
                    Some(spec) => self.module(spec, source.span.start),
                    None => self.f.hard.push((e.span.start, "import(ชื่อที่ได้ตอนรัน) / import of a name made at run time".into())),
                }
                self.expr(source);
                if let Some(o) = options {
                    self.expr(o);
                }
            }
            ExprKind::Yield { arg, .. } => {
                if let Some(a) = arg {
                    self.expr(a);
                }
            }
        }
        self.depth -= 1;
    }
}
