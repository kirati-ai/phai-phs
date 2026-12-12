//! `phs serve`: the engine that keeps every site of a machine running (docs/blueprint.md 3.1),
//! as php-fpm keeps PHP's. Settings: `/etc/phs/phs.toml` and one file a site in
//! `/etc/phs/sites/*.toml`; each site is a `.phsa` (`/var/lib/phs/sites/<name>.phsa`).
//!
//! What it bears, each written for:
//! - a site that dies: started again, waiting 1, 2, 4... up to 60 seconds while it keeps dying
//!   within 10 seconds of starting;
//! - a new `.phsa` copied over the old: the new version is first started on a port of its own and
//!   asked for `/`; only when it answers below 500 is it started on the site's address, and the
//!   old one is told to finish what it has and end (its stop file); the new one waits for the
//!   address. A version that does not start is said in the log and the old one goes on.
//! - a `.phsa` half copied: read only when its size and time have stayed the same for 2 seconds;
//!   a broken one is refused by its unpacking, not run.
//! - the engine itself stopped hard and started again: every run folder left gets its stop
//!   file, so a site still running from before finishes and frees its address for the new one.
//! - a site's settings removed: the site is stopped; changed: started again with the new ones.
//! - logs that would grow for months: each site's output goes through the engine into
//!   `/var/log/phs/<name>.log`, which is turned to `.log.1` past `log_max_mb` (10).
//! - root: a site runs as its `user` (default `phs`), never as root; its data folder is its own.

use std::collections::BTreeMap;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

use crate::conf::Conf;
use crate::phsa;

pub struct Engine {
    pub config: PathBuf,
    pub state: PathBuf,
    pub log: PathBuf,
    pub log_max: u64,
}

impl Engine {
    /// From `--config DIR` (`/etc/phs`), then its `phs.toml`, then `--state` and `--log`.
    pub fn from_args(args: &[String]) -> Result<Engine, String> {
        let flag = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
        let config = PathBuf::from(flag("--config").unwrap_or_else(|| "/etc/phs".into()));
        let mut e = Engine { state: "/var/lib/phs".into(), log: "/var/log/phs".into(), log_max: 10 << 20, config: config.clone() };
        let main = config.join("phs.toml");
        if main.exists() {
            let text = fs::read_to_string(&main).map_err(|err| format!("{}: {err}", main.display()))?;
            let c = Conf::parse(&text, &main.display().to_string())?;
            for k in c.unknown(&["state", "log", "log_max_mb"]) {
                eprintln!("phs: {}: ไม่รู้จัก {k} / unknown setting {k}", main.display());
            }
            if let Some(s) = c.str("state")? {
                e.state = s.into();
            }
            if let Some(s) = c.str("log")? {
                e.log = s.into();
            }
            if let Some(n) = c.int("log_max_mb")? {
                e.log_max = (n.max(1) as u64) << 20;
            }
        }
        if let Some(s) = flag("--state") {
            e.state = s.into();
        }
        if let Some(s) = flag("--log") {
            e.log = s.into();
        }
        Ok(e)
    }
}

/// One site's settings (`/etc/phs/sites/<name>.toml`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SiteConf {
    pub name: String,
    pub phsa: PathBuf,
    pub listen: String,
    pub fastcgi: bool,
    pub user: Option<String>,
    pub threads: Option<i64>,
    pub page_limit: Option<i64>,
    pub session_idle: Option<i64>,
    pub data: PathBuf,
    /// `trust_proxy = "127.0.0.1,::1"` or `"none"`: whose X-Forwarded-Proto is believed.
    pub trust_proxy: Option<String>,
    /// `wall = "1"` (the default: the wall goes up, a missing one is said), `"strict"` (not
    /// started without every wall) or `"0"` (no wall: for a site that must start programs).
    pub wall: Option<String>,
    /// Connections at once and requests a second from one address (32 and 100).
    pub max_per_ip: Option<i64>,
    pub rate_per_ip: Option<i64>,
}

const SITE_KEYS: [&str; 13] = ["name", "phsa", "listen", "fastcgi", "user", "threads", "page_limit", "session_idle", "data", "trust_proxy", "wall", "max_per_ip", "rate_per_ip"];

