//! Putting a new version of a site on its server in one command (the owner, 2026-12-13: "ทำเลย").
//!
//! - `phs deploy [DIR]`, on the machine the site is written on: builds and packs the site for the
//!   server, signs it, and sends it over SSH to `phs put` there, which answers once the server has
//!   run the new version or refused it. Where to is in the site's `Cargo.toml`:
//!
//!   ```toml
//!   [package.metadata.phs.deploy]
//!   to = "ubuntu@203.0.113.7"          # the server, as ssh takes it (required)
//!   port = 22                          # ssh's port
//!   identity = "~/.ssh/server_key"     # ssh's key file
//!   sign = "~/.phs/shop.key"           # the signing key (`phs key new`): never on the server
//!   site = "shop"                      # the site's name on the server (/etc/phs/sites/shop.toml)
//!   target = "x86_64-unknown-linux-musl"
//!   sudo = true                        # put it in with `sudo -n` (no password asked: never typed)
//!   ```
//!
//!   The file goes through ssh's own input: nothing waits in the server's /tmp, where another user
//!   could have put something first. ssh is asked never to ask (BatchMode): a key, or nothing.
//!
//! - `phs put SITE [FILE | -]` on the server (as root, or the user who owns phs's folders): reads
//!   the `.phsa` (from stdin with `-`), checks it as `phs serve` will (an archive, the site's own,
//!   signed when the machine has keys), puts it in place of the site's `.phsa` in one rename, and
//!   waits until `phs serve` has run it (exit 0) or refused it (exit 1, and why), at most `--wait`
//!   seconds (180: every page is checked before the swap, up to 120 s).

use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime};

use crate::conf::Conf;
use crate::serve::{self, Engine, State};
use crate::{phsa, sign};

/// The most a `.phsa` may be: as `phs serve` takes.
const PHSA_MOST: u64 = (4 << 30) + (64 << 20);

