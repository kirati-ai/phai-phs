# crates/phai-* come from phai-os

These eight crates are copies of phai-os's own (`crates/` of phai-os, commit `07d1c9d`, 2026-12-12),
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
| phai-ssh | a site's database reached through SSH (crates/phs-db, by phai-data); taken 2026-12-13 at phai-os `cd636f8` (the owner: "Copy phai-ssh into phai-phs"), unchanged |
| phai-gzip | DEFLATE for `ZipArchive` (crates/phs, ก5 of Studio's phs_blueprint); taken 2026-12-14 at phai-os `f56d693`, unchanged |

Changes from phai-os:
- After Fable 5.2's review (2026-12-13), to go back to phai-os (tell its session): phai-beneath opens with
  O_NONBLOCK (a FIFO under the folder no longer holds the thread; files and folders are not changed by it).
  phai-box's seccomp refuses clone with any CLONE_NEW* flag, answers clone3 ENOSYS (the C library falls back to
  clone), and refuses pidfd_getfd, kcmp, process_madvise, syslog; its Landlock (ABI 6) also scopes abstract unix
  sockets with the signals.
- 2026-12-13 (Fable's review F-20 to F-24): phai-sys gains `signal` (SIGTERM/SIGINT as a flag, for `phs serve` and
  each site to stop gently); phai-beneath refuses Windows names with `:` or a short name (`ENV~1`) and stops the build
  on MIPS, where openat2 has another number; phai-crypto's AES key expansion takes its room at once (no copies of the
  key left behind) and HKDF-Expand panics past 255 blocks instead of giving fewer bytes.
- 2026-12-13: taken again at phai-os `12e32aa` (its VPN วพ1): `blake2s.rs` new, and its XChaCha20-Poly1305 and
  `pub mod blake2s` applied by hand onto PHS's own `chacha.rs` and `lib.rs` (both kept by the script); phai-crypto's
  tests 56 to 61, all pass. phai-sys's `lib.rs` and `signal.rs` are now on the script's list too.
- 2026-12-13: taken again at phai-os `cd636f8` (its Mail ม4): phai-fw's default ports gain phai-sql 3306 and mail
  (25, 143, 993, 587, 465) and its tests follow; phs only parses its own firewall lines with phai-fw, never these
  defaults, so `phs serve` opens nothing more.
- 2026-12-13: taken again at phai-os `b5dbda5` (its VPN role): phai-fw learns `forward` and `masquerade` lines (a VPN's
  links: `conf::links`, `Ruleset::with_links`, forward and nat chains) and `conf::parse` passes over them; phai-sys's
  `account.rs` follows phai-os's VPN users. phs only parses its own firewall lines with `conf::parse`, which reads
  them as before: nothing changes for `phs serve`. Workspace tests 368 pass.
