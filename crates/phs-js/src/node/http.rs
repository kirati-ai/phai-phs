//! `node:http` server module for converted servers (convert-blueprint 10.4, PHS-ท4).
//!
//! Provides `http.createServer((req, res) => ...)` with `req.method`/`url`/`headers`,
//! `res.statusCode`/`setHeader`/`writeHead`/`write`/`end`, `server.listen`, and in-process
//! `server.dispatch(method, url)` for tests and PHS bridge integration.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use crate::{Agent, HostFn, JsResult, ObjRef, Value};

/// Builds the `node:http` module object.
pub fn build_http(a: &mut Agent) -> ObjRef {
    let m = a.new_plain_object();

    let create_server: HostFn = Rc::new(|a, c| {
        let handler = c.arg(0);
        let server = a.new_plain_object();
        let h_cell = Rc::new(RefCell::new(handler));

        let hc = h_cell.clone();
        let dispatch_fn: HostFn = Rc::new(move |a, c| {
            let method = crate::to_str(a, c.arg(0))?;
            let url = crate::to_str(a, c.arg(1))?;
            let (code, body, headers) = dispatch_http(a, *hc.borrow(), &method, &url)?;
            let out = a.new_plain_object();
            let _ = crate::set_prop(a, Value::Object(out), "statusCode", Value::Number(code as f64));
            let bv = a.string(&body);
            let _ = crate::set_prop(a, Value::Object(out), "body", bv);
            let ho = crate::node::object_from_map(a, &headers);
            let _ = crate::set_prop(a, Value::Object(out), "headers", Value::Object(ho));
            Ok(Value::Object(out))
        });
        let _ = a.define_host_method(server, "dispatch", 2, dispatch_fn);

        let listen_fn: HostFn = Rc::new(|a, c| {
            if let Some(cb) = c.args.iter().find(|v| a.is_callable(**v)) {
                let _ = a.call(*cb, Value::Undefined, &[])?;
            }
            Ok(c.this)
        });
        let _ = a.define_host_method(server, "listen", 2, listen_fn);

        let close_fn: HostFn = Rc::new(|a, c| {
            if let Some(cb) = c.args.iter().find(|v| a.is_callable(**v)) {
                let _ = a.call(*cb, Value::Undefined, &[])?;
            }
            Ok(c.this)
        });
        let _ = a.define_host_method(server, "close", 1, close_fn);

        Ok(Value::Object(server))
    });
    let _ = a.define_host_method(m, "createServer", 1, create_server);
    m
}

/// Dispatches one HTTP request through a `http.createServer` handler.
pub fn dispatch_http(
    a: &mut Agent,
    handler: Value,
    method: &str,
    url: &str,
) -> JsResult<(u16, String, HashMap<String, String>)> {
    let req = a.new_plain_object();
    let res = a.new_plain_object();
    let status = Rc::new(RefCell::new(200u16));
    let body = Rc::new(RefCell::new(String::new()));
    let headers = Rc::new(RefCell::new(HashMap::<String, String>::new()));

    let mv = a.string(method);
    let _ = crate::set_prop(a, Value::Object(req), "method", mv);
    let uv = a.string(url);
    let _ = crate::set_prop(a, Value::Object(req), "url", uv);
    let req_h = a.new_plain_object();
    let _ = crate::set_prop(a, Value::Object(req), "headers", Value::Object(req_h));
    let _ = crate::set_prop(a, Value::Object(res), "statusCode", Value::Number(200.0));

    let hd = headers.clone();
    let set_header: HostFn = Rc::new(move |a, c| {
        let k = crate::to_str(a, c.arg(0))?.to_ascii_lowercase();
        let v = crate::to_str(a, c.arg(1))?;
        hd.borrow_mut().insert(k, v);
        Ok(c.this)
    });
    let _ = a.define_host_method(res, "setHeader", 2, set_header);

    let st = status.clone();
    let hd = headers.clone();
    let write_head: HostFn = Rc::new(move |a, c| {
        let code = crate::to_num(a, c.arg(0))? as u16;
        *st.borrow_mut() = code;
        let _ = crate::set_prop(a, c.this, "statusCode", Value::Number(code as f64));
        if let Some(ho) = c.arg(1).as_object() {
            let keys = a.own_property_keys(ho)?;
            for k in keys {
                let kn = a.heap.key_text(k).to_ascii_lowercase();
                let v = a.get_prop(ho, k)?;
                let vs = crate::to_str(a, v)?;
                hd.borrow_mut().insert(kn, vs);
            }
        }
        Ok(c.this)
    });
    let _ = a.define_host_method(res, "writeHead", 2, write_head);

    let bd = body.clone();
    let write_fn: HostFn = Rc::new(move |a, c| {
        if !c.arg(0).is_undefined() {
            let chunk = crate::to_str(a, c.arg(0))?;
            bd.borrow_mut().push_str(&chunk);
        }
        Ok(Value::Bool(true))
    });
    let _ = a.define_host_method(res, "write", 1, write_fn);

    let bd = body.clone();
    let st = status.clone();
    let end_fn: HostFn = Rc::new(move |a, c| {
        if let Ok(sc) = crate::get_prop(a, c.this, "statusCode") {
            if let Ok(n) = crate::to_num(a, sc) {
                *st.borrow_mut() = n as u16;
            }
        }
        if !c.arg(0).is_undefined() {
            let chunk = crate::to_str(a, c.arg(0))?;
            bd.borrow_mut().push_str(&chunk);
        }
        Ok(c.this)
    });
    let _ = a.define_host_method(res, "end", 1, end_fn);

    if a.is_callable(handler) {
        let _ = a.call(handler, Value::Undefined, &[Value::Object(req), Value::Object(res)])?;
    }
    let code = *status.borrow();
    let text = body.borrow().clone();
    let h = headers.borrow().clone();
    Ok((code, text, h))
}
