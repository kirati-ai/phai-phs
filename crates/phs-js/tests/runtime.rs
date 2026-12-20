use std::rc::Rc;

use phs_js::{
    self, Agent, BinOp, Flow, HostCall, Js, JsResult, Value,
};

#[test]
fn console_log_and_inspect_match_node() {
    let mut js = Js::new();
    js.capture_console();
    let console = js.get_global("console").unwrap();
    let thai = js.agent.string("ไผ่");
    let arr = phs_js::new_array(
        &mut js.agent,
        vec![Value::Number(1.0), thai, Value::Bool(true)],
    )
    .unwrap();
    let obj = phs_js::new_obj(&mut js.agent);
    let _ = phs_js::set_prop(&mut js.agent, Value::Object(obj), "x", Value::Number(42.0)).unwrap();
    let hi = js.agent.string("hi");
    let _ = phs_js::call_method(
        &mut js.agent,
        console,
        "log",
        &[hi, Value::Number(3.5), arr, Value::Object(obj)],
    )
    .unwrap();
    assert_eq!(
        js.take_console(),
        "hi 3.5 [ 1, 'ไผ่', true ] { x: 42 }"
    );
}

#[test]
fn closure_captures_mutable_env_binding() {
    let mut js = Js::new();
    let root = js.new_module_env();
    phs_js::env_def(&mut js.agent, root, "count", Value::Number(0.0)).unwrap();

    let inc = phs_js::closure(
        &mut js.agent,
        "inc",
        0,
        Value::Object(root),
        false,
        Rc::new(|a: &mut Agent, c: &HostCall| -> JsResult<Value> {
            let env = phs_js::callee_env(a, c.callee);
            let cur = phs_js::env_get(a, env, "count")?;
            let next = phs_js::bin(a, BinOp::Add, cur, Value::Number(1.0))?;
            phs_js::env_set(a, env, "count", next)?;
            Ok(next)
        }),
    );

    let r1 = phs_js::call(&mut js.agent, inc, Value::Undefined, &[]).unwrap();
    let r2 = phs_js::call(&mut js.agent, inc, Value::Undefined, &[]).unwrap();
    let v = phs_js::env_get(&mut js.agent, root, "count").unwrap();
    assert_eq!(phs_js::to_num(&mut js.agent, r1).unwrap(), 1.0);
    assert_eq!(phs_js::to_num(&mut js.agent, r2).unwrap(), 2.0);
    assert_eq!(phs_js::to_num(&mut js.agent, v).unwrap(), 2.0);
}

#[test]
fn class_and_method_dispatch() {
    let mut js = Js::new();
    let root = js.new_module_env();
    let (ctor, proto) = phs_js::define_class(
        &mut js.agent,
        "Counter",
        1,
        Value::Undefined,
        Value::Object(root),
        Rc::new(|a: &mut Agent, c: &HostCall| -> JsResult<Value> {
            let _ = phs_js::set_prop(a, c.this, "n", c.arg(0))?;
            Ok(c.this)
        }),
    )
    .unwrap();
    phs_js::define_method(
        &mut js.agent,
        proto,
        "get",
        0,
        Value::Object(root),
        Rc::new(|a: &mut Agent, c: &HostCall| -> JsResult<Value> {
            phs_js::get_prop(a, c.this, "n")
        }),
    )
    .unwrap();
    let inst = phs_js::construct(&mut js.agent, Value::Object(ctor), &[Value::Number(7.0)]).unwrap();
    let got = phs_js::call_method(&mut js.agent, inst, "get", &[]).unwrap();
    assert_eq!(phs_js::to_num(&mut js.agent, got).unwrap(), 7.0);
}

#[test]
fn try_flow_roundtrip() {
    let mut js = Js::new();
    let out = phs_js::try_run(&mut js.agent, |a| {
        Err(phs_js::err_msg(a, "boom"))
    });
    assert!(out.is_err());
    let ok = phs_js::try_run(&mut js.agent, |_a| Ok(Flow::Return(Value::Number(9.0)))).unwrap();
    assert!(matches!(ok, Flow::Return(Value::Number(n)) if n == 9.0));
}