pub fn site_conf(file: &Path, state: &Path) -> Result<SiteConf, String> {
    let text = fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?;
    let c = Conf::parse(&text, &file.display().to_string())?;
    for k in c.unknown(&SITE_KEYS) {
        eprintln!("phs: {}: ไม่รู้จัก {k} / unknown setting {k}", file.display());
    }
    let stem = file.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let name = c.str("name")?.unwrap_or(stem);
    if name.is_empty() || name.contains(['/', '\\', '.']) {
        return Err(format!("{}: ชื่อเว็บ {name:?} ใช้ไม่ได้ / bad site name", file.display()));
    }
    let listen = c.str("listen")?.ok_or_else(|| format!("{}: ต้องมี listen = \"127.0.0.1:9001\" / listen is needed", file.display()))?;
    Ok(SiteConf {
        phsa: c.str("phsa")?.map(PathBuf::from).unwrap_or_else(|| state.join("sites").join(format!("{name}.phsa"))),
        data: c.str("data")?.map(PathBuf::from).unwrap_or_else(|| state.join("data").join(&name)),
        name,
        listen,
        fastcgi: c.bool("fastcgi")?.unwrap_or(false),
        user: c.str("user")?,
        threads: c.int("threads")?,
        page_limit: c.int("page_limit")?,
        session_idle: c.int("session_idle")?,
        trust_proxy: c.str("trust_proxy")?,
        wall: c.str("wall")?,
        max_per_ip: c.int("max_per_ip")?,
        rate_per_ip: c.int("rate_per_ip")?,
    })
}

/// A site's log: the engine writes it, so it can turn it over while the site runs.
struct Log {
    path: PathBuf,
    file: Option<fs::File>,
    size: u64,
    max: u64,
}

impl Log {
    fn new(path: PathBuf, max: u64) -> Log {
        let size = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        Log { path, file: None, size, max }
    }

    fn line(&mut self, text: &str) {
        if self.size > self.max {
            self.file = None;
            let _ = fs::rename(&self.path, self.path.with_extension("log.1"));
            self.size = 0;
        }
        if self.file.is_none() {
            self.file = fs::OpenOptions::new().create(true).append(true).open(&self.path).ok();
        }
        let line = format!("{} {text}\n", stamp());
        if let Some(f) = &mut self.file {
            if f.write_all(line.as_bytes()).is_ok() {
                self.size += line.len() as u64;
            }
        }
    }
}

/// `2026-12-12 09:30:05` in UTC.
fn stamp() -> String {
    let s = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
    let (days, rem) = (s.div_euclid(86400), s.rem_euclid(86400));
    // days to a date (Howard Hinnant's civil_from_days)
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!("{y:04}-{m:02}-{d:02} {:02}:{:02}:{:02}", rem / 3600, rem % 3600 / 60, rem % 60)
}

type SharedLog = Arc<Mutex<Log>>;

fn say(log: &SharedLog, text: &str) {
    eprintln!("phs: {text}");
    log.lock().unwrap_or_else(|e| e.into_inner()).line(&format!("[phs] {text}"));
}

/// Sends a child's output into the log, a line at a time; `addr` hears the line that says where
/// it listens.
fn pipe_to_log(r: impl std::io::Read + Send + 'static, log: SharedLog, tag: String, addr: Option<std::sync::mpsc::Sender<String>>) {
    std::thread::spawn(move || {
        let mut r = BufReader::new(r);
        let mut buf = Vec::new();
        loop {
            buf.clear();
            // a line at most 64 KiB: a site that writes without line breaks cannot fill memory
            match std::io::Read::take(&mut r, 64 * 1024).read_until(b'\n', &mut buf) {
                Ok(0) | Err(_) => return,
                Ok(_) => {}
            }
            let line = String::from_utf8_lossy(&buf);
            let line = line.trim_end();
            if let Some(tx) = &addr {
                if let Some(at) = line.split(" at http://").nth(1).or_else(|| line.split(" at fastcgi://").nth(1)) {
                    let _ = tx.send(at.trim_end_matches(|c: char| c == '/' || c == ' ' || c == ')' || c == '(' || c.is_alphabetic()).to_string());
                }
            }
            log.lock().unwrap_or_else(|e| e.into_inner()).line(&format!("[{tag}] {line}"));
        }
    });
}

