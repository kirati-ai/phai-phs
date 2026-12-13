//! `phs gate` end to end: two builds started, measured in turns, decided; the site is phs itself
//! run as its test site (PHS_TEST_SITE, debug builds only), serving a file of public/.

use std::process::Command;

const PHS: &str = env!("CARGO_BIN_EXE_phs");

#[test]
fn the_same_build_passes_and_a_missing_one_is_named() {
    let root = std::env::temp_dir().join(format!("phs-gate-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("public")).unwrap();
    std::fs::write(root.join("public/x.txt"), "ไผ่ ".repeat(500)).unwrap();
    let gate = |before: &str, after: &str| {
        Command::new(PHS)
            .args(["gate", before, after, "--root"])
            .arg(&root)
            .args(["--path", "/x.txt", "--rounds", "2", "--seconds", "1", "--conns", "2", "--slower", "50"])
            .env("PHS_TEST_SITE", "1")
            .output()
            .unwrap()
    };
    // the same program on both sides: never more than 50 % apart, so it passes, both measured
    let same = gate(PHS, PHS);
    let said = String::from_utf8_lossy(&same.stdout).to_string() + &String::from_utf8_lossy(&same.stderr);
    assert!(same.status.success(), "{said}");
    assert!(said.contains("/x.txt") && said.contains("BEFORE") && said.contains("AFTER") && said.contains("passed"), "{said}");
    assert!(!said.contains("the pages differ"), "{said}");
    // a build that is not there: refused with its name, nothing left running
    let missing = root.join("no-such-build");
    let gone = gate(PHS, missing.to_str().unwrap());
    let said = String::from_utf8_lossy(&gone.stderr);
    assert!(!gone.status.success() && said.contains("no-such-build"), "{said}");
    let _ = std::fs::remove_dir_all(&root);
}
