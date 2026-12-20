//! Replacement shims for common npm packages used by converted servers (convert-blueprint 10.5,
//! PHS-ท5 and PHS-ท6): `express` (router + middleware + `req`/`res`), `cors`, `uuid`, `dotenv`,
//! and minimal `fastify` routing.

pub mod three;

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use crate::modules::ModuleRegistry;
use crate::{Agent, HostFn, JsResult, ObjRef, Value};

/// Registers all built-in npm replacement modules onto `reg`.
pub fn install_all(a: &mut Agent, reg: &ModuleRegistry) {
    let express_mod = build_express(a);
    reg.register_object("express", express_mod);

    let uuid_mod = build_uuid(a);
    reg.register_object("uuid", uuid_mod);

    let dotenv_mod = build_dotenv(a);
    reg.register_object("dotenv", dotenv_mod);

    let cors_mod = build_cors(a);
    reg.register_object("cors", cors_mod);

    let fastify_mod = build_fastify(a);
    reg.register_object("fastify", fastify_mod);

    let three_mod = three::build_three(a);
    reg.register_object("three", three_mod);
}

// ---------------------------------------------------------------------------
// express (app.get/post/put/patch/delete/use + in-process dispatch for tests)
// ---------------------------------------------------------------------------

#[derive(Clone)]
struct Route {
    method: String,
    pattern: String,
    handler: Value,
}

#[derive(Default)]
pub struct ExpressState {
    routes: Vec<Route>,
    middlewares: Vec<Value>,
}

/// Matches a route pattern like `"/users/:id"` against a request path like `"/users/42"`.
pub fn match_route(pattern: &str, path: &str) -> Option<HashMap<String, String>> {
    let p_segs: Vec<&str> = pattern.trim_matches('/').split('/').collect();
    let r_segs: Vec<&str> = path.trim_matches('/').split('/').collect();
    if p_segs.len() != r_segs.len() {
        return None;
    }
    let mut params = HashMap::new();
    for (p, r) in p_segs.iter().zip(r_segs.iter()) {
        if let Some(name) = p.strip_prefix(':') {
            params.insert(name.to_string(), (*r).to_string());
        } else if p != r {
            return None;
        }
    }
    Some(params)
}

