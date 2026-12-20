use std::path::PathBuf;
use std::rc::Rc;

use phs_js::{self, Agent, HostCall, Js, JsResult, Value};

#[test]
fn module_registry_caches_and_supports_require() {
    let mut js = Js::new();
    let calls = Rc::new(std::cell::Cell::new(0u32));
    let c_clone = calls.clone();
    js.modules.register(
        "./math",
        Rc::new(move |a: &mut Agent, exports| {
            c_clone.set(c_clone.get() + 1);
            phs_js::env_def(a, exports, "pi", Value::Number(3.14))?;
            Ok(Value::Undefined)
        }),
    );
    let req = js.get_global("require").unwrap();
    let spec = js.agent.string("./math.ts");
    let m1 = phs_js::call(&mut js.agent, req, Value::Undefined, &[spec]).unwrap();
    let m2 = phs_js::call(&mut js.agent, req, Value::Undefined, &[spec]).unwrap();
    let pi1 = phs_js::get_prop(&mut js.agent, m1, "pi").unwrap();
    let pi2 = phs_js::get_prop(&mut js.agent, m2, "pi").unwrap();
    assert_eq!(phs_js::to_num(&mut js.agent, pi1).unwrap(), 3.14);
    assert_eq!(phs_js::to_num(&mut js.agent, pi2).unwrap(), 3.14);
    assert_eq!(calls.get(), 1);
}

#[test]
fn event_loop_runs_microtasks_before_timers() {
    let mut js = Js::new();
    js.capture_console();
    let root = js.new_module_env();
    let mut log_cb = |tag: &'static str| {
        phs_js::closure(
            &mut js.agent,
            tag,
            0,
            Value::Object(root),
            false,
            Rc::new(move |a: &mut Agent, _c: &HostCall| -> JsResult<Value> {
                let console = phs_js::get_prop(a, Value::Object(a.vm.realm.global_object), "console")?;
                let s = a.string(tag);
                let _ = phs_js::call_method(a, console, "log", &[s])?;
                Ok(Value::Undefined)
            }),
        )
    };
    let t_cb = log_cb("timer");
    let m_cb = log_cb("micro");
    let st = js.get_global("setTimeout").unwrap();
    let qm = js.get_global("queueMicrotask").unwrap();
    let _ = phs_js::call(&mut js.agent, st, Value::Undefined, &[t_cb, Value::Number(0.0)]).unwrap();
    let _ = phs_js::call(&mut js.agent, qm, Value::Undefined, &[m_cb]).unwrap();
    js.run_until_idle().unwrap();
    assert_eq!(js.take_console(), "micro\ntimer");
}

