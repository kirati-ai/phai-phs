#!/bin/sh
# ภาษาไผ่ · PHS: install on any Linux in one go (Alpine, Phai OS, Debian, Ubuntu, Fedora, RHEL, Arch).
#
#   sh install.sh                 install, or upgrade in place (run again with a newer package)
#   sh install.sh --uninstall     take away what this script put; sites, data, logs and settings stay
#   sh install.sh --uninstall --purge   ... and /etc/phs, /var/lib/phs, /var/log/phs and the user phs too
#                                 (--purge alone is the same: it never installs)
#
# As root: phs goes to /usr/local/bin (or where an earlier install put it, /usr/bin on the first
# servers), the user phs (no login, no home of its own) is made, /etc/phs (phs.toml, sites/),
# /var/lib/phs and /var/log/phs are made, and the service for systemd or OpenRC, whichever the
# machine runs. Without root: phs goes to ~/.local/bin, for `phs new` and `phs dev`; no service.
# The source in src/ goes to share/phs/src beside phs's bin/ (/usr/local/share/phs/src,
# ~/.local/share/phs/src): `phs new` builds new sites on it.
# Settings are never written over: a newer example is put beside them as *.new.
# DESTDIR=/some/root: the files only, under that root, no user, no service started (for packages
# and tests).
#
# Upgrading: the new phs is written beside the old and renamed over it, then the running phs serve
# becomes the new one in its own process (phs serve upgrade): no site stops. An engine too old to do
# that (0.3.1 and before), or one that cannot, is restarted as a service: its sites stop and start
# again, and a visitor in that moment may be refused. Changed limits in the service's own file take
# effect at its next restart.
set -eu

here=$(cd "$(dirname "$0")" && pwd)
dest=${DESTDIR:-}
uninstall=0
purge=0
for a in "$@"; do
    case "$a" in
        --uninstall) uninstall=1 ;;
        --purge) purge=1; uninstall=1 ;;
        -h|--help) sed -n '2,17p' "$0"; exit 0 ;;
        *) echo "phs: ไม่รู้จัก $a / unknown option $a (--uninstall, --purge)"; exit 2 ;;
    esac
done

say() { printf '%s\n' "$*"; }

# root, or a DESTDIR (files laid out as root would have them)
if [ -n "$dest" ] || [ "$(id -u)" = 0 ]; then
    system=1
else
    system=0
fi

etc="$dest/etc/phs"
state="$dest/var/lib/phs"
logs="$dest/var/log/phs"
manifest="$state/.installed"

if [ "$system" = 1 ]; then
    # where phs is: an earlier install's place is kept, else /usr/local/bin
    if [ -f "$manifest" ] && grep -q '^bin ' "$manifest"; then
        bin="$dest$(sed -n 's/^bin //p' "$manifest" | head -n 1)"
    elif [ -f "$dest/usr/bin/phs" ] && [ ! -f "$dest/usr/local/bin/phs" ]; then
        bin="$dest/usr/bin/phs"
    else
        bin="$dest/usr/local/bin/phs"
    fi
else
    bin="$HOME/.local/bin/phs"
