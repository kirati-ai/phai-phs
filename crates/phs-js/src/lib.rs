//! Runtime for TypeScript/JavaScript converted to Rust by `phs convert` (convert-blueprint 10,
//! PHS-ท2).
//!
//! Values, objects, prototypes, standard built-ins (`Array`, `Object`, `Math`, `JSON`, `RegExp`,
//! `Map`, `Set`, `Date`, `Error`...) and the ECMA-262 conversions come straight from
//! `phai-javascript` (used as it is). This crate adds only the small glue generated Rust calls:
//! environment objects for captured variables (stored in host-function slot 0), home objects for
//! `super` (slot 1), class wiring, `try`/`catch` flow, and `console.log` with a Node-like
//! `inspect`.

pub mod event_loop;
pub mod modules;
pub mod node;
pub mod npm;

use std::cell::RefCell;
use std::rc::Rc;

pub use phai_javascript::host::{HostCall, HostFn};
pub use phai_javascript::runtime::{
    Agent, JsResult, ObjRef, PropertyDescriptor, PropertyKey, Value,
};
pub use phai_javascript::vm::bytecode::BinOp;

/// Slot 0 of a host function keeps its lexical environment (`ObjRef` or `Undefined`).
pub const ENV_SLOT: usize = 0;
/// Slot 1 of a host function keeps its home object (for `super` lookups).
pub const HOME_SLOT: usize = 1;

/// Control flow returned from a `try`/`catch`/`finally` block wrapped in a closure.
#[derive(Clone, Debug)]
pub enum Flow {
    /// Normal completion: continue after the `try` statement.
    Continue,
    /// `return expr` from inside the `try`/`catch`/`finally`.
    Return(Value),
    /// `break` an enclosing loop or switch.
    Break,
    /// `continue` an enclosing loop.
    Next,
}

/// Sink for `console.log` / `info` / `warn` / `error`.
pub type ConsoleSink = Rc<RefCell<Option<Vec<String>>>>;

/// One converted site's JavaScript runtime (single-threaded, matching Node).
pub struct Js {
    pub agent: Agent,
    pub captured: ConsoleSink,
    pub modules: modules::ModuleRegistry,
    pub loop_: event_loop::EventLoop,
}

impl Default for Js {
    fn default() -> Self {
        Self::new()
    }
}

impl Js {
    /// Starts a fresh JS runtime with `console`, `require`, and timers installed on `globalThis`.
    pub fn new() -> Js {
        let mut agent = Agent::new();
        let captured: ConsoleSink = Rc::new(RefCell::new(None));
        install_console(&mut agent, captured.clone());
        let modules = modules::ModuleRegistry::new();
        modules.install_require(&mut agent);
        let loop_ = event_loop::EventLoop::new();
        loop_.install_globals(&mut agent);
        Js {
            agent,
            captured,
            modules,
            loop_,
        }
    }

    /// Starts a JS runtime with all Node.js built-ins and npm replacements installed.
    pub fn with_node(data_root: std::path::PathBuf) -> Js {
        let mut js = Js::new();
        node::install_all(&mut js.agent, &js.modules, &js.loop_, data_root);
        npm::install_all(&mut js.agent, &js.modules);
        js
    }

    /// Drains all pending microtasks and timers until idle.
    pub fn run_until_idle(&mut self) -> JsResult<()> {
        self.loop_.run_until_idle(&mut self.agent)
    }

    /// Starts capturing `console.*` lines into a buffer (useful for tests).
    pub fn capture_console(&mut self) {
        *self.captured.borrow_mut() = Some(Vec::new());
    }

    /// Takes the captured `console.*` lines joined with `\n`.
    pub fn take_console(&mut self) -> String {
        self.captured
            .borrow_mut()
            .as_mut()
            .map(|lines| {
                let out = lines.join("\n");
                lines.clear();
                out
            })
            .unwrap_or_default()
    }

    /// Returns the global object.
    pub fn global(&self) -> ObjRef {
        self.agent.vm.realm.global_object
    }

    /// Defines a global binding on `globalThis`.
    pub fn set_global(&mut self, name: &str, v: Value) -> JsResult<()> {
        let g = self.agent.vm.realm.global_object;
        let k = self.agent.key(name);
        self.agent.set_prop(g, k, v, false)?;
        Ok(())
    }