/// A site's name as phs serve's settings give it: what goes into a path and a remote command.
fn name_ok(s: &str) -> bool {
    !s.is_empty() && s.len() <= 64 && !s.starts_with('-') && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

fn now() -> i64 {
    SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

/// `phs put SITE [FILE | -] [--wait S] [--config DIR] [--state DIR]`.
pub fn put(args: &[String]) -> Result<(), String> {
    let mut words = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if ["--config", "--state", "--log", "--wait"].contains(&args[i].as_str()) {
            i += 2;
            continue;
        }
        words.push(args[i].as_str());
        i += 1;
    }
    let usage = "phs put SITE [FILE | -] [--wait SECONDS] [--config /etc/phs]";
    let site = *words.first().ok_or(usage)?;
    if !name_ok(site) {
        return Err(format!("ชื่อเว็บ {site:?} ใช้ไม่ได้ / bad site name"));
    }
    let wait = match args.iter().position(|a| a == "--wait").and_then(|i| args.get(i + 1)) {
        Some(s) => s.parse::<u64>().map_err(|_| usage.to_string())?.clamp(1, 3600),
        None => 180,
    };
    let eng = Engine::from_args(args)?;
    let file = eng.config.join("sites").join(format!("{site}.toml"));
    if !file.exists() {
        return Err(format!("ไม่มีเว็บ {site} ในเครื่องนี้ ({}) / no such site here", file.display()));
    }
    let conf = serve::site_conf(&file, &eng.state)?;
    let dest = conf.phsa.clone();
    let dir = dest.parent().ok_or("phsa")?.to_path_buf();
    fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let tmp = dir.join(format!(".{site}.phsa.put-{}", std::process::id()));
    let got = (|| {
        let mut out = fs::OpenOptions::new().write(true).create_new(true).open(&tmp).map_err(|e| format!("{}: {e}", tmp.display()))?;
        let n = match words.get(1).copied().unwrap_or("-") {
            "-" => std::io::copy(&mut std::io::stdin().lock().take(PHSA_MOST + 1), &mut out),
            f => fs::File::open(f).and_then(|f| std::io::copy(&mut f.take(PHSA_MOST + 1), &mut out)),
        }
        .map_err(|e| format!("อ่านไฟล์ไม่ได้ / cannot read it: {e}"))?;
        if n > PHSA_MOST {
            return Err("ใหญ่เกิน 4 GiB / over 4 GiB".to_string());
        }
        if n == 0 {
            return Err("ไม่ได้รับอะไรเลย / nothing came".to_string());
        }
        out.sync_all().map_err(|e| e.to_string())?;
        drop(out);
        let info = phsa::read_info(&tmp)?;
        let package = conf.package.clone().unwrap_or_else(|| conf.name.clone());
        if info.name != package {
            return Err(format!("ไฟล์นี้เป็นของเว็บ {:?} ไม่ใช่ {package:?} / the archive is {:?}'s, not {package:?}", info.name, info.name));
        }
        let keys_dir = eng.config.join("keys");
        let (keys, _) = sign::keys(&keys_dir);
        match sign::check(&tmp, &keys)? {
            Some(who) => eprintln!("phs: ลงนามโดย / signed by {who}"),
            None if keys_dir.exists() => return Err(format!("ไม่ได้ลงนาม แต่เครื่องนี้รับแค่ที่ลงนาม ({}) / not signed, and this machine runs only signed ones", keys_dir.display())),
            None => eprintln!("phs: ไม่ได้ลงนาม (เครื่องนี้ไม่มีกุญแจ) / not signed (no keys here)"),
        }
        same_owner(&tmp, if dest.exists() { &dest } else { &dir })?;
        Ok(info)
    })();
    let info = match got {
        Ok(i) => i,
        Err(e) => {
            let _ = fs::remove_file(&tmp);
            return Err(format!("{site}: {e}"));
        }
    };
    let put_at = now();
    if let Err(e) = fs::rename(&tmp, &dest) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("{}: {e}", dest.display()));
    }
    let build = if info.build.is_empty() { "-".to_string() } else { info.build.clone() };
    eprintln!("phs: วาง {site} รุ่นเว็บ {build} แล้ว รอ phs serve ตรวจและสลับ / put in, waiting for phs serve to check it and swap");
    let state = serve::state_file(&eng.state, site);
    let end = Instant::now() + Duration::from_secs(wait);
    while Instant::now() < end {
        let s = fs::read_to_string(&state).ok().and_then(|t| State::parse(&t, "").ok()).unwrap_or_default();
        if let Some((_, b, ok, why, at)) = s.last {
            if at >= put_at && (info.build.is_empty() || b == info.build) {
                if ok {
                    println!("{site}: รันรุ่นเว็บ {build} แล้ว ตรวจ {} หน้าก่อนสลับ / now running build {build}, {} pages checked before the swap", s.pages, s.pages);
                    return Ok(());
                }
                return Err(format!("{site}: รุ่นเว็บ {build} ถูกปฏิเสธ รุ่นเดิมยังรันอยู่ / refused, the running version goes on: {why}"));
            }
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    Err(format!("{site}: phs serve ยังไม่รับรุ่นนี้ใน {wait} วินาที (phs serve รันอยู่ไหม? phs status) / not taken in {wait} s: is phs serve running?"))
}

/// The new file owned as the one it replaces (phs's own user), readable, not writable by others.
fn same_owner(f: &Path, like: &Path) -> Result<(), String> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::{MetadataExt, PermissionsExt};
        let m = fs::metadata(like).map_err(|e| format!("{}: {e}", like.display()))?;
        fs::set_permissions(f, fs::Permissions::from_mode(0o644)).map_err(|e| format!("{}: {e}", f.display()))?;
        if std::os::unix::fs::chown(f, Some(m.uid()), Some(m.gid())).is_err() {
            // not root: the file stays the putter's, who could write the folder anyway
        }
    }
    #[cfg(not(unix))]
    let _ = (f, like);
    Ok(())
}

/// Where and how a site goes up: `[package.metadata.phs.deploy]`.
#[derive(Debug, PartialEq, Eq)]
pub struct Settings {
    /// The server, as ssh takes it; empty when `config` is given.
    pub to: String,
    /// phs serve's settings folder on this machine (`phs deploy --to local`): no ssh.
    pub config: Option<PathBuf>,
    pub port: Option<u16>,
    pub identity: Option<PathBuf>,
    pub sign: Option<PathBuf>,
    pub site: String,
    /// None: this machine's own (for `config`)
    pub target: Option<String>,
    pub sudo: bool,
}

const KEYS: [&str; 8] = ["to", "config", "port", "identity", "sign", "site", "target", "sudo"];

/// `~/` at the start of a path: the user's home.
fn home_path(p: &str, home: Option<&Path>) -> PathBuf {
    match (p.strip_prefix("~/").or_else(|| p.strip_prefix("~\\")), home) {
        (Some(rest), Some(h)) => h.join(rest),
        _ => PathBuf::from(p),
    }
}

