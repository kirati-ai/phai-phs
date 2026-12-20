//! Three.js compatibility bridge backed by Phai Studio's `phai-3d` (docs/3d-blueprint.md,
//! phase 3D-4).
//!
//! Maps the core Three.js API (`Scene`, `Group`, `Mesh`, `BoxGeometry`, `PlaneGeometry`,
//! `SphereGeometry`, `CylinderGeometry`, `MeshBasicMaterial`, `MeshStandardMaterial`,
//! `AmbientLight`, `DirectionalLight`, `PerspectiveCamera`, `WebGLRenderer`) onto `phai-3d`.

use std::cell::RefCell;
use std::rc::Rc;

use phai_3d::{
    box_geo, cylinder, plane, render, sphere, BufferGeometry, Camera, Color, Framebuffer, Light,
    Material, Mesh, Node, Quat, Scene, Vec3,
};

use crate::{Agent, HostFn, ObjRef, Value};

/// Builds the `three` module object exposing core Three.js constructors backed by `phai-3d`.
pub fn build_three(a: &mut Agent) -> ObjRef {
    let m = a.new_plain_object();
    let root = crate::env_new(a, Value::Undefined);

    // Scene
    let (scene_ctor, _) = crate::define_class(
        a,
        "Scene",
        0,
        Value::Undefined,
        Value::Object(root),
        Rc::new(|a, c| {
            let children = crate::new_array(a, Vec::new())?;
            let k_s = a.string("Scene");
            let _ = crate::set_prop(a, c.this, "__kind", k_s);
            let _ = crate::set_prop(a, c.this, "children", children);
            let _ = crate::set_prop(a, c.this, "background", Value::Number(0x000000 as f64));
            let add_fn: HostFn = Rc::new(|a, c| {
                let kids = crate::get_prop(a, c.this, "children")?;
                for &item in c.args {
                    crate::array_push(a, kids, item)?;
                }
                Ok(c.this)
            });
            if let Some(o) = c.this.as_object() {
                let _ = a.define_host_method(o, "add", 1, add_fn);
            }
            Ok(c.this)
        }),
    )
    .expect("Scene class");
    let _ = crate::set_prop(a, Value::Object(m), "Scene", Value::Object(scene_ctor));

    // Group
    let (group_ctor, _) = crate::define_class(
        a,
        "Group",
        0,
        Value::Undefined,
        Value::Object(root),
        Rc::new(|a, c| {
            init_object3d(a, c.this, "Group")?;
            let children = crate::new_array(a, Vec::new())?;
            let _ = crate::set_prop(a, c.this, "children", children);
            let add_fn: HostFn = Rc::new(|a, c| {
                let kids = crate::get_prop(a, c.this, "children")?;
                for &item in c.args {
                    crate::array_push(a, kids, item)?;
                }
                Ok(c.this)
            });
            if let Some(o) = c.this.as_object() {
                let _ = a.define_host_method(o, "add", 1, add_fn);
            }
            Ok(c.this)
        }),
    )
    .expect("Group class");
    let _ = crate::set_prop(a, Value::Object(m), "Group", Value::Object(group_ctor));

    // PerspectiveCamera(fov, aspect, near, far)
    let (cam_ctor, _) = crate::define_class(
        a,
        "PerspectiveCamera",
        4,
        Value::Undefined,
        Value::Object(root),
        Rc::new(|a, c| {
            init_object3d(a, c.this, "PerspectiveCamera")?;
            let fov = num_or(a, c.arg(0), 50.0);
            let near = num_or(a, c.arg(2), 0.1);
            let far = num_or(a, c.arg(3), 1000.0);
            let _ = crate::set_prop(a, c.this, "fov", Value::Number(fov));
            let _ = crate::set_prop(a, c.this, "near", Value::Number(near));
            let _ = crate::set_prop(a, c.this, "far", Value::Number(far));
            let look_fn: HostFn = Rc::new(|a, c| {
                let tx = num_or(a, c.arg(0), 0.0);
                let ty = num_or(a, c.arg(1), 0.0);
                let tz = num_or(a, c.arg(2), 0.0);
                let t = make_vec3_obj(a, tx, ty, tz)?;
                let _ = crate::set_prop(a, c.this, "__target", Value::Object(t));
                Ok(c.this)
            });
            if let Some(o) = c.this.as_object() {
                let _ = a.define_host_method(o, "lookAt", 3, look_fn);
            }
            Ok(c.this)
        }),
    )
    .expect("PerspectiveCamera class");
    let _ = crate::set_prop(a, Value::Object(m), "PerspectiveCamera", Value::Object(cam_ctor));

    // Geometries
    define_geom(a, m, root, "BoxGeometry", |a, c| {
        let w = num_or(a, c.arg(0), 1.0);
        let h = num_or(a, c.arg(1), 1.0);
        let d = num_or(a, c.arg(2), 1.0);
        let k_s = a.string("box");
        let _ = crate::set_prop(a, c.this, "__geo", k_s);
        let _ = crate::set_prop(a, c.this, "width", Value::Number(w));
        let _ = crate::set_prop(a, c.this, "height", Value::Number(h));
        let _ = crate::set_prop(a, c.this, "depth", Value::Number(d));
        Ok(c.this)
    });
    define_geom(a, m, root, "PlaneGeometry", |a, c| {
        let w = num_or(a, c.arg(0), 1.0);
        let h = num_or(a, c.arg(1), 1.0);
        let k_s = a.string("plane");
        let _ = crate::set_prop(a, c.this, "__geo", k_s);
        let _ = crate::set_prop(a, c.this, "width", Value::Number(w));
        let _ = crate::set_prop(a, c.this, "height", Value::Number(h));
        Ok(c.this)
    });
    define_geom(a, m, root, "SphereGeometry", |a, c| {
        let r = num_or(a, c.arg(0), 1.0);
        let k_s = a.string("sphere");
        let _ = crate::set_prop(a, c.this, "__geo", k_s);
        let _ = crate::set_prop(a, c.this, "radius", Value::Number(r));
        Ok(c.this)
    });
    define_geom(a, m, root, "CylinderGeometry", |a, c| {
        let r = num_or(a, c.arg(0), 1.0);
        let h = num_or(a, c.arg(2), 1.0);
        let k_s = a.string("cylinder");
        let _ = crate::set_prop(a, c.this, "__geo", k_s);
        let _ = crate::set_prop(a, c.this, "radius", Value::Number(r));
        let _ = crate::set_prop(a, c.this, "height", Value::Number(h));
        Ok(c.this)
    });

    // Materials
    define_mat(a, m, root, "MeshBasicMaterial", "basic");
    define_mat(a, m, root, "MeshStandardMaterial", "standard");

    // Lights
    define_light(a, m, root, "AmbientLight", "ambient");
    define_light(a, m, root, "DirectionalLight", "directional");

    // Mesh(geometry, material)
    let (mesh_ctor, _) = crate::define_class(
        a,
        "Mesh",
        2,
        Value::Undefined,
        Value::Object(root),
        Rc::new(|a, c| {
            init_object3d(a, c.this, "Mesh")?;
            let _ = crate::set_prop(a, c.this, "geometry", c.arg(0));
            let _ = crate::set_prop(a, c.this, "material", c.arg(1));
            Ok(c.this)
        }),
    )
    .expect("Mesh class");
    let _ = crate::set_prop(a, Value::Object(m), "Mesh", Value::Object(mesh_ctor));

    // WebGLRenderer
    let (ren_ctor, _) = crate::define_class(
        a,
        "WebGLRenderer",
        0,
        Value::Undefined,
        Value::Object(root),
        Rc::new(|a, c| {
            let fb = Rc::new(RefCell::new(Framebuffer::new(128, 128)));
            let fb_s = fb.clone();
            let set_size: HostFn = Rc::new(move |a, c| {
                let w = num_or(a, c.arg(0), 128.0).max(0.0) as u32;
                let h = num_or(a, c.arg(1), 128.0).max(0.0) as u32;
                fb_s.borrow_mut().resize(w, h);
                Ok(c.this)
            });
            let fb_r = fb.clone();
            let render_fn: HostFn = Rc::new(move |a, c| {
                let scene = extract_scene(a, c.arg(0));
                let cam = extract_camera(a, c.arg(1));
                render(&scene, &cam, &mut fb_r.borrow_mut());
                Ok(Value::Undefined)
            });
            let fb_p = fb.clone();
            let get_px: HostFn = Rc::new(move |a, c| {
                let x = num_or(a, c.arg(0), 0.0).max(0.0) as u32;
                let y = num_or(a, c.arg(1), 0.0).max(0.0) as u32;
                let px = fb_p.borrow().pixel(x, y);
                crate::new_array(
                    a,
                    vec![
                        Value::Number(px[0] as f64),
                        Value::Number(px[1] as f64),
                        Value::Number(px[2] as f64),
                        Value::Number(px[3] as f64),
                    ],
                )
            });
            let fb_l = fb;
            let px_len: HostFn = Rc::new(move |_a, _c| {
                Ok(Value::Number(fb_l.borrow().rgba.len() as f64))
            });
            if let Some(o) = c.this.as_object() {
                let _ = a.define_host_method(o, "setSize", 2, set_size);
                let _ = a.define_host_method(o, "render", 2, render_fn);
                let _ = a.define_host_method(o, "getPixel", 2, get_px);
                let _ = a.define_host_method(o, "pixelsLength", 0, px_len);
            }
            Ok(c.this)
        }),
    )
    .expect("WebGLRenderer class");
    let _ = crate::set_prop(a, Value::Object(m), "WebGLRenderer", Value::Object(ren_ctor));

    m
}