- 2026-12-14 (ก5, e-Tax's openssl_sign): phai-os's RSA private side lifted by hand into PHS's own `rsa.rs` and
  `bignum.rs` (both kept by the script): `PrivateKey` with `sign_pkcs1` and `from_der` (its key generation and
  `to_der` left in phai-os), `from_pkcs8` new here; bignum's `mul`, `mul_small`, `div_small`, `bits`, `trim`,
  `Mont::reduce_long`, and phai-os's bit-by-bit `Mont::reduce`, all on PHS's wiping `Limbs`; `PrivateKey`'s
  secret parts wiped on drop. Test: a key and signature PHP 8.2's openssl made, signed again to the same bytes.
  Also new here (for phai-os to take): AES's inverse cipher (`Aes::decrypt`, FIPS 197 5.3) and `aes::cbc_decrypt`
  (SP 800-38A 6.2, PKCS #7 padding checked), tested on FIPS 197 C.1/C.3, SP 800-38A F.2.6 and PHP 8.2's openssl.
  And `mac::Hash::Sha1`/`Sha512` (SHA-1 from phs's own), `mac::sha1`, `mac::pbkdf2` (RFC 8018 5.2, at most 10 million
  iterations), tested on RFC 6070 and PHP's hash_pbkdf2 / hash_hmac.
  And `des.rs` (3DES-CBC decryption, FIPS 46-3 / SP 800-67) and `rc2.rs` (RC2-CBC decryption, RFC 2268), only to read
  old PKCS #12 files; tested on FIPS 46's textbook block, OpenSSL's des-ede3-cbc and RFC 2268 section 5.
- **For phai-os's session: `crates/TO-PHAI-OS.patch`** (2026-12-13, against phai-os `12e32aa`): every change above
  in one patch, 21 files of phai-http, phai-crypto, phai-sys, phai-beneath, phai-box (phai-fw's test is not in it).
  In phai-os: `git apply --ignore-whitespace ../phai-phs/crates/TO-PHAI-OS.patch` (checked: it applies cleanly),
  run phai-os's tests (callers of `hkdf_expand` asking past 255 blocks now panic; none here does), commit. Then here:
  take the crates again with the script, and empty CHANGED_HERE in the script and in `apps/phs/tests/from_phai_os.rs`
  of what phai-os took. phai-phs's session did not change phai-os itself: another session was at work there.
- phai-http's response head written in place for speed (2026-12-13, commit 50739dc): `Response::head_framed_kept_into`
  and `date::push_imf_fixdate` (no `format!`, the same bytes; `imf_fixdate` now calls it); `head_fields_into` (the same head
  from borrowed fields, 2026-12-13: `head_framed_kept_into` calls it). Not in TO-PHAI-OS.patch yet:
  to go back to phai-os with it; until then the script keeps PHS's `date.rs` and the test does not count it.
- phai-fw's test that phai-os's CD `firewall.conf` matches the defaults is left out (that file is phai-os's).
- phai-http keeps a connection for the next request (`Response::head_framed_kept`, 2026-12-12): made here
  for PHS's keep-alive, to go back to phai-os (tell its session). Until phai-os has it, the script keeps
  PHS's file and the test does not count it.
- Security fixes after the v3 audit (2026-12-12), to go back to phai-os (tell its session); until then the
  script keeps PHS's files and the test does not count them:
  - phai-http: no memory reserved before body bytes arrive (Content-Length, chunk sizes, checked sums);
    a reply's header names must be tokens, its own Content-Length / Transfer-Encoding / Date are dropped,
    control characters leave values; `send()` checks its request (`check_request`) and has a write timeout;
    control characters in request fields and any `#` in the target are a 400; `Request::header_values`.
  - phai-crypto: RSA's e must be odd, 3 or more, at most 256 bits; ECDSA signatures strict DER; `x25519::shared`
    refuses an all-zero secret; `Aes::try_new`, `gcm_open`/`ccm_open` give None on a wrong key size, GCM length
    limits; secrets wiped (`wipe`: write_volatile + compiler_fence, the crate's one
    `#[allow(unsafe_code)]` under `deny(unsafe_code)`): AES, SHA-256/512 state, HMAC/HKDF, ChaCha20/Poly1305 keys,
    Ed25519/X25519/P-256 private values, CMAC subkeys, shacrypt; signing and key-making temporaries too (named locals, and
    `wipe_stack` clears 16 KiB of stack below each secret path; SHA's W per block). `bignum::Limbs` is a type of
    its own that wipes its whole buffer on drop (RSA, ecdsa.rs's ECDH; its API changed from `Vec<u32>`: no phai-os crate
    outside phai-crypto uses it). Not reached: registers, copies a caller keeps.
  - phai-http also: a status outside 100-599 is sent as 500 (`valid_status`).
  - phai-box: seccomp always filters `socket()` (AF_UNIX only without the network; with it AF_UNIX, AF_INET,
    AF_INET6: netlink then gets EPERM, check glibc's getaddrinfo on phai-os); landlock opens each path once
    (O_PATH); Windows closes the job handle when setup fails.
  - phai-beneath off Linux: links and junctions are refused on the way and at the end (`no_link`,
    FILE_FLAG_OPEN_REPARSE_POINT); on Windows the folder is held open and its real path
    (GetFinalPathNameByHandleW) must be inside the root, so a junction swapped in between is seen (left: other non-Linux
    systems: module doc); a file with more than one name (a hard link) is refused for open, stat, may and
    set_times (EMLINK), and truncation waits until after that check (Linux and Windows).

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