/// The settings from a `Cargo.toml`'s text, `package` its `[package] name`: the section
/// `[package.metadata.phs.deploy]`, or `[package.metadata.phs.deploy.NAME]` for `--to NAME`.
pub fn settings(cargo: &str, package: &str, home: Option<&Path>, name: Option<&str>) -> Result<Settings, String> {
    if name.is_some_and(|n| !name_ok(n)) {
        return Err(format!("--to {:?} ใช้ไม่ได้ / bad name", name.unwrap_or_default()));
    }
    let head = match name {
        Some(n) => format!("[package.metadata.phs.deploy.{n}]"),
        None => "[package.metadata.phs.deploy]".to_string(),
    };
    let mut lines = Vec::new();
    let mut inside = false;
    for l in cargo.lines() {
        let t = l.trim();
        if t.starts_with('[') {
            inside = t == head;
            continue;
        }
        lines.push(if inside { l } else { "" });
    }
    if !cargo.lines().any(|l| l.trim() == head) {
        return Err(format!("Cargo.toml ยังไม่บอกว่าจะเอาขึ้นที่ไหน ใส่ {head} to = \"user@server\" / Cargo.toml has no {head}"));
    }
    let c = Conf::parse(&lines.join("\n"), &format!("Cargo.toml {head}"))?;
    if let Some(k) = c.unknown(&KEYS).first() {
        return Err(format!("Cargo.toml {head}: ไม่รู้จัก {k} / unknown setting {k}"));
    }
    let config = c.str("config")?.map(|p| home_path(&p, home));
    let to = match (c.str("to")?, &config) {
        (Some(_), Some(_)) => return Err(format!("Cargo.toml {head}: to หรือ config อย่างใดอย่างหนึ่ง / to or config, not both")),
        (Some(t), None) => t,
        (None, Some(_)) => String::new(),
        (None, None) => return Err(format!("Cargo.toml {head}: ต้องมี to = \"user@server\" (หรือ config = \"โฟลเดอร์ตั้งค่าของ phs serve ในเครื่องนี้\") / to (or config) is needed")),
    };
    // what ssh would take as an option, or a second word: never
    if config.is_none() && (to.is_empty() || to.starts_with('-') || to.chars().any(|ch| ch.is_whitespace() || ch.is_control())) {
        return Err(format!("to = {to:?} ใช้ไม่ได้ / bad server"));
    }
    let port = match c.int("port")? {
        Some(n) if (1..=65535).contains(&n) => Some(n as u16),
        Some(n) => return Err(format!("port = {n} ใช้ไม่ได้ / bad port")),
        None => None,
    };
    let site = c.str("site")?.unwrap_or_else(|| package.to_string());
    if !name_ok(&site) {
        return Err(format!("site = {site:?} ใช้ไม่ได้ (a-z 0-9 - _) / bad site name"));
    }
    let target = c.str("target")?.or_else(|| config.is_none().then(|| "x86_64-unknown-linux-musl".into()));
    if let Some(target) = &target {
        if target.is_empty() || target.starts_with('-') || !target.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-' || b == b'.') {
            return Err(format!("target = {target:?} ใช้ไม่ได้ / bad target"));
        }
    }
    let identity = c.str("identity")?.map(|p| home_path(&p, home));
    if identity.as_ref().is_some_and(|p| p.to_string_lossy().starts_with('-')) {
        return Err("identity ใช้ไม่ได้ / bad identity".into());
    }
    Ok(Settings { to, config, port, identity, sign: c.str("sign")?.map(|p| home_path(&p, home)), site, target, sudo: c.bool("sudo")?.unwrap_or(true) })
}

/// The ssh command that hands the file to `phs put` on the server (its input is the file).
pub fn ssh_args(s: &Settings) -> Vec<String> {
    let mut a: Vec<String> = ["-o", "BatchMode=yes", "-o", "ConnectTimeout=20", "-o", "ServerAliveInterval=15"].map(String::from).to_vec();
    if let Some(p) = s.port {
        a.extend(["-p".into(), p.to_string()]);
    }
    if let Some(i) = &s.identity {
        a.extend(["-i".into(), i.to_string_lossy().into_owned()]);
    }
    a.push(s.to.clone());
    a.push(format!("{}phs put {} -", if s.sudo { "sudo -n " } else { "" }, s.site));
    a
}

