//! PHP programs written as Rust by phs convert (code.rs), built against phs and run: each must
//! print what PHP 8.2 printed (tests/php/*.out, from `php82 x.php`). The programs are in
//! tests/php: each has a `function main()`, which the test calls.
//!
//! It builds a crate of its own (in cargo's tmp folder, its own target, so it does not wait for
//! the one this test runs from): the first run takes a minute or two, later ones seconds.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;

fn programs() -> Vec<(String, PathBuf)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/php");
    let mut out: Vec<(String, PathBuf)> = std::fs::read_dir(&dir)
        .expect("tests/php")
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "php"))
        .map(|p| (p.file_stem().unwrap().to_string_lossy().into_owned(), p))
        .collect();
    out.sort();
    out
}

#[test]
fn php_programs_print_what_php_printed() {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("run_php");
    let src = root.join("src");
    std::fs::create_dir_all(&src).unwrap();
    let phs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../phs").canonicalize().unwrap();
    let phs = phs.to_string_lossy().replace('\\', "/");
    let phs = phs.trim_start_matches("//?/");
    write_if_changed(
        &root.join("Cargo.toml"),
        &format!("[package]\nname = \"run-php\"\nversion = \"0.0.0\"\nedition = \"2021\"\npublish = false\n\n[dependencies]\nphs = {{ path = \"{phs}\" }}\n\n[workspace]\n\n[profile.dev]\ndebug = 0\n"),
    );
    let mut main = String::from("use phs::php::prelude::*;\n\n");
    let mut arms = String::new();
    let programs = programs();
    for (name, path) in &programs {
        let text = std::fs::read_to_string(path).unwrap();
        let stmts = phs_convert::parse::parse(&text).unwrap_or_else(|e| panic!("{name}: {}: {}", e.line, e.msg));
        let rel = format!("{name}.php");
        let src_map: HashMap<String, String> = [(rel.clone(), text.clone())].into();
        let code = phs_convert::code::write(&[(rel, stmts)], &src_map);
        for (f, t) in &code.files {
            let p = src.join(name).join(f.trim_start_matches("code/"));
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            write_if_changed(&p, t);
        }
        main.push_str(&format!("#[path = \"{name}/mod.rs\"]\nmod {name};\n"));
        arms.push_str(&format!("        \"{name}\" => {{ {name}::ready(); {name}::FUNCTIONS.iter().find(|(n, _)| n.rsplit('\\\\').next() == Some(\"main\")).expect(\"main()\").1 }}\n"));
    }
    main.push_str(&format!(
        "\nfn main() {{\n    let which = std::env::args().nth(1).unwrap_or_default();\n    let f = match which.as_str() {{\n{arms}        _ => panic!(\"no such program\"),\n    }};\n    rt::begin_request();\n    let r = f(&Ctx::NONE, &mut []);\n    print!(\"{{}}\", rt::take_output());\n    if let Err(e) = r {{\n        print!(\"ERR {{e}}\");\n    }}\n}}\n"
    ));
    write_if_changed(&src.join("main.rs"), &main);
    let target = root.join("target");
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let built = Command::new(&cargo).args(["build", "--offline", "--quiet"]).current_dir(&root).env("CARGO_TARGET_DIR", &target).output().expect("cargo");
    assert!(built.status.success(), "the converted programs do not build:\n{}", String::from_utf8_lossy(&built.stderr));
    let exe = target.join("debug").join(if cfg!(windows) { "run-php.exe" } else { "run-php" });
    let mut wrong = Vec::new();
    for (name, path) in &programs {
        let want = std::fs::read_to_string(path.with_extension("out")).unwrap().replace("\r\n", "\n");
        let ran = Command::new(&exe).arg(name).output().unwrap();
        let got = String::from_utf8_lossy(&ran.stdout).replace("\r\n", "\n");
        if got != want {
            wrong.push(format!("== {name}: PHP printed\n{want}\n== the Rust printed\n{got}{}", String::from_utf8_lossy(&ran.stderr)));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

fn write_if_changed(p: &Path, text: &str) {
    if std::fs::read_to_string(p).ok().as_deref() != Some(text) {
        std::fs::write(p, text).unwrap();
    }
}
