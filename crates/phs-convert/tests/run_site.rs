//! A PHP site written as Rust by phs convert (code.rs) and run as phs runs one (ก4.3): its front
//! controller `require`s its bootstrap, autoload, helpers and config, a Router finds its
//! controllers by listing a folder and reading their attributes, lang files and a view are
//! `require`d with the caller's variables. It must print what PHP 8.2 printed
//! (tests/site.out, from `php82 -d display_errors=stderr public/index.php` in tests/site).
//!
//! The Rust runs from a folder that has only the site's files that are not PHP (config.php, read
//! when it runs, as phs convert leaves it; notes.txt): every PHP file it reaches is the table's.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;

fn php_files(dir: &Path, root: &Path, out: &mut Vec<(String, PathBuf)>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            php_files(&p, root, out);
        } else if p.extension().is_some_and(|x| x == "php") {
            out.push((p.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/"), p));
        }
    }
}

#[test]
fn a_php_site_prints_what_php_printed() {
    let site = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/site");
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("run_site");
    let src = root.join("src");
    std::fs::create_dir_all(src.join("site")).unwrap();
    let phs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../phs").canonicalize().unwrap();
    let phs = phs.to_string_lossy().replace('\\', "/");
    let phs = phs.trim_start_matches("//?/");
    write_if_changed(
        &root.join("Cargo.toml"),
        &format!("[package]\nname = \"run-site\"\nversion = \"0.0.0\"\nedition = \"2021\"\npublish = false\n\n[dependencies]\nphs = {{ path = \"{phs}\" }}\n\n[workspace]\n\n[profile.dev]\ndebug = 0\n"),
    );
    let mut files = Vec::new();
    php_files(&site, &site, &mut files);
    files.sort();
    // config.php: a file of values, read when the site runs (never converted: it holds passwords)
    files.retain(|(rel, _)| rel != "config.php");
    let mut parsed = Vec::new();
    let mut texts = HashMap::new();
    for (rel, p) in &files {
        let text = std::fs::read_to_string(p).unwrap();
        let st = phs_convert::parse::parse(&text).unwrap_or_else(|e| panic!("{rel}: {}: {}", e.line, e.msg));
        parsed.push((rel.clone(), st));
        texts.insert(rel.clone(), text);
    }
    // public/index.php is what the web server runs first: its top level is the global scope
    let code = phs_convert::code::write_entry(&parsed, &texts, Some("public/index.php"));
    assert!(code.spots.is_empty(), "{:#?}", code.spots);
    for (f, t) in &code.files {
        let p = src.join("site").join(f.trim_start_matches("code/"));
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        write_if_changed(&p, t);
    }
    write_if_changed(
        &src.join("main.rs"),
        "use phs::php::prelude::*;\n\nmod site;\n\nfn main() {\n    let root = std::env::args().nth(1).expect(\"the site's folder\");\n    rt::set_root(&root);\n    site::ready();\n    rt::begin_request();\n    let mut scope = Array::new();\n    let r = phs::php::include::include(\"require\", &rt::site_path(\"public/index.php\"), &mut scope);\n    print!(\"{}\", rt::take_output());\n    if let Err(e) = r {\n        print!(\"ERR {e}\");\n    }\n}\n",
    );
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let target = root.join("target");
    let built = Command::new(&cargo).args(["build", "--offline", "--quiet"]).current_dir(&root).env("CARGO_TARGET_DIR", &target).output().expect("cargo");
    assert!(built.status.success(), "the converted site does not build:\n{}", String::from_utf8_lossy(&built.stderr));
    // where it runs: the site's files that are not PHP, and no PHP but config.php
    let run = root.join("www");
    let _ = std::fs::remove_dir_all(&run);
    std::fs::create_dir_all(run.join("src/Modules/Sales")).unwrap();
    std::fs::copy(site.join("config.php"), run.join("config.php")).unwrap();
    std::fs::copy(site.join("src/Modules/Sales/notes.txt"), run.join("src/Modules/Sales/notes.txt")).unwrap();
    let exe = target.join("debug").join(if cfg!(windows) { "run-site.exe" } else { "run-site" });
    let ran = Command::new(&exe).arg(run.to_string_lossy().replace('\\', "/")).output().unwrap();
    let got = String::from_utf8_lossy(&ran.stdout).replace("\r\n", "\n");
    let want = std::fs::read_to_string(site.with_extension("out")).unwrap().replace("\r\n", "\n");
    assert_eq!(got, want, "{}", String::from_utf8_lossy(&ran.stderr));
}

fn write_if_changed(p: &Path, text: &str) {
    if std::fs::read_to_string(p).ok().as_deref() != Some(text) {
        std::fs::write(p, text).unwrap();
    }
}