/// Dispatches an HTTP-like request directly through an `ExpressState` (for PHS-ท5 tests & bridge).
pub fn dispatch_express(
    a: &mut Agent,
    state: &ExpressState,
    method: &str,
    path: &str,
    body: Option<&str>,
) -> JsResult<(u16, String, HashMap<String, String>)> {
    let req = a.new_plain_object();
    let res = a.new_plain_object();
    let status = Rc::new(RefCell::new(200u16));
    let out_body = Rc::new(RefCell::new(String::new()));
    let headers = Rc::new(RefCell::new(HashMap::<String, String>::new()));

    let mv = a.string(method);
    let _ = crate::set_prop(a, Value::Object(req), "method", mv);
    let pv = a.string(path);
    let _ = crate::set_prop(a, Value::Object(req), "path", pv);
    if let Some(b) = body {
        let bv = a.string(b);
        let _ = crate::set_prop(a, Value::Object(req), "body", bv);
    }

    let st = status.clone();
    let status_fn: HostFn = Rc::new(move |a, c| {
        let code = crate::to_num(a, c.arg(0))? as u16;
        *st.borrow_mut() = code;
        Ok(c.this)
    });
    let _ = a.define_host_method(res, "status", 1, status_fn);

    let ob = out_body.clone();
    let hd = headers.clone();
    let send_fn: HostFn = Rc::new(move |a, c| {
        let text = crate::to_str(a, c.arg(0))?;
        *ob.borrow_mut() = text;
        hd.borrow_mut()
            .entry("content-type".into())
            .or_insert_with(|| "text/html; charset=utf-8".into());
        Ok(c.this)
    });
    let _ = a.define_host_method(res, "send", 1, send_fn);

    let ob = out_body.clone();
    let hd = headers.clone();
    let json_fn: HostFn = Rc::new(move |a, c| {
        let v = c.arg(0);
        let js = a.json_stringify(v, Value::Undefined, Value::Undefined)?;
        let text = match js {
            Value::String(s) => a.heap.to_rust_string(s),
            _ => "null".into(),
        };
        *ob.borrow_mut() = text;
        hd.borrow_mut()
            .insert("content-type".into(), "application/json; charset=utf-8".into());
        Ok(c.this)
    });
    let _ = a.define_host_method(res, "json", 1, json_fn);

    let hd = headers.clone();
    let set_fn: HostFn = Rc::new(move |a, c| {
        let k = crate::to_str(a, c.arg(0))?.to_ascii_lowercase();
        let v = crate::to_str(a, c.arg(1))?;
        hd.borrow_mut().insert(k, v);
        Ok(c.this)
    });
    let _ = a.define_host_method(res, "set", 2, set_fn);

    let st = status.clone();
    let hd = headers.clone();
    let redir_fn: HostFn = Rc::new(move |a, c| {
        let loc = crate::to_str(a, c.arg(0))?;
        *st.borrow_mut() = 302;
        hd.borrow_mut().insert("location".into(), loc);
        Ok(c.this)
    });
    let _ = a.define_host_method(res, "redirect", 1, redir_fn);

    for mw in &state.middlewares {
        let called_next = Rc::new(RefCell::new(false));
        let cn = called_next.clone();
        let next_fn = a.new_host_function(
            "next",
            0,
            false,
            Rc::new(move |_a, _c| {
                *cn.borrow_mut() = true;
                Ok(Value::Undefined)
            }),
        );
        let _ = a.call(*mw, Value::Undefined, &[Value::Object(req), Value::Object(res), Value::Object(next_fn)])?;
        if !*called_next.borrow() {
            let code = *status.borrow();
            let text = out_body.borrow().clone();
            let h = headers.borrow().clone();
            return Ok((code, text, h));
        }
    }

    for r in &state.routes {
        if r.method != method && r.method != "ALL" {
            continue;
        }
        if let Some(params) = match_route(&r.pattern, path) {
            let params_obj = crate::node::object_from_map(a, &params);
            let _ = crate::set_prop(a, Value::Object(req), "params", Value::Object(params_obj));
            let _ = a.call(r.handler, Value::Undefined, &[Value::Object(req), Value::Object(res)])?;
            let code = *status.borrow();
            let text = out_body.borrow().clone();
            let h = headers.borrow().clone();
            return Ok((code, text, h));
        }
    }

    Ok((404, format!("Cannot {method} {path}"), HashMap::new()))
}

fn build_express(a: &mut Agent) -> ObjRef {
    let factory: HostFn = Rc::new(|a, _c| {
        let app = a.new_plain_object();
        let state = Rc::new(RefCell::new(ExpressState::default()));

        for (js_name, http_method) in [
            ("get", "GET"),
            ("post", "POST"),
            ("put", "PUT"),
            ("patch", "PATCH"),
            ("delete", "DELETE"),
            ("all", "ALL"),
        ] {
            let st = state.clone();
            let hm = http_method.to_string();
            let f: HostFn = Rc::new(move |a, c| {
                let pattern = crate::to_str(a, c.arg(0))?;
                let handler = c.arg(1);
                st.borrow_mut().routes.push(Route {
                    method: hm.clone(),
                    pattern,
                    handler,
                });
                Ok(c.this)
            });
            let _ = a.define_host_method(app, js_name, 2, f);
        }

        let st = state.clone();
        let use_fn: HostFn = Rc::new(move |_a, c| {
            if let Some(&h) = c.args.last() {
                st.borrow_mut().middlewares.push(h);
            }
            Ok(c.this)
        });
        let _ = a.define_host_method(app, "use", 1, use_fn);

        let st = state;
        let handle_fn: HostFn = Rc::new(move |a, c| {
            let method = crate::to_str(a, c.arg(0))?;
            let path = crate::to_str(a, c.arg(1))?;
            let (code, body, _) = dispatch_express(a, &st.borrow(), &method, &path, None)?;
            let out = a.new_plain_object();
            let _ = crate::set_prop(a, Value::Object(out), "status", Value::Number(code as f64));
            let bv = a.string(&body);
            let _ = crate::set_prop(a, Value::Object(out), "body", bv);
            Ok(Value::Object(out))
        });
        let _ = a.define_host_method(app, "handle", 2, handle_fn);

        let listen_fn: HostFn = Rc::new(|a, c| {
            if let Some(cb) = c.args.iter().find(|v| a.is_callable(**v)) {
                let _ = a.call(*cb, Value::Undefined, &[])?;
            }
            Ok(c.this)
        });
        let _ = a.define_host_method(app, "listen", 2, listen_fn);

        Ok(Value::Object(app))
    });
    let f = a.new_host_function("express", 0, false, factory);
    let noop: HostFn = Rc::new(|a, _c| {
        let mw = a.new_host_function(
            "middleware",
            3,
            false,
            Rc::new(|a, c| {
                let next = c.arg(2);
                if a.is_callable(next) {
                    let _ = a.call(next, Value::Undefined, &[])?;
                }
                Ok(Value::Undefined)
            }),
        );
        Ok(Value::Object(mw))
    });
    let _ = a.define_host_method(f, "json", 0, noop.clone());
    let _ = a.define_host_method(f, "urlencoded", 1, noop.clone());
    let _ = a.define_host_method(f, "static", 1, noop);
    f
}