fi
shown_bin=${bin#"$dest"}

has_systemd() { [ -z "$dest" ] && command -v systemctl >/dev/null 2>&1 && [ -d /run/systemd/system ]; }
has_openrc() { [ -z "$dest" ] && command -v rc-service >/dev/null 2>&1; }

# ---- uninstall ------------------------------------------------------------------------------
if [ "$uninstall" = 1 ]; then
    if [ "$system" = 1 ]; then
        if has_systemd && [ -f /etc/systemd/system/phs.service ]; then
            systemctl disable --now phs >/dev/null 2>&1 || true
        elif has_openrc && [ -f /etc/init.d/phs ]; then
            rc-service phs stop >/dev/null 2>&1 || true
            rc-update del phs default >/dev/null 2>&1 || true
        fi
        # only what this script put (its list), never a file someone else made
        if [ -f "$manifest" ]; then
            sed -n 's/^file //p' "$manifest" | while IFS= read -r f; do rm -f "$dest$f"; done
        fi
        rm -f "$dest/etc/systemd/system/phs.service" "$dest/etc/init.d/phs" "$bin"
        rm -rf "$(dirname "$(dirname "$bin")")/share/phs/src"
        rmdir "$(dirname "$(dirname "$bin")")/share/phs" 2>/dev/null || true
        if has_systemd; then systemctl daemon-reload || true; fi
        rm -f "$manifest"
        if [ "$purge" = 1 ]; then
            rm -rf "$etc" "$state" "$logs"
            if [ -z "$dest" ] && id phs >/dev/null 2>&1; then
                if command -v userdel >/dev/null 2>&1; then userdel phs 2>/dev/null || true; else deluser phs 2>/dev/null || true; fi
            fi
            say "phs: เอาออกหมดแล้ว รวมเว็บ ข้อมูล และค่าตั้ง / removed, sites, data and settings too"
        else
            rmdir "$etc/examples" 2>/dev/null || true
            say "phs: เอาออกแล้ว เว็บ ข้อมูล และค่าตั้งยังอยู่ใน /etc/phs /var/lib/phs /var/log/phs (--purge เอาออกด้วย)"
            say "phs: removed; sites, data and settings stay in /etc/phs /var/lib/phs /var/log/phs (--purge takes them too)"
        fi
    else
        rm -f "$bin"
        rm -rf "$HOME/.local/share/phs/src"
        rmdir "$HOME/.local/share/phs" 2>/dev/null || true
        say "phs: เอา $bin ออกแล้ว / removed $bin"
    fi
    exit 0
fi

# ---- install --------------------------------------------------------------------------------
arch=$(uname -m)
src="$here/phs"
[ -f "$src" ] || src="$here/phs-$arch"
[ -f "$src" ] || { say "phs: ไม่มีตัว phs ข้างสคริปต์นี้ / no phs beside this script"; exit 1; }

mkdir -p "$(dirname "$bin")"
# beside the old one, then renamed over it: a running phs keeps the copy it started from
cp "$src" "$bin.new"
chmod 0755 "$bin.new"
mv -f "$bin.new" "$bin"

# the source a new site builds on (`phs new` finds it at ../share/phs/src from phs's folder): a new
# one in full each time, an older one never mixed in
share="$(dirname "$(dirname "$bin")")/share/phs"
if [ -d "$here/src/crates/phs" ]; then
    mkdir -p "$share"
    rm -rf "$share/src.new"
    cp -R "$here/src" "$share/src.new"
    rm -rf "$share/src"
    mv "$share/src.new" "$share/src"
fi

if [ "$system" = 0 ]; then
    say "phs $("$bin" --version 2>/dev/null | cut -d' ' -f2) ติดตั้งที่ $bin / installed at $bin"
    case ":$PATH:" in *":$HOME/.local/bin:"*) ;; *) say "phs: เพิ่ม ~/.local/bin ใน PATH / add ~/.local/bin to PATH: export PATH=\"\$HOME/.local/bin:\$PATH\"" ;; esac
    say "เริ่มเว็บแรก / a first site: phs new shop && cd shop && phs dev"
    say "ติดตั้งเป็นบริการของเครื่อง: รันสคริปต์นี้ด้วย root / to serve sites as a service, run this script as root"
    exit 0
fi

# the user the sites run as: no login, no home of its own
if [ -z "$dest" ] && ! id phs >/dev/null 2>&1; then
    if command -v useradd >/dev/null 2>&1; then
        useradd --system --home-dir /var/lib/phs --no-create-home --shell /sbin/nologin phs
    else
        addgroup -S phs 2>/dev/null || true
        adduser -S -D -H -h /var/lib/phs -s /sbin/nologin -G phs phs
    fi
fi