struct Run {
    version: String,
    dir: PathBuf,
    child: Child,
    started: Instant,
}

impl Run {
    fn stop_file(&self) -> PathBuf {
        self.dir.join("stop")
    }
    fn tell_to_stop(&self) {
        let _ = fs::write(self.stop_file(), b"stop\n");
    }
}

struct Site {
    conf: SiteConf,
    log: SharedLog,
    current: Option<Run>,
    stopping: Vec<(Run, Instant)>,
    failures: u32,
    next_try: Instant,
    /// The `.phsa` as last seen (size, time) and since when it has stayed so.
    seen: Option<(String, Instant)>,
    /// A version that did not start: not tried again until the `.phsa` changes.
    bad: Option<String>,
    said: String,
}

fn version_of(phsa: &Path) -> Option<String> {
    let m = fs::metadata(phsa).ok()?;
    let t = m.modified().ok()?.duration_since(SystemTime::UNIX_EPOCH).ok()?;
    Some(format!("{}-{}", t.as_secs(), m.len()))
}

#[cfg(unix)]
fn user_ids(user: &str) -> Result<(u32, u32), String> {
    let passwd = fs::read_to_string("/etc/passwd").map_err(|e| format!("/etc/passwd: {e}"))?;
    for line in passwd.lines() {
        let f: Vec<&str> = line.split(':').collect();
        if f.len() >= 4 && f[0] == user {
            return Ok((f[2].parse().map_err(|_| "bad uid")?, f[3].parse().map_err(|_| "bad gid")?));
        }
    }
    Err(format!("ไม่มีผู้ใช้ {user} ในเครื่อง: สร้างด้วย adduser -S {user} (Alpine) หรือ useradd --system {user} (Debian) / no such user"))
}

