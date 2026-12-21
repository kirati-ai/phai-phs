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
# phs-db (a site's database) and phs-form (เว็บฟอร์มไผ่: pages designed in Phai Studio) are workspaces of
# their own that a site reads, not `phs`: what they read goes in too (Phai Studio's phai-data and
# phai-surface in vendor/phai-studio, phai-sql in vendor/phai-sql), so `phs new` and `phs new --form` of a
# downloaded phs make a site with its database. `phs` itself still builds --offline with no registry
# crate; a site with a database takes phai-sql's and phai-data's crates from crates.io at its first build.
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

# the workspace's members (what builds `phs`), and the two a new site reads (above); the other excluded
# workspaces (phs-fuzz, phs-convert-db, phai-converter) keep the repository's paths
MEMBERS=$(sed -n 's/^members *= *\[\(.*\)\]/\1/p' Cargo.toml | tr -d '" ' | tr ',' ' ')
MEMBERS="$MEMBERS crates/phs-db crates/phs-form"
STUDIO=${PHAI_STUDIO:-../phai-studio}
SQL=${PHAI_SQL:-../phai-sql}
[ -f "$SQL/Cargo.toml" ] || { echo "phai-sql not found at $SQL (set PHAI_SQL)" >&2; exit 1; }
SQL_COMMIT=$(git -C "$SQL" rev-parse --short=12 HEAD)
# a manifest without its [dev-dependencies]: Studio's tests are not shipped, nor what only they read
no_dev() { awk '/^\[/ { dev = ($0 ~ /dev-dependencies/) } !dev { print }' "$1"; }
# the phai-os crates the members' manifests name by path, and theirs in turn
CRATES=$(for m in $MEMBERS; do grep -ho 'phai-os/crates/[a-z0-9-]*' "$m/Cargo.toml" || true; done | sed 's|phai-os/crates/||' | sort -u)
# and those Phai Studio's crates read (phai-data: phai-ssh, phai-secret), found from Studio's own manifests
more=$(for m in $MEMBERS; do grep -ho 'phai-studio/crates/[a-z0-9-]*' "$m/Cargo.toml" || true; done | sed 's|phai-studio/crates/||' | sort -u)
seen=" "
while [ -n "$more" ]; do
    next=""
    for c in $more; do
        case "$seen" in *" $c "*) continue ;; esac
        seen="$seen$c "
        [ -f "$STUDIO/crates/$c/Cargo.toml" ] || { echo "Phai Studio has no crates/$c at $STUDIO (set PHAI_STUDIO)" >&2; exit 1; }
        CRATES="$CRATES $(no_dev "$STUDIO/crates/$c/Cargo.toml" | grep -o 'phai-os/crates/[a-z0-9-]*' | sed 's|phai-os/crates/||' || true)"
        next="$next $(no_dev "$STUDIO/crates/$c/Cargo.toml" | grep -o 'path *= *"\.\./[a-z0-9-]*"' | sed 's|.*\.\./||; s|"||' || true)"
    done
    more=$(echo $next)
done
CRATES=$(echo $CRATES | tr ' ' '\n' | sort -u)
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
        # a key phai-os's root does not have is fine when no crate asks for it
        [ -n "$line" ] || ! grep -q "^$k\.workspace *= *true" "$m" || { echo "phai-os's [workspace.package] has no $k" >&2; exit 1; }
        [ -n "$line" ] || continue
        # the line as phai-os's root has it, in place of `k.workspace = true`
        awk -v k="$k" -v line="$line" '$0 ~ "^" k "\\.workspace *= *true" { print line; next } { print }' "$m" > "$m.new"
        mv "$m.new" "$m"
    done
    # phai-os moved to the Phai License (license-file, 2026-12-17): named from its root, two folders up
    awk '/^license-file\.workspace *= *true/ { print "license-file = \"../../LICENSE\""; next } { print }' "$m" > "$m.new"
    mv "$m.new" "$m"
    if grep -q '\.workspace *= *true\|workspace *= *true' "$m"; then
        echo "$c: a workspace key this script does not write out: $(grep -n 'workspace *= *true' "$m")" >&2
        exit 1
    fi
done

# Phai Studio's crates that PHS and phai-os's crates read by path (phai-gzip since phai-os 0f41c9f, 2026-12-18:
# `../../../phai-studio/crates/X`): they go in vendor/phai-studio/crates, where that same path lands
# from vendor/phai-os/crates/<c>, so phai-os's manifests stay as they are. What if: Studio is not
# beside phai-phs (stops, says where it looked); a crate is missing there (stops); uncommitted changes
# (the committed one goes in, said); a Studio crate reads another of Studio's by `../x` (taken too).
SCRATES=$( (for c in $CRATES; do grep -ho 'phai-studio/crates/[a-z0-9-]*' "$WORK/vendor/phai-os/crates/$c/Cargo.toml" || true; done
    for m in $MEMBERS; do grep -ho 'phai-studio/crates/[a-z0-9-]*' "$m/Cargo.toml" || true; done) | sed 's|phai-studio/crates/||' | sort -u)
