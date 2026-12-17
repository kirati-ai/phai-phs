//! Lesson 2 of docs/status.md (memory that isn't safe leads to running someone's code): every
//! crate a visitor's bytes reach keeps `#![forbid(unsafe_code)]`, and this test fails the day one
//! loses it. phai-http, phai-tar and phai-crypto are phai-os's (the family's one copy, read by path
//! from ../phai-os, or from vendor/phai-os in a source package made by tools/package.sh); phai-crypto
//! wipes its secrets without `unsafe` and forbids it too. phai-beneath, phai-box, phai-sys, phai-fw,
//! phai-alloc, phai-ssh and phai-tls call the system (random bytes, the machine's roots) and are not
//! on the list.

use std::path::{Path, PathBuf};

const FORBIDDEN: &[&str] = &[
    "crates/phs/src/lib.rs",
    "crates/phs-compile/src/lib.rs",
    "crates/phs-convert/src/lib.rs",
    "crates/phs-db/src/lib.rs",
    "crates/phs-form/src/lib.rs",
    "crates/phai-gzip/src/lib.rs",
    "apps/phs/src/main.rs",
];

/// phai-os's crates PHS's visitors reach.
const FROM_PHAI_OS: &[&str] = &["phai-http", "phai-tar", "phai-crypto"];

/// Where phai-os's crates are: beside phai-phs, or in a source package's vendor/.
fn phai_os(root: &Path) -> PathBuf {
    let beside = root.join("../phai-os/crates");
    if beside.is_dir() {
        beside
    } else {
        root.join("vendor/phai-os/crates")
    }
}

#[test]
fn every_crate_at_the_door_forbids_unsafe_code() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let attr = concat!("#![forbid(", "unsafe_code)]");
    let has = |f: &Path| {
        let src = std::fs::read_to_string(f).unwrap_or_else(|e| panic!("{}: {e}", f.display()));
        assert!(src.lines().any(|l| l.trim() == attr), "{} has lost {attr}", f.display());
    };
    for f in FORBIDDEN {
        has(&root.join(f));
    }
    let os = phai_os(&root);
    for c in FROM_PHAI_OS {
        has(&os.join(c).join("src/lib.rs"));
    }
}