fn define_geom(
    a: &mut Agent,
    m: ObjRef,
    root: ObjRef,
    name: &str,
    init: fn(&mut Agent, &crate::HostCall) -> crate::JsResult<Value>,
) {
    let (ctor, _) = crate::define_class(a, name, 3, Value::Undefined, Value::Object(root), Rc::new(init))
        .expect("geometry class");
    let _ = crate::set_prop(a, Value::Object(m), name, Value::Object(ctor));
}

fn define_mat(a: &mut Agent, m: ObjRef, root: ObjRef, name: &str, kind: &'static str) {
    let (ctor, _) = crate::define_class(
        a,
        name,
        1,
        Value::Undefined,
        Value::Object(root),
        Rc::new(move |a, c| {
            let k_v = a.string(kind);
            let _ = crate::set_prop(a, c.this, "__mat", k_v);
            let color = if !c.arg(0).is_nullish() {
                crate::get_prop(a, c.arg(0), "color").unwrap_or(Value::Number(0xFFFFFF as f64))
            } else {
                Value::Number(0xFFFFFF as f64)
            };
            let _ = crate::set_prop(a, c.this, "color", color);
            Ok(c.this)
        }),
    )
    .expect("material class");
    let _ = crate::set_prop(a, Value::Object(m), name, Value::Object(ctor));
}

