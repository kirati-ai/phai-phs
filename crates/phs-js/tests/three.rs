use phs_js::{self, Js, Value};

#[test]
fn three_bridge_renders_green_box_via_phai_3d() {
    let mut js = Js::with_node(std::env::temp_dir());
    let req = js.get_global("require").unwrap();
    let spec = js.agent.string("three");
    let three = phs_js::call(&mut js.agent, req, Value::Undefined, &[spec]).unwrap();

    let scene_c = phs_js::get_prop(&mut js.agent, three, "Scene").unwrap();
    let cam_c = phs_js::get_prop(&mut js.agent, three, "PerspectiveCamera").unwrap();
    let box_c = phs_js::get_prop(&mut js.agent, three, "BoxGeometry").unwrap();
    let mat_c = phs_js::get_prop(&mut js.agent, three, "MeshBasicMaterial").unwrap();
    let mesh_c = phs_js::get_prop(&mut js.agent, three, "Mesh").unwrap();
    let ren_c = phs_js::get_prop(&mut js.agent, three, "WebGLRenderer").unwrap();

    let scene = phs_js::construct(&mut js.agent, scene_c, &[]).unwrap();
    let cam = phs_js::construct(
        &mut js.agent,
        cam_c,
        &[Value::Number(60.0), Value::Number(1.0), Value::Number(0.1), Value::Number(50.0)],
    )
    .unwrap();
    let pos = phs_js::get_prop(&mut js.agent, cam, "position").unwrap();
    let _ = phs_js::call_method(
        &mut js.agent,
        pos,
        "set",
        &[Value::Number(0.0), Value::Number(0.0), Value::Number(4.0)],
    )
    .unwrap();

    let geo = phs_js::construct(
        &mut js.agent,
        box_c,
        &[Value::Number(2.0), Value::Number(2.0), Value::Number(2.0)],
    )
    .unwrap();
    let opts = phs_js::new_obj(&mut js.agent);
    let _ = phs_js::set_prop(&mut js.agent, Value::Object(opts), "color", Value::Number(0x00FF00 as f64)).unwrap();
    let mat = phs_js::construct(&mut js.agent, mat_c, &[Value::Object(opts)]).unwrap();
    let mesh = phs_js::construct(&mut js.agent, mesh_c, &[geo, mat]).unwrap();
    let _ = phs_js::call_method(&mut js.agent, scene, "add", &[mesh]).unwrap();

    let renderer = phs_js::construct(&mut js.agent, ren_c, &[]).unwrap();
    let _ = phs_js::call_method(
        &mut js.agent,
        renderer,
        "setSize",
        &[Value::Number(64.0), Value::Number(64.0)],
    )
    .unwrap();
    let _ = phs_js::call_method(&mut js.agent, renderer, "render", &[scene, cam]).unwrap();

    let px = phs_js::call_method(
        &mut js.agent,
        renderer,
        "getPixel",
        &[Value::Number(32.0), Value::Number(32.0)],
    )
    .unwrap();
    let rv = phs_js::get_idx(&mut js.agent, px, Value::Number(0.0)).unwrap();
    let r = phs_js::to_num(&mut js.agent, rv).unwrap();
    let gv = phs_js::get_idx(&mut js.agent, px, Value::Number(1.0)).unwrap();
    let g = phs_js::to_num(&mut js.agent, gv).unwrap();
    let bv = phs_js::get_idx(&mut js.agent, px, Value::Number(2.0)).unwrap();
    let b = phs_js::to_num(&mut js.agent, bv).unwrap();
    assert_eq!((r as u8, g as u8, b as u8), (0, 255, 0));

    let len = phs_js::call_method(&mut js.agent, renderer, "pixelsLength", &[]).unwrap();
    assert_eq!(phs_js::to_num(&mut js.agent, len).unwrap() as usize, 64 * 64 * 4);
}
