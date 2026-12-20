//! Node.js built-in modules for converted TypeScript/JavaScript servers (convert-blueprint 10.4,
//! PHS-ท4).
//!
//! Registered into `ModuleRegistry` under both bare (`"path"`) and prefixed (`"node:path"`) names.
//! File-system helpers (`fs`, `fs/promises`) stay inside the configured data root (`..` escapes
//! are rejected).

pub mod http;

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Component, Path, PathBuf};
use std::rc::Rc;

use crate::event_loop::EventLoop;
use crate::modules::ModuleRegistry;
use crate::{Agent, HostFn, JsResult, ObjRef, Value};

/// Registers all Node.js built-in modules onto `reg` and installs `process` / `Buffer` globals.
pub fn install_all(a: &mut Agent, reg: &ModuleRegistry, ev: &EventLoop, data_root: PathBuf) {
    let path_mod = build_path(a);
    reg.register_object("path", path_mod);

    let qs_mod = build_querystring(a);
    reg.register_object("querystring", qs_mod);

    let events_mod = build_events(a);
    reg.register_object("events", events_mod);

    let util_mod = build_util(a);
    reg.register_object("util", util_mod);

    let buffer_mod = build_buffer(a);
    reg.register_object("buffer", buffer_mod);
    if let Ok(buf_ctor) = crate::get_prop(a, Value::Object(buffer_mod), "Buffer") {
        let g = a.vm.realm.global_object;
        let k = a.key("Buffer");
        let _ = a.create_data_property_or_throw(g, k, buf_ctor);
    }

    let fs_mod = build_fs(a, data_root.clone());
    reg.register_object("fs", fs_mod);

    let fs_p_mod = build_fs_promises(a, data_root);
    reg.register_object("fs/promises", fs_p_mod);

    let crypto_mod = build_crypto(a);
    reg.register_object("crypto", crypto_mod);

    let url_mod = build_url(a);
    reg.register_object("url", url_mod);

    let http_mod = http::build_http(a);
    reg.register_object("http", http_mod);

    let proc_obj = build_process(a, ev.clone());
    reg.register_object("process", proc_obj);
    let g = a.vm.realm.global_object;
    let pk = a.key("process");
    let _ = a.create_data_property_or_throw(g, pk, Value::Object(proc_obj));
}

// ---------------------------------------------------------------------------
// path
// ---------------------------------------------------------------------------

fn build_path(a: &mut Agent) -> ObjRef {
    let m = a.new_plain_object();

    let sep = a.string(if cfg!(windows) { "\\" } else { "/" });
    let sk = a.key("sep");
    let _ = a.create_data_property_or_throw(m, sk, sep);

    let join: HostFn = Rc::new(|a, c| {
        let mut p = PathBuf::new();
        for &arg in c.args {
            let s = crate::to_str(a, arg)?;
            if !s.is_empty() {
                p.push(s);
            }
        }
        Ok(a.string(&p.to_string_lossy().replace('\\', "/")))
    });
    let _ = a.define_host_method(m, "join", 0, join);

    let basename: HostFn = Rc::new(|a, c| {
        let s = crate::to_str(a, c.arg(0))?;
        let base = Path::new(&s)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("");
        let out = if c.args.len() >= 2 && !c.arg(1).is_undefined() {
            let ext = crate::to_str(a, c.arg(1))?;
            base.strip_suffix(&ext).unwrap_or(base)
        } else {
            base
        };
        Ok(a.string(out))
    });
    let _ = a.define_host_method(m, "basename", 1, basename);

    let dirname: HostFn = Rc::new(|a, c| {
        let s = crate::to_str(a, c.arg(0))?;
        let dir = Path::new(&s)
            .parent()
            .and_then(|n| n.to_str())
            .unwrap_or(".");
        let shown = if dir.is_empty() { "." } else { dir };
        Ok(a.string(&shown.replace('\\', "/")))
    });
    let _ = a.define_host_method(m, "dirname", 1, dirname);

    let extname: HostFn = Rc::new(|a, c| {
        let s = crate::to_str(a, c.arg(0))?;
        let ext = Path::new(&s)
            .extension()
            .and_then(|n| n.to_str())
            .map(|e| format!(".{e}"))
            .unwrap_or_default();
        Ok(a.string(&ext))
    });
    let _ = a.define_host_method(m, "extname", 1, extname);

    let normalize: HostFn = Rc::new(|a, c| {
        let s = crate::to_str(a, c.arg(0))?;
        let mut parts: Vec<String> = Vec::new();
        let abs = s.starts_with('/') || s.starts_with('\\');
        for seg in s.split(['/', '\\']) {
            match seg {
                "" | "." => {}
                ".." => {
                    if let Some(last) = parts.last() {
                        if last != ".." {
                            parts.pop();
                        } else {
                            parts.push("..".into());
                        }
                    } else if !abs {
                        parts.push("..".into());
                    }
                }
                other => parts.push(other.to_string()),
            }
        }
        let mut out = parts.join("/");
        if abs {
            out = format!("/{out}");
        }
        if out.is_empty() {
            out = ".".into();
        }
        Ok(a.string(&out))
    });
    let _ = a.define_host_method(m, "normalize", 1, normalize);

    m
}

