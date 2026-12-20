//! Each pattern's example (patterns/php.json) converted with the patterns, written as Rust by
//! code.rs, built against phs and run: it must print what the PHP that still had the function
//! printed (`out`, from PHP 5.6), and its own pattern must be what caught it.
//!
//! It builds a crate of its own beside run_php's and shares that test's target, so phs is built
//! once for both: the first run takes a minute or two, later ones seconds.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::process::Command;

use phs_convert::patterns::{declared_functions, Patterns};

#[test]
fn each_example_prints_what_php_printed() {
    let tmp = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let root = tmp.join("run_patterns");
    let src = root.join("src");
    std::fs::create_dir_all(&src).unwrap();
    let phs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../phs").canonicalize().unwrap();
    let phs = phs.to_string_lossy().replace('\\', "/");
    let phs = phs.trim_start_matches("//?/");
    write_if_changed(
        &root.join("Cargo.toml"),
        &format!("[package]\nname = \"run-patterns\"\nversion = \"0.0.0\"\nedition = \"2021\"\npublish = false\n\n[dependencies]\nphs = {{ path = \"{phs}\" }}\n\n[workspace]\n\n[profile.dev]\ndebug = 0\n"),
    );
    let pats = Patterns::builtin();
    let mut main = String::from("use phs::php::prelude::*;\n\n");
    let mut arms = String::new();
    let mut names = Vec::new();
    for (k, p) in pats.list.iter().enumerate() {
        let ex = p.example.as_ref().unwrap_or_else(|| panic!("{}: no example", p.id));
        let name = format!("p{k}");
        let text = format!("<?php\nfunction main() {{\n{}\n}}\n", ex.php);
        let mut stmts = phs_convert::parse::parse(&text).unwrap_or_else(|e| panic!("{}: {}: {}", p.id, e.line, e.msg));
        let mut used = BTreeMap::new();
        let declared = declared_functions([stmts.as_slice()]);
        pats.apply(&mut stmts, &declared, &mut used);
        assert!(used.contains_key(&p.id), "{}: its example is not caught by it ({used:?})", p.id);
        let rel = format!("{name}.php");
        let src_map: HashMap<String, String> = [(rel.clone(), text.clone())].into();
        let code = phs_convert::code::write(&[(rel, stmts)], &src_map);
        assert!(code.missing.is_empty(), "{}: still calls what phs lacks: {:?}", p.id, code.missing);
        for (f, t) in &code.files {
            let path = src.join(&name).join(f.trim_start_matches("code/"));
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            write_if_changed(&path, t);
        }
        main.push_str(&format!("#[path = \"{name}/mod.rs\"]\nmod {name};\n"));
        arms.push_str(&format!("        \"{name}\" => {{ {name}::ready(); {name}::FUNCTIONS.iter().find(|(n, _)| n.rsplit('\\\\').next() == Some(\"main\")).expect(\"main()\").1 }}\n"));
        names.push((name, p.id.clone(), ex.out.clone()));
    }
    main.push_str(&format!(
        "\nfn main() {{\n    let which = std::env::args().nth(1).unwrap_or_default();\n    let f = match which.as_str() {{\n{arms}        _ => panic!(\"no such program\"),\n    }};\n    rt::begin_request();\n    let r = f(&Ctx::NONE, &mut []);\n    print!(\"{{}}\", rt::take_output());\n    if let Err(e) = r {{\n        print!(\"ERR {{e}}\");\n    }}\n}}\n"
    ));
    write_if_changed(&src.join("main.rs"), &main);
    let target = tmp.join("run_php").join("target");
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let built = Command::new(&cargo).args(["build", "--offline", "--quiet"]).current_dir(&root).env("CARGO_TARGET_DIR", &target).output().expect("cargo");
    assert!(built.status.success(), "the converted examples do not build:\n{}", String::from_utf8_lossy(&built.stderr));
    let exe = target.join("debug").join(if cfg!(windows) { "run-patterns.exe" } else { "run-patterns" });
    let mut wrong = Vec::new();
    for (name, id, want) in &names {
        let ran = Command::new(&exe).arg(name).output().unwrap();
        let got = String::from_utf8_lossy(&ran.stdout).replace("\r\n", "\n");
        if got != *want {
            wrong.push(format!("== {id}: PHP printed\n{want}\n== the Rust printed\n{got}{}", String::from_utf8_lossy(&ran.stderr)));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

fn write_if_changed(p: &Path, text: &str) {
    if std::fs::read_to_string(p).ok().as_deref() != Some(text) {
        std::fs::write(p, text).unwrap();
    }
}