impl Site {
    fn start(&mut self, eng: &Engine, version: &str, dir: &Path, listen: &str, probe: bool) -> Result<(Run, Option<std::sync::mpsc::Receiver<String>>), String> {
        let c = &self.conf;
        fs::create_dir_all(&c.data).map_err(|e| format!("{}: {e}", c.data.display()))?;
        let program = phsa::program(dir);
        let mut cmd = Command::new(&program);
        cmd.arg("--listen").arg(listen).arg("--root").arg(dir).arg("--stop-file").arg(dir.join("stop"));
        if !probe {
            cmd.arg("--bind-wait").arg("15");
            if c.fastcgi {
                cmd.arg("--fastcgi");
            }
        }
        if let Some(n) = c.threads {
            cmd.arg("--threads").arg(n.to_string());
        }
        if let Some(n) = c.page_limit {
            cmd.arg("--page-limit").arg(n.to_string());
        }
        if let Some(n) = c.session_idle {
            cmd.arg("--session-idle").arg(n.to_string());
        }
        if let Some(t) = &c.trust_proxy {
            cmd.arg("--trust-proxy").arg(t);
        }
        if let Some(n) = c.max_per_ip {
            cmd.arg("--max-per-ip").arg(n.max(0).to_string());
        }
        if let Some(n) = c.rate_per_ip {
            cmd.arg("--rate-per-ip").arg(n.max(1).to_string());
        }
        cmd.current_dir(&c.data).env("PHS_DATA", &c.data).env("PHS_WALL", c.wall.as_deref().unwrap_or("1")).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            let keep = std::env::var("PHS_TEST_SITE").ok();
            cmd.env_clear().env("PATH", "/usr/local/bin:/usr/bin:/bin").env("LANG", "C.UTF-8").env("HOME", &c.data).env("PHS_DATA", &c.data);
            if let Some(k) = keep {
                cmd.env("PHS_TEST_SITE", k);
            }
            let root = fs::metadata("/proc/self").map(|m| std::os::unix::fs::MetadataExt::uid(&m) == 0).unwrap_or(false);
            match (root, &c.user) {
                (true, user) => {
                    let user = user.as_deref().unwrap_or("phs");
                    let (uid, gid) = user_ids(user)?;
                    if uid == 0 {
                        return Err("ไม่รันเว็บด้วย root: ตั้ง user ของเว็บ / a site never runs as root".into());
                    }
                    // chown follows a link: a data folder swapped for a link to /etc/shadow would
                    // hand that file to the site's user (the audit of 2026-12-12)
                    let meta = fs::symlink_metadata(&c.data).map_err(|e| format!("{}: {e}", c.data.display()))?;
                    if !meta.file_type().is_dir() {
                        return Err(format!("{}: โฟลเดอร์ข้อมูลต้องเป็นโฟลเดอร์จริง ไม่ใช่ลิงก์ / the data folder must be a real folder, not a link", c.data.display()));
                    }
                    std::os::unix::fs::lchown(&c.data, Some(uid), Some(gid)).map_err(|e| format!("{}: {e}", c.data.display()))?;
                    // std's Command, given a uid and no groups, calls setgroups(0, NULL) before
                    // setuid: the site keeps none of root's supplementary groups
                    cmd.uid(uid).gid(gid);
                }
                (false, Some(user)) if std::env::var("USER").ok().as_deref() != Some(user.as_str()) => {
                    return Err(format!("รันเป็นผู้ใช้ {user} ต้องเริ่ม phs serve ด้วย root / running as {user} needs phs serve started as root"));
                }
                _ => {}
            }
        }
        let _ = eng;
        let mut child = cmd.spawn().map_err(|e| format!("{}: {e}", program.display()))?;
        if !probe {
            // which process runs this version: for people looking, and for tests
            let _ = fs::write(dir.join("pid"), format!("{}\n", child.id()));
        }
        let tag = if probe { format!("{} {version} ลอง", c.name) } else { format!("{} {version}", c.name) };
        let (tx, rx) = std::sync::mpsc::channel();
        pipe_to_log(child.stderr.take().unwrap(), self.log.clone(), tag.clone(), Some(tx));
        pipe_to_log(child.stdout.take().unwrap(), self.log.clone(), tag, None);
        Ok((Run { version: version.to_string(), dir: dir.to_path_buf(), child, started: Instant::now() }, Some(rx)))
    }

    /// The new version on a port of its own, asked for `/`: does it start and answer?
    fn probe(&mut self, eng: &Engine, version: &str, dir: &Path) -> Result<(), String> {
        let (mut run, rx) = self.start(eng, version, dir, "127.0.0.1:0", true)?;
        let rx = rx.unwrap();
        let result = (|| {
            let t = Instant::now();
            let addr = loop {
                if let Ok(a) = rx.recv_timeout(Duration::from_millis(100)) {
                    break a;
                }
                if let Ok(Some(st)) = run.child.try_wait() {
                    return Err(format!("จบเองทันที ({st}) / ended at once"));
                }
                if t.elapsed() > Duration::from_secs(30) {
                    return Err("ไม่บอกที่อยู่ใน 30 วินาที / did not listen in 30 s".into());
                }
            };
            let r = phai_get(&addr, "/").map_err(|e| format!("ถาม / ไม่ได้: {e}"))?;
            if r >= 500 {
                return Err(format!("/ ตอบ {r}"));
            }
            Ok(())
        })();
        run.tell_to_stop();
        let t = Instant::now();
        while run.child.try_wait().ok().flatten().is_none() && t.elapsed() < Duration::from_secs(10) {
            std::thread::sleep(Duration::from_millis(20));
        }
        let _ = run.child.kill();
        let _ = run.child.wait();
        let _ = fs::remove_file(run.stop_file());
        result
    }

    fn tick(&mut self, eng: &Engine) {
        // old versions that have finished: their folders go
        self.stopping.retain_mut(|(run, since)| {
            let done = run.child.try_wait().ok().flatten().is_some();
            if !done && since.elapsed() > Duration::from_secs(120) {
                let _ = run.child.kill();
                let _ = run.child.wait();
            } else if !done {
                return true;
            }
            let _ = fs::remove_dir_all(&run.dir);
            false
        });

        let Some(version) = version_of(&self.conf.phsa) else {
            self.tell(&format!("{}: ยังไม่มีไฟล์ {} / no .phsa yet", self.conf.name, self.conf.phsa.display()));
            return;
        };
        // copied in whole? the same size and time for 2 seconds
        match &self.seen {
            Some((v, since)) if *v == version => {
                if since.elapsed() < Duration::from_secs(2) && self.current.is_some() {
                    return;
                }
            }
            _ => {
                self.seen = Some((version.clone(), Instant::now()));
                if self.current.is_some() {
                    return;
                }
                std::thread::sleep(Duration::from_millis(0));
            }
        }

        // the running one died: start again (after a wait while it keeps dying)
        if let Some(run) = &mut self.current {
            if let Ok(Some(status)) = run.child.try_wait() {
                let quick = run.started.elapsed() < Duration::from_secs(10);
                self.failures = if quick { self.failures + 1 } else { 1 };
                let wait = Duration::from_secs((1u64 << self.failures.min(6)).min(60) / 2);
                say(&self.log, &format!("{} {} จบเอง ({status}) เริ่มใหม่ใน {} วินาที / ended, starting again in {} s", self.conf.name, run.version, wait.as_secs(), wait.as_secs()));
                self.next_try = Instant::now() + wait;
                let v = run.version.clone();
                let dir = run.dir.clone();
                self.current = None;
                if v != version {
                    let _ = fs::remove_dir_all(&dir);
                }
            }
        }
        if Instant::now() < self.next_try {
            return;
        }
        let running = self.current.as_ref().map(|r| r.version.clone());
        if running.as_deref() == Some(version.as_str()) || self.bad.as_deref() == Some(version.as_str()) {
            return;
        }

        // a version to start: unpack it beside the others
        let dir = eng.state.join("run").join(&self.conf.name).join(&version);
        if !phsa::program(&dir).exists() {
            let _ = fs::remove_dir_all(&dir);
            // the file is copied into phs's own folder first, and that copy is checked and
            // unpacked: a swap of the original after the check changes nothing (p4)
            let copy = dir.with_extension("phsa");
            let keys_dir = eng.config.join("keys");
            let got = fs::create_dir_all(dir.parent().unwrap())
                .and_then(|_| fs::copy(&self.conf.phsa, &copy))
                .map_err(|e| format!("{}: {e}", self.conf.phsa.display()))
                .and_then(|_| {
                    let (keys, bad) = crate::sign::keys(&keys_dir);
                    for b in bad {
                        say(&self.log, &format!("{}: {b}", self.conf.name));
                    }
                    // unsigned runs only on a machine that never asked for signatures: no keys
                    // folder at all. A folder that is there, even empty or with only keys that
                    // cannot be read, means signed ones only (fail closed, the audit of 2026-12-12)
                    let unsigned_ok = keys.is_empty() && !keys_dir.exists();
                    match crate::sign::check(&copy, &keys)? {
                        Some(who) => say(&self.log, &format!("{} รุ่น {version} ลงนามโดย {who} / signed by {who}", self.conf.name)),
                        None if unsigned_ok => say(&self.log, &format!(
                            "{} รุ่น {version} ไม่ได้ลงนาม และ {} ไม่มีกุญแจ: ใครเขียนไฟล์นี้ได้ก็เปลี่ยนเว็บได้ / not signed and no keys in {}: whoever can write the file can change the site",
                            self.conf.name,
                            keys_dir.display(),
                            keys_dir.display()
                        )),
                        None => return Err(format!(
                            "{}: ไม่ได้ลงนาม แต่เครื่องนี้รับแค่ที่ลงนาม (มี {}) / not signed, and this machine runs only signed ones ({} is there)",
                            self.conf.phsa.display(),
                            keys_dir.display(),
                            keys_dir.display()
                        )),
                    }
                    Ok(())
                })
                .and_then(|_| phsa::unpack(&copy, &dir))
                .and_then(|info| info.runs_here().map(|_| info));
            let _ = fs::remove_file(&copy);
            if let Err(e) = got {
                say(&self.log, &format!("{}: {e}", self.conf.name));
                let _ = fs::remove_dir_all(&dir);
                self.bad = Some(version);
                return;
            }
        }
        if self.current.is_some() {
            if let Err(e) = self.probe(eng, &version, &dir) {
                say(&self.log, &format!("{} รุ่น {version} ใช้ไม่ได้: {e} คงรุ่น {} ไว้ / version does not start, keeping the running one", self.conf.name, running.unwrap_or_default()));
                self.bad = Some(version);
                let _ = fs::remove_dir_all(&dir);
                return;
            }
        }
        let listen = self.conf.listen.clone();
        match self.start(eng, &version, &dir, &listen, false) {
            Ok((run, _)) => {
                if let Some(old) = self.current.take() {
                    old.tell_to_stop();
                    say(&self.log, &format!("{}: เปลี่ยนจาก {} เป็น {version} / switching versions", self.conf.name, old.version));
                    self.stopping.push((old, Instant::now()));
                } else {
                    say(&self.log, &format!("{} {version} เริ่มที่ {listen} / started", self.conf.name));
                }
                self.current = Some(run);
                self.bad = None;
            }
            Err(e) => {
                say(&self.log, &format!("{}: {e}", self.conf.name));
                self.failures += 1;
                self.next_try = Instant::now() + Duration::from_secs((1u64 << self.failures.min(6)).min(60));
            }
        }
    }

    fn tell(&mut self, text: &str) {
        if self.said != text {
            say(&self.log, text);
            self.said = text.to_string();
        }
    }

    /// Stops it: told to finish, then ended if it will not.
    fn stop(&mut self) {
        let mut runs: Vec<Run> = self.stopping.drain(..).map(|(r, _)| r).collect();
        runs.extend(self.current.take());
        for r in &runs {
            r.tell_to_stop();
        }
        let t = Instant::now();
        for mut r in runs {
            while r.child.try_wait().ok().flatten().is_none() && t.elapsed() < Duration::from_secs(30) {
                std::thread::sleep(Duration::from_millis(20));
            }
            let _ = r.child.kill();
            let _ = r.child.wait();
            let _ = fs::remove_dir_all(&r.dir);
        }
    }
}

