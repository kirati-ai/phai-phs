#!/bin/sh
# Takes phai-os's committed crates again (crates/FROM-PHAI-OS.md): run from phai-phs, phai-os beside it.
#   sh crates/from-phai-os.sh            the crates as phai-os's HEAD has them
#   sh crates/from-phai-os.sh <commit>   as that commit has them
# Then: cargo test --offline --workspace, write the commit in crates/FROM-PHAI-OS.md, commit by name.
set -eu
cd "$(dirname "$0")/.."
OS=../phai-os
REV=${1:-HEAD}
for c in phai-http phai-crypto phai-sys phai-beneath phai-box phai-tar phai-fw phai-ssh phai-gzip; do
    rm -rf "crates/$c"
    git -C "$OS" archive "$REV" "crates/$c" | tar -x -C .
done
# the one change: phai-fw's test of phai-os's CD firewall.conf (that file is phai-os's)
awk '
    /^#\[test\]$/ { held = $0; next }
    held != "" && /fn the_cds_file_says_what_the_default_says/ { skip = 1; held = ""; print "// phai-os'"'"'s own test that its CD'"'"'s firewall.conf says what the default says is left in phai-os:"; print "// the file is not in phai-phs (the only change to this copy)"; next }
    held != "" { print held; held = "" }
    skip && /^}$/ { skip = 0; next }
    skip { next }
    { print }
' crates/phai-fw/src/tests.rs > crates/phai-fw/src/tests.rs.new
mv crates/phai-fw/src/tests.rs.new crates/phai-fw/src/tests.rs
# files changed here and waiting for phai-os (crates/FROM-PHAI-OS.md "Changes from phai-os"): PHS's own are
# kept; once phai-os has taken a change, take its file by hand and drop the name here and in from_phai_os.rs
for f in phai-http/src/lib.rs phai-http/src/date.rs \
         phai-crypto/src/aes.rs phai-crypto/src/bignum.rs phai-crypto/src/ecdsa.rs phai-crypto/src/lib.rs phai-crypto/src/rsa.rs phai-crypto/src/x25519.rs \
         phai-crypto/src/chacha.rs phai-crypto/src/cmac.rs phai-crypto/src/ed25519.rs phai-crypto/src/mac.rs phai-crypto/src/p256.rs phai-crypto/src/sha512.rs phai-crypto/src/shacrypt.rs \
         phai-box/src/seccomp.rs phai-box/src/landlock.rs phai-box/src/windows.rs \
         phai-beneath/src/lib.rs phai-beneath/src/tests.rs \
         phai-sys/src/lib.rs phai-sys/src/signal.rs; do
    if ! git diff --quiet HEAD -- "crates/$f"; then
        git checkout HEAD -- "crates/$f"
        echo "crates/$f: PHS's own kept (waiting for phai-os); compare with phai-os's by hand"
    fi
done
echo "phai-os $(git -C "$OS" rev-parse --short "$REV"): copied; now cargo test --offline --workspace"