STUDIO_COMMIT=""
if [ -n "$SCRATES" ]; then
    [ -f "$STUDIO/Cargo.toml" ] && [ -d "$STUDIO/crates" ] || { echo "phai-os's crates read Phai Studio's ($(echo $SCRATES)), and Phai Studio is not at $STUDIO (set PHAI_STUDIO)" >&2; exit 1; }
    STUDIO_COMMIT=$(git -C "$STUDIO" rev-parse --short=12 HEAD)
    more=$SCRATES
    while [ -n "$more" ]; do
        next=""
        for c in $more; do
            for d in $(no_dev "$STUDIO/crates/$c/Cargo.toml" | grep -o 'path *= *"\.\./[a-z0-9-]*"' | sed 's|.*\.\./||; s|"||'); do
                case " $SCRATES " in *" $d "*) ;; *) SCRATES="$SCRATES $d"; next="$next $d" ;; esac
            done
        done
        more=$next
    done
    SCRATES=$(echo $SCRATES | tr ' ' '\n' | sort -u)
    mkdir -p "$WORK/vendor/phai-studio/crates"
    for c in $SCRATES; do
        [ -f "$STUDIO/crates/$c/Cargo.toml" ] || { echo "Phai Studio has no crates/$c" >&2; exit 1; }
        if [ -n "$(git -C "$STUDIO" status --porcelain -- "crates/$c")" ]; then
            echo "phai-studio crates/$c has uncommitted changes: the committed one ($STUDIO_COMMIT) goes in"
        fi
        git -C "$STUDIO" archive --format=tar HEAD "crates/$c" | tar -x -C "$WORK/vendor/phai-studio"
        # its tests stay in Phai Studio (phai-image's pictures alone are 5 MB)
        rm -rf "$WORK/vendor/phai-studio/crates/$c/tests" "$WORK/vendor/phai-studio/crates/$c/benches"
        no_dev "$WORK/vendor/phai-studio/crates/$c/Cargo.toml" > "$WORK/vendor/phai-studio/crates/$c/Cargo.toml.new"
        mv "$WORK/vendor/phai-studio/crates/$c/Cargo.toml.new" "$WORK/vendor/phai-studio/crates/$c/Cargo.toml"
    done
    cp "$STUDIO/LICENSE" "$WORK/vendor/phai-studio/LICENSE"
    [ -f "$STUDIO/NOTICE" ] && cp "$STUDIO/NOTICE" "$WORK/vendor/phai-studio/NOTICE"
    # the crates PHS takes are the Phai License 1.1 or GPL-2.0-or-later (Studio's NOTICE): both texts go with them
    mkdir -p "$WORK/vendor/phai-studio/LICENSES"
    cp "$STUDIO/LICENSES/GPL-2.0-only.txt" "$WORK/vendor/phai-studio/LICENSES/GPL-2.0-only.txt"
    sws() { sed -n '/^\[workspace.package\]/,/^\[/p' "$STUDIO/Cargo.toml" | grep "^$1 *=" | head -1; }
    for c in $SCRATES; do
        m="$WORK/vendor/phai-studio/crates/$c/Cargo.toml"
        for k in version edition publish authors; do
            line=$(sws "$k")
            [ -n "$line" ] || { echo "Phai Studio's [workspace.package] has no $k" >&2; exit 1; }
            awk -v k="$k" -v line="$line" '$0 ~ "^" k "\\.workspace *= *true" { print line; next } { print }' "$m" > "$m.new"
            mv "$m.new" "$m"
        done
        # `windows = { workspace = true, features ... }` (phai-data): the version Studio's root gives it
        for d in $(sed -n 's/^\([a-z0-9_-]*\) *= *{ *workspace *= *true.*/\1/p' "$m"); do
            v=$(sed -n "s/^$d *= *\(\"[^\"]*\"\) *\$/\1/p" "$STUDIO/Cargo.toml" | head -1)
            [ -n "$v" ] || { echo "$c: Phai Studio's root gives no plain version of $d" >&2; exit 1; }
            sed "s/^$d *= *{ *workspace *= *true/$d = { version = $v/" "$m" > "$m.new"
            mv "$m.new" "$m"
        done
        # Studio's licence file is named from its root: from the crate it is two folders up
        awk '/^license-file\.workspace *= *true/ { print "license-file = \"../../LICENSE\""; next } { print }' "$m" > "$m.new"
        mv "$m.new" "$m"
        if grep -q 'workspace *= *true' "$m"; then
            echo "$c: a workspace key this script does not write out: $(grep -n 'workspace *= *true' "$m")" >&2
            exit 1
        fi
    done