/// A plain GET, for the probe: the status.
fn phai_get(addr: &str, path: &str) -> std::io::Result<u16> {
    use std::io::Read;
    let mut s = std::net::TcpStream::connect(addr)?;
    s.set_read_timeout(Some(Duration::from_secs(30)))?;
    s.write_all(format!("GET {path} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n").as_bytes())?;
    let mut head = [0u8; 12];
    s.read_exact(&mut head)?;
    std::str::from_utf8(&head[9..12]).ok().and_then(|c| c.parse().ok()).ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidData, "not HTTP"))
}

/// Serves every site in `config/sites/` until `stop` is set (the program: until it is ended).
pub fn serve(eng: &Engine, stop: &std::sync::atomic::AtomicBool) -> Result<(), String> {
    for d in [eng.state.join("run"), eng.state.join("sites"), eng.state.join("data"), eng.log.clone()] {
        fs::create_dir_all(&d).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    // what an engine before this one left running: told to stop, so the address comes free
    if let Ok(sites) = fs::read_dir(eng.state.join("run")) {
        for s in sites.flatten() {
            for v in fs::read_dir(s.path()).into_iter().flatten().flatten() {
                if v.path().is_dir() {
                    let _ = fs::write(v.path().join("stop"), b"stop\n");
                }
            }
        }
    }
    let left_from_before = Instant::now();
    let mut sites: BTreeMap<PathBuf, Site> = BTreeMap::new();
    eprintln!("phs: serve {} (state {}, log {})", eng.config.display(), eng.state.display(), eng.log.display());
    // `phs serve stop` leaves this file: every site is told to finish what it is answering and
    // end, then phs ends (the service's stop; the audit of 2026-12-12: a plain kill gave the
    // sites no time). phs itself takes no signal handler: that would need unsafe code
    let stop_file = eng.state.join("stop");
    let _ = fs::remove_file(&stop_file);
    while !stop.load(std::sync::atomic::Ordering::SeqCst) {
        if stop_file.exists() {
            eprintln!("phs: serve stop: หยุดทุกเว็บ / stopping every site");
            break;
        }
        // the settings, read again each round
        let mut files: Vec<PathBuf> = fs::read_dir(eng.config.join("sites"))
            .map(|d| d.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "toml")).collect())
            .unwrap_or_default();
        files.sort();
        for gone in sites.keys().filter(|k| !files.contains(k)).cloned().collect::<Vec<_>>() {
            let mut s = sites.remove(&gone).unwrap();
            say(&s.log, &format!("{}: ตั้งค่าถูกเอาออก หยุดเว็บ / settings removed, stopping", s.conf.name));
            s.stop();
        }
        for f in files {
            let conf = match site_conf(&f, &eng.state) {
                Ok(c) => c,
                Err(e) => {
                    if let Some(s) = sites.get_mut(&f) {
                        s.tell(&e);
                    } else {
                        eprintln!("phs: {e}");
                    }
                    continue;
                }
            };
            if let Some(s) = sites.get_mut(&f) {
                if s.conf != conf {
                    say(&s.log, &format!("{}: ตั้งค่าเปลี่ยน เริ่มใหม่ / settings changed, starting again", s.conf.name));
                    s.stop();
                    sites.remove(&f);
                }
            }
            sites.entry(f.clone()).or_insert_with(|| {
                let log = Arc::new(Mutex::new(Log::new(eng.log.join(format!("{}.log", conf.name)), eng.log_max)));
                Site { conf, log, current: None, stopping: Vec::new(), failures: 0, next_try: Instant::now(), seen: None, bad: None, said: String::new() }
            });
        }
        for s in sites.values_mut() {
            s.tick(eng);
        }
        // folders of versions no longer running (left by an engine before, once they ended)
        if left_from_before.elapsed() > Duration::from_secs(5) {
            let live: Vec<PathBuf> = sites.values().flat_map(|s| s.current.iter().map(|r| r.dir.clone()).chain(s.stopping.iter().map(|(r, _)| r.dir.clone()))).collect();
            if let Ok(names) = fs::read_dir(eng.state.join("run")) {
                for n in names.flatten() {
                    for v in fs::read_dir(n.path()).into_iter().flatten().flatten() {
                        if !live.contains(&v.path()) && v.path().join("stop").exists() {
                            let _ = fs::remove_dir_all(v.path());
                        }
                    }
                }
            }
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    for s in sites.values_mut() {
        s.stop();
    }
    let _ = fs::remove_file(&stop_file);
    Ok(())
}

/// `phs serve stop`: asks the running `phs serve` to stop every site and end, and waits for it
/// (at most `wait`). Nothing running: the file is taken away again after the wait.
pub fn ask_to_stop(eng: &Engine, wait: Duration) -> Result<(), String> {
    let f = eng.state.join("stop");
    fs::write(&f, b"stop\n").map_err(|e| format!("{}: {e}", f.display()))?;
    let t = Instant::now();
    while t.elapsed() < wait {
        if !f.exists() {
            eprintln!("phs: serve หยุดแล้ว / stopped");
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    let _ = fs::remove_file(&f);
    Err(format!("phs serve ไม่ตอบใน {} วินาที / did not stop within {} s", wait.as_secs(), wait.as_secs()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn site_settings() {
        let d = std::env::temp_dir().join(format!("phs-conf-{}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        let f = d.join("shop.toml");
        fs::write(&f, "listen = \"127.0.0.1:9001\"\nfastcgi = true\nuser = \"shop\"\nthreads = 4\n").unwrap();
        let c = site_conf(&f, Path::new("/var/lib/phs")).unwrap();
        assert_eq!(c.name, "shop");
        assert_eq!(c.phsa, Path::new("/var/lib/phs/sites/shop.phsa"));
        assert_eq!(c.data, Path::new("/var/lib/phs/data/shop"));
        assert!(c.fastcgi && c.threads == Some(4));
        fs::write(&f, "fastcgi = true\n").unwrap();
        assert!(site_conf(&f, Path::new("/x")).unwrap_err().contains("listen"));
        fs::write(&f, "name = \"../etc\"\nlisten = \"x\"\n").unwrap();
        assert!(site_conf(&f, Path::new("/x")).is_err());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn logs_turn_over() {
        let d = std::env::temp_dir().join(format!("phs-log-{}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        let mut l = Log::new(d.join("a.log"), 1000);
        for i in 0..200 {
            l.line(&format!("บรรทัด {i}"));
        }
        assert!(fs::metadata(d.join("a.log")).unwrap().len() < 1100);
        assert!(d.join("a.log.1").exists());
        assert!(fs::read_to_string(d.join("a.log")).unwrap().contains("บรรทัด 199"));
        assert_eq!(stamp().len(), 19);
        let _ = fs::remove_dir_all(&d);
    }
}