/// `phs deploy --to NAME --watch`: this machine's own phs serve takes every version as it is saved
/// (the owner, 2026-12-13: "แบบที่เปลี่ยน version แล้วมัน restart ตัวเอง"). The build id is looked at
/// each second (it counts what the program is made of, outside files and path crates too); once it
/// has stayed the same for a moment after a change (an editor saving many files), that version
/// goes up. A version that fails (does not build, a page answers 500) is said, the running one goes
/// on, and the same id is not tried again: the next save is. Only to this machine: a real server
/// takes a version when a person says so (`phs deploy`).
pub fn watch(root: &Path, name: Option<&str>) -> Result<(), String> {
    let package = crate::package_name(root)?;
    let cargo = fs::read_to_string(root.join("Cargo.toml")).map_err(|e| format!("Cargo.toml: {e}"))?;
    let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from);
    if settings(&cargo, &package, home.as_deref(), name)?.config.is_none() {
        return Err("--watch ใช้กับเครื่องนี้เท่านั้น (config = ...) ขึ้นเว็บจริงสั่ง phs deploy เอง / --watch is for this machine's phs serve only (config = ...); a real server takes phs deploy".into());
    }
    let id = |r: &Path| phsa::build_id(r).map_err(|e| format!("{}: {e}", r.display()));
    let mut tried = String::new();
    let mut seen = id(root)?;
    let mut since = Instant::now() - Duration::from_secs(60);
    eprintln!("phs: เฝ้าเว็บอยู่ บันทึกแล้วขึ้นเอง (Ctrl+C เลิก) / watching: a save goes up by itself (Ctrl+C to end)");
    loop {
        let now_id = match id(root) {
            Ok(i) => i,
            Err(e) => {
                // a file being written over just now: asked again in a moment
                eprintln!("phs: {e}");
                std::thread::sleep(Duration::from_secs(1));
                continue;
            }
        };
        if now_id != seen {
            seen = now_id;
            since = Instant::now();
        } else if seen != tried && since.elapsed() >= Duration::from_millis(1500) {
            let clock = crate::clock_now();
            eprintln!("\nphs: [{clock}] รุ่นเว็บ {seen}: เอาขึ้น / putting up");
            match deploy(root, name, false) {
                Ok(()) => {}
                Err(e) => eprintln!("{e}\nphs: รุ่นนี้ไม่ขึ้น รุ่นเดิมยังรันอยู่ แก้แล้วบันทึกอีกที / not put up, the running one goes on: fix and save again"),
            }
            // what the build wrote (phs_site.rs, ...) is not counted, but a build may touch others
            seen = id(root).unwrap_or(seen);
            tried = seen.clone();
        }
        std::thread::sleep(Duration::from_secs(1));
    }
}