fi

# phai-sql, the database: what builds it, as committed (its tests and lessons stay in its repository).
# Phai Studio's phai-data reads it as ../../../phai-sql, which from vendor/phai-studio/crates/X is here.
[ -z "$(git -C "$SQL" status --porcelain -- src Cargo.toml)" ] || echo "phai-sql has uncommitted changes: the committed one ($SQL_COMMIT) goes in"
mkdir -p "$WORK/vendor/phai-sql"
git -C "$SQL" archive --format=tar HEAD Cargo.toml src LICENSE LICENSES NOTICE | tar -x -C "$WORK/vendor/phai-sql"
no_dev "$WORK/vendor/phai-sql/Cargo.toml" > "$WORK/vendor/phai-sql/Cargo.toml.new"
mv "$WORK/vendor/phai-sql/Cargo.toml.new" "$WORK/vendor/phai-sql/Cargo.toml"

# the package's manifests point at vendor/ (the repository's own keep ../phai-os)
for m in $MEMBERS; do
    m="$m/Cargo.toml"
    if grep -q 'phai-os/crates/' "$WORK/$m"; then
        depth=$(dirname "$m" | awk -F/ '{ print ($0 == "." ? 0 : NF) }')
        up=$(awk -v n="$depth" 'BEGIN { s = ""; for (i = 0; i < n; i++) s = s "../"; print s }')
        sed "s|\"\\(\\.\\./\\)*phai-os/crates/|\"${up}vendor/phai-os/crates/|g" "$WORK/$m" > "$WORK/$m.new"
        mv "$WORK/$m.new" "$WORK/$m"
    fi
    if grep -q 'phai-studio/crates/' "$WORK/$m"; then
        depth=$(dirname "$m" | awk -F/ '{ print ($0 == "." ? 0 : NF) }')
        up=$(awk -v n="$depth" 'BEGIN { s = ""; for (i = 0; i < n; i++) s = s "../"; print s }')
        sed "s|\"\\(\\.\\./\\)*phai-studio/crates/|\"${up}vendor/phai-studio/crates/|g" "$WORK/$m" > "$WORK/$m.new"
        mv "$WORK/$m.new" "$WORK/$m"
    fi
    # phai-sql is read by phs-db alone, two folders down
    if grep -q '"[./]*/phai-sql"' "$WORK/$m"; then
        sed 's|"[./]*/phai-sql"|"../../vendor/phai-sql"|g' "$WORK/$m" > "$WORK/$m.new"
        mv "$WORK/$m.new" "$WORK/$m"
    fi
done

cat > "$WORK/vendor/README.md" <<EOF
# vendor/phai-os

phai-os's crates that PHS builds on, as phai-os's commit $OS_COMMIT has them (GPL-2.0-or-later,
LICENSE beside this file): $(echo $CRATES | sed 's/ /, /g'). In the repository they are read from ../phai-os,
the family's one copy; this source package (phai-phs $COMMIT) carries them so that
\`cargo build --offline --release\` works with nothing beside it. Fix them in phai-os, not here.
EOF
if [ -n "$SCRATES" ]; then
    cat >> "$WORK/vendor/README.md" <<EOF

# vendor/phai-studio

Phai Studio's crates that phai-os's crates, phs-db and phs-form read by path, as Studio's commit $STUDIO_COMMIT has them
(the Phai License 1.1 or GPL-2.0-or-later, at your choice: NOTICE, LICENSE and LICENSES/ beside this file): $(echo $SCRATES | sed 's/ /, /g'). Fix them in Phai Studio, not here.
EOF
fi
cat >> "$WORK/vendor/README.md" <<EOF

# vendor/phai-sql

Phai SQL, the database of a site (phs-db), as phai-sql's commit $SQL_COMMIT has it (the Phai License 1.1
or GPL-2.0-or-later, at your choice: NOTICE, LICENSE and LICENSES/ beside this file), without its tests. Fix it in phai-sql, not here.
EOF
printf 'phai-phs %s %s\nphai-os %s\n' "$VERSION" "$COMMIT" "$OS_COMMIT" > "$WORK/PACKAGE-VERSION"
printf 'phai-sql %s\n' "$SQL_COMMIT" >> "$WORK/PACKAGE-VERSION"
[ -z "$STUDIO_COMMIT" ] || printf 'phai-studio %s\n' "$STUDIO_COMMIT" >> "$WORK/PACKAGE-VERSION"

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
