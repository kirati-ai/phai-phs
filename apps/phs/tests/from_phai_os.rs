//! crates/phai-* are copies of phai-os's crates (crates/FROM-PHAI-OS.md). On a machine with phai-os
//! beside phai-phs, this test compares what each side has committed and fails when phai-os has
//! moved on, naming the crates and the command that takes them (the owner, 2026-12-12: "ถ้าแก้ไขที่
//! phai-os จะมาที่นี่โดยอัตโนมัติ ก็ใช้ได้เลย"). Without phai-os (a clone of phai-phs alone) it says so
//! and passes. Committed files only: work in progress on either side is not compared.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

const CRATES: [&str; 8] = ["phai-http", "phai-crypto", "phai-sys", "phai-beneath", "phai-box", "phai-tar", "phai-fw", "phai-ssh"];
/// The files changed here on purpose (crates/FROM-PHAI-OS.md): phai-fw's test of phai-os's CD file,
/// and phai-http's keep-alive until phai-os takes it (then take it off this list).
const CHANGED_HERE: [&str; 23] = [
    "crates/phai-fw/src/tests.rs",
    "crates/phai-http/src/lib.rs",
    "crates/phai-http/src/date.rs",
    "crates/phai-crypto/src/aes.rs",
    "crates/phai-crypto/src/bignum.rs",
    "crates/phai-crypto/src/ecdsa.rs",
    "crates/phai-crypto/src/lib.rs",
    "crates/phai-crypto/src/rsa.rs",
    "crates/phai-crypto/src/x25519.rs",
    "crates/phai-crypto/src/chacha.rs",
    "crates/phai-crypto/src/cmac.rs",
    "crates/phai-crypto/src/ed25519.rs",
    "crates/phai-crypto/src/mac.rs",
    "crates/phai-crypto/src/p256.rs",
    "crates/phai-crypto/src/sha512.rs",
    "crates/phai-crypto/src/shacrypt.rs",
    "crates/phai-box/src/seccomp.rs",
    "crates/phai-box/src/landlock.rs",
    "crates/phai-box/src/windows.rs",
    "crates/phai-beneath/src/lib.rs",
    "crates/phai-beneath/src/tests.rs",
    "crates/phai-sys/src/lib.rs",
    "crates/phai-sys/src/signal.rs",
];

/// path -> blob id of every committed file under `crates/<c>` at HEAD.
fn blobs(repo: &Path, c: &str) -> Option<BTreeMap<String, String>> {
    let out = Command::new("git").arg("-C").arg(repo).args(["ls-tree", "-r", "HEAD", &format!("crates/{c}")]).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8(out.stdout).ok()?;
    Some(
        text.lines()
            .filter_map(|l| {
                let (meta, path) = l.split_once('\t')?;
                Some((path.to_string(), meta.split_whitespace().nth(2)?.to_string()))
            })
            .collect(),
    )
}

#[test]
fn the_copies_are_phai_os_s_latest() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let os = here.join("../phai-os");
    if !os.join("crates").is_dir() {
        eprintln!("phai-os is not beside phai-phs: the copies in crates/ are not compared");
        return;
    }
    let mut behind = Vec::new();
    for c in CRATES {
        let (Some(theirs), Some(ours)) = (blobs(&os, c), blobs(&here, c)) else {
            eprintln!("{c}: git could not list it here or in phai-os: not compared");
            continue;
        };
        let differ = |p: &&String| !CHANGED_HERE.contains(&p.as_str()) && theirs.get(*p) != ours.get(*p);
        let changed: std::collections::BTreeSet<&String> = theirs.keys().chain(ours.keys()).filter(differ).collect();
        if !changed.is_empty() {
            behind.push(format!("{c} ({})", changed.iter().take(3).map(|s| s.as_str()).collect::<Vec<_>>().join(", ")));
        }
    }
    assert!(
        behind.is_empty(),
        "phai-os has changed these since they were copied: {}\ntake them with `sh crates/from-phai-os.sh`, run the tests, write the commit in crates/FROM-PHAI-OS.md and commit",
        behind.join("; ")
    );
}