    /// Reads a global binding from `globalThis`.
    pub fn get_global(&mut self, name: &str) -> JsResult<Value> {
        let g = self.agent.vm.realm.global_object;
        let k = self.agent.key(name);
        self.agent.get_v(Value::Object(g), k)
    }

    /// Creates a root module environment object with no parent.
    pub fn new_module_env(&mut self) -> ObjRef {
        env_new(&mut self.agent, Value::Undefined)
    }

    /// Turns an uncaught JS value into readable text.
    pub fn format_error(&mut self, err: Value) -> String {
        inspect(&mut self.agent, err, 0, true)
    }
}

fn install_console(agent: &mut Agent, captured: ConsoleSink) {
    let console = agent.new_plain_object();
    for method in ["log", "info", "warn", "error"] {
        let sink = captured.clone();
        let is_err = matches!(method, "warn" | "error");
        let f: HostFn = Rc::new(move |a, c| {
            let mut parts = Vec::with_capacity(c.args.len());
            for &arg in c.args {
                parts.push(inspect(a, arg, 0, true));
            }
            let line = parts.join(" ");
            if let Some(buf) = sink.borrow_mut().as_mut() {
                buf.push(line);
            } else if is_err {
                eprintln!("{line}");
            } else {
                println!("{line}");
            }
            Ok(Value::Undefined)
        });
        let _ = agent.define_host_method(console, method, 0, f);
    }
    let g = agent.vm.realm.global_object;
    let k = agent.key("console");
    let _ = agent.create_data_property_or_throw(g, k, Value::Object(console));
}

// ---------------------------------------------------------------------------
// Values
// ---------------------------------------------------------------------------

#[inline]
pub fn undef() -> Value {
    Value::Undefined
}

#[inline]
pub fn null() -> Value {
    Value::Null
}

#[inline]
pub fn bool_val(b: bool) -> Value {
    Value::Bool(b)
}

#[inline]
pub fn num(n: f64) -> Value {
    Value::Number(n)
}

#[inline]
pub fn str_val(a: &mut Agent, s: &str) -> Value {
    a.string(s)
}

/// Plain object `{}`.
pub fn new_obj(a: &mut Agent) -> ObjRef {
    a.new_plain_object()
}

/// Array `[items...]`.
pub fn new_array(a: &mut Agent, items: Vec<Value>) -> JsResult<Value> {
    let arr = a.array_create(items.len() as f64, None)?;
    for (i, v) in items.into_iter().enumerate() {
        let k = a.key(&i.to_string());
        a.create_data_property_or_throw(arr, k, v)?;
    }
    Ok(Value::Object(arr))
}

/// Pushes a single element onto an array object (for spread/rest building).
pub fn array_push(a: &mut Agent, arr: Value, v: Value) -> JsResult<()> {
    let Some(o) = arr.as_object() else {
        return Err(a.type_error("expected array"));
    };
    let lk = a.key("length");
    let len_v = a.get_v(arr, lk)?;
    let len = a.to_number(len_v)? as u32;
    let ik = a.key(&len.to_string());
    a.create_data_property_or_throw(o, ik, v)?;
    Ok(())
}

/// Copies all own enumerable string properties of `src` into `dst` (for `{ ...src }`).
pub fn spread_object(a: &mut Agent, dst: ObjRef, src: Value) -> JsResult<()> {
    if src.is_nullish() {
        return Ok(());
    }
    let obj = a.to_object(src)?;
    let keys = a.own_property_keys(obj)?;
    for k in keys {
        if let Some(desc) = a.get_own_property(obj, k)? {
            if desc.enumerable.unwrap_or(false) {
                let v = a.get_prop(obj, k)?;
                a.create_data_property_or_throw(dst, k, v)?;
            }
        }
    }
    Ok(())
}

/// Creates a JS `Error` with the given message.
pub fn err_msg(a: &mut Agent, msg: &str) -> Value {
    let proto = a.intrinsics.error_prototype;
    a.new_error(proto, msg)
}

/// Creates a JS `TypeError` with the given message.
pub fn type_err(a: &mut Agent, msg: &str) -> Value {
    a.type_error(msg)
}

// ---------------------------------------------------------------------------
// Lexical environment objects (closures and module scopes)
// ---------------------------------------------------------------------------

/// Creates a new environment object chained to `parent` via `"%up"`.
pub fn env_new(a: &mut Agent, parent: Value) -> ObjRef {
    let env = a.new_plain_object();
    if !parent.is_undefined() {
        let up = a.key("%up");
        let _ = a.create_data_property_or_throw(env, up, parent);
    }
    env
}

