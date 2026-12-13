//! What code converted from PHP runs on (Phai Studio's docs/phs_blueprint.md พ4 ก4.1): objects,
//! classes, exceptions, static properties, and writing into arrays as PHP does. `phs convert` writes
//! each PHP function and method as a Rust function `fn(&Ctx, &mut [Value]) -> R` and a table of the
//! site's classes ([`ClassInfo`]); this module finds a method up the classes, makes objects, and
//! keeps what PHP keeps for one request.
//!
//! PHP's rules, from its manual:
//! - an array is a value: `$b = $a; $b[] = 1;` leaves `$a` alone (copied when written: `Arc::make_mut`);
//!   an object is a handle: `$b = $a; $b->x = 1;` changes the one object both name.
//! - `throw` is `Err(Throw)`, passed up with `?`; `catch (X $e)` takes it when `$e instanceof X`.
//! - static properties start again with each request (PHP starts every request anew):
//!   [`begin_request`] clears them.
//! - names of classes, functions and methods are found whatever their case.
//!
//! What if: a class or method that is not there (an `Error` thrown, as PHP's "Call to undefined
//! method"); a property not set (null, as PHP 8 reads it with a warning); a method calls itself
//! without end (the thread's stack: `phs` answers 500); an object's property read while the same
//! object is being written (never: each read and write takes the lock for itself alone, and the
//! value to write is worked out before).
//!
//! Written from PHP's documentation, not from PHP's code.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex, OnceLock};

use super::{f, Array, Key, Value, NULL};

/// What converted code gives back: a value, or an exception on its way up.
pub type R = Result<Value, Throw>;

/// An exception thrown (the object).
#[derive(Clone)]
pub struct Throw(pub Value);

impl Throw {
    /// The class's name.
    pub fn class(&self) -> &str {
        match &self.0 {
            Value::Obj(o) => o.class.name,
            _ => "Exception",
        }
    }

    pub fn message(&self) -> String {
        self.0.prop("message").string()
    }
}

impl fmt::Display for Throw {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Uncaught {}: {}", self.class(), self.message())
    }
}

impl fmt::Debug for Throw {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl std::error::Error for Throw {}

/// An object: its class and its properties (in the order they were set, as PHP shows them).
pub struct Obj {
    pub class: &'static ClassInfo,
    /// `spl_object_id`: one for each object of a request.
    pub id: u64,
    props: Mutex<Array>,
}

impl Obj {
    fn props(&self) -> std::sync::MutexGuard<'_, Array> {
        // a panic while one was held leaves the props as they were: still readable
        self.props.lock().unwrap_or_else(|p| p.into_inner())
    }

    pub fn get(&self, name: &str) -> Value {
        self.props().get(&Key::of_str(name)).cloned().unwrap_or_default()
    }

    pub fn set(&self, name: &str, v: Value) {
        self.props().set(Key::of_str(name), v);
    }

    pub fn has(&self, name: &str) -> bool {
        self.props().get(&Key::of_str(name)).is_some()
    }

    pub fn unset(&self, name: &str) {
        self.props().remove(&Key::of_str(name));
    }

    /// Its properties as an array (`(array) $o`, `get_object_vars`, `foreach`, JSON).
    pub fn to_array(&self) -> Array {
        self.props().clone()
    }
}

/// How the object is the object it is, for a method: `$this` and the class `static::` names.
#[derive(Clone)]
pub struct Ctx {
    pub this: Value,
    pub class: &'static str,
}

impl Ctx {
    /// Outside any class (a function).
    pub const NONE: Ctx = Ctx { this: Value::Null, class: "" };
}

/// A method or function as converted.
pub type Method = fn(&Ctx, &mut [Value]) -> R;

/// A method's flags.
pub const STATIC: u8 = 1;
pub const ABSTRACT: u8 = 2;
pub const PRIVATE: u8 = 4;
pub const PROTECTED: u8 = 8;

/// One method of a class: its name in lowercase, its code, its flags, the parameters that are
/// references (`&$x`), and its name as written.
pub struct MethodInfo {
    pub lower: &'static str,
    pub name: &'static str,
    pub code: Method,
    pub flags: u8,
    pub by_ref: &'static [usize],
}

/// A class, as `phs convert` writes it (and PHP's own classes here, as this module writes them).
pub struct ClassInfo {
    /// Its full name without the first `\` (`Phai\Core\Db\Db`).
    pub name: &'static str,
    pub parent: Option<&'static str>,
    pub interfaces: &'static [&'static str],
    pub interface: bool,
    pub methods: &'static [MethodInfo],
    /// Its own constants: `None` for one it does not have.
    pub consts: fn(&str) -> Option<R>,
    /// Sets its own properties' first values on a new object.
    pub props: fn(&Value) -> R,
    /// Its own static properties' first values.
    pub statics: fn(&str) -> Option<R>,
}

