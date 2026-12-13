//! `site.phsa`: a whole site in one file, to copy to the machine that runs it (docs/blueprint.md
//! 3.1). A ustar archive (POSIX, phai-tar), so any `tar tf` can look inside:
//!
//! - `phsa.toml`: `format = 1`, `name`, `arch` and `os` it runs on, `built` (seconds since 1970),
//!   `build` (the site's BUILD id) and `pages` (its pages, percent-encoded, a space between)
//! - `site`: the site's program (`site.exe` when unpacked on Windows)
//! - `public/...`: the site's files as they are
//!
//! Unpacking refuses whatever could land outside its folder (`..`, a leading `/`, `\`, links) and
//! writes into a new folder that is renamed into place only when whole: a machine that stops
//! half way leaves no half site.

use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use crate::conf::{quote, Conf};

pub const FORMAT: i64 = 1;

/// What `phsa.toml` says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Info {
    pub name: String,
    pub arch: String,
    pub os: String,
    pub built: i64,
    /// The site's `BUILD` id (phs::Build), empty in a `.phsa` made before it was written.
    pub build: String,
    /// The pages that take no part from the path (`/`, `/manual/install`), percent-encoded: what
    /// `phs serve` asks a new version for before it swaps. Empty in an older `.phsa`: `/` alone.
    pub pages: Vec<String>,
}

impl Info {
    /// Whether this machine can run it.
    pub fn runs_here(&self) -> Result<(), String> {
        if self.arch != std::env::consts::ARCH || self.os != std::env::consts::OS {
            return Err(format!(
                "{} ทำไว้สำหรับ {}-{} แต่เครื่องนี้เป็น {}-{}: build ใหม่ด้วย phs pack --target / built for {}-{}, this machine is {}-{}",
                self.name,
                self.arch,
                self.os,
                std::env::consts::ARCH,
                std::env::consts::OS,
                self.arch,
                self.os,
                std::env::consts::ARCH,
                std::env::consts::OS
            ));
        }
        Ok(())
    }
}

/// `x86_64-unknown-linux-musl` → (`x86_64`, `linux`).
pub fn arch_os(target: &str) -> (String, String) {
    let parts: Vec<&str> = target.split('-').collect();
    let arch = parts.first().copied().unwrap_or("").to_string();
    let os = ["linux", "windows", "macos", "freebsd", "netbsd", "openbsd"]
        .into_iter()
        .find(|o| parts.contains(o) || (*o == "macos" && parts.contains(&"darwin")))
        .unwrap_or("")
        .to_string();
    (arch, os)
}