// ---------------------------------------------------------------------------
// querystring & url
// ---------------------------------------------------------------------------

fn pct_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                let hex = &s[i + 1..i + 3];
                if let Ok(b) = u8::from_str_radix(hex, 16) {
                    out.push(b);
                    i += 3;
                } else {
                    out.push(b'%');
                    i += 1;
                }
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn pct_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn build_querystring(a: &mut Agent) -> ObjRef {
    let m = a.new_plain_object();

    let parse: HostFn = Rc::new(|a, c| {
        let raw = crate::to_str(a, c.arg(0))?;
        let obj = a.new_plain_object();
        for pair in raw.trim_start_matches('?').split('&') {
            if pair.is_empty() {
                continue;
            }
            let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
            let key = a.key(&pct_decode(k));
            let val = a.string(&pct_decode(v));
            a.create_data_property_or_throw(obj, key, val)?;
        }
        Ok(Value::Object(obj))
    });
    let _ = a.define_host_method(m, "parse", 1, parse);

    let stringify: HostFn = Rc::new(|a, c| {
        let obj = a.to_object(c.arg(0))?;
        let keys = a.own_property_keys(obj)?;
        let mut parts = Vec::new();
        for k in keys {
            let kn = a.heap.key_text(k);
            let v = a.get_prop(obj, k)?;
            let vs = crate::to_str(a, v)?;
            parts.push(format!("{}={}", pct_encode(&kn), pct_encode(&vs)));
        }
        Ok(a.string(&parts.join("&")))
    });
    let _ = a.define_host_method(m, "stringify", 1, stringify);

    m
}

fn build_url(a: &mut Agent) -> ObjRef {
    let m = a.new_plain_object();
    let parse: HostFn = Rc::new(|a, c| {
        let raw = crate::to_str(a, c.arg(0))?;
        let obj = a.new_plain_object();
        let (before_hash, hash) = raw.split_once('#').unwrap_or((&raw, ""));
        let (before_q, query) = before_hash.split_once('?').unwrap_or((before_hash, ""));
        let (proto, rest) = before_q
            .split_once("://")
            .map(|(p, r)| (format!("{p}:"), r))
            .unwrap_or_else(|| (String::new(), before_q));
        let (host, pathname) = rest
            .find('/')
            .map(|i| (&rest[..i], &rest[i..]))
            .unwrap_or((rest, "/"));
        let search = if query.is_empty() { String::new() } else { format!("?{query}") };
        let h = if hash.is_empty() { String::new() } else { format!("#{hash}") };
        for (k, v) in [
            ("href", raw.as_str()),
            ("protocol", proto.as_str()),
            ("host", host),
            ("pathname", pathname),
            ("search", search.as_str()),
            ("query", query),
            ("hash", h.as_str()),
        ] {
            let sv = a.string(v);
            let _ = crate::set_prop(a, Value::Object(obj), k, sv);
        }
        Ok(Value::Object(obj))
    });
    let _ = a.define_host_method(m, "parse", 1, parse);
    m
}

// ---------------------------------------------------------------------------
// events (EventEmitter)
// ---------------------------------------------------------------------------