#[test]
fn node_builtins_path_buffer_events_and_fs_guard() {
    let tmp = PathBuf::from(std::env::temp_dir()).join("phs_js_test_fs_guard");
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();

    let mut js = Js::with_node(tmp.clone());
    let req = js.get_global("require").unwrap();

    // path
    let p_spec = js.agent.string("node:path");
    let path_mod = phs_js::call(&mut js.agent, req, Value::Undefined, &[p_spec]).unwrap();
    let a1 = js.agent.string("a/b");
    let a2 = js.agent.string("c.txt");
    let joined = phs_js::call_method(&mut js.agent, path_mod, "join", &[a1, a2]).unwrap();
    assert_eq!(phs_js::to_str(&mut js.agent, joined).unwrap(), "a/b/c.txt");

    // Buffer
    let buf_ctor = js.get_global("Buffer").unwrap();
    let hello = js.agent.string("hello");
    let b = phs_js::call_method(&mut js.agent, buf_ctor, "from", &[hello]).unwrap();
    let b64_arg = js.agent.string("base64");
    let b64 = phs_js::call_method(&mut js.agent, b, "toString", &[b64_arg]).unwrap();
    assert_eq!(phs_js::to_str(&mut js.agent, b64).unwrap(), "aGVsbG8=");

    // fs confines to data root
    let fs_spec = js.agent.string("fs");
    let fs_mod = phs_js::call(&mut js.agent, req, Value::Undefined, &[fs_spec]).unwrap();
    let escape = js.agent.string("../secret.txt");
    let escaped = phs_js::call_method(&mut js.agent, fs_mod, "readFileSync", &[escape]);
    assert!(escaped.is_err());

    let ok_name = js.agent.string("note.txt");
    let ok_data = js.agent.string("ไผ่");
    let _ = phs_js::call_method(&mut js.agent, fs_mod, "writeFileSync", &[ok_name, ok_data]).unwrap();
    let read_back = phs_js::call_method(&mut js.agent, fs_mod, "readFileSync", &[ok_name]).unwrap();
    assert_eq!(phs_js::to_str(&mut js.agent, read_back).unwrap(), "ไผ่");

    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn express_route_matching_and_json_response() {
    let mut js = Js::with_node(std::env::temp_dir());
    let req = js.get_global("require").unwrap();
    let exp_spec = js.agent.string("express");
    let express = phs_js::call(&mut js.agent, req, Value::Undefined, &[exp_spec]).unwrap();
    let app = phs_js::call(&mut js.agent, express, Value::Undefined, &[]).unwrap();

    let root = js.new_module_env();
    let handler = phs_js::closure(
        &mut js.agent,
        "getUser",
        2,
        Value::Object(root),
        false,
        Rc::new(|a: &mut Agent, c: &HostCall| -> JsResult<Value> {
            let params = phs_js::get_prop(a, c.arg(0), "params")?;
            let id = phs_js::get_prop(a, params, "id")?;
            let body = phs_js::new_obj(a);
            let _ = phs_js::set_prop(a, Value::Object(body), "id", id)?;
            let _ = phs_js::call_method(a, c.arg(1), "json", &[Value::Object(body)])?;
            Ok(Value::Undefined)
        }),
    );

    let pat = js.agent.string("/users/:id");
    let _ = phs_js::call_method(&mut js.agent, app, "get", &[pat, handler]).unwrap();

    let m = js.agent.string("GET");
    let u = js.agent.string("/users/42");
    let resp = phs_js::call_method(&mut js.agent, app, "handle", &[m, u]).unwrap();
    let status = phs_js::get_prop(&mut js.agent, resp, "status").unwrap();
    let body = phs_js::get_prop(&mut js.agent, resp, "body").unwrap();
    assert_eq!(phs_js::to_num(&mut js.agent, status).unwrap(), 200.0);
    assert_eq!(phs_js::to_str(&mut js.agent, body).unwrap(), "{\"id\":\"42\"}");
}

#[test]
fn node_http_server_dispatches_request_and_response() {
    let mut js = Js::with_node(std::env::temp_dir());
    let req = js.get_global("require").unwrap();
    let spec = js.agent.string("node:http");
    let http = phs_js::call(&mut js.agent, req, Value::Undefined, &[spec]).unwrap();

    let root = js.new_module_env();
    let handler = phs_js::closure(
        &mut js.agent,
        "handler",
        2,
        Value::Object(root),
        false,
        Rc::new(|a: &mut Agent, c: &HostCall| -> JsResult<Value> {
            let url = phs_js::get_prop(a, c.arg(0), "url")?;
            let url_s = phs_js::to_str(a, url)?;
            let res = c.arg(1);
            let ct = a.string("content-type");
            let tv = a.string("text/plain; charset=utf-8");
            let _ = phs_js::call_method(a, res, "setHeader", &[ct, tv])?;
            let body = a.string(&format!("ok:{url_s}"));
            let _ = phs_js::call_method(a, res, "end", &[body])?;
            Ok(Value::Undefined)
        }),
    );

    let server = phs_js::call_method(&mut js.agent, http, "createServer", &[handler]).unwrap();
    let m = js.agent.string("GET");
    let u = js.agent.string("/hello");
    let resp = phs_js::call_method(&mut js.agent, server, "dispatch", &[m, u]).unwrap();
    let code = phs_js::get_prop(&mut js.agent, resp, "statusCode").unwrap();
    let body = phs_js::get_prop(&mut js.agent, resp, "body").unwrap();
    assert_eq!(phs_js::to_num(&mut js.agent, code).unwrap(), 200.0);
    assert_eq!(phs_js::to_str(&mut js.agent, body).unwrap(), "ok:/hello");
}

#[test]
fn promise_await_unwraps_fulfilled_and_surfaces_rejected() {
    let mut js = Js::new();
    let ok = phs_js::event_loop::promise_resolve(&mut js.agent, Value::Number(99.0)).unwrap();
    let got = phs_js::event_loop::promise_await(&mut js.agent, Value::Object(ok)).unwrap();
    assert_eq!(phs_js::to_num(&mut js.agent, got).unwrap(), 99.0);

    let boom = js.agent.string("boom");
    let bad = phs_js::event_loop::promise_reject(&mut js.agent, boom);
    let err = phs_js::event_loop::promise_await(&mut js.agent, Value::Object(bad));
    assert!(err.is_err());
}