fn file_header(path: &str, size: u64, mode: u32) -> phai_tar::Header {
    let mut h = phai_tar::Header::new(path.as_bytes().to_vec(), phai_tar::Kind::File);
    h.size = size;
    h.mode = mode;
    h.mtime = now();
    h
}

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Writes `out` from the site's program and its `public/`.
pub fn pack(root: &Path, program: &Path, info: &Info, out: &Path) -> Result<u64, String> {
    let tmp = out.with_extension("phsa.part");
    let made = (|| -> io::Result<()> {
        let f = io::BufWriter::new(fs::File::create(&tmp)?);
        let mut w = phai_tar::Writer::new(f);
        let bin = fs::read(program)?;
        // what it was made from and what was made, so a build again can be compared (p4)
        let toml = format!(
            "# ภาษาไผ่ · PHS site archive\nformat = {FORMAT}\nname = {}\narch = {}\nos = {}\nbuilt = {}\nbuild = {}\npages = {}\nsource_sha256 = {}\nprogram_sha256 = {}\n",
            quote(&info.name),
            quote(&info.arch),
            quote(&info.os),
            info.built,
            quote(&info.build),
            quote(&info.pages.join(" ")),
            quote(&source_hash(root)?),
            quote(&hex(&phai_crypto::Sha256::digest(&bin)))
        );
        w.member(&file_header("phsa.toml", toml.len() as u64, 0o644), toml.as_bytes())?;
        w.member(&file_header("site", bin.len() as u64, 0o755), &bin)?;
        let public = root.join("public");
        if public.is_dir() {
            let mut files = Vec::new();
            walk(&public, &mut files)?;
            files.sort();
            for f in files {
                let rel = f.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
                let data = fs::read(&f)?;
                w.member(&file_header(&rel, data.len() as u64, 0o644), &data).map_err(|e| io::Error::new(e.kind(), format!("{rel}: {e}")))?;
            }
        }
        let mut f = w.finish()?;
        f.flush()?;
        f.into_inner().map_err(|e| e.into_error())?.sync_all()
    })();
    if let Err(e) = made {
        let _ = fs::remove_file(&tmp);
        return Err(format!("{}: {e}", out.display()));
    }
    fs::rename(&tmp, out).map_err(|e| format!("{}: {e}", out.display()))?;
    Ok(fs::metadata(out).map(|m| m.len()).unwrap_or(0))
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// SHA-256 over the site's sources: each file's path, its length and its bytes, in path order
/// (Cargo.toml, Cargo.lock, and every file under src/, pages/, layouts/, parts/, public/).
pub fn source_hash(root: &Path) -> io::Result<String> {
    let mut files = Vec::new();
    for top in ["src", "pages", "layouts", "parts", "public"] {
        let d = root.join(top);
        if d.is_dir() {
            walk(&d, &mut files)?;
        }
    }
    for f in ["Cargo.toml", "Cargo.lock"] {
        if root.join(f).is_file() {
            files.push(root.join(f));
        }
    }
    let mut named: Vec<(String, PathBuf)> = files.into_iter().map(|f| (f.strip_prefix(root).unwrap_or(&f).to_string_lossy().replace('\\', "/"), f)).collect();
    named.sort();
    let mut h = phai_crypto::Sha256::new();
    for (name, f) in named {
        let data = fs::read(&f)?;
        h.update(name.as_bytes());
        h.update(&[0]);
        h.update(&(data.len() as u64).to_be_bytes());
        h.update(&data);
    }
    Ok(hex(&h.finish()))
}

/// The id `phs build` writes as the site's `BUILD` (phs::Build): the first 12 hex of SHA-256 over
/// what the site is made of, as [`source_hash`], without the files phs writes from it (they hold
/// the id: `phs_site.rs`, `*_page.rs`, `*_part.rs`) and with phs's own version (a new phs makes
/// another program from the same pages). The same files give the same id on any machine.
pub fn build_id(root: &Path) -> io::Result<String> {
    let mut files = Vec::new();
    for top in ["src", "pages", "layouts", "parts", "public"] {
        let d = root.join(top);
        if d.is_dir() {
            walk(&d, &mut files)?;
        }
    }
    for f in ["Cargo.toml", "Cargo.lock"] {
        if root.join(f).is_file() {
            files.push(root.join(f));
        }
    }
    let generated = |n: &str| {
        let base = n.rsplit('/').next().unwrap_or(n);
        base == "phs_site.rs" || base.ends_with("_page.rs") || base.ends_with("_part.rs") || base.starts_with('.') || base.ends_with(".phs-tmp")
    };
    // by name, each once: a file reached two ways is counted once
    let mut named: std::collections::BTreeMap<String, PathBuf> = std::collections::BTreeMap::new();
    for f in files {
        let n = f.strip_prefix(root).unwrap_or(&f).to_string_lossy().replace('\\', "/");
        if !generated(&n) {
            named.insert(n, f);
        }
    }
    // what the program is also made of, outside the folder: files its own code takes in whole
    // (`include_str!("../../CHANGELOG.md")`) and the crates it uses by path, with theirs (a change
    // there changes the program, so the id; the owner, 2026-12-13, after a CHANGELOG change kept
    // the id). Named by the path written, so the id is the same on every machine.
    let own: Vec<(String, PathBuf)> = named.iter().filter(|(n, _)| n.ends_with(".rs")).map(|(n, f)| (n.clone(), f.clone())).collect();
    for (n, f) in own {
        let text = fs::read_to_string(&f).unwrap_or_default();
        for inc in included(&text) {
            let dir = n.rsplit_once('/').map_or("", |(d, _)| d);
            let name = tidy(&format!("{dir}/{inc}"));
            let file = root.join(&name);
            if file.is_file() {
                named.entry(name).or_insert(file);
            }
        }
    }
    let mut crates = vec![String::new()];
    let mut seen = std::collections::BTreeSet::new();
    while let Some(c) = crates.pop() {
        if seen.len() >= 64 {
            break;
        }
        let toml = fs::read_to_string(root.join(&c).join("Cargo.toml")).unwrap_or_default();
        for dep in path_deps(&toml) {
            let d = if Path::new(&dep).is_absolute() { dep } else { tidy(&if c.is_empty() { dep } else { format!("{c}/{dep}") }) };
            if !seen.insert(d.clone()) || !root.join(&d).join("Cargo.toml").is_file() {
                continue;
            }
            let mut fs_ = vec![root.join(&d).join("Cargo.toml")];
            if root.join(&d).join("src").is_dir() {
                walk(&root.join(&d).join("src"), &mut fs_)?;
            }
            for f in fs_ {
                let rel = f.strip_prefix(root.join(&d)).unwrap_or(&f).to_string_lossy().replace('\\', "/");
                named.entry(format!("{d}/{rel}")).or_insert(f);
            }
            crates.push(d);
        }
    }
    let mut h = phai_crypto::Sha256::new();
    h.update(concat!("phs ", env!("CARGO_PKG_VERSION")).as_bytes());
    h.update(&[0]);
    for (name, f) in named {
        let data = fs::read(&f)?;
        h.update(name.as_bytes());
        h.update(&[0]);
        h.update(&(data.len() as u64).to_be_bytes());
        h.update(&data);
    }
    Ok(hex(&h.finish())[..12].to_string())
}

/// The paths in `include_str!("...")` and `include_bytes!("...")` of a Rust file (plain strings).
fn included(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for mac in ["include_str!(\"", "include_bytes!(\""] {
        let mut rest = text;
        while let Some(i) = rest.find(mac) {
            rest = &rest[i + mac.len()..];
            if let Some(end) = rest.find('"') {
                let p = &rest[..end];
                if !p.contains('\\') && !p.is_empty() {
                    out.push(p.to_string());
                }
            }
        }
    }
    out
}

/// The `path = "..."` of a Cargo.toml's dependencies (not those only for tests).
fn path_deps(toml: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut deps = false;
    for l in toml.lines() {
        let t = l.trim();
        if t.starts_with('[') {
            deps = t.contains("dependencies") && !t.contains("dev-dependencies");
            continue;
        }
        if !deps {
            continue;
        }
        let mut rest = t;
        while let Some(i) = rest.find("path") {
            let after = rest[i + 4..].trim_start();
            let before_ok = i == 0 || !rest.as_bytes()[i - 1].is_ascii_alphanumeric() && rest.as_bytes()[i - 1] != b'_';
            if let (true, Some(v)) = (before_ok, after.strip_prefix('=').map(str::trim_start).and_then(|v| v.strip_prefix('"'))) {
                if let Some(end) = v.find('"') {
                    out.push(v[..end].replace('\\', "/"));
                }
            }
            rest = &rest[i + 4..];
        }
    }
    out
}

/// A relative path with `.` and `a/..` taken out, written with `/` (`../` at the start stays).
fn tidy(p: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for s in p.split(['/', '\\']) {
        match s {
            "" | "." => {}
            ".." if parts.last().is_some_and(|l| *l != "..") => {
                parts.pop();
            }
            s => parts.push(s),
        }
    }
    parts.join("/")
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) -> io::Result<()> {
    for e in fs::read_dir(dir)? {
        let e = e?;
        let t = e.file_type()?;
        if t.is_dir() {
            walk(&e.path(), out)?;
        } else if t.is_file() {
            out.push(e.path());
        }
        // links are left out: what they point to may be anywhere
    }
    Ok(())
}

/// A member's name as a path under the folder, or why it may not be one.
fn safe_name(raw: &[u8]) -> Result<PathBuf, String> {
    let name = std::str::from_utf8(raw).map_err(|_| "a name that is not UTF-8".to_string())?;
    let bad = name.is_empty()
        || name.starts_with('/')
        || name.contains('\\')
        || name.contains('\0')
        || name.contains(':')
        || name.split('/').any(|p| p.is_empty() || p == "." || p == "..");
    if bad {
        return Err(format!("{name:?} อาจไปอยู่นอกโฟลเดอร์ / may land outside the folder"));
    }
    Ok(name.split('/').collect())
}

/// Reads only `phsa.toml`.
pub fn read_info(phsa: &Path) -> Result<Info, String> {
    let f = fs::File::open(phsa).map_err(|e| format!("{}: {e}", phsa.display()))?;
    let mut r = phai_tar::Reader::new(io::BufReader::new(f));
    let mut h = r.next_header().map_err(|e| format!("{}: {e}", phsa.display()))?.ok_or("ไฟล์ว่าง / an empty archive")?;
    // a signed one has its signature first (sign.rs)
    if h.path == b"phsa.sig" {
        h = r.next_header().map_err(|e| format!("{}: {e}", phsa.display()))?.ok_or("ไฟล์ว่าง / an empty archive")?;
    }
    if h.path != b"phsa.toml" || h.size > 64 * 1024 {
        return Err(format!("{}: ไม่ใช่ .phsa (ไม่มี phsa.toml ก่อน) / not a .phsa", phsa.display()));
    }
    let mut text = String::new();
    r.read_to_string(&mut text).map_err(|e| e.to_string())?;
    info_of(&text, &phsa.display().to_string())
}

fn info_of(text: &str, file: &str) -> Result<Info, String> {
    let c = Conf::parse(text, file)?;
    let format = c.int("format")?.unwrap_or(0);
    if format < 1 || format > FORMAT {
        return Err(format!("{file}: .phsa รุ่น {format} ใหม่กว่า phs นี้ (รู้จักถึงรุ่น {FORMAT}): อัปเดต phs / format {format} is newer than this phs"));
    }
    let need = |k: &str| c.str(k).and_then(|v| v.ok_or(format!("{file}: ไม่มี {k} / no {k}")));
    // a page is a path, percent-encoded by pack: anything else is left out, never asked for
    let pages = c.str("pages")?.unwrap_or_default().split(' ').filter(|p| page_path_ok(p)).take(PAGES_MOST).map(String::from).collect();
    Ok(Info { name: need("name")?, arch: need("arch")?, os: need("os")?, built: c.int("built")?.unwrap_or(0), build: c.str("build")?.unwrap_or_default(), pages })
}

/// The most pages a `.phsa` lists: a new version is asked for each before it swaps.
pub const PAGES_MOST: usize = 2000;

/// A page as `pages` holds it: `/` then only what a URL path may hold unescaped (`%XX` for the
/// rest), so it goes into a request line as it is.
pub fn page_path_ok(p: &str) -> bool {
    p.starts_with('/') && p.len() <= 2048 && p.bytes().all(|b| b.is_ascii_alphanumeric() || b"/-._~%".contains(&b)) && !p.split('/').any(|s| s == "." || s == "..")
}

/// A page's route as a path for `pages`: `["manual", "ติดตั้ง"]` → `/manual/%E0%B8%95...`.
pub fn page_path(route: &[String]) -> String {
    let mut out = String::new();
    for part in route {
        out.push('/');
        for b in part.bytes() {
            if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
                out.push(b as char);
            } else {
                out.push_str(&format!("%{b:02X}"));
            }
        }
    }
    if out.is_empty() {
        out.push('/');
    }
    out
}

