#!/bin/sh
# Takes phai-os's committed crates again (crates/FROM-PHAI-OS.md): run from phai-phs, phai-os beside it.
#   sh crates/from-phai-os.sh            the crates as phai-os's HEAD has them
#   sh crates/from-phai-os.sh <commit>   as that commit has them
# Then: cargo test --offline --workspace, write the commit in crates/FROM-PHAI-OS.md, commit by name.
set -eu
cd "$(dirname "$0")/.."
OS=../phai-os
REV=${1:-HEAD}
for c in phai-http phai-crypto phai-sys phai-beneath phai-box phai-tar phai-fw; do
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
# phai-http's keep-alive (head_framed_kept) is PHS's, waiting for phai-os: kept until phai-os has it
if ! grep -q "fn head_framed_kept" crates/phai-http/src/lib.rs; then
    git checkout HEAD -- crates/phai-http/src/lib.rs
    echo "phai-http/src/lib.rs: phai-os has no keep-alive yet: PHS's own kept"
fi
echo "phai-os $(git -C "$OS" rev-parse --short "$REV"): copied; now cargo test --offline --workspace"
