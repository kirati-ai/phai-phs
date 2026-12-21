#!/bin/sh
# Checks packaging/install.sh without root and without touching this machine: everything under a
# scratch DESTDIR, with a stand-in phs. Install, install again over it (an upgrade: settings kept,
# a newer example beside them as .new, the binary replaced), uninstall (settings, sites, data kept),
# uninstall --purge (all gone). Modes are checked where the filesystem keeps them (not on Windows).
#   sh tools/test-install.sh
set -eu
cd "$(dirname "$0")/.."
work=$(mktemp -d 2>/dev/null || echo "${TMPDIR:-/tmp}/phs-install-test-$$")
mkdir -p "$work/pkg/sites" "$work/root"
trap 'rm -rf "$work"' EXIT
fail() { echo "FAIL: $*"; exit 1; }

for f in install.sh phs.service phs.openrc phs.toml nginx-phs.conf apache-phs.conf sites/example.toml; do
    cp "packaging/$f" "$work/pkg/$f"
done
cp LICENSE NOTICE LICENSES/PHS-runtime-exception.txt "$work/pkg/"
printf '#!/bin/sh\necho "phs 9.9.1"\n' > "$work/pkg/phs"
chmod 0755 "$work/pkg/phs"
# the source new sites build on (a stand-in)
mkdir -p "$work/pkg/src/crates/phs"
echo '[package]' > "$work/pkg/src/crates/phs/Cargo.toml"

R="$work/root"
DESTDIR="$R" sh "$work/pkg/install.sh" > "$work/out1.txt"
[ -x "$R/usr/local/bin/phs" ] || fail "phs not in /usr/local/bin"
"$R/usr/local/bin/phs" | grep -q 9.9.1 || fail "the phs installed is not the one given"
for d in etc/phs/sites var/lib/phs/sites var/lib/phs/run var/lib/phs/data var/log/phs; do [ -d "$R/$d" ] || fail "no $d"; done
for f in etc/phs/phs.toml etc/phs/sites/example.toml.off etc/phs/examples/nginx-phs.conf etc/phs/examples/LICENSE etc/systemd/system/phs.service etc/init.d/phs var/lib/phs/.installed; do
    [ -f "$R/$f" ] || fail "no $f"
done
[ -f "$R/usr/local/share/phs/src/crates/phs/Cargo.toml" ] || fail "the source is not in /usr/local/share/phs/src"
grep -q 'ExecStart=/usr/local/bin/phs serve' "$R/etc/systemd/system/phs.service" || fail "the service does not start /usr/local/bin/phs"
grep -q 'command="/usr/local/bin/phs"' "$R/etc/init.d/phs" || fail "OpenRC does not start /usr/local/bin/phs"
# OpenRC makes the folders again on every start: with install.sh's modes, never wider
grep -q 'checkpath -d -m 0711 /var/lib/phs/run' "$R/etc/init.d/phs" && grep -q 'checkpath -d -m 0750 /var/lib/phs/sites /var/log/phs' "$R/etc/init.d/phs" || fail "OpenRC's folder modes"
! grep -Eq 'checkpath -d -m 07[0-9]5 .*(/run|/var/log/phs)' "$R/etc/init.d/phs" || fail "OpenRC opens run or the logs"
case "$(uname -s)" in
    MINGW*|MSYS*|CYGWIN*) ;;
    *)
        mode() { stat -c %a "$1" 2>/dev/null || stat -f %Lp "$1"; }
        [ "$(mode "$R/usr/local/bin/phs")" = 755 ] || fail "phs mode"
        [ "$(mode "$R/etc/phs/sites")" = 750 ] || fail "sites mode"
        [ "$(mode "$R/etc/phs/sites/example.toml.off")" = 600 ] || fail "example.toml mode"
        [ "$(mode "$R/var/lib/phs/run")" = 711 ] || fail "run mode"
        ;;
esac

