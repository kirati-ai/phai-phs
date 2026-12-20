use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use phs_convert::ts::code::write_file;
use phs_convert::ts::project::{Framework, Project, TsConfig};

#[test]
fn converts_typescript_functions_closures_classes_and_try() {
    let src = r#"
interface Greeter {
    name: string;
}

function makeCounter(start: number): () => number {
    let n: number = start;
    return () => {
        n += 1;
        return n;
    };
}

class Boxed {
    value: number;
    constructor(v: number) {
        this.value = v;
    }
    get(): number {
        return this.value;
    }
}

try {
    const c = makeCounter(1);
    const b = new Boxed(c());
    console.log(`val=${b.get()}`);
} catch (err) {
    console.log("err", err);
}
"#;
    let project = Project {
        root: PathBuf::from("."),
        name: "test".into(),
        esm: false,
        main: None,
        scripts: Vec::new(),
        deps: BTreeMap::new(),
        dev_deps: BTreeMap::new(),
        workspaces: Vec::new(),
        framework: Framework::Plain,
        tsconfig: TsConfig::default(),
        entry: None,
        entry_why: String::new(),
        problems: Vec::new(),
    };
    let out = write_file(src, Path::new("app.ts"), &project, "run").expect("converts cleanly");
    assert!(out.spots.is_empty(), "unexpected spots: {:?}", out.spots);
    assert!(out.rust.contains("pub fn run("));
    assert!(out.rust.contains("phs_js::closure("));
    assert!(out.rust.contains("phs_js::define_class("));
    assert!(out.rust.contains("phs_js::define_method("));
    assert!(out.rust.contains("Flow::Continue"));
    // interface must have been erased
    assert!(!out.rust.contains("interface Greeter"));
}

#[test]
fn lowers_async_await_super_accessors_and_esm_imports() {
    let src = r#"
import path, { join } from "node:path";

class Base {
    greet(): string {
        return "hi";
    }
}

class Child extends Base {
    get label(): string {
        return super.greet() + "!";
    }
}

export async function load(x: number): Promise<number> {
    return await x;
}
"#;
    let project = Project {
        root: PathBuf::from("."),
        name: "esm-test".into(),
        esm: true,
        main: None,
        scripts: Vec::new(),
        deps: BTreeMap::new(),
        dev_deps: BTreeMap::new(),
        workspaces: Vec::new(),
        framework: Framework::Plain,
        tsconfig: TsConfig::default(),
        entry: None,
        entry_why: String::new(),
        problems: Vec::new(),
    };
    let out = write_file(src, Path::new("mod.ts"), &project, "run").expect("converts cleanly");
    assert!(out.spots.is_empty(), "unexpected spots: {:?}", out.spots);
    assert!(out.rust.contains("\"require\""));
    assert!(out.rust.contains("phs_js::super_call_method("));
    assert!(out.rust.contains("phs_js::define_accessor("));
    assert!(out.rust.contains("phs_js::event_loop::promise_resolve("));
    assert!(out.rust.contains("phs_js::event_loop::promise_await("));
}

#[test]
fn strips_this_param_in_object_literal_methods() {
    let src = r#"
export const addonPlacingMethods = {
  startAddon(this: GameThis, owner: number, kind: AddonKind): void {
    if (!owner) return;
  },
  addonPlace(this: GameThis, x: number, y: number): any {
    return x + y;
  }
};
"#;
    let project = Project {
        root: PathBuf::from("."),
        name: "this-test".into(),
        esm: true,
        main: None,
        scripts: Vec::new(),
        deps: BTreeMap::new(),
        dev_deps: BTreeMap::new(),
        workspaces: Vec::new(),
        framework: Framework::Plain,
        tsconfig: TsConfig::default(),
        entry: None,
        entry_why: String::new(),
        problems: Vec::new(),
    };
    let s = phs_convert::ts::strip::strip(src, &project.options().for_file(Path::new("a.ts")));
    println!("STRIPPED:\n{}", s.js);
    let out = write_file(src, Path::new("a.ts"), &project, "run");
    assert!(out.is_ok(), "failed to parse stripped JS: {:?}\nSTRIPPED:\n{}", out.err(), s.js);
}

#[test]
fn strips_overloads_arrow_return_types_as_and_non_null() {
    let project = Project {
        root: PathBuf::from("."),
        name: "edge-test".into(),
        esm: true,
        main: None,
        scripts: Vec::new(),
        deps: BTreeMap::new(),
        dev_deps: BTreeMap::new(),
        workspaces: Vec::new(),
        framework: Framework::Plain,
        tsconfig: TsConfig::default(),
        entry: None,
        entry_why: String::new(),
        problems: Vec::new(),
    };
    let cases = [
        ("overload", "export function f(x: number): number;\nexport function f(x: number | null): number | null;\nexport function f(x: number | null): number | null { return x; }\n"),
        ("arrow_ret", "const landTest = (city: CommandTarget): ((x: number, y: number) => boolean) => (x, y) => true;\n"),
        ("non_null", "const o = (pose: any) => ({ edge: 1 - pose.side! / 2, side: pose.side! / 2 });\n"),
        ("as_after_call", "async function g(r: any) { const data = await r.json().catch(() => ({})) as Record<string, unknown>; return data; }\n"),
    ];
    for (name, src) in cases {
        let s = phs_convert::ts::strip::strip(src, &project.options().for_file(Path::new("a.ts")));
        let res = write_file(src, Path::new("a.ts"), &project, "run");
        assert!(res.is_ok(), "CASE {name} failed: {:?}\nSTRIPPED: {}", res.err(), s.js);
    }
}