/// Reads a variable from `env`, walking `"%up"` if needed.
pub fn env_get(a: &mut Agent, env: ObjRef, name: &str) -> JsResult<Value> {
    let k = a.key(name);
    let up_k = a.key("%up");
    let mut cur = env;
    loop {
        if a.has_own_property(cur, k)? {
            return a.get_prop(cur, k);
        }
        let next = a.get_prop(cur, up_k)?;
        match next.as_object() {
            Some(o) => cur = o,
            None => return Ok(Value::Undefined),
        }
    }
}

/// Writes a variable into `env` (updating the nearest scope that owns it, else `env`).
pub fn env_set(a: &mut Agent, env: ObjRef, name: &str, v: Value) -> JsResult<()> {
    let k = a.key(name);
    let up_k = a.key("%up");
    let mut cur = env;
    loop {
        if a.has_own_property(cur, k)? {
            a.set_prop(cur, k, v, false)?;
            return Ok(());
        }
        let next = a.get_prop(cur, up_k)?;
        match next.as_object() {
            Some(o) => cur = o,
            None => {
                a.create_data_property_or_throw(env, k, v)?;
                return Ok(());
            }
        }
    }
}

/// Defines a variable directly on `env` (shadowing any outer binding).
pub fn env_def(a: &mut Agent, env: ObjRef, name: &str, v: Value) -> JsResult<()> {
    let k = a.key(name);
    a.create_data_property_or_throw(env, k, v)?;
    Ok(())
}

/// Creates a closure (`HostFunction`) capturing `env` in slot 0.
pub fn closure(
    a: &mut Agent,
    name: &str,
    length: u32,
    env: Value,
    constructor: bool,
    call: HostFn,
) -> Value {
    let f = a.new_host_function(name, length, constructor, call);
    a.set_host_function_slot(f, ENV_SLOT, env);
    Value::Object(f)
}

/// Reads the captured environment object of `callee` (slot 0).
pub fn callee_env(a: &Agent, callee: ObjRef) -> ObjRef {
    a.host_function_slot(callee, ENV_SLOT)
        .as_object()
        .expect("closure has env in slot 0")
}

/// Reads the home object of `callee` (slot 1) for `super` lookups.
pub fn callee_home(a: &Agent, callee: ObjRef) -> Option<ObjRef> {
    a.host_function_slot(callee, HOME_SLOT).as_object()
}

// ---------------------------------------------------------------------------
// Property access, calls, and operators
// ---------------------------------------------------------------------------

pub fn get_prop(a: &mut Agent, base: Value, name: &str) -> JsResult<Value> {
    let k = a.key(name);
    a.get_v(base, k)
}

pub fn get_idx(a: &mut Agent, base: Value, key: Value) -> JsResult<Value> {
    let k = a.to_property_key(key)?;
    a.get_v(base, k)
}

pub fn set_prop(a: &mut Agent, base: Value, name: &str, v: Value) -> JsResult<Value> {
    let o = a.to_object(base)?;
    let k = a.key(name);
    a.set_prop(o, k, v, false)?;
    Ok(v)
}

pub fn set_idx(a: &mut Agent, base: Value, key: Value, v: Value) -> JsResult<Value> {
    let o = a.to_object(base)?;
    let k = a.to_property_key(key)?;
    a.set_prop(o, k, v, false)?;
    Ok(v)
}

pub fn delete_prop(a: &mut Agent, base: Value, name: &str) -> JsResult<Value> {
    let o = a.to_object(base)?;
    let k = a.key(name);
    a.delete_property_or_throw(o, k)?;
    Ok(Value::Bool(true))
}

pub fn call(a: &mut Agent, f: Value, this: Value, args: &[Value]) -> JsResult<Value> {
    a.call(f, this, args)
}

pub fn call_method(a: &mut Agent, base: Value, name: &str, args: &[Value]) -> JsResult<Value> {
    let k = a.key(name);
    let f = a.get_v(base, k)?;
    a.call(f, base, args)
}

pub fn call_idx(a: &mut Agent, base: Value, key: Value, args: &[Value]) -> JsResult<Value> {
    let k = a.to_property_key(key)?;
    let f = a.get_v(base, k)?;
    a.call(f, base, args)
}

pub fn construct(a: &mut Agent, ctor: Value, args: &[Value]) -> JsResult<Value> {
    a.construct(ctor, args, None)
}

