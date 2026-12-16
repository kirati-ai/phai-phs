//! Lesson 2 of docs/status.md (memory that isn't safe leads to running someone's code): every
//! crate a visitor's bytes reach keeps `#![forbid(unsafe_code)]`, and this test fails the day one
//! loses it. phai-crypto is the one exception: `deny`, with a single `allow` for its volatile wipe
//! (its own test, `the_wipe_is_volatile_and_the_only_unsafe`, holds it to that). phai-beneath,
//! phai-box, phai-sys, phai-fw, phai-alloc and phai-ssh call the system and are not on the list.

use std::path::Path;

const FORBIDDEN: &[&str] = &[
    "crates/phs/src/lib.rs",
    "crates/phs-compile/src/lib.rs",
    "crates/phs-convert/src/lib.rs",
    "crates/phs-db/src/lib.rs",
    "crates/phs-form/src/lib.rs",
    "crates/phai-http/src/lib.rs",
    "crates/phai-tar/src/lib.rs",
    "crates/phai-gzip/src/lib.rs",
    "apps/phs/src/main.rs",
];

#[test]
fn every_crate_at_the_door_forbids_unsafe_code() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let attr = concat!("#![forbid(", "unsafe_code)]");
    for f in FORBIDDEN {
        let src = std::fs::read_to_string(root.join(f)).unwrap_or_else(|e| panic!("{f}: {e}"));
        assert!(src.lines().any(|l| l.trim() == attr), "{f} has lost {attr}");
    }
    let crypto = std::fs::read_to_string(root.join("crates/phai-crypto/src/lib.rs")).unwrap();
    assert!(crypto.lines().any(|l| l.trim() == concat!("#![deny(", "unsafe_code)]")), "phai-crypto has lost deny(unsafe_code)");
}