fn define_light(a: &mut Agent, m: ObjRef, root: ObjRef, name: &'static str, kind: &'static str) {
    let (ctor, _) = crate::define_class(
        a,
        name,
        2,
        Value::Undefined,
        Value::Object(root),
        Rc::new(move |a, c| {
            init_object3d(a, c.this, name)?;
            let k_v = a.string(kind);
            let _ = crate::set_prop(a, c.this, "__light", k_v);
            let color = if !c.arg(0).is_undefined() {
                c.arg(0)
            } else {
                Value::Number(0xFFFFFF as f64)
            };
            let intensity = num_or(a, c.arg(1), 1.0);
            let _ = crate::set_prop(a, c.this, "color", color);
            let _ = crate::set_prop(a, c.this, "intensity", Value::Number(intensity));
            Ok(c.this)
        }),
    )
    .expect("light class");
    let _ = crate::set_prop(a, Value::Object(m), name, Value::Object(ctor));
}

fn init_object3d(a: &mut Agent, this: Value, kind: &str) -> crate::JsResult<()> {
    let kv = a.string(kind);
    let _ = crate::set_prop(a, this, "__kind", kv);
    let pos = make_vec3_obj(a, 0.0, 0.0, 0.0)?;
    let rot = make_vec3_obj(a, 0.0, 0.0, 0.0)?;
    let scl = make_vec3_obj(a, 1.0, 1.0, 1.0)?;
    let _ = crate::set_prop(a, this, "position", Value::Object(pos));
    let _ = crate::set_prop(a, this, "rotation", Value::Object(rot));
    let _ = crate::set_prop(a, this, "scale", Value::Object(scl));
    Ok(())
}

