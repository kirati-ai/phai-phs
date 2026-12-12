#!/bin/sh
# ภาษาไผ่ · PHS: install on any Linux in one go (Debian, Ubuntu, RHEL, Alpine, Arch, Phai Server).
# sh install.sh [path/to/phs]   (the static phs for this machine: phs-x86_64 or phs-aarch64 beside this file)
# Puts phs in /usr/bin, makes the user phs and /etc/phs, /var/lib/phs, /var/log/phs, and the service
# (systemd or OpenRC, whichever the machine has). Running it again updates phs and keeps the settings.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
arch=$(uname -m)
bin=${1:-"$here/phs-$arch"}
[ -f "$bin" ] || bin="$here/phs"
[ "$(id -u)" = 0 ] || { echo "phs: ต้องรันด้วย root / run as root"; exit 1; }
[ -f "$bin" ] || { echo "phs: ไม่มี $bin / no phs for $arch here"; exit 1; }

install -m 0755 "$bin" /usr/bin/phs.new && mv /usr/bin/phs.new /usr/bin/phs
if ! id phs >/dev/null 2>&1; then
    if command -v useradd >/dev/null 2>&1; then
        useradd --system --home-dir /var/lib/phs --shell /sbin/nologin phs
    else
        adduser -S -D -H -h /var/lib/phs -s /sbin/nologin phs
    fi
fi
mkdir -p /etc/phs/sites /var/lib/phs/sites /var/lib/phs/run /var/lib/phs/data /var/log/phs
[ -f /etc/phs/phs.toml ] || install -m 0644 "$here/phs.toml" /etc/phs/phs.toml
[ -f /etc/phs/sites/example.toml.off ] || install -m 0644 "$here/sites/example.toml" /etc/phs/sites/example.toml.off

if command -v systemctl >/dev/null 2>&1 && [ -d /run/systemd/system ]; then
    install -m 0644 "$here/phs.service" /etc/systemd/system/phs.service
    systemctl daemon-reload
    systemctl enable phs >/dev/null
    systemctl restart phs
    how="systemctl status phs"
elif command -v rc-service >/dev/null 2>&1; then
    install -m 0755 "$here/phs.openrc" /etc/init.d/phs
    rc-update add phs default >/dev/null
    rc-service phs restart
    how="rc-service phs status"
else
    echo "phs: ไม่พบ systemd หรือ OpenRC: รัน /usr/bin/phs serve เอง / no systemd or OpenRC: run phs serve yourself"
    how="phs serve"
fi
echo "phs $(/usr/bin/phs --version | cut -d' ' -f2) ติดตั้งแล้ว / installed ($how)"
echo "เว็บใหม่: phs pack (เครื่องที่เขียน) -> /var/lib/phs/sites/<ชื่อ>.phsa + /etc/phs/sites/<ชื่อ>.toml (ดู example.toml.off)"