fn no_consts(_: &str) -> Option<R> {
    None
}

fn no_props(_: &Value) -> R {
    Ok(NULL)
}

/// The site's classes and functions, given once by the converted site ([`register`]).
struct Table {
    classes: HashMap<String, &'static ClassInfo>,
    functions: HashMap<String, Method>,
    consts: HashMap<&'static str, fn() -> R>,
}

static TABLE: OnceLock<Table> = OnceLock::new();

/// The converted site's classes, functions (by lowercase name) and global constants. The first
/// call counts; each later one is the same table.
pub fn register(classes: &'static [ClassInfo], functions: &'static [(&'static str, Method)], consts: &'static [(&'static str, fn() -> R)]) {
    TABLE.get_or_init(|| {
        let mut t = Table { classes: HashMap::new(), functions: HashMap::new(), consts: HashMap::new() };
        for c in BUILTIN.iter().chain(classes) {
            t.classes.insert(c.name.to_ascii_lowercase(), c);
        }
        for (n, m) in functions {
            t.functions.insert(n.to_ascii_lowercase(), *m);
        }
        for (n, c) in consts {
            t.consts.insert(n, *c);
        }
        t
    });
}

fn table() -> &'static Table {
    TABLE.get_or_init(|| {
        let mut t = Table { classes: HashMap::new(), functions: HashMap::new(), consts: HashMap::new() };
        for c in BUILTIN.iter() {
            t.classes.insert(c.name.to_ascii_lowercase(), c);
        }
        t
    })
}

/// A class by name, whatever its case, with or without the first `\`.
pub fn class(name: &str) -> Option<&'static ClassInfo> {
    table().classes.get(&name.trim_start_matches('\\').to_ascii_lowercase()).copied()
}

fn class_or_throw(name: &str) -> Result<&'static ClassInfo, Throw> {
    class(name).ok_or_else(|| error("Error", &format!("Class \"{}\" not found", name.trim_start_matches('\\'))))
}

thread_local! {
    static STATICS: RefCell<HashMap<(&'static str, String), Value>> = RefCell::new(HashMap::new());
    static NEXT_ID: Cell<u64> = const { Cell::new(1) };
}

/// A new request: static properties start again, as PHP starts every request anew.
pub fn begin_request() {
    STATICS.with(|s| s.borrow_mut().clear());
    NEXT_ID.with(|n| n.set(1));
}

/// What a page does with what may throw: a page catches nothing (PHP's views do not), so an
/// exception there is uncaught, and the answer is 500 with its message, as PHP's.
pub trait Page {
    fn page(self) -> Value;
}

impl Page for R {
    fn page(self) -> Value {
        match self {
            Ok(v) => v,
            Err(t) => panic!("{t}"),
        }
    }
}

// ---- objects -------------------------------------------------------------------------------

/// `new Class(...)`: its properties' first values, from the first parent down, then its
/// constructor.
pub fn new(class_name: &str, args: &mut [Value]) -> R {
    let c = class_or_throw(class_name)?;
    if c.interface {
        return Err(error("Error", &format!("Cannot instantiate interface {}", c.name)));
    }
    let id = NEXT_ID.with(|n| {
        let id = n.get();
        n.set(id + 1);
        id
    });
    let o = Value::Obj(Arc::new(Obj { class: c, id, props: Mutex::new(Array::new()) }));
    let mut chain = vec![c];
    while let Some(p) = chain.last().and_then(|c| c.parent).and_then(class) {
        chain.push(p);
    }
    for c in chain.iter().rev() {
        (c.props)(&o)?;
    }
    if let Some((_, m)) = find_method(c, "__construct") {
        (m.code)(&Ctx { this: o.clone(), class: c.name }, args)?;
    }
    Ok(o)
}

/// A method of a class or of its parents: the class it is written in, and the method.
pub fn find_method(c: &'static ClassInfo, name: &str) -> Option<(&'static ClassInfo, &'static MethodInfo)> {
    let lower = name.to_ascii_lowercase();
    let mut at = Some(c);
    let mut depth = 0;
    while let Some(k) = at {
        if let Some(m) = k.methods.iter().find(|m| m.lower == lower) {
            return Some((k, m));
        }
        depth += 1;
        if depth > 64 {
            break;
        }
        at = k.parent.and_then(class);
    }
    None
}

/// `$obj->name(...)`.
pub fn call(obj: &Value, name: &str, args: &mut [Value]) -> R {
    match obj {
        Value::Obj(o) => match find_method(o.class, name) {
            Some((_, m)) => (m.code)(&Ctx { this: obj.clone(), class: o.class.name }, args),
            None => match find_method(o.class, "__call") {
                Some((_, m)) => {
                    let mut a = [Value::from(name), Value::from(Array::from_values(args.to_vec()))];
                    (m.code)(&Ctx { this: obj.clone(), class: o.class.name }, &mut a)
                }
                None => Err(error("Error", &format!("Call to undefined method {}::{name}()", o.class.name))),
            },
        },
        // a closure's own methods
        Value::Func(_) if name.eq_ignore_ascii_case("__invoke") || name.eq_ignore_ascii_case("call") => invoke(obj, args),
        Value::Null => Err(error("Error", &format!("Call to a member function {name}() on null"))),
        other => Err(error("Error", &format!("Call to a member function {name}() on {}", type_name(other)))),
    }
}

/// `Class::name(...)`, `self::`, `parent::`, `static::`: `ctx` is the caller's, so a method that
/// is not static keeps `$this`; `static::` inside it names the class called.
pub fn scall(ctx: &Ctx, class_name: &str, name: &str, args: &mut [Value]) -> R {
    let c = class_or_throw(class_name)?;
    match find_method(c, name) {
        Some((_, m)) => {
            let this = if m.flags & STATIC != 0 { NULL } else { ctx.this.clone() };
            // `static::` stays the class called through, when it is this class or a child of it
            let called = if !ctx.class.is_empty() && is_a_name(ctx.class, c.name) { ctx.class } else { c.name };
            (m.code)(&Ctx { this, class: called }, args)
        }
        None => match find_method(c, "__callStatic") {
            Some((_, m)) => {
                let mut a = [Value::from(name), Value::from(Array::from_values(args.to_vec()))];
                (m.code)(&Ctx { this: NULL, class: c.name }, &mut a)
            }
            None => Err(error("Error", &format!("Call to undefined method {}::{name}()", c.name))),
        },
    }
}

/// A function of the site, then one of PHP's.
pub fn fcall(name: &str, args: &mut [Value]) -> R {
    let n = name.trim_start_matches('\\');
    if let Some(m) = table().functions.get(&n.to_ascii_lowercase()) {
        return m(&Ctx::NONE, args);
    }
    match f::by_name(&n.to_ascii_lowercase()) {
        Some(g) => g.call(args),
        None => Err(error("Error", &format!("Call to undefined function {n}()"))),
    }
}

/// Calls something PHP calls a callable: a closure, a function's name, `"Class::method"`,
/// `[$obj, 'method']` or `['Class', 'method']`.
pub fn invoke(callable: &Value, args: &mut [Value]) -> R {
    match callable {
        Value::Func(func) => func(args),
        Value::Str(s) => match s.split_once("::") {
            Some((c, m)) => scall(&Ctx::NONE, c, m, args),
            None => fcall(s, args),
        },
        Value::Array(a) if a.len() == 2 => {
            let (target, m) = (a.get(&Key::Int(0)).cloned().unwrap_or_default(), a.get(&Key::Int(1)).cloned().unwrap_or_default().string());
            match target {
                Value::Obj(_) => call(&target, &m, args),
                Value::Str(c) => scall(&Ctx::NONE, &c, &m, args),
                _ => Err(error("Error", "Array callback must have exactly two elements")),
            }
        }
        Value::Obj(_) => call(callable, "__invoke", args),
        _ => Err(error("Error", "Value not callable")),
    }
}

/// `$obj->name` (null when not set).
pub fn prop(obj: &Value, name: &str) -> Value {
    match obj {
        Value::Obj(o) => o.get(name),
        _ => NULL,
    }
}

/// `$obj->name = v`.
pub fn set_prop(obj: &Value, name: &str, v: Value) -> R {
    match obj {
        Value::Obj(o) => {
            o.set(name, v.clone());
            Ok(v)
        }
        _ => Err(error("Error", &format!("Attempt to assign property \"{name}\" on {}", type_name(obj)))),
    }
}

/// `$obj->name[...] = v` and the like: the property read, written into, set again.
pub fn set_prop_path(obj: &Value, name: &str, path: &[K], v: Value) -> R {
    let Value::Obj(o) = obj else {
        return Err(error("Error", &format!("Attempt to modify property \"{name}\" on {}", type_name(obj))));
    };
    // taken out while it is written (the object's lock held for the move alone): one copy, not two
    let mut cur = {
        let mut p = o.props();
        match p.get_mut(&Key::of_str(name)) {
            Some(slot) => std::mem::take(slot),
            None => NULL,
        }
    };
    set_path(&mut cur, path, v.clone())?;
    o.set(name, cur);
    Ok(v)
}

// ---- static properties and constants -------------------------------------------------------

/// The class a static property is declared in, and its first value.
fn static_home(class_name: &str, prop: &str) -> Result<(&'static str, R), Throw> {
    let c = class_or_throw(class_name)?;
    let mut at = Some(c);
    while let Some(k) = at {
        if let Some(first) = (k.statics)(prop) {
            return Ok((k.name, first));
        }
        at = k.parent.and_then(class);
    }
    Err(error("Error", &format!("Access to undeclared static property {}::${prop}", c.name)))
}

/// `Class::$prop`.
pub fn sget(class_name: &str, prop: &str) -> R {
    let (home, first) = static_home(class_name, prop)?;
    let key = (home, prop.to_string());
    if let Some(v) = STATICS.with(|s| s.borrow().get(&key).cloned()) {
        return Ok(v);
    }
    let v = first?;
    STATICS.with(|s| s.borrow_mut().insert(key, v.clone()));
    Ok(v)
}

/// `Class::$prop = v`.
pub fn sset(class_name: &str, prop: &str, v: Value) -> R {
    let (home, _) = static_home(class_name, prop)?;
    STATICS.with(|s| s.borrow_mut().insert((home, prop.to_string()), v.clone()));
    Ok(v)
}

/// `Class::$prop[...] = v`.
pub fn sset_path(class_name: &str, prop: &str, path: &[K], v: Value) -> R {
    let (home, _) = static_home(class_name, prop)?;
    let mut cur = sget(class_name, prop)?;
    // the map's own copy let go first, so the array is not copied to be written
    STATICS.with(|s| s.borrow_mut().remove(&(home, prop.to_string())));
    let r = set_path(&mut cur, path, v.clone());
    STATICS.with(|s| s.borrow_mut().insert((home, prop.to_string()), cur));
    r?;
    Ok(v)
}

/// `Class::NAME`, from the class up its parents and interfaces.
pub fn cconst(class_name: &str, name: &str) -> R {
    if name.eq_ignore_ascii_case("class") {
        return Ok(Value::from(class(class_name).map_or(class_name.trim_start_matches('\\'), |c| c.name)));
    }
    let c = class_or_throw(class_name)?;
    let mut todo = vec![c];
    let mut seen = 0;
    while let Some(k) = todo.pop() {
        if let Some(v) = (k.consts)(name) {
            return v;
        }
        seen += 1;
        if seen > 256 {
            break;
        }
        todo.extend(k.interfaces.iter().filter_map(|i| class(i)));
        if let Some(p) = k.parent.and_then(class) {
            todo.push(p);
        }
    }
    Err(error("Error", &format!("Undefined constant {}::{name}", c.name)))
}

/// A global constant: the site's (`define`, `const`), then PHP's.
pub fn gconst(name: &str) -> R {
    let n = name.trim_start_matches('\\');
    if let Some(c) = table().consts.get(n) {
        return c();
    }
    php_const(n).ok_or_else(|| error("Error", &format!("Undefined constant \"{n}\"")))
}

/// PHP's own constants that converted code uses.
fn php_const(n: &str) -> Option<Value> {
    Some(match n {
        "PHP_EOL" => Value::from("\n"),
        "PHP_INT_MAX" => Value::Int(i64::MAX),
        "PHP_INT_MIN" => Value::Int(i64::MIN),
        "PHP_INT_SIZE" => Value::Int(8),
        "PHP_FLOAT_EPSILON" => Value::Float(f64::EPSILON),
        "PHP_FLOAT_MAX" => Value::Float(f64::MAX),
        "PHP_VERSION" => Value::from("8.2.0"),
        "PHP_OS" | "PHP_OS_FAMILY" => Value::from("Linux"),
        "DIRECTORY_SEPARATOR" => Value::from("/"),
        "M_PI" => Value::Float(std::f64::consts::PI),
        "NAN" => Value::Float(f64::NAN),
        "INF" => Value::Float(f64::INFINITY),
        "E_ALL" => Value::Int(32767),
        "E_ERROR" => Value::Int(1),
        "E_WARNING" => Value::Int(2),
        "E_NOTICE" => Value::Int(8),
        "E_DEPRECATED" => Value::Int(8192),
        "E_STRICT" => Value::Int(2048),
        "ENT_QUOTES" => Value::Int(3),
        "ENT_COMPAT" => Value::Int(2),
        "ENT_NOQUOTES" => Value::Int(0),
        "ENT_HTML401" => Value::Int(0),
        "ENT_HTML5" => Value::Int(48),
        "ENT_SUBSTITUTE" => Value::Int(8),
        "JSON_PRETTY_PRINT" => Value::Int(128),
        "JSON_UNESCAPED_SLASHES" => Value::Int(64),
        "JSON_UNESCAPED_UNICODE" => Value::Int(256),
        "JSON_THROW_ON_ERROR" => Value::Int(4_194_304),
        "JSON_PRESERVE_ZERO_FRACTION" => Value::Int(1024),
        "JSON_HEX_TAG" => Value::Int(1),
        "JSON_HEX_AMP" => Value::Int(2),
        "JSON_HEX_APOS" => Value::Int(4),
        "JSON_HEX_QUOT" => Value::Int(8),
        "JSON_NUMERIC_CHECK" => Value::Int(32),
        "JSON_INVALID_UTF8_SUBSTITUTE" => Value::Int(2_097_152),
        "JSON_BIGINT_AS_STRING" => Value::Int(2),
        "JSON_OBJECT_AS_ARRAY" => Value::Int(1),
        "ARRAY_FILTER_USE_KEY" => Value::Int(2),
        "ARRAY_FILTER_USE_BOTH" => Value::Int(1),
        "SORT_REGULAR" => Value::Int(0),
        "SORT_NUMERIC" => Value::Int(1),
        "SORT_STRING" => Value::Int(2),
        "SORT_NATURAL" => Value::Int(6),
        "SORT_FLAG_CASE" => Value::Int(8),
        "COUNT_RECURSIVE" => Value::Int(1),
        "PREG_SET_ORDER" => Value::Int(2),
        "PREG_PATTERN_ORDER" => Value::Int(1),
        "PREG_OFFSET_CAPTURE" => Value::Int(256),
        "PREG_SPLIT_NO_EMPTY" => Value::Int(1),
        "PREG_SPLIT_DELIM_CAPTURE" => Value::Int(2),
        "PREG_UNMATCHED_AS_NULL" => Value::Int(512),
        "STR_PAD_RIGHT" => Value::Int(1),
        "STR_PAD_LEFT" => Value::Int(0),
        "STR_PAD_BOTH" => Value::Int(2),
        "LOCK_EX" => Value::Int(2),
        "LOCK_SH" => Value::Int(1),
        "FILE_APPEND" => Value::Int(8),
        "FILTER_VALIDATE_EMAIL" => Value::Int(274),
        "FILTER_VALIDATE_INT" => Value::Int(257),
        "FILTER_VALIDATE_FLOAT" => Value::Int(259),
        "FILTER_VALIDATE_BOOLEAN" | "FILTER_VALIDATE_BOOL" => Value::Int(258),
        "FILTER_VALIDATE_URL" => Value::Int(273),
        "FILTER_VALIDATE_IP" => Value::Int(275),
        "FILTER_NULL_ON_FAILURE" => Value::Int(134_217_728),
        "PHP_SESSION_ACTIVE" => Value::Int(2),
        "PHP_SESSION_NONE" => Value::Int(1),
        "PASSWORD_DEFAULT" | "PASSWORD_BCRYPT" => Value::from("2y"),
        "MB_CASE_TITLE" => Value::Int(2),
        "MB_CASE_UPPER" => Value::Int(0),
        "MB_CASE_LOWER" => Value::Int(1),
        _ => return None,
    })
}

// ---- writing into a value ------------------------------------------------------------------

/// One step of a place written into: `[k]`, or `[]` (the next index).
pub enum K {
    Key(Value),
    Push,
}

/// `$a[k1][k2][] = v`: each step made an array when it is null (as PHP makes one), the arrays on
/// the way copied only when shared.
pub fn set_path(base: &mut Value, path: &[K], v: Value) -> Result<(), Throw> {
    let Some((first, rest)) = path.split_first() else {
        *base = v;
        return Ok(());
    };
    match base {
        Value::Null => *base = Value::from(Array::new()),
        Value::Bool(false) => *base = Value::from(Array::new()),
        Value::Str(s) if s.is_empty() => *base = Value::from(Array::new()),
        // an object that is written through `[...]` (ArrayAccess): its offsetSet / offsetGet
        Value::Obj(_) => {
            let obj = base.clone();
            return match (first, rest.is_empty()) {
                (K::Key(k), true) => call(&obj, "offsetSet", &mut [k.clone(), v]).map(|_| ()),
                (K::Push, true) => call(&obj, "offsetSet", &mut [NULL, v]).map(|_| ()),
                (K::Key(k), false) => {
                    let mut inner = call(&obj, "offsetGet", &mut [k.clone()])?;
                    set_path(&mut inner, rest, v)?;
                    call(&obj, "offsetSet", &mut [k.clone(), inner]).map(|_| ())
                }
                (K::Push, false) => Err(error("Error", "Cannot use [] for reading")),
            };
        }
        _ => {}
    }
    match base {
        Value::Array(a) => {
            let a = Arc::make_mut(a);
            let slot = match first {
                K::Key(k) => a.slot(Key::of(k)),
                K::Push => a.push_slot(),
            };
            set_path(slot, rest, v)
        }
        Value::Str(_) => Err(error("Error", "Cannot write into a string offset")),
        other => Err(error("Error", &format!("Cannot use a scalar value as an array ({})", type_name(other)))),
    }
}

/// `unset($a[k1][k2])`.
pub fn unset_path(base: &mut Value, path: &[Value]) {
    let Some((first, rest)) = path.split_first() else { return };
    match base {
        Value::Array(a) => {
            let a = Arc::make_mut(a);
            if rest.is_empty() {
                a.remove(&Key::of(first));
            } else if let Some(slot) = a.get_mut(&Key::of(first)) {
                unset_path(slot, rest);
            }
        }
        Value::Obj(_) if rest.is_empty() => {
            let _ = call(base, "offsetUnset", &mut [first.clone()]);
        }
        _ => {}
    }
}

// ---- classes -------------------------------------------------------------------------------

/// Whether the class named `child` is `parent` or under it (by names, case ignored).
fn is_a_name(child: &str, parent: &str) -> bool {
    class(child).is_some_and(|c| is_a(c, parent))
}

/// Whether a class is `name`, a child of it, or has it as an interface.
pub fn is_a(c: &'static ClassInfo, name: &str) -> bool {
    let want = name.trim_start_matches('\\');
    let mut todo = vec![c];
    let mut seen = 0;
    while let Some(k) = todo.pop() {
        if k.name.eq_ignore_ascii_case(want) {
            return true;
        }
        seen += 1;
        if seen > 256 {
            return false;
        }
        todo.extend(k.interfaces.iter().filter_map(|i| class(i)));
        if let Some(p) = k.parent.and_then(class) {
            todo.push(p);
        }
    }
    false
}

/// `$v instanceof Class`.
pub fn instance_of(v: &Value, name: &str) -> bool {
    match v {
        Value::Obj(o) => is_a(o.class, name),
        Value::Func(_) => name.trim_start_matches('\\').eq_ignore_ascii_case("Closure"),
        _ => false,
    }
}

/// `get_class($o)`, `$o::class`.
pub fn class_name(v: &Value) -> Value {
    match v {
        Value::Obj(o) => Value::from(o.class.name),
        Value::Func(_) => Value::from("Closure"),
        _ => Value::Bool(false),
    }
}

/// PHP's name of a value's type in its messages.
pub fn type_name(v: &Value) -> String {
    match v {
        Value::Null => "null".into(),
        Value::Bool(_) => "bool".into(),
        Value::Int(_) => "int".into(),
        Value::Float(_) => "float".into(),
        Value::Str(_) => "string".into(),
        Value::Array(_) => "array".into(),
        Value::Func(_) => "Closure".into(),
        Value::Obj(o) => o.class.name.into(),
    }
}

// ---- PHP's own classes ---------------------------------------------------------------------

/// An exception of one of PHP's classes, with its message.
pub fn error(class_name: &str, message: &str) -> Throw {
    match new(class_name, &mut [Value::from(message)]) {
        Ok(o) => Throw(o),
        Err(t) => t,
    }
}

/// `Exception::__construct($message = "", $code = 0, $previous = null)`.
fn exc_construct(ctx: &Ctx, a: &mut [Value]) -> R {
    let this = &ctx.this;
    if let Some(m) = a.first() {
        set_prop(this, "message", Value::from(m.string()))?;
    }
    if let Some(c) = a.get(1) {
        set_prop(this, "code", c.clone())?;
    }
    if let Some(p) = a.get(2) {
        set_prop(this, "previous", p.clone())?;
    }
    Ok(NULL)
}

fn exc_props(o: &Value) -> R {
    set_prop(o, "message", Value::from(""))?;
    set_prop(o, "code", Value::Int(0))?;
    set_prop(o, "file", Value::from(""))?;
    set_prop(o, "line", Value::Int(0))?;
    set_prop(o, "previous", NULL)
}

fn exc_get(name: &'static str) -> Method {
    match name {
        "message" => |c, _| Ok(prop(&c.this, "message")),
        "code" => |c, _| Ok(prop(&c.this, "code")),
        "previous" => |c, _| Ok(prop(&c.this, "previous")),
        "file" => |c, _| Ok(prop(&c.this, "file")),
        _ => |c, _| Ok(prop(&c.this, "line")),
    }
}

fn exc_trace(_: &Ctx, _: &mut [Value]) -> R {
    Ok(Value::from(Array::new()))
}

fn exc_trace_text(_: &Ctx, _: &mut [Value]) -> R {
    Ok(Value::from("#0 {main}"))
}

fn exc_text(c: &Ctx, _: &mut [Value]) -> R {
    Ok(Value::from(format!("{}: {}", type_name(&c.this), prop(&c.this, "message").string())))
}

const EXC_METHODS: &[MethodInfo] = &[
    MethodInfo { lower: "__construct", name: "__construct", code: exc_construct, flags: 0, by_ref: &[] },
    MethodInfo { lower: "getmessage", name: "getMessage", code: |c, a| exc_get("message")(c, a), flags: 0, by_ref: &[] },
    MethodInfo { lower: "getcode", name: "getCode", code: |c, a| exc_get("code")(c, a), flags: 0, by_ref: &[] },
    MethodInfo { lower: "getprevious", name: "getPrevious", code: |c, a| exc_get("previous")(c, a), flags: 0, by_ref: &[] },
    MethodInfo { lower: "getfile", name: "getFile", code: |c, a| exc_get("file")(c, a), flags: 0, by_ref: &[] },
    MethodInfo { lower: "getline", name: "getLine", code: |c, a| exc_get("line")(c, a), flags: 0, by_ref: &[] },
    MethodInfo { lower: "gettrace", name: "getTrace", code: exc_trace, flags: 0, by_ref: &[] },
    MethodInfo { lower: "gettraceasstring", name: "getTraceAsString", code: exc_trace_text, flags: 0, by_ref: &[] },
    MethodInfo { lower: "__tostring", name: "__toString", code: exc_text, flags: 0, by_ref: &[] },
];

const fn exception(name: &'static str, parent: Option<&'static str>) -> ClassInfo {
    ClassInfo {
        name,
        parent,
        interfaces: if parent.is_none() { &["Throwable"] } else { &[] },
        interface: false,
        methods: if parent.is_none() { EXC_METHODS } else { &[] },
        consts: no_consts,
        props: if parent.is_none() { exc_props } else { no_props },
        statics: |_| None,
    }
}

const fn interface(name: &'static str) -> ClassInfo {
    ClassInfo { name, parent: None, interfaces: &[], interface: true, methods: &[], consts: no_consts, props: no_props, statics: |_| None }
}

/// PHP's own classes converted code uses: its exceptions (as in PHP 8's manual), and the
/// interfaces classes say they keep.
pub static BUILTIN: &[ClassInfo] = &[
    interface("Throwable"),
    interface("Stringable"),
    interface("JsonSerializable"),
    interface("Countable"),
    interface("ArrayAccess"),
    interface("IteratorAggregate"),
    interface("Traversable"),
    exception("Exception", None),
    exception("Error", None),
    exception("ErrorException", Some("Exception")),
    exception("RuntimeException", Some("Exception")),
    exception("LogicException", Some("Exception")),
    exception("InvalidArgumentException", Some("LogicException")),
    exception("DomainException", Some("LogicException")),
    exception("LengthException", Some("LogicException")),
    exception("OutOfRangeException", Some("LogicException")),
    exception("BadFunctionCallException", Some("LogicException")),
    exception("BadMethodCallException", Some("BadFunctionCallException")),
    exception("OutOfBoundsException", Some("RuntimeException")),
    exception("OverflowException", Some("RuntimeException")),
    exception("UnderflowException", Some("RuntimeException")),
    exception("RangeException", Some("RuntimeException")),
    exception("UnexpectedValueException", Some("RuntimeException")),
    exception("JsonException", Some("Exception")),
    exception("PDOException", Some("RuntimeException")),
    exception("TypeError", Some("Error")),
    exception("ValueError", Some("Error")),
    exception("ArithmeticError", Some("Error")),
    exception("DivisionByZeroError", Some("ArithmeticError")),
    exception("ArgumentCountError", Some("TypeError")),
    exception("UnhandledMatchError", Some("Error")),
    ClassInfo { name: "stdClass", parent: None, interfaces: &[], interface: false, methods: &[], consts: no_consts, props: no_props, statics: |_| None },
];

#[cfg(test)]
mod tests {
    use super::super::{arr, v};
    use super::*;

    fn point_x(c: &Ctx, _: &mut [Value]) -> R {
        Ok(prop(&c.this, "x"))
    }

    fn point_new(c: &Ctx, a: &mut [Value]) -> R {
        set_prop(&c.this, "x", a.first().cloned().unwrap_or_default())
    }

    fn point_make(c: &Ctx, a: &mut [Value]) -> R {
        // `new static(...)`: the class called
        new(c.class, a)
    }

    fn counter_bump(_: &Ctx, _: &mut [Value]) -> R {
        let n = sget("T\\Counter", "n")?.add(&v(1));
        sset("T\\Counter", "n", n)
    }

    static CLASSES: &[ClassInfo] = &[
        ClassInfo {
            name: "T\\Point",
            parent: None,
            interfaces: &[],
            interface: false,
            methods: &[
                MethodInfo { lower: "__construct", name: "__construct", code: point_new, flags: 0, by_ref: &[] },
                MethodInfo { lower: "x", name: "x", code: point_x, flags: 0, by_ref: &[] },
                MethodInfo { lower: "make", name: "make", code: point_make, flags: STATIC, by_ref: &[] },
            ],
            consts: |n| (n == "ORIGIN").then(|| Ok(v(0))),
            props: |o| set_prop(o, "y", v(7)),
            statics: |_| None,
        },
        ClassInfo { name: "T\\Point3", parent: Some("T\\Point"), interfaces: &[], interface: false, methods: &[], consts: no_consts, props: |o| set_prop(o, "z", v(9)), statics: |_| None },
        ClassInfo { name: "T\\NotFound", parent: Some("RuntimeException"), interfaces: &[], interface: false, methods: &[], consts: no_consts, props: no_props, statics: |_| None },
        ClassInfo {
            name: "T\\Counter",
            parent: None,
            interfaces: &[],
            interface: false,
            methods: &[MethodInfo { lower: "bump", name: "bump", code: counter_bump, flags: STATIC, by_ref: &[] }],
            consts: no_consts,
            props: no_props,
            statics: |n| (n == "n").then(|| Ok(v(0))),
        },
    ];

    #[test]
    fn objects_classes_and_exceptions() {
        register(CLASSES, &[], &[]);
        begin_request();
        // a handle: both names change one object
        let p = new("t\\point", &mut [v(3)]).unwrap();
        let q = p.clone();
        set_prop(&q, "x", v(4)).unwrap();
        assert_eq!(call(&p, "X", &mut []).unwrap().int(), 4);
        assert_eq!(prop(&p, "y").int(), 7);
        // a child: its parent's constructor and properties, then its own
        let p3 = scall(&Ctx::NONE, "T\\Point3", "make", &mut [v(5)]).unwrap();
        assert_eq!(class_name(&p3).string(), "T\\Point3");
        assert_eq!((prop(&p3, "x").int(), prop(&p3, "y").int(), prop(&p3, "z").int()), (5, 7, 9));
        assert!(instance_of(&p3, "\\T\\Point") && !instance_of(&p, "T\\Point3"));
        assert_eq!(cconst("T\\Point3", "ORIGIN").unwrap().int(), 0);
        assert_eq!(cconst("T\\Point3", "class").unwrap().string(), "T\\Point3");
        // an exception of the site under PHP's own
        let e = Throw(new("T\\NotFound", &mut [v("ไม่พบ"), v(404)]).unwrap());
        assert!(instance_of(&e.0, "RuntimeException") && instance_of(&e.0, "Throwable") && !instance_of(&e.0, "Error"));
        assert_eq!(call(&e.0, "getMessage", &mut []).unwrap().string(), "ไม่พบ");
        assert_eq!(call(&e.0, "getCode", &mut []).unwrap().int(), 404);
        assert_eq!(e.to_string(), "Uncaught T\\NotFound: ไม่พบ");
        // what is not there: PHP's Error
        let missing = call(&p, "nope", &mut []).unwrap_err();
        assert!(instance_of(&missing.0, "Error") && missing.message().contains("undefined method T\\Point::nope()"));
        assert!(new("T\\Nothing", &mut []).is_err());
        assert!(call(&NULL, "x", &mut []).unwrap_err().message().contains("on null"));
        // static properties: one request keeps them, the next starts again
        scall(&Ctx::NONE, "T\\Counter", "bump", &mut []).unwrap();
        scall(&Ctx::NONE, "T\\Counter", "bump", &mut []).unwrap();
        assert_eq!(sget("T\\Counter", "n").unwrap().int(), 2);
        begin_request();
        assert_eq!(sget("T\\Counter", "n").unwrap().int(), 0);
    }

    #[test]
    fn written_into_as_php_writes() {
        // `$b = $a; $b['x']['y'][] = 1;` leaves $a as it was
        let a = arr([(Some(v("k")), v(1))]);
        let mut b = a.clone();
        set_path(&mut b, &[K::Key(v("x")), K::Key(v("y")), K::Push], v(1)).unwrap();
        set_path(&mut b, &[K::Key(v("x")), K::Key(v("y")), K::Push], v(2)).unwrap();
        assert_eq!(f::json_encode(&[a.clone()]).string(), r#"{"k":1}"#);
        assert_eq!(f::json_encode(&[b.clone()]).string(), r#"{"k":1,"x":{"y":[1,2]}}"#);
        // "5" is the key 5
        set_path(&mut b, &[K::Key(v("5"))], v("five")).unwrap();
        assert_eq!(b.at(&v(5)).string(), "five");
        unset_path(&mut b, &[v("x"), v("y")]);
        assert_eq!(f::json_encode(&[b.clone()]).string(), r#"{"k":1,"x":[],"5":"five"}"#);
        // a string cannot be written into as an array
        let mut s = v("abc");
        assert!(set_path(&mut s, &[K::Key(v(0))], v("x")).is_err());
        // a property's array, written into (the object is a handle)
        register(CLASSES, &[], &[]);
        let p = new("T\\Point", &mut [v(1)]).unwrap();
        set_prop_path(&p, "cache", &[K::Key(v("t"))], v(1)).unwrap();
        set_prop_path(&p, "cache", &[K::Key(v("u"))], v(2)).unwrap();
        assert_eq!(f::json_encode(&[prop(&p, "cache")]).string(), r#"{"t":1,"u":2}"#);
    }
}