fn make_vec3_obj(a: &mut Agent, x: f64, y: f64, z: f64) -> crate::JsResult<ObjRef> {
    let o = a.new_plain_object();
    let _ = crate::set_prop(a, Value::Object(o), "x", Value::Number(x));
    let _ = crate::set_prop(a, Value::Object(o), "y", Value::Number(y));
    let _ = crate::set_prop(a, Value::Object(o), "z", Value::Number(z));
    let set_fn: HostFn = Rc::new(|a, c| {
        let _ = crate::set_prop(a, c.this, "x", c.arg(0));
        let _ = crate::set_prop(a, c.this, "y", c.arg(1));
        let _ = crate::set_prop(a, c.this, "z", c.arg(2));
        Ok(c.this)
    });
    let _ = a.define_host_method(o, "set", 3, set_fn);
    Ok(o)
}

fn num_or(a: &mut Agent, v: Value, fallback: f64) -> f64 {
    if v.is_nullish() {
        fallback
    } else {
        crate::to_num(a, v).unwrap_or(fallback)
    }
}

fn read_vec3(a: &mut Agent, v: Value, def: Vec3) -> Vec3 {
    if v.is_nullish() {
        return def;
    }
    Vec3::new(
        crate::get_prop(a, v, "x").map(|n| num_or(a, n, def.x as f64)).unwrap_or(def.x as f64) as f32,
        crate::get_prop(a, v, "y").map(|n| num_or(a, n, def.y as f64)).unwrap_or(def.y as f64) as f32,
        crate::get_prop(a, v, "z").map(|n| num_or(a, n, def.z as f64)).unwrap_or(def.z as f64) as f32,
    )
}

fn extract_camera(a: &mut Agent, cam_v: Value) -> Camera {
    let eye = crate::get_prop(a, cam_v, "position")
        .map(|v| read_vec3(a, v, Vec3::new(0.0, 0.0, 5.0)))
        .unwrap_or(Vec3::new(0.0, 0.0, 5.0));
    let target = crate::get_prop(a, cam_v, "__target")
        .map(|v| read_vec3(a, v, Vec3::ZERO))
        .unwrap_or(Vec3::ZERO);
    let fov_deg = crate::get_prop(a, cam_v, "fov").map(|n| num_or(a, n, 50.0)).unwrap_or(50.0) as f32;
    let near = crate::get_prop(a, cam_v, "near").map(|n| num_or(a, n, 0.1)).unwrap_or(0.1) as f32;
    let far = crate::get_prop(a, cam_v, "far").map(|n| num_or(a, n, 1000.0)).unwrap_or(1000.0) as f32;
    Camera::Perspective {
        eye,
        target,
        up: Vec3::UP,
        fov_y_rad: fov_deg.to_radians(),
        near,
        far,
    }
}

fn extract_scene(a: &mut Agent, scene_v: Value) -> Scene {
    let mut scene = Scene::new();
    if let Ok(bg) = crate::get_prop(a, scene_v, "background") {
        scene.background = Color::from_hex(num_or(a, bg, 0.0) as u32);
    }
    scene.lights.clear();
    if let Ok(kids) = crate::get_prop(a, scene_v, "children") {
        let len = crate::get_prop(a, kids, "length").map(|n| num_or(a, n, 0.0)).unwrap_or(0.0) as usize;
        for i in 0..len {
            if let Ok(item) = crate::get_idx(a, kids, Value::Number(i as f64)) {
                if let Ok(ltype) = crate::get_prop(a, item, "__light") {
                    if !ltype.is_undefined() {
                        let ls = crate::to_str(a, ltype).unwrap_or_default();
                        let hex = crate::get_prop(a, item, "color").map(|n| num_or(a, n, 0xFFFFFF as f64)).unwrap_or(0xFFFFFF as f64) as u32;
                        let intensity = crate::get_prop(a, item, "intensity").map(|n| num_or(a, n, 1.0)).unwrap_or(1.0) as f32;
                        if ls == "ambient" {
                            scene.lights.push(Light::Ambient { color: Color::from_hex(hex), intensity });
                        } else {
                            let pos = crate::get_prop(a, item, "position").map(|v| read_vec3(a, v, Vec3::new(1.0, 1.0, 1.0))).unwrap_or(Vec3::new(1.0, 1.0, 1.0));
                            scene.lights.push(Light::Directional { direction: pos.scale(-1.0).normalize(), color: Color::from_hex(hex), intensity });
                        }
                        continue;
                    }
                }
                scene.add(extract_node(a, item));
            }
        }
    }
    if scene.lights.is_empty() {
        scene.lights.push(Light::Ambient { color: Color::WHITE, intensity: 1.0 });
    }
    scene
}