fn build_events(a: &mut Agent) -> ObjRef {
    let m = a.new_plain_object();
    let root = crate::env_new(a, Value::Undefined);
    let (ctor, proto) = crate::define_class(
        a,
        "EventEmitter",
        0,
        Value::Undefined,
        Value::Object(root),
        Rc::new(|a, c| {
            let map = a.new_plain_object();
            let k = a.key("__events");
            let o = c.this.as_object().unwrap_or(a.vm.realm.global_object);
            let _ = a.create_data_property_or_throw(o, k, Value::Object(map));
            Ok(c.this)
        }),
    )
    .expect("EventEmitter class");

    let on_fn: HostFn = Rc::new(|a, c| {
        let name = crate::to_str(a, c.arg(0))?;
        let listener = c.arg(1);
        let map = get_or_init_events(a, c.this)?;
        let k = a.key(&name);
        let list = if a.has_own_property(map, k)? {
            a.get_prop(map, k)?
        } else {
            let arr = crate::new_array(a, Vec::new())?;
            a.create_data_property_or_throw(map, k, arr)?;
            arr
        };
        crate::array_push(a, list, listener)?;
        Ok(c.this)
    });
    let _ = crate::define_method(a, proto, "on", 2, Value::Object(root), on_fn.clone());
    let _ = crate::define_method(a, proto, "addListener", 2, Value::Object(root), on_fn);

    let emit_fn: HostFn = Rc::new(|a, c| {
        let name = crate::to_str(a, c.arg(0))?;
        let map = get_or_init_events(a, c.this)?;
        let k = a.key(&name);
        if !a.has_own_property(map, k)? {
            return Ok(Value::Bool(false));
        }
        let list = a.get_prop(map, k)?;
        let len_v = crate::get_prop(a, list, "length")?;
        let len = crate::to_num(a, len_v)? as usize;
        let args: Vec<Value> = if c.args.len() > 1 { c.args[1..].to_vec() } else { Vec::new() };
        for i in 0..len {
            let listener = crate::get_idx(a, list, Value::Number(i as f64))?;
            if a.is_callable(listener) {
                let _ = a.call(listener, c.this, &args)?;
            }
        }
        Ok(Value::Bool(len > 0))
    });
    let _ = crate::define_method(a, proto, "emit", 1, Value::Object(root), emit_fn);

    let k = a.key("EventEmitter");
    let _ = a.create_data_property_or_throw(m, k, Value::Object(ctor));
    m
}

fn get_or_init_events(a: &mut Agent, this: Value) -> JsResult<ObjRef> {
    let o = a.to_object(this)?;
    let ek = a.key("__events");
    if a.has_own_property(o, ek)? {
        if let Some(m) = a.get_prop(o, ek)?.as_object() {
            return Ok(m);
        }
    }
    let map = a.new_plain_object();
    a.create_data_property_or_throw(o, ek, Value::Object(map))?;
    Ok(map)
}

// ---------------------------------------------------------------------------
// util
// ---------------------------------------------------------------------------

fn build_util(a: &mut Agent) -> ObjRef {
    let m = a.new_plain_object();
    let inspect_fn: HostFn = Rc::new(|a, c| {
        let s = crate::inspect(a, c.arg(0), 0, false);
        Ok(a.string(&s))
    });
    let _ = a.define_host_method(m, "inspect", 1, inspect_fn);

    let format_fn: HostFn = Rc::new(|a, c| {
        let mut parts = Vec::with_capacity(c.args.len());
        for &arg in c.args {
            parts.push(crate::inspect(a, arg, 0, true));
        }
        Ok(a.string(&parts.join(" ")))
    });
    let _ = a.define_host_method(m, "format", 0, format_fn);
    m
}

// ---------------------------------------------------------------------------
// buffer (UTF-8 / hex / base64 helpers)
// ---------------------------------------------------------------------------

fn build_buffer(a: &mut Agent) -> ObjRef {
    let m = a.new_plain_object();
    let buf = a.new_plain_object();

    let from_fn: HostFn = Rc::new(|a, c| {
        let s = crate::to_str(a, c.arg(0))?;
        let enc = if c.args.len() >= 2 && !c.arg(1).is_undefined() {
            crate::to_str(a, c.arg(1))?.to_ascii_lowercase()
        } else {
            "utf8".into()
        };
        let bytes = match enc.as_str() {
            "hex" => decode_hex(&s),
            "base64" => decode_base64(&s),
            _ => s.into_bytes(),
        };
        let obj = a.new_plain_object();
        let data_v = a.string(&encode_hex(&bytes));
        let _ = crate::set_prop(a, Value::Object(obj), "__hex", data_v);
        let _ = crate::set_prop(a, Value::Object(obj), "length", Value::Number(bytes.len() as f64));
        let to_string_fn: HostFn = Rc::new(|a, c| {
            let hex_v = crate::get_prop(a, c.this, "__hex")?;
            let hex_s = crate::to_str(a, hex_v)?;
            let bytes = decode_hex(&hex_s);
            let enc = if !c.arg(0).is_undefined() {
                crate::to_str(a, c.arg(0))?.to_ascii_lowercase()
            } else {
                "utf8".into()
            };
            let out = match enc.as_str() {
                "hex" => encode_hex(&bytes),
                "base64" => encode_base64(&bytes),
                _ => String::from_utf8_lossy(&bytes).into_owned(),
            };
            Ok(a.string(&out))
        });
        let _ = a.define_host_method(obj, "toString", 1, to_string_fn);
        Ok(Value::Object(obj))
    });
    let _ = a.define_host_method(buf, "from", 2, from_fn);

    let k = a.key("Buffer");
    let _ = a.create_data_property_or_throw(m, k, Value::Object(buf));
    m
}

