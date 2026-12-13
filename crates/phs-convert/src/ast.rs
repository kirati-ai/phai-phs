//! A PHP file as the reader leaves it: statements with their lines, expressions, declarations.
//! Everything PHP 8 writes has a place here, so the converter sees all of it and says what it
//! cannot make (never leaves it out without a word).

#[derive(Clone, Debug, PartialEq)]
pub struct Stmt {
    pub line: u32,
    pub s: S,
}

#[derive(Clone, Debug, PartialEq)]
pub enum S {
    /// HTML outside `<?php ... ?>`.
    Html(String),
    Echo(Vec<Expr>),
    Expr(Expr),
    If { cond: Expr, then: Vec<Stmt>, elifs: Vec<(Expr, Vec<Stmt>)>, els: Option<Vec<Stmt>> },
    While { cond: Expr, body: Vec<Stmt> },
    DoWhile { body: Vec<Stmt>, cond: Expr },
    For { init: Vec<Expr>, cond: Vec<Expr>, step: Vec<Expr>, body: Vec<Stmt> },
    Foreach { subject: Expr, key: Option<Expr>, value: Expr, by_ref: bool, body: Vec<Stmt> },
    Switch { subject: Expr, cases: Vec<Case> },
    Break(Option<Expr>),
    Continue(Option<Expr>),
    Return(Option<Expr>),
    Function(Func),
    Class(Class),
    /// `namespace X;` (body None: the rest of the file) or `namespace X { }`.
    Namespace { name: Option<String>, body: Option<Vec<Stmt>> },
    Use { kind: UseKind, items: Vec<UseItem> },
    Const(Vec<(String, Expr)>),
    Declare(Vec<(String, Expr)>),
    Try { body: Vec<Stmt>, catches: Vec<Catch>, finally: Option<Vec<Stmt>> },
    Global(Vec<String>),
    StaticVar(Vec<(String, Option<Expr>)>),
    Unset(Vec<Expr>),
    Block(Vec<Stmt>),
    Label(String),
    Goto(String),
    /// `__halt_compiler();` and what follows it.
    Halt,
    Nop,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Case {
    /// None: `default`.
    pub test: Option<Expr>,
    pub body: Vec<Stmt>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum UseKind {
    Class,
    Function,
    Const,
}

#[derive(Clone, Debug, PartialEq)]
pub struct UseItem {
    pub name: String,
    pub alias: Option<String>,
    pub kind: UseKind,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Catch {
    pub types: Vec<String>,
    pub var: Option<String>,
    pub body: Vec<Stmt>,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Attr {
    pub name: String,
    pub args: Vec<Arg>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Param {
    pub name: String,
    pub ty: Option<String>,
    pub default: Option<Expr>,
    pub by_ref: bool,
    pub variadic: bool,
    /// `public`, `private readonly`... a constructor's promoted property.
    pub promote: Vec<String>,
    pub attrs: Vec<Attr>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Func {
    pub name: String,
    pub params: Vec<Param>,
    pub ret: Option<String>,
    pub by_ref: bool,
    /// None: abstract, or in an interface.
    pub body: Option<Vec<Stmt>>,
    pub attrs: Vec<Attr>,
    pub line: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ClassKind {
    Class,
    Interface,
    Trait,
    Enum,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Class {
    pub kind: ClassKind,
    /// Empty: an anonymous class.
    pub name: String,
    /// `abstract`, `final`, `readonly`.
    pub mods: Vec<String>,
    pub extends: Vec<String>,
    pub implements: Vec<String>,
    /// An enum's `: string`.
    pub backed: Option<String>,
    pub members: Vec<Member>,
    pub attrs: Vec<Attr>,
    pub line: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Member {
    Const { mods: Vec<String>, ty: Option<String>, items: Vec<(String, Expr)>, line: u32 },
    Prop { mods: Vec<String>, ty: Option<String>, items: Vec<(String, Option<Expr>)>, line: u32 },
    Method { mods: Vec<String>, func: Func },
    /// `use A, B { A::x insteadof B; y as protected z; }`: the rules as written.
    TraitUse { names: Vec<String>, rules: Vec<String>, line: u32 },
    Case { name: String, value: Option<Expr>, line: u32 },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Arg {
    /// `name: value`.
    pub name: Option<String>,
    pub value: Expr,
    pub spread: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub key: Option<Expr>,
    pub value: Expr,
    pub by_ref: bool,
    pub spread: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MatchArm {
    /// None: `default`.
    pub conds: Option<Vec<Expr>>,
    pub body: Expr,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Part {
    Lit(String),
    Expr(Expr),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    Var(String),
    /// `$$x`, `${expr}`.
    VarVar(Box<Expr>),
    Int(String),
    Float(String),
    Str(String),
    Interp(Vec<Part>),
    /// A constant or a class's name as written (`PHP_EOL`, `true`, `\PDO`, `self`).
    Name(String),
    Array { items: Vec<Item>, short: bool },
    /// `list(...)` (`[...] =` is an `Array` on the left of `=`).
    List(Vec<Option<Item>>),
    Index { base: Box<Expr>, index: Option<Box<Expr>> },
    Prop { base: Box<Expr>, name: Box<Expr>, nullsafe: bool },
    StaticProp { class: Box<Expr>, name: Box<Expr> },
    ClassConst { class: Box<Expr>, name: String },
    Call { func: Box<Expr>, args: Vec<Arg> },
    /// `strlen(...)`: a function as a value.
    CallableRef(Box<Expr>),
    MethodCall { obj: Box<Expr>, name: Box<Expr>, args: Vec<Arg>, nullsafe: bool },
    StaticCall { class: Box<Expr>, name: Box<Expr>, args: Vec<Arg> },
    New { class: Box<Expr>, args: Vec<Arg> },
    NewClass { class: Box<Class>, args: Vec<Arg> },
    Unary { op: &'static str, e: Box<Expr> },
    Binary { op: &'static str, l: Box<Expr>, r: Box<Expr> },
    /// `=`, `+=`, `??=`...
    Assign { op: &'static str, target: Box<Expr>, value: Box<Expr> },
    AssignRef { target: Box<Expr>, value: Box<Expr> },
    IncDec { pre: bool, inc: bool, e: Box<Expr> },
    Ternary { cond: Box<Expr>, then: Option<Box<Expr>>, els: Box<Expr> },
    Cast { ty: String, e: Box<Expr> },
    InstanceOf { e: Box<Expr>, class: Box<Expr> },
    Isset(Vec<Expr>),
    Empty(Box<Expr>),
    Exit(Option<Box<Expr>>),
    Print(Box<Expr>),
    /// `include`, `include_once`, `require`, `require_once`.
    Include { kind: String, e: Box<Expr> },
    Clone(Box<Expr>),
    Throw(Box<Expr>),
    Yield { key: Option<Box<Expr>>, value: Option<Box<Expr>> },
    YieldFrom(Box<Expr>),
    Closure { params: Vec<Param>, uses: Vec<(String, bool)>, ret: Option<String>, by_ref: bool, is_static: bool, body: Vec<Stmt> },
    ArrowFn { params: Vec<Param>, ret: Option<String>, by_ref: bool, is_static: bool, body: Box<Expr> },
    Match { subject: Box<Expr>, arms: Vec<MatchArm> },
    /// `` `ls` ``.
    Shell(String),
    /// `&$x` where a reference is passed (an array's item is `Item::by_ref`).
    Ref(Box<Expr>),
}
