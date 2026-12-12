# crates/phai-* come from phai-os

These seven crates are copies of phai-os's own (`crates/` of phai-os, commit `07d1c9d`, 2026-12-12),
brought here so that phai-phs builds from one clone, without phai-os beside it (the owner, 2026-12-12:
"Yes, copy them in"). They are MIT, with the same signature as the rest of phai-phs.

| Crate | What phs uses it for |
|---|---|
| phai-http | reading HTTP requests (crates/phs) |
| phai-crypto | SHA-512-crypt, HMAC, Ed25519 for signed `.phsa` |
| phai-sys | random bytes from the kernel |
| phai-beneath | `openat2(RESOLVE_BENEATH)` for `public/` and `Reply::file` |
| phai-box | Landlock, seccomp around each site |
| phai-tar | `.phsa` archives (apps/phs) |
| phai-fw | the firewall rules of `phs serve` (apps/phs) |

Changes from phai-os:
- phai-fw's test that phai-os's CD `firewall.conf` matches the defaults is left out (that file is phai-os's).
- phai-http keeps a connection for the next request (`Response::head_framed_kept`, 2026-12-12): made here
  for PHS's keep-alive, to go back to phai-os (tell its session). Until phai-os has it, the script keeps
  PHS's file and the test does not count it.

**Keeping them in step.** phai-os is where they grow; a fix made here goes to phai-os too (tell its
session). On a machine with phai-os beside phai-phs, `cargo test` tells by itself when phai-os has moved
on: `apps/phs/tests/from_phai_os.rs` compares what both sides have committed and fails, naming the
crates (a clone of phai-phs alone skips it). Then:

```
sh crates/from-phai-os.sh
cargo test --offline --workspace
```

The script takes all seven again from phai-os's HEAD (or `sh crates/from-phai-os.sh <commit>`) and
leaves phai-fw's one test out again; write the new commit above and commit by name. Cargo cannot follow
phai-os by itself here: a clone of phai-phs alone has no phai-os to follow. Should phai-os become
public, the paths in the Cargo.toml files can point there again and these copies go.

`apps/phs-fuzz` still needs phai-os's `phai-fuzz` beside this folder; it is a workspace of its own,
so nothing else needs it.