# folders: settings readable by all (a site's own .toml is 0600, phs serve checks it), the state
# and logs root's; phs serve gives each site its own folders and user beneath them
mkdir -p "$etc/sites" "$etc/examples" "$state/sites" "$state/run" "$state/data" "$logs"
chmod 0755 "$etc" "$etc/examples" "$state" "$state/data"
chmod 0750 "$etc/sites" "$state/sites" "$logs"
chmod 0711 "$state/run"

: > "$manifest.tmp"
echo "bin $shown_bin" >> "$manifest.tmp"

# a file of settings: put when missing, else the newer one beside it as .new (never written over)
put_conf() { # src dst mode
    if [ ! -f "$2" ]; then
        cp "$1" "$2"
        chmod "$3" "$2"
    elif ! cmp -s "$1" "$2"; then
        cp "$1" "$2.new"
        chmod "$3" "$2.new"
    fi
}
put_conf "$here/phs.toml" "$etc/phs.toml" 0644
put_conf "$here/sites/example.toml" "$etc/sites/example.toml.off" 0600
# examples for the web server in front (HTTPS stays with it), and the licence: copied by hand,
# never enabled here
for f in nginx-phs.conf apache-phs.conf LICENSE NOTICE PHS-runtime-exception.txt; do
    if [ -f "$here/$f" ]; then
        cp "$here/$f" "$etc/examples/$f"
        chmod 0644 "$etc/examples/$f"
        echo "file /etc/phs/examples/$f" >> "$manifest.tmp"
    fi
done

# the running engine becomes the new phs; no: it is not running, or cannot (phs says why)
take_over() {
    "$bin" serve upgrade --config /etc/phs
}

how="$shown_bin serve --config /etc/phs"
if [ -n "$dest" ]; then
    # packages and tests: both services laid out, nothing started
    mkdir -p "$dest/etc/systemd/system" "$dest/etc/init.d"
    sed "s#/usr/bin/phs#$shown_bin#g" "$here/phs.service" > "$dest/etc/systemd/system/phs.service"
    sed "s#/usr/bin/phs#$shown_bin#g" "$here/phs.openrc" > "$dest/etc/init.d/phs"
    chmod 0644 "$dest/etc/systemd/system/phs.service"
    chmod 0755 "$dest/etc/init.d/phs"
elif has_systemd; then
    sed "s#/usr/bin/phs#$shown_bin#g" "$here/phs.service" > /etc/systemd/system/phs.service
    chmod 0644 /etc/systemd/system/phs.service
    systemctl daemon-reload
    systemctl enable phs >/dev/null
    take_over || systemctl restart phs
    how="systemctl status phs"
elif has_openrc; then
    sed "s#/usr/bin/phs#$shown_bin#g" "$here/phs.openrc" > /etc/init.d/phs
    chmod 0755 /etc/init.d/phs
    rc-update add phs default >/dev/null
    take_over || rc-service phs restart
    how="rc-service phs status"
else
    say "phs: ไม่พบ systemd หรือ OpenRC: เริ่มเองด้วย / no systemd or OpenRC: start it with"
    say "     $shown_bin serve --config /etc/phs"
fi
mv -f "$manifest.tmp" "$manifest"
chmod 0644 "$manifest"

v=$("$bin" --version 2>/dev/null | cut -d' ' -f2 || true)
say "phs ${v:-?} ติดตั้งแล้ว / installed: $shown_bin ($how)"
say "เว็บใหม่: phs pack (เครื่องที่เขียน) แล้ววาง /var/lib/phs/sites/<ชื่อ>.phsa และ /etc/phs/sites/<ชื่อ>.toml (ดู example.toml.off)"
say "a new site: phs pack (where it is written), then /var/lib/phs/sites/<name>.phsa and /etc/phs/sites/<name>.toml (see example.toml.off)"
say "ด้านหน้า (HTTPS): ตัวอย่างของ nginx และ Apache อยู่ใน /etc/phs/examples / in front (HTTPS): nginx and Apache examples in /etc/phs/examples"