# an upgrade: the owner's settings stay, the newer example goes beside them, phs is replaced
echo '# mine' >> "$R/etc/phs/phs.toml"
echo 'site' > "$R/var/lib/phs/sites/shop.phsa"
printf '#!/bin/sh\necho "phs 9.9.2"\n' > "$work/pkg/phs"
DESTDIR="$R" sh "$work/pkg/install.sh" > "$work/out2.txt"
grep -q '# mine' "$R/etc/phs/phs.toml" || fail "the settings were written over"
[ -f "$R/etc/phs/phs.toml.new" ] || fail "no phs.toml.new beside the changed settings"
"$R/usr/local/bin/phs" | grep -q 9.9.2 || fail "phs was not upgraded"
[ ! -f "$R/usr/local/bin/phs.new" ] || fail "phs.new left behind"
# the newer source replaces the older in full: nothing of the old one stays
echo old > "$R/usr/local/share/phs/src/stale.txt"
DESTDIR="$R" sh "$work/pkg/install.sh" > /dev/null
[ ! -e "$R/usr/local/share/phs/src/stale.txt" ] && [ ! -e "$R/usr/local/share/phs/src.new" ] || fail "the old source mixed with the new"

# an earlier server's /usr/bin/phs is upgraded where it is
R2="$work/root2"
mkdir -p "$R2/usr/bin"
cp "$work/pkg/phs" "$R2/usr/bin/phs"
DESTDIR="$R2" sh "$work/pkg/install.sh" > /dev/null
[ ! -f "$R2/usr/local/bin/phs" ] && grep -q 'ExecStart=/usr/bin/phs' "$R2/etc/systemd/system/phs.service" || fail "the /usr/bin install moved"

# uninstall: what it put goes; sites, data, settings stay
DESTDIR="$R" sh "$work/pkg/install.sh" --uninstall > /dev/null
[ ! -f "$R/usr/local/bin/phs" ] || fail "phs left after uninstall"
[ ! -f "$R/etc/systemd/system/phs.service" ] && [ ! -f "$R/etc/init.d/phs" ] || fail "a service left"
[ ! -f "$R/etc/phs/examples/nginx-phs.conf" ] || fail "an example left"
[ ! -e "$R/usr/local/share/phs" ] || fail "the source left after uninstall"
[ -f "$R/etc/phs/phs.toml" ] && [ -f "$R/var/lib/phs/sites/shop.phsa" ] || fail "settings or sites were taken"

# purge: all gone
DESTDIR="$R" sh "$work/pkg/install.sh" --uninstall --purge > /dev/null
[ ! -e "$R/etc/phs" ] && [ ! -e "$R/var/lib/phs" ] && [ ! -e "$R/var/log/phs" ] || fail "purge left something"
# --purge alone is the same, never an install (it installed again before, found 2026-12-18)
DESTDIR="$R" sh "$work/pkg/install.sh" > /dev/null
DESTDIR="$R" sh "$work/pkg/install.sh" --purge > /dev/null
[ ! -e "$R/usr/local/bin/phs" ] && [ ! -e "$R/etc/phs" ] && [ ! -e "$R/var/lib/phs" ] || fail "--purge alone did not take it all"

# a person without root: ~/.local/bin only
HOME="$work/home" sh -c 'unset DESTDIR; [ "$(id -u)" = 0 ] && exit 0; sh "$1/pkg/install.sh" > "$1/out3.txt"; [ -x "$HOME/.local/bin/phs" ] && [ -f "$HOME/.local/share/phs/src/crates/phs/Cargo.toml" ] || exit 1; sh "$1/pkg/install.sh" --uninstall > /dev/null; [ ! -f "$HOME/.local/bin/phs" ] && [ ! -e "$HOME/.local/share/phs" ]' _ "$work" || fail "the install for one person"

echo "install.sh: ok (install, upgrade, the source replaced whole, /usr/bin kept, uninstall, purge, one person)"