/// Unpacks into `dest` (which must not exist), through a folder beside it.
pub fn unpack(phsa: &Path, dest: &Path) -> Result<Info, String> {
    let tmp = dest.with_extension("part");
    let _ = fs::remove_dir_all(&tmp);
    let done = unpack_into(phsa, &tmp);
    match done {
        Ok(info) => {
            fs::rename(&tmp, dest).map_err(|e| format!("{}: {e}", dest.display()))?;
            Ok(info)
        }
        Err(e) => {
            let _ = fs::remove_dir_all(&tmp);
            Err(e)
        }
    }
}

/// The site's program in an unpacked folder.
pub fn program(dir: &Path) -> PathBuf {
    dir.join(if cfg!(windows) { "site.exe" } else { "site" })
}

fn unpack_into(phsa: &Path, dir: &Path) -> Result<Info, String> {
    let at = |e: &dyn std::fmt::Display| format!("{}: {e}", phsa.display());
    fs::create_dir_all(dir).map_err(|e| at(&e))?;
    let f = fs::File::open(phsa).map_err(|e| at(&e))?;
    let mut r = phai_tar::Reader::new(io::BufReader::new(f));
    let mut info = None;
    let mut has_site = false;
    let mut total = 0u64;
    let mut members = 0u32;
    let mut first_member = true;
    while let Some(h) = r.next_header().map_err(|e| at(&e))? {
        let rel = safe_name(&h.path).map_err(|e| at(&e))?;
        // the signature, checked before unpacking (sign.rs), only ever as the first member
        let was_first = std::mem::replace(&mut first_member, false);
        if h.path == b"phsa.sig" {
            if was_first {
                continue;
            }
            return Err(at(&"phsa.sig ต้องอยู่ก่อนทุกอย่าง / phsa.sig must come first"));
        }
        members += 1;
        if members > 200_000 {
            return Err(at(&"มีสมาชิกเกิน 200,000 / over 200,000 members"));
        }
        match h.kind {
            // a folder only where files may be: public/ and below (Fable's review F-15); others
            // were made wherever the archive said, and not counted
            phai_tar::Kind::Directory => {
                let first = rel.components().next().map(|c| c.as_os_str().to_string_lossy().into_owned()).unwrap_or_default();
                if first != "public" {
                    return Err(at(&format!("{} ไม่ใช่ส่วนของ .phsa / not part of a .phsa", rel.display())));
                }
                fs::create_dir_all(dir.join(&rel)).map_err(|e| at(&e))?;
                continue;
            }
            phai_tar::Kind::File => {}
            _ => return Err(at(&format!("{} ไม่ใช่ไฟล์ธรรมดา (link) / not a plain file", rel.display()))),
        }
        total = total.checked_add(h.size).ok_or_else(|| at(&"ขนาดไฟล์ใน .phsa ล้น / archive size overflow"))?;
        if total > 4 << 30 {
            return Err(at(&"ใหญ่เกิน 4 GiB / over 4 GiB"));
        }
        let first = rel.components().next().map(|c| c.as_os_str().to_string_lossy().into_owned()).unwrap_or_default();
        let target = match (first.as_str(), rel.components().count()) {
            ("phsa.toml", 1) => {
                // one phsa.toml, read whole: read_info reads the first, so a second one (or one cut
                // at 64 KiB) could say one name to `phs status` and another to the unpacking
                if info.is_some() {
                    return Err(at(&"มี phsa.toml ซ้ำใน .phsa / duplicate phsa.toml"));
                }
                if h.size > 64 * 1024 {
                    return Err(at(&"phsa.toml ใหญ่เกิน 64 KiB / phsa.toml exceeds 64 KiB"));
                }
                let mut text = String::new();
                (&mut r).take(h.size).read_to_string(&mut text).map_err(|e| at(&e))?;
                info = Some(info_of(&text, &phsa.display().to_string())?);
                continue;
            }
            ("site", 1) => {
                if has_site {
                    return Err(at(&"มีโปรแกรม site ซ้ำใน .phsa / duplicate site program"));
                }
                has_site = true;
                program(dir)
            }
            ("public", n) if n > 1 => dir.join(&rel),
            _ => return Err(at(&format!("{} ไม่ใช่ส่วนของ .phsa / not part of a .phsa", rel.display()))),
        };
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|e| at(&e))?;
        }
        // a name met twice (or twice once Windows folds its case) is refused, not written over:
        // the folder is new, so whatever is there came from this archive
        let mut out = fs::OpenOptions::new().write(true).create_new(true).open(&target).map_err(|e| at(&format!("{}: {e}", rel.display())))?;
        let copied = io::copy(&mut (&mut r).take(h.size), &mut out).map_err(|e| at(&e))?;
        if copied != h.size {
            return Err(at(&format!("{} สั้นกว่าขนาดในหัวไฟล์ / truncated member", rel.display())));
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = if first == "site" { 0o755 } else { 0o644 };
            fs::set_permissions(&target, fs::Permissions::from_mode(mode)).map_err(|e| at(&e))?;
        }
    }
    let info = info.ok_or_else(|| at(&"ไม่มี phsa.toml / no phsa.toml"))?;
    if !has_site {
        return Err(at(&"ไม่มีโปรแกรมของเว็บ (site) / no site program"));
    }
    Ok(info)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("phs-phsa-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn pages_as_paths_and_the_build_id() {
        assert_eq!(page_path(&[]), "/");
        assert_eq!(page_path(&["manual".into(), "ติด ตั้ง".into()]), "/manual/%E0%B8%95%E0%B8%B4%E0%B8%94%20%E0%B8%95%E0%B8%B1%E0%B9%89%E0%B8%87");
        assert!(page_path_ok("/") && page_path_ok("/manual/%E0%B8%95") && page_path_ok(&page_path(&["a b".into()])));
        for bad in ["", "manual", "/a b", "/a\r\nHost: x", "/../etc", "/a/./b", "/a?x=1"] {
            assert!(!page_path_ok(bad), "{bad:?}");
        }
        // the files phs writes from the pages are not counted (they hold the id); the rest are
        let d = scratch("build-id");
        fs::create_dir_all(d.join("pages")).unwrap();
        fs::create_dir_all(d.join("src")).unwrap();
        fs::write(d.join("pages/index.phs"), "<p>ไผ่</p>").unwrap();
        let a = build_id(&d).unwrap();
        assert_eq!(a.len(), 12);
        fs::write(d.join("pages/index_page.rs"), "// Written by phs").unwrap();
        fs::write(d.join("src/phs_site.rs"), "pub const BUILD").unwrap();
        assert_eq!(build_id(&d).unwrap(), a);
        fs::write(d.join("pages/index.phs"), "<p>ไผ่ไทย</p>").unwrap();
        assert_ne!(build_id(&d).unwrap(), a);
        // what the code takes in from outside the folder, and the crates it uses by path, count too
        let site = d.join("site");
        let lib = d.join("lib");
        fs::create_dir_all(site.join("src")).unwrap();
        fs::create_dir_all(lib.join("src")).unwrap();
        fs::write(d.join("NOTES.md"), "หนึ่ง").unwrap();
        fs::write(site.join("src/site.rs"), "const N: &str = include_str!(\"../../NOTES.md\");").unwrap();
        fs::write(site.join("Cargo.toml"), "[package]\nname = \"s\"\n[dependencies]\nlib = { path = \"../lib\" }\n[dev-dependencies]\nt = { path = \"../t\" }\n").unwrap();
        fs::write(lib.join("Cargo.toml"), "[package]\nname = \"lib\"\n").unwrap();
        fs::write(lib.join("src/lib.rs"), "pub fn f() {}").unwrap();
        let b = build_id(&site).unwrap();
        fs::write(d.join("NOTES.md"), "สอง").unwrap();
        let c = build_id(&site).unwrap();
        assert_ne!(c, b, "an included file outside the folder");
        fs::write(lib.join("src/lib.rs"), "pub fn f() { }").unwrap();
        let e = build_id(&site).unwrap();
        assert_ne!(e, c, "a crate used by path");
        fs::create_dir_all(d.join("t/src")).unwrap();
        fs::write(d.join("t/Cargo.toml"), "[package]\nname = \"t\"\n").unwrap();
        assert_eq!(build_id(&site).unwrap(), e, "a crate only for tests");
        assert_eq!((tidy("pages/manual/../../../x.md"), tidy("./a//b/./c"), tidy("../../a/../b")), ("../x.md".into(), "a/b/c".into(), "../../b".into()));
        assert_eq!(path_deps("[dependencies]\na = { path = \"../a\", version = \"1\" }\nxpath = \"no\"\n[dependencies.b]\npath = \"../b\"\n"), ["../a", "../b"]);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn packs_and_unpacks_whole() {
        let d = scratch("whole");
        let site = d.join("site");
        fs::create_dir_all(site.join("public/รูป")).unwrap();
        fs::write(site.join("public/site.css"), "body{}").unwrap();
        fs::write(site.join("public/รูป/ไผ่.svg"), "<svg/>").unwrap();
        fs::write(d.join("prog"), b"\x7fELF...").unwrap();
        let info = Info { name: "ร้านไผ่".into(), arch: std::env::consts::ARCH.into(), os: std::env::consts::OS.into(), built: 1, build: "a1b2c3d4e5f6".into(), pages: vec!["/".into(), "/manual/%E0%B8%95".into()] };
        let out = d.join("shop.phsa");
        pack(&site, &d.join("prog"), &info, &out).unwrap();
        assert_eq!(read_info(&out).unwrap(), info);
        let to = d.join("run/1");
        fs::create_dir_all(d.join("run")).unwrap();
        assert_eq!(unpack(&out, &to).unwrap(), info);
        assert_eq!(fs::read(program(&to)).unwrap(), b"\x7fELF...");
        assert_eq!(fs::read_to_string(to.join("public/รูป/ไผ่.svg")).unwrap(), "<svg/>");
        assert!(info.runs_here().is_ok());
        let other = Info { arch: "riscv64".into(), ..info };
        assert!(other.runs_here().unwrap_err().contains("riscv64"));
        let _ = fs::remove_dir_all(&d);
    }

    fn raw_archive(members: &[(&str, phai_tar::Kind, &[u8])]) -> Vec<u8> {
        let mut w = phai_tar::Writer::new(Vec::new());
        for (name, kind, data) in members {
            let mut h = phai_tar::Header::new(name.as_bytes().to_vec(), *kind);
            h.size = data.len() as u64;
            if *kind == phai_tar::Kind::Symlink {
                h.size = 0;
                h.link = b"/etc/passwd".to_vec();
            }
            w.member(&h, if *kind == phai_tar::Kind::Symlink { &[] } else { data }).unwrap();
        }
        w.finish().unwrap()
    }

    #[test]
    fn refuses_what_could_land_elsewhere() {
        let d = scratch("bad");
        let toml = format!("format = 1\nname = \"x\"\narch = \"{}\"\nos = \"{}\"\n", std::env::consts::ARCH, std::env::consts::OS);
        let ok: (&str, phai_tar::Kind, &[u8]) = ("phsa.toml", phai_tar::Kind::File, toml.as_bytes());
        let site: (&str, phai_tar::Kind, &[u8]) = ("site", phai_tar::Kind::File, b"x");
        let cases: Vec<Vec<(&str, phai_tar::Kind, &[u8])>> = vec![
            vec![ok, site, ("public/../../evil", phai_tar::Kind::File, b"x")],
            vec![ok, site, ("/etc/evil", phai_tar::Kind::File, b"x")],
            vec![ok, site, ("public\\..\\evil", phai_tar::Kind::File, b"x")],
            vec![ok, site, ("public/link", phai_tar::Kind::Symlink, b"")],
            vec![ok, site, ("other/file", phai_tar::Kind::File, b"x")],
            vec![ok, site, ("public/C:x", phai_tar::Kind::File, b"x")],
            vec![ok],
            vec![site],
            vec![ok, ok, site],
            vec![ok, site, site],
            vec![ok, site, ("public/a.css", phai_tar::Kind::File, b"x"), ("public/a.css", phai_tar::Kind::File, b"y")],
            vec![ok, site, ("public/b", phai_tar::Kind::Directory, b""), ("public/b", phai_tar::Kind::File, b"y")],
            // Fable's review F-15: a folder outside public/
            vec![ok, site, ("lib", phai_tar::Kind::Directory, b"")],
            vec![ok, site, ("other/deep", phai_tar::Kind::Directory, b"")],
            vec![("phsa.toml", phai_tar::Kind::File, b"format = 9\nname = \"x\"\narch = \"a\"\nos = \"b\"\n"), site],
        ];
        for (i, members) in cases.iter().enumerate() {
            let f = d.join(format!("{i}.phsa"));
            fs::write(&f, raw_archive(members)).unwrap();
            let to = d.join(format!("out{i}"));
            assert!(unpack(&f, &to).is_err(), "case {i}");
            assert!(!to.exists() && !to.with_extension("part").exists(), "case {i}: nothing left");
        }
        assert!(!d.parent().unwrap().join("evil").exists());
        // a phsa.toml over 64 KiB: refused, not read up to 64 KiB and the rest left out
        let big = format!("{toml}# {}\n", "x".repeat(70 * 1024));
        let f = d.join("big.phsa");
        fs::write(&f, raw_archive(&[("phsa.toml", phai_tar::Kind::File, big.as_bytes()), site])).unwrap();
        assert!(unpack(&f, &d.join("big")).is_err() && !d.join("big").exists());
        // cut short
        let good = raw_archive(&[ok, site]);
        let f = d.join("cut.phsa");
        fs::write(&f, &good[..good.len() - 700]).unwrap();
        assert!(unpack(&f, &d.join("cut")).is_err() && !d.join("cut").exists());
        let _ = fs::remove_dir_all(&d);
    }
}