fn extract_node(a: &mut Agent, v: Value) -> Node {
    let mut node = Node::default();
    if let Ok(pv) = crate::get_prop(a, v, "position") {
        node.position = read_vec3(a, pv, Vec3::ZERO);
    }
    if let Ok(rv) = crate::get_prop(a, v, "rotation") {
        let e = read_vec3(a, rv, Vec3::ZERO);
        node.rotation = Quat::from_euler(e.x, e.y, e.z);
    }
    if let Ok(sv) = crate::get_prop(a, v, "scale") {
        node.scale = read_vec3(a, sv, Vec3::ONE);
    }
    if let (Ok(gv), Ok(mv)) = (crate::get_prop(a, v, "geometry"), crate::get_prop(a, v, "material")) {
        if !gv.is_nullish() && !mv.is_nullish() {
            let geo = extract_geo(a, gv);
            let mat = extract_mat(a, mv);
            node.mesh = Some(Mesh::new(geo, mat));
        }
    }
    if let Ok(kids) = crate::get_prop(a, v, "children") {
        let len = crate::get_prop(a, kids, "length").map(|n| num_or(a, n, 0.0)).unwrap_or(0.0) as usize;
        for i in 0..len {
            if let Ok(item) = crate::get_idx(a, kids, Value::Number(i as f64)) {
                node.add_child(extract_node(a, item));
            }
        }
    }
    node
}

fn extract_geo(a: &mut Agent, gv: Value) -> BufferGeometry {
    let kind = crate::get_prop(a, gv, "__geo").and_then(|v| crate::to_str(a, v)).unwrap_or_default();
    match kind.as_str() {
        "plane" => plane(
            crate::get_prop(a, gv, "width").map(|n| num_or(a, n, 1.0)).unwrap_or(1.0) as f32,
            crate::get_prop(a, gv, "height").map(|n| num_or(a, n, 1.0)).unwrap_or(1.0) as f32,
        ),
        "sphere" => sphere(
            crate::get_prop(a, gv, "radius").map(|n| num_or(a, n, 1.0)).unwrap_or(1.0) as f32,
            16,
            12,
        ),
        "cylinder" => cylinder(
            crate::get_prop(a, gv, "radius").map(|n| num_or(a, n, 1.0)).unwrap_or(1.0) as f32,
            crate::get_prop(a, gv, "height").map(|n| num_or(a, n, 1.0)).unwrap_or(1.0) as f32,
            16,
        ),
        _ => box_geo(
            crate::get_prop(a, gv, "width").map(|n| num_or(a, n, 1.0)).unwrap_or(1.0) as f32,
            crate::get_prop(a, gv, "height").map(|n| num_or(a, n, 1.0)).unwrap_or(1.0) as f32,
            crate::get_prop(a, gv, "depth").map(|n| num_or(a, n, 1.0)).unwrap_or(1.0) as f32,
        ),
    }
}

fn extract_mat(a: &mut Agent, mv: Value) -> Material {
    let kind = crate::get_prop(a, mv, "__mat").and_then(|v| crate::to_str(a, v)).unwrap_or_default();
    let hex = crate::get_prop(a, mv, "color").map(|n| num_or(a, n, 0xFFFFFF as f64)).unwrap_or(0xFFFFFF as f64) as u32;
    let color = Color::from_hex(hex);
    if kind == "standard" {
        Material::Standard { color, roughness: 0.7, metalness: 0.0 }
    } else {
        Material::Basic { color }
    }
}