// ---------------------------------------------------------------------------
// fs & fs/promises (confined to data_root)
// ---------------------------------------------------------------------------

fn safe_path(root: &Path, req: &str) -> Result<PathBuf, &'static str> {
    let mut out = root.to_path_buf();
    for comp in Path::new(req).components() {
        match comp {
            Component::Normal(seg) => out.push(seg),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err("path escapes site data folder");
            }
        }
    }
    Ok(out)
}

fn build_fs(a: &mut Agent, root: PathBuf) -> ObjRef {
    let m = a.new_plain_object();

    let r = root.clone();
    let read_sync: HostFn = Rc::new(move |a, c| {
        let req = crate::to_str(a, c.arg(0))?;
        let p = safe_path(&r, &req).map_err(|msg| a.type_error(msg))?;
        let text = std::fs::read_to_string(&p)
            .map_err(|e| a.new_error(a.intrinsics.error_prototype, &e.to_string()))?;
        Ok(a.string(&text))
    });
    let _ = a.define_host_method(m, "readFileSync", 2, read_sync);

    let r = root.clone();
    let write_sync: HostFn = Rc::new(move |a, c| {
        let req = crate::to_str(a, c.arg(0))?;
        let data = crate::to_str(a, c.arg(1))?;
        let p = safe_path(&r, &req).map_err(|msg| a.type_error(msg))?;
        if let Some(parent) = p.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        std::fs::write(&p, data.as_bytes())
            .map_err(|e| a.new_error(a.intrinsics.error_prototype, &e.to_string()))?;
        Ok(Value::Undefined)
    });
    let _ = a.define_host_method(m, "writeFileSync", 2, write_sync);

    let r = root;
    let exists_sync: HostFn = Rc::new(move |a, c| {
        let req = crate::to_str(a, c.arg(0))?;
        let ok = safe_path(&r, &req).map(|p| p.exists()).unwrap_or(false);
        Ok(Value::Bool(ok))
    });
    let _ = a.define_host_method(m, "existsSync", 1, exists_sync);

    m
}

fn build_fs_promises(a: &mut Agent, root: PathBuf) -> ObjRef {
    let m = a.new_plain_object();
    let r = root.clone();
    let read_file: HostFn = Rc::new(move |a, c| {
        let req = crate::to_str(a, c.arg(0))?;
        let res = safe_path(&r, &req)
            .map_err(|e| e.to_string())
            .and_then(|p| std::fs::read_to_string(&p).map_err(|e| e.to_string()));
        match res {
            Ok(text) => {
                let s = a.string(&text);
                Ok(Value::Object(a.promise_resolved_with(s)?))
            }
            Err(msg) => {
                let err = a.new_error(a.intrinsics.error_prototype, &msg);
                Ok(Value::Object(a.promise_rejected_with(err)))
            }
        }
    });
    let _ = a.define_host_method(m, "readFile", 2, read_file);

    let r = root;
    let write_file: HostFn = Rc::new(move |a, c| {
        let req = crate::to_str(a, c.arg(0))?;
        let data = crate::to_str(a, c.arg(1))?;
        let res = safe_path(&r, &req)
            .map_err(|e| e.to_string())
            .and_then(|p| {
                if let Some(parent) = p.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                std::fs::write(&p, data.as_bytes()).map_err(|e| e.to_string())
            });
        match res {
            Ok(()) => Ok(Value::Object(a.promise_resolved_with(Value::Undefined)?)),
            Err(msg) => {
                let err = a.new_error(a.intrinsics.error_prototype, &msg);
                Ok(Value::Object(a.promise_rejected_with(err)))
            }
        }
    });
    let _ = a.define_host_method(m, "writeFile", 2, write_file);
    m
}

// ---------------------------------------------------------------------------
// crypto (basic helpers without external crates)
// ---------------------------------------------------------------------------

fn build_crypto(a: &mut Agent) -> ObjRef {
    let m = a.new_plain_object();
    let counter = Rc::new(RefCell::new(0u64));
    let random_uuid: HostFn = Rc::new(move |a, _c| {
        let mut ctr = counter.borrow_mut();
        *ctr += 1;
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let hi = (nanos as u64) ^ (*ctr).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let lo = ((nanos >> 64) as u64) ^ (*ctr).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        let uuid = format!(
            "{:08x}-{:04x}-4{:03x}-{:04x}-{:012x}",
            (hi >> 32) as u32,
            (hi >> 16) as u16,
            (hi & 0x0FFF) as u16,
            ((lo >> 48) as u16 & 0x3FFF) | 0x8000,
            lo & 0xFFFF_FFFF_FFFF
        );
        Ok(a.string(&uuid))
    });
    let _ = a.define_host_method(m, "randomUUID", 0, random_uuid);
    m
}