fn build_uuid(a: &mut Agent) -> ObjRef {
    let m = a.new_plain_object();
    let v4: HostFn = Rc::new(|a, _c| {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let hi = nanos as u64;
        let lo = (nanos >> 64) as u64 ^ 0xA5A5_5A5A_1234_5678;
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
    let _ = a.define_host_method(m, "v4", 0, v4);
    m
}

fn build_dotenv(a: &mut Agent) -> ObjRef {
    let m = a.new_plain_object();
    let cfg: HostFn = Rc::new(|a, _c| {
        let out = a.new_plain_object();
        let ok = a.new_plain_object();
        let _ = crate::set_prop(a, Value::Object(out), "parsed", Value::Object(ok));
        Ok(Value::Object(out))
    });
    let _ = a.define_host_method(m, "config", 0, cfg);
    m
}

fn build_cors(a: &mut Agent) -> ObjRef {
    let f: HostFn = Rc::new(|a, _c| {
        let mw = a.new_host_function(
            "corsMiddleware",
            3,
            false,
            Rc::new(|a, c| {
                let res = c.arg(1);
                let hk = a.string("access-control-allow-origin");
                let hv = a.string("*");
                let _ = crate::call_method(a, res, "set", &[hk, hv]);
                let next = c.arg(2);
                if a.is_callable(next) {
                    let _ = a.call(next, Value::Undefined, &[])?;
                }
                Ok(Value::Undefined)
            }),
        );
        Ok(Value::Object(mw))
    });
    a.new_host_function("cors", 0, false, f)
}

fn build_fastify(a: &mut Agent) -> ObjRef {
    let factory: HostFn = Rc::new(|a, _c| {
        let app = a.new_plain_object();
        let state = Rc::new(RefCell::new(ExpressState::default()));
        for (js_name, http_method) in [
            ("get", "GET"),
            ("post", "POST"),
            ("put", "PUT"),
            ("patch", "PATCH"),
            ("delete", "DELETE"),
        ] {
            let st = state.clone();
            let hm = http_method.to_string();
            let f: HostFn = Rc::new(move |a, c| {
                let pattern = crate::to_str(a, c.arg(0))?;
                let handler = c.arg(1);
                st.borrow_mut().routes.push(Route {
                    method: hm.clone(),
                    pattern,
                    handler,
                });
                Ok(c.this)
            });
            let _ = a.define_host_method(app, js_name, 2, f);
        }
        let st = state;
        let inject_fn: HostFn = Rc::new(move |a, c| {
            let opts = c.arg(0);
            let method = crate::get_prop(a, opts, "method")
                .and_then(|v| crate::to_str(a, v))
                .unwrap_or_else(|_| "GET".into());
            let url = crate::get_prop(a, opts, "url")
                .and_then(|v| crate::to_str(a, v))
                .unwrap_or_else(|_| "/".into());
            let (code, body, _) = dispatch_express(a, &st.borrow(), &method, &url, None)?;
            let out = a.new_plain_object();
            let _ = crate::set_prop(a, Value::Object(out), "statusCode", Value::Number(code as f64));
            let bv = a.string(&body);
            let _ = crate::set_prop(a, Value::Object(out), "body", bv);
            Ok(Value::Object(out))
        });
        let _ = a.define_host_method(app, "inject", 1, inject_fn);
        Ok(Value::Object(app))
    });
    a.new_host_function("fastify", 0, false, factory)
}
