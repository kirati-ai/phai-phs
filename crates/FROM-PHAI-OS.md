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

The only change from phai-os: phai-fw's test that phai-os's CD `firewall.conf` matches the defaults is
left out (that file is phai-os's).

**Keeping them in step.** phai-os is where they grow. A fix made here goes to phai-os too (tell its
session); to take phai-os's newer version, copy the crate again from a committed phai-os
(`git -C ../phai-os archive <commit> crates/phai-x | tar -x`), write the commit here, and run every
test. Should phai-os become public, the paths in the Cargo.toml files can point there again and
these copies go.

`apps/phs-fuzz` still needs phai-os's `phai-fuzz` beside this folder; it is a workspace of its own,
so nothing else needs it.