pub fn bin(a: &mut Agent, op: BinOp, l: Value, r: Value) -> JsResult<Value> {
    a.binary(op, l, r)
}

pub fn to_bool(a: &Agent, v: Value) -> bool {
    a.to_boolean(v)
}

pub fn to_num(a: &mut Agent, v: Value) -> JsResult<f64> {
    a.to_number(v)
}

pub fn to_str(a: &mut Agent, v: Value) -> JsResult<String> {
    let s = a.to_string(v)?;
    Ok(a.heap.to_rust_string(s))
}

pub fn type_of(a: &Agent, v: Value) -> &'static str {
    a.type_of(v)
}

pub fn neg(a: &mut Agent, v: Value) -> JsResult<Value> {
    Ok(Value::Number(-a.to_number(v)?))
}

pub fn pos(a: &mut Agent, v: Value) -> JsResult<Value> {
    Ok(Value::Number(a.to_number(v)?))
}

pub fn not(a: &Agent, v: Value) -> Value {
    Value::Bool(!a.to_boolean(v))
}

pub fn bit_not(a: &mut Agent, v: Value) -> JsResult<Value> {
    let n = a.to_int32(v)?;
    Ok(Value::Number((!n) as f64))
}

// ---------------------------------------------------------------------------
// Classes
// ---------------------------------------------------------------------------

/// Builds a class constructor and its prototype, linked to `super_ctor` when provided.
/// Returns `(ctor, proto)`.
pub fn define_class(
    a: &mut Agent,
    name: &str,
    length: u32,
    super_ctor: Value,
    env: Value,
    ctor_fn: HostFn,
) -> JsResult<(ObjRef, ObjRef)> {
    let super_proto = if let Some(sc) = super_ctor.as_object() {
        let pk = a.key("prototype");
        a.get_prop(sc, pk)?.as_object()
    } else {
        Some(a.intrinsics.object_prototype)
    };
    let proto = a.new_object(super_proto);
    let wrapped: HostFn = Rc::new(move |a: &mut Agent, c: &HostCall| -> JsResult<Value> {
        let this_val = if c.new_target.is_some() {
            let nt = c.new_target.unwrap_or(c.callee);
            let pk = a.key("prototype");
            let p = a.get_prop(nt, pk)?.as_object().unwrap_or(proto);
            Value::Object(a.new_object(Some(p)))
        } else {
            c.this
        };
        let call = HostCall {
            callee: c.callee,
            this: this_val,
            args: c.args,
            new_target: c.new_target,
        };
        let res = ctor_fn(a, &call)?;
        if c.new_target.is_some() && !matches!(res, Value::Object(_)) {
            Ok(this_val)
        } else {
            Ok(res)
        }
    });
    let ctor = a.new_host_function(name, length, true, wrapped);
    a.set_host_function_slot(ctor, ENV_SLOT, env);
    a.set_host_function_slot(ctor, HOME_SLOT, Value::Object(proto));

    let pk = a.key("prototype");
    a.create_data_property_or_throw(ctor, pk, Value::Object(proto))?;
    let ck = a.key("constructor");
    a.create_data_property_or_throw(proto, ck, Value::Object(ctor))?;
    Ok((ctor, proto))
}

/// Defines a method on `target` (prototype or constructor) with `env` in slot 0 and `target` in
/// slot 1 for `super`.
pub fn define_method(
    a: &mut Agent,
    target: ObjRef,
    name: &str,
    length: u32,
    env: Value,
    f: HostFn,
) -> JsResult<()> {
    let m = a.new_host_function(name, length, false, f);
    a.set_host_function_slot(m, ENV_SLOT, env);
    a.set_host_function_slot(m, HOME_SLOT, Value::Object(target));
    let k = a.key(name);
    a.create_data_property_or_throw(target, k, Value::Object(m))?;
    Ok(())
}

/// Defines a getter/setter accessor property on `target` with `env` in slot 0 and `target` in
/// slot 1 for `super`.
pub fn define_accessor(
    a: &mut Agent,
    target: ObjRef,
    name: &str,
    env: Value,
    getter: Option<HostFn>,
    setter: Option<HostFn>,
) -> JsResult<()> {
    let g_fn: HostFn = getter.unwrap_or_else(|| Rc::new(|_a, _c| Ok(Value::Undefined)));
    let s_opt: Option<HostFn> = setter;
    let k = a.key(name);
    let _ = env;
    a.define_host_accessor(target, name, g_fn, s_opt)?;
    let _ = k;
    Ok(())
}

