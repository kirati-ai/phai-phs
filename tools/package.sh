#!/bin/sh
# ภาษาไผ่ · PHS: a release's source package, which builds alone (docs/blueprint.md 3.1).
#
# The repository reads phai-os's crates (phai-http, phai-tls, phai-crypto, phai-ssh, phai-sys,
# phai-beneath, phai-box, phai-tar, phai-fw) by path from ../phai-os: the family has one copy of
# each. Someone who downloads PHS alone has no phai-os beside it, so the source package carries
# them in vendor/phai-os/crates (with phai-os's LICENSE), their `x.workspace = true` lines written
# out from phai-os's [workspace.package], and the package's Cargo.toml paths point there. Both sides
# are taken as committed (git archive): nothing uncommitted goes into a release.
#
#   sh tools/package.sh [OUT]            OUT/phai-phs-VERSION-src.tar.gz (OUT: out/package)
#   PHS_PACKAGE_BUILD=1 sh tools/package.sh [OUT]
#                                        then unpacks it in an empty folder with no phai-os beside
#                                        it, `cargo build --offline --release` there, and builds the
#                                        installed `phs` for each target whose standard library is
#                                        here: x86_64/aarch64-unknown-linux-musl (one static file,
#                                        rust-lld) and x86_64-pc-windows-msvc (static CRT), into
#                                        OUT/bin/TARGET/
#
# What if: phai-os is not beside phai-phs (stops, says where it looked); phai-os has uncommitted
# changes in a crate PHS takes (the committed one goes in, the script says so); a crate PHS needs
# is not found among phai-os's (stops); Cargo.lock names a registry crate (stops: PHS builds
# --offline with none); a target's standard library is missing (skipped, said; nothing downloaded).
set -eu
cd "$(dirname "$0")/.."
ROOT=$(pwd)
OS=${PHAI_OS:-../phai-os}
OUT=${1:-out/package}
case "$OUT" in /*|?:*) ;; *) OUT="$ROOT/$OUT" ;; esac

[ -f "$OS/Cargo.toml" ] && [ -d "$OS/crates" ] || { echo "phai-os not found at $OS (set PHAI_OS)" >&2; exit 1; }
if grep -q 'source = "registry' Cargo.lock; then
    echo "Cargo.lock names a registry crate: PHS builds --offline with none" >&2
    exit 1
fi

VERSION=$(sed -n '/^\[workspace.package\]/,/^\[/s/^version *= *"\(.*\)"/\1/p' Cargo.toml)
COMMIT=$(git rev-parse --short=12 HEAD)
OS_COMMIT=$(git -C "$OS" rev-parse --short=12 HEAD)
NAME=phai-phs-$VERSION-src
WORK="$OUT/$NAME"
rm -rf "$WORK" "$OUT/$NAME.tar.gz"
mkdir -p "$WORK"

# phai-phs as committed; out/, target/ and agents' files are not in git
git archive --format=tar HEAD | tar -x -C "$WORK"

# the workspace's members (what builds `phs`); the excluded workspaces (phs-fuzz, phs-db, phs-form,
# phs-convert-db, phai-converter) need Phai Studio or phai-sql beside them and keep the repository's paths
MEMBERS=$(sed -n 's/^members *= *\[\(.*\)\]/\1/p' Cargo.toml | tr -d '" ' | tr ',' ' ')
# the phai-os crates the members' manifests name by path, and theirs in turn
CRATES=$(for m in $MEMBERS; do grep -ho 'phai-os/crates/[a-z0-9-]*' "$m/Cargo.toml" || true; done | sed 's|phai-os/crates/||' | sort -u)
more=$CRATES
while [ -n "$more" ]; do
    next=""
    for c in $more; do
        for d in $(grep -o 'path *= *"\.\./[a-z0-9-]*"' "$OS/crates/$c/Cargo.toml" 2>/dev/null | sed 's|.*\.\./||; s|"||'); do
            case " $CRATES " in *" $d "*) ;; *) CRATES="$CRATES $d"; next="$next $d" ;; esac
        done
    done
    more=$next
done
CRATES=$(echo $CRATES | tr ' ' '\n' | sort -u)
mkdir -p "$WORK/vendor/phai-os/crates"
for c in $CRATES; do
    [ -f "$OS/crates/$c/Cargo.toml" ] || { echo "phai-os has no crates/$c" >&2; exit 1; }
    if [ -n "$(git -C "$OS" status --porcelain -- "crates/$c")" ]; then
        echo "phai-os crates/$c has uncommitted changes: the committed one ($OS_COMMIT) goes in"
    fi
    git -C "$OS" archive --format=tar HEAD "crates/$c" | tar -x -C "$WORK/vendor/phai-os"
done
cp "$OS/LICENSE" "$WORK/vendor/phai-os/LICENSE"
[ -f "$OS/NOTICE" ] && cp "$OS/NOTICE" "$WORK/vendor/phai-os/NOTICE"

# phai-os's [workspace.package] written into each crate: they become members of PHS's workspace
ws() { sed -n '/^\[workspace.package\]/,/^\[/p' "$OS/Cargo.toml" | grep "^$1 *=" | head -1; }
for c in $CRATES; do
    m="$WORK/vendor/phai-os/crates/$c/Cargo.toml"
    for k in version edition publish authors license; do
        line=$(ws "$k")
        [ -n "$line" ] || { echo "phai-os's [workspace.package] has no $k" >&2; exit 1; }
        # the line as phai-os's root has it, in place of `k.workspace = true`
        awk -v k="$k" -v line="$line" '$0 ~ "^" k "\\.workspace *= *true" { print line; next } { print }' "$m" > "$m.new"
        mv "$m.new" "$m"
    done
    if grep -q '\.workspace *= *true\|workspace *= *true' "$m"; then
        echo "$c: a workspace key this script does not write out: $(grep -n 'workspace *= *true' "$m")" >&2
        exit 1
    fi
done

# the package's manifests point at vendor/ (the repository's own keep ../phai-os)
for m in $MEMBERS; do
    m="$m/Cargo.toml"
    if grep -q 'phai-os/crates/' "$WORK/$m"; then
        depth=$(dirname "$m" | awk -F/ '{ print ($0 == "." ? 0 : NF) }')
        up=$(awk -v n="$depth" 'BEGIN { s = ""; for (i = 0; i < n; i++) s = s "../"; print s }')
        sed "s|\"\\(\\.\\./\\)*phai-os/crates/|\"${up}vendor/phai-os/crates/|g" "$WORK/$m" > "$WORK/$m.new"
        mv "$WORK/$m.new" "$WORK/$m"
    fi
done

cat > "$WORK/vendor/README.md" <<EOF
# vendor/phai-os

phai-os's crates that PHS builds on, as phai-os's commit $OS_COMMIT has them (MIT, LICENSE beside
this file): $(echo $CRATES | sed 's/ /, /g'). In the repository they are read from ../phai-os,
the family's one copy; this source package (phai-phs $COMMIT) carries them so that
\`cargo build --offline --release\` works with nothing beside it. Fix them in phai-os, not here.
EOF
printf 'phai-phs %s %s\nphai-os %s\n' "$VERSION" "$COMMIT" "$OS_COMMIT" > "$WORK/PACKAGE-VERSION"

(cd "$OUT" && tar -czf "$NAME.tar.gz" "$NAME")
rm -rf "$WORK"
echo "$OUT/$NAME.tar.gz: phai-phs $COMMIT, phai-os $OS_COMMIT ($(echo $CRATES | wc -w) crates)"

[ "${PHS_PACKAGE_BUILD:-0}" = 1 ] || exit 0

# Built where nothing is beside it: an empty folder, the package unpacked, no ../phai-os
TRY=$(mktemp -d)
tar -xzf "$OUT/$NAME.tar.gz" -C "$TRY"
[ ! -e "$TRY/phai-os" ] || { echo "$TRY/phai-os exists" >&2; exit 1; }
cd "$TRY/$NAME"
JOBS=${CARGO_BUILD_JOBS:-3}
cargo build --offline --release -j "$JOBS" -p phs-cli
installed=$(rustup target list --installed 2>/dev/null || true)
for t in x86_64-unknown-linux-musl aarch64-unknown-linux-musl x86_64-pc-windows-msvc; do
    if ! echo "$installed" | grep -qx "$t"; then
        echo "$t: its standard library is not installed here: skipped (nothing downloaded)"
        continue
    fi
    cargo build --offline --release -j "$JOBS" -p phs-cli --target "$t"
    mkdir -p "$OUT/bin/$t"
    for f in phs phs.exe; do
        [ -f "target/$t/release/$f" ] && cp "target/$t/release/$f" "$OUT/bin/$t/"
    done
    echo "$t: $(ls "$OUT/bin/$t")"
done
cd "$OUT"
rm -rf "$TRY"