/// `phs deploy [DIR] [--to NAME] [--dry-run]`.
pub fn deploy(root: &Path, name: Option<&str>, dry: bool) -> Result<(), String> {
    let package = crate::package_name(root)?;
    let cargo = fs::read_to_string(root.join("Cargo.toml")).map_err(|e| format!("Cargo.toml: {e}"))?;
    let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from);
    let s = settings(&cargo, &package, home.as_deref(), name)?;
    match &s.sign {
        Some(k) if !k.exists() => return Err(format!("ไม่พบกุญแจลงนาม {} / no signing key there", k.display())),
        Some(_) => {}
        None => eprintln!("phs: ไม่ได้ตั้ง sign: ไฟล์ไม่ได้ลงนาม เครื่องที่มีกุญแจจะไม่รับ / no sign key set: a server with keys refuses it"),
    }
    let out = root.join("target").join("deploy").join(format!("{}.phsa", s.site));
    fs::create_dir_all(out.parent().unwrap()).map_err(|e| e.to_string())?;
    let t = Instant::now();
    crate::pack(root, s.target.clone(), None, Some(out.to_string_lossy().into_owned()), s.sign.as_ref().map(|k| k.to_string_lossy().into_owned()))?;
    if let Some(config) = &s.config {
        // this machine's own phs serve: put in here, as phs put on a server would
        let args: Vec<String> = vec![s.site.clone(), out.to_string_lossy().into_owned(), "--config".into(), config.to_string_lossy().into_owned()];
        if dry {
            println!("phs put {}", args.join(" "));
            return Ok(());
        }
        put(&args)?;
        eprintln!("phs: เสร็จใน {:.0} วินาที / done in {:.0} s", t.elapsed().as_secs_f64(), t.elapsed().as_secs_f64());
        return Ok(());
    }
    let args = ssh_args(&s);
    if dry {
        println!("ssh {} < {}", args.join(" "), out.display());
        return Ok(());
    }
    eprintln!("phs: ส่งขึ้น {} / sending to {}", s.to, s.to);
    let mut child = Command::new("ssh").args(&args).stdin(Stdio::piped()).spawn().map_err(|e| format!("เรียก ssh ไม่ได้ / cannot run ssh: {e}"))?;
    let mut input = child.stdin.take().unwrap();
    let mut f = fs::File::open(&out).map_err(|e| format!("{}: {e}", out.display()))?;
    let sent = std::io::copy(&mut f, &mut input);
    let _ = input.flush();
    drop(input);
    let st = child.wait().map_err(|e| e.to_string())?;
    if let Err(e) = sent {
        if st.success() {
            return Err(format!("ส่งไม่ครบ / not all sent: {e}"));
        }
    }
    if !st.success() {
        return Err(format!("phs deploy: {} ไม่รับ (ดูข้อความข้างบน) / not taken (see above), ssh exit {}", s.to, st.code().unwrap_or(-1)));
    }
    eprintln!("phs: เสร็จใน {:.0} วินาที / done in {:.0} s", t.elapsed().as_secs_f64(), t.elapsed().as_secs_f64());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: &str = "[package]\nname = \"shop\"\n\n[package.metadata.phs]\ntitle = \"x\"\n\n";

    #[test]
    fn the_settings_and_what_ssh_is_told() {
        let home = Path::new("/home/me");
        let s = settings(&format!("{BASE}[package.metadata.phs.deploy]\nto = \"ubuntu@203.0.113.7\"\nport = 2222\nidentity = \"~/.ssh/k\"\nsign = \"~/.phs/shop.key\"\n\n[dependencies]\nto = \"not this\"\n"), "shop", Some(home), None).unwrap();
        assert_eq!(s, Settings { to: "ubuntu@203.0.113.7".into(), config: None, port: Some(2222), identity: Some(home.join(".ssh/k")), sign: Some(home.join(".phs/shop.key")), site: "shop".into(), target: Some("x86_64-unknown-linux-musl".into()), sudo: true });
        let a = ssh_args(&s);
        assert_eq!(&a[a.len() - 2..], ["ubuntu@203.0.113.7", "sudo -n phs put shop -"]);
        assert!(a.windows(2).any(|w| w == ["-o", "BatchMode=yes"]) && a.windows(2).any(|w| w == ["-p", "2222"]));
        let s = settings(&format!("{BASE}[package.metadata.phs.deploy]\nto = \"root@h\"\nsudo = false\nsite = \"web_2\"\n"), "shop", None, None).unwrap();
        assert_eq!(ssh_args(&s).last().unwrap(), "phs put web_2 -");
        // --to local: this machine's phs serve, its own target, no ssh
        let cargo = format!("{BASE}[package.metadata.phs.deploy]\nto = \"h\"\n[package.metadata.phs.deploy.local]\nconfig = \"~/phs/etc\"\n");
        let s = settings(&cargo, "shop", Some(home), Some("local")).unwrap();
        assert_eq!((s.to.as_str(), s.config, s.target), ("", Some(home.join("phs/etc")), None));
        assert_eq!(settings(&cargo, "shop", Some(home), None).unwrap().to, "h");
        assert!(settings(&cargo, "shop", Some(home), Some("other")).is_err());
        assert!(settings(&cargo, "shop", Some(home), Some("a]x")).is_err());
        assert!(settings(&format!("{BASE}[package.metadata.phs.deploy]\nto = \"h\"\nconfig = \"c\"\n"), "shop", None, None).is_err(), "both");
    }

    #[test]
    fn what_could_be_taken_as_more_is_refused() {
        assert!(settings(BASE, "shop", None, None).unwrap_err().contains("[package.metadata.phs.deploy]"));
        for bad in [
            "to = \"-oProxyCommand=x\"",
            "to = \"a b\"",
            "to = \"\"",
            "to = \"h\"\nsite = \"a;reboot\"",
            "to = \"h\"\nsite = \"../x\"",
            "to = \"h\"\nsite = \"-x\"",
            "to = \"h\"\nport = 0",
            "to = \"h\"\nport = 70000",
            "to = \"h\"\ntarget = \"--x\"",
            "to = \"h\"\nidentity = \"-x\"",
            "to = \"h\"\nhost = \"y\"",
            "port = 22",
        ] {
            assert!(settings(&format!("{BASE}[package.metadata.phs.deploy]\n{bad}\n"), "shop", None, None).is_err(), "{bad}");
        }
        // a package name that would not do as a site's name must be set by hand
        assert!(settings(&format!("{BASE}[package.metadata.phs.deploy]\nto = \"h\"\n"), "ร้าน", None, None).is_err());
    }
}