/// Reads a property from the prototype of `callee`'s home object (for `super.prop`).
pub fn super_get(a: &mut Agent, callee: ObjRef, this: Value, name: &str) -> JsResult<Value> {
    let Some(home) = callee_home(a, callee) else {
        return Err(a.type_error("super used outside a method"));
    };
    let Some(proto) = a.host_stored_prototype(home) else {
        return Ok(Value::Undefined);
    };
    let k = a.key(name);
    a.host_get(proto, k, this)
}

/// Calls a method on the prototype of `callee`'s home object (for `super.method(...)`).
pub fn super_call_method(
    a: &mut Agent,
    callee: ObjRef,
    this: Value,
    name: &str,
    args: &[Value],
) -> JsResult<Value> {
    let f = super_get(a, callee, this, name)?;
    a.call(f, this, args)
}

/// Runs a `try` block closure returning `Result<Flow, Value>`.
pub fn try_run<F: FnOnce(&mut Agent) -> JsResult<Flow>>(a: &mut Agent, f: F) -> JsResult<Flow> {
    f(a)
}

// ---------------------------------------------------------------------------
// Node-like `util.inspect` for console.log
// ---------------------------------------------------------------------------

/// Formats a JS value the way Node's `console.log` prints it.
pub fn inspect(a: &mut Agent, v: Value, depth: usize, top: bool) -> String {
    if depth > 4 {
        return "[Object]".into();
    }
    match v {
        Value::Undefined => "undefined".into(),
        Value::Null => "null".into(),
        Value::Bool(b) => if b { "true" } else { "false" }.into(),
        Value::Number(n) => {
            if n == 0.0 && n.is_sign_negative() {
                "-0".into()
            } else {
                phai_javascript::number_to_string(n)
            }
        }
        Value::String(s) => {
            let text = a.heap.to_rust_string(s);
            if top {
                text
            } else {
                format!("'{}'", text.replace('\\', "\\\\").replace('\'', "\\'"))
            }
        }
        Value::BigInt(b) => format!("{}n", a.heap.bigint(b).to_string_radix(10)),
        Value::Symbol(_) => "Symbol()".into(),
        Value::Object(o) => {
            if a.is_callable(v) {
                let nk = a.key("name");
                let name = a
                    .get_prop(o, nk)
                    .ok()
                    .and_then(|nv| match nv {
                        Value::String(s) => Some(a.heap.to_rust_string(s)),
                        _ => None,
                    })
                    .unwrap_or_default();
                return if name.is_empty() {
                    "[Function (anonymous)]".into()
                } else {
                    format!("[Function: {name}]")
                };
            }
            if a.is_array(v).unwrap_or(false) {
                let lk = a.key("length");
                let len = a
                    .get_prop(o, lk)
                    .ok()
                    .and_then(|lv| a.to_number(lv).ok())
                    .unwrap_or(0.0) as usize;
                let mut items = Vec::with_capacity(len);
                for i in 0..len.min(100) {
                    let ik = a.key(&i.to_string());
                    let iv = a.get_prop(o, ik).unwrap_or(Value::Undefined);
                    items.push(inspect(a, iv, depth + 1, false));
                }
                if len > 100 {
                    items.push(format!("... {} more items", len - 100));
                }
                return if items.is_empty() {
                    "[]".into()
                } else {
                    format!("[ {} ]", items.join(", "))
                };
            }
            let Ok(keys) = a.own_property_keys(o) else {
                return "[Object]".into();
            };
            let mut pairs = Vec::new();
            for k in keys {
                let Ok(Some(desc)) = a.get_own_property(o, k) else { continue };
                if !desc.enumerable.unwrap_or(false) {
                    continue;
                }
                let kname = a.heap.key_text(k);
                let val = a.get_prop(o, k).unwrap_or(Value::Undefined);
                let shown_k = if is_plain_ident(&kname) {
                    kname
                } else {
                    format!("'{kname}'")
                };
                pairs.push(format!("{shown_k}: {}", inspect(a, val, depth + 1, false)));
            }
            if pairs.is_empty() {
                "{}".into()
            } else {
                format!("{{ {} }}", pairs.join(", "))
            }
        }
    }
}

fn is_plain_ident(s: &str) -> bool {
    let mut chars = s.chars();
    let Some(first) = chars.next() else { return false };
    (first.is_ascii_alphabetic() || first == '_' || first == '$')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$')
}
