#!/bin/sh
# ภาษาไผ่ · PHS: the packages people download (docs/release.md step 8), from this folder as it is.
#
#   sh tools/installers.sh        builds phs (release) for each target whose standard library is here
#                                 and writes into out/package/:
#     phs-<version>-linux-x86_64.tar.gz    static phs (musl), install.sh, services, examples, LICENSE...
#     phs-<version>-linux-aarch64.tar.gz   the same for ARM64
#     phs-<version>-windows-x86_64.zip     phs.exe (C runtime inside), LICENSE, NOTICE, README
#     SHA256SUMS
#
# Nothing is downloaded (cargo --offline): a target whose standard library is missing is skipped and
# said. CARGO_TARGET_DIR is honoured (default: out/release-target, so a running `phs dev` keeps
# target/). Archives are made by Python's tarfile/zipfile with fixed modes, owners and times, so the
# same source gives the same bytes on Windows and Linux.
set -eu
cd "$(dirname "$0")/.."
VERSION=$(sed -n '/^\[workspace.package\]/,/^\[/s/^version *= *"\(.*\)"/\1/p' Cargo.toml)
OUT=out/package
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$(pwd)/out/release-target}"
mkdir -p "$OUT"
installed=$(rustup target list --installed 2>/dev/null || true)
built=""

for t in x86_64-unknown-linux-musl aarch64-unknown-linux-musl x86_64-pc-windows-msvc; do
    if ! printf '%s\n' "$installed" | grep -qx "$t"; then
        echo "phs: ข้าม $t: ไม่มี standard library ของมันในเครื่องนี้ / skipped $t: its standard library is not here"
        continue
    fi
    echo "phs: build $t"
    cargo build --offline --release -j "${JOBS:-3}" -p phs-cli --bin phs --target "$t"
    built="$built $t"
done

python - "$VERSION" "$OUT" "$CARGO_TARGET_DIR" $built <<'EOF'
import hashlib, io, os, sys, tarfile, zipfile
version, out, target, built = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4:]
when = 1797465600  # 2026-12-17 00:00 UTC: one time for every file, the same bytes each build
docs = ["LICENSE", "NOTICE", "README.md", "README.en.md"]
made = []

def add(tar, name, data, mode):
    info = tarfile.TarInfo(name)
    info.size, info.mode, info.mtime = len(data), mode, when
    info.uid = info.gid = 0
    info.uname = info.gname = "root"
    tar.addfile(info, io.BytesIO(data))

for t in built:
    if "linux" not in t:
        continue
    arch = t.split("-")[0]
    top = f"phs-{version}-linux-{arch}"
    path = os.path.join(out, top + ".tar.gz")
    files = [("phs", open(os.path.join(target, t, "release", "phs"), "rb").read(), 0o755),
             ("install.sh", open("packaging/install.sh", "rb").read(), 0o755)]
    for f in ["phs.service", "phs.openrc", "phs.toml", "nginx-phs.conf", "apache-phs.conf", "sites/example.toml"]:
        files.append((f, open(os.path.join("packaging", f), "rb").read(), 0o644))
    for f in docs:
        files.append((f, open(f, "rb").read(), 0o644))
    raw = io.BytesIO()
    with tarfile.open(fileobj=raw, mode="w", format=tarfile.USTAR_FORMAT) as tar:
        for d in [top, top + "/sites"]:
            info = tarfile.TarInfo(d)
            info.type, info.mode, info.mtime = tarfile.DIRTYPE, 0o755, when
            tar.addfile(info)
        for name, data, mode in files:
            add(tar, f"{top}/{name}", data, mode)
    import gzip
    with open(path, "wb") as f:
        f.write(gzip.compress(raw.getvalue(), compresslevel=9, mtime=when))
    made.append(path)

if "x86_64-pc-windows-msvc" in built:
    top = f"phs-{version}-windows-x86_64"
    path = os.path.join(out, top + ".zip")
    with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED) as z:
        for name, src in [("phs.exe", os.path.join(target, "x86_64-pc-windows-msvc", "release", "phs.exe"))] + [(f, f) for f in docs]:
            info = zipfile.ZipInfo(f"{top}/{name}", date_time=(2026, 12, 17, 0, 0, 0))
            info.compress_type = zipfile.ZIP_DEFLATED
            info.external_attr = 0o644 << 16
            z.writestr(info, open(src, "rb").read())
    made.append(path)

with open(os.path.join(out, "SHA256SUMS"), "w", newline="\n") as s:
    for p in made:
        h = hashlib.sha256(open(p, "rb").read()).hexdigest()
        s.write(f"{h}  {os.path.basename(p)}\n")
        print(f"{os.path.basename(p)}  {os.path.getsize(p):,} bytes  sha256 {h}")
EOF