// ---------------------------------------------------------------------------
// process
// ---------------------------------------------------------------------------

fn build_process(a: &mut Agent, ev: EventLoop) -> ObjRef {
    let p = a.new_plain_object();
    let env_obj = a.new_plain_object();
    for (k, v) in std::env::vars() {
        let pk = a.key(&k);
        let pv = a.string(&v);
        let _ = a.create_data_property_or_throw(env_obj, pk, pv);
    }
    let _ = crate::set_prop(a, Value::Object(p), "env", Value::Object(env_obj));
    let plat = if cfg!(windows) { "win32" } else { "linux" };
    let pv = a.string(plat);
    let _ = crate::set_prop(a, Value::Object(p), "platform", pv);
    let ver = a.string("v20.0.0-phs");
    let _ = crate::set_prop(a, Value::Object(p), "version", ver);

    let cwd_fn: HostFn = Rc::new(|a, _c| {
        let s = std::env::current_dir()
            .map(|d| d.to_string_lossy().replace('\\', "/"))
            .unwrap_or_else(|_| ".".into());
        Ok(a.string(&s))
    });
    let _ = a.define_host_method(p, "cwd", 0, cwd_fn);

    let next_tick: HostFn = Rc::new(move |a, c| {
        let cb = c.arg(0);
        if !a.is_callable(cb) {
            return Err(a.type_error("process.nextTick expects a function"));
        }
        let args = if c.args.len() > 1 { c.args[1..].to_vec() } else { Vec::new() };
        ev.enqueue_microtask(Box::new(move |a| {
            let _ = a.call(cb, Value::Undefined, &args)?;
            Ok(())
        }));
        Ok(Value::Undefined)
    });
    let _ = a.define_host_method(p, "nextTick", 1, next_tick);
    p
}

// ---------------------------------------------------------------------------
// hex & base64
// ---------------------------------------------------------------------------

fn encode_hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn decode_hex(s: &str) -> Vec<u8> {
    let clean: Vec<u8> = s.bytes().filter(|b| b.is_ascii_hexdigit()).collect();
    let mut out = Vec::with_capacity(clean.len() / 2);
    for pair in clean.chunks_exact(2) {
        if let Ok(text) = std::str::from_utf8(pair) {
            if let Ok(v) = u8::from_str_radix(text, 16) {
                out.push(v);
            }
        }
    }
    out
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn encode_base64(bytes: &[u8]) -> String {
    let mut out = String::with_capacity((bytes.len() + 2) / 3 * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(B64[((n >> 18) & 63) as usize] as char);
        out.push(B64[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 { B64[((n >> 6) & 63) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { B64[(n & 63) as usize] as char } else { '=' });
    }
    out
}

fn decode_base64(s: &str) -> Vec<u8> {
    let mut table = [255u8; 256];
    for (i, &c) in B64.iter().enumerate() {
        table[c as usize] = i as u8;
    }
    let clean: Vec<u8> = s.bytes().filter(|&b| b == b'=' || table[b as usize] != 255).collect();
    let mut out = Vec::with_capacity(clean.len() / 4 * 3);
    for chunk in clean.chunks_exact(4) {
        let v0 = table[chunk[0] as usize] as u32;
        let v1 = table[chunk[1] as usize] as u32;
        let v2 = if chunk[2] == b'=' { 0 } else { table[chunk[2] as usize] as u32 };
        let v3 = if chunk[3] == b'=' { 0 } else { table[chunk[3] as usize] as u32 };
        let n = (v0 << 18) | (v1 << 12) | (v2 << 6) | v3;
        out.push(((n >> 16) & 0xFF) as u8);
        if chunk[2] != b'=' {
            out.push(((n >> 8) & 0xFF) as u8);
        }
        if chunk[3] != b'=' {
            out.push((n & 0xFF) as u8);
        }
    }
    out
}

/// Convenience helper for converting a HashMap<String, String> to a JS object.
pub fn object_from_map(a: &mut Agent, map: &HashMap<String, String>) -> ObjRef {
    let o = a.new_plain_object();
    for (k, v) in map {
        let pk = a.key(k);
        let pv = a.string(v);
        let _ = a.create_data_property_or_throw(o, pk, pv);
    }
    o
}
