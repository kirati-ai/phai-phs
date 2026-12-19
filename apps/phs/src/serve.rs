//! `phs serve`: the engine that keeps every site of a machine running (docs/blueprint.md 3.1),
//! as php-fpm keeps PHP's. Settings: `/etc/phs/phs.toml` and one file a site in
//! `/etc/phs/sites/*.toml`; each site is a `.phsa` (`/var/lib/phs/sites/<name>.phsa`).
//!
//! What it bears, each written for:
//! - a site that dies: started again, waiting 1, 2, 4... up to 60 seconds while it keeps dying
//!   within 10 seconds of starting;
//! - a new `.phsa` copied over the old: the new version is first started on a port of its own and
//!   asked for every page it lists (`pages` in its phsa.toml; `/` for an older one); only when
//!   each answers below 500 is it started on the site's address, and the
//!   old one is told to finish what it has and end (its stop file). On Linux the engine holds the
//!   site's listening socket and both versions take from it, so no visitor is refused in between
//!   ([`Site::socket`]); elsewhere, and for a site built by an older PHS, the new one waits for
//!   the address, and who comes in that moment is refused. A version that does not start is said in the log and the old one goes on.
//! - a `.phsa` half copied: read only when its size and time have stayed the same for 2 seconds;
//!   a broken one is refused by its unpacking, not run.
//! - the engine itself stopped hard and started again: every run folder left gets its stop
//!   file, so a site still running from before finishes and frees its address for the new one.
//! - phs itself replaced by a newer one (`phs serve upgrade`, what install.sh asks; Linux): the
//!   engine becomes the new program in the same process (execve), so every site goes on answering,
//!   is still its child, and still writes to its log (handover.rs).
//! - a site's settings removed: the site is stopped; changed: started again with the new ones.
//! - logs that would grow for months: each site's output goes through the engine into
//!   `/var/log/phs/<name>.log`, which is turned to `.log.1` past `log_max_mb` (10).
//! - root: a site runs as its `user` (default `phs`), never as root; its data folder is its own.

use std::collections::BTreeMap;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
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
        // Whole paths: each site is started with its data folder as its working folder, so a
        // relative --state (`phs serve --state lib`) would name its program from the wrong place
        // (Linux: ENOENT, the site never starts; Windows looked from phs's own folder and worked)
        for p in [&mut e.config, &mut e.state, &mut e.log] {
            *p = std::path::absolute(&*p).map_err(|err| format!("{}: {err}", p.display()))?;
        }
        Ok(e)
    }
}

/// One site's settings (`/etc/phs/sites/<name>.toml`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SiteConf {
    pub name: String,
    /// The name its `.phsa` must carry in `phsa.toml` (default: `name`): a package signed for
    /// another site with the same key is not run in this one's place.
    pub package: Option<String>,
    /// Whether a signed `.phsa` built before the one last started may run (default: no; the last
    /// one's `built` is kept in `<state>/run/<name>/.built`, so a restart does not forget it).
    pub allow_rollback: bool,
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
    /// The most a multipart upload may hold, in megabytes (64; 0: no uploads): `--max-upload`.
    pub max_upload: Option<i64>,
    /// The most memory one request's page may take, in megabytes (256; 0: no budget): `--max-memory`.
    pub max_memory: Option<i64>,
    /// The site's database, as phs-db reads `PHS_DB`: `mysql://user:password@127.0.0.1/shop`,
    /// `postgres://...`, `phai-sql:/var/lib/phs/data/shop/site.phdb`; none: phs-db's own file
    /// in the data folder. `db_key`: an encrypted file's key (`PHS_DB_KEY`).
    pub db: Option<String>,
    pub db_key: Option<String>,
}

const SITE_KEYS: [&str; 19] = ["name", "package", "allow_rollback", "phsa", "listen", "fastcgi", "user", "threads", "page_limit", "session_idle", "data", "trust_proxy", "wall", "max_per_ip", "rate_per_ip", "max_upload", "max_memory", "db", "db_key"];

/// Whether a database address carries a secret: a password before the `@`, an SSH password or
/// a file's key after the `?`.
fn holds_secret(db: &str) -> bool {
    let login = db.split_once("://").map(|(_, r)| r.split(['/', '?']).next().unwrap_or("")).unwrap_or("");
    let login = login.rsplit_once('@').map(|(l, _)| l).unwrap_or("");
    login.contains(':') || db.split_once('?').is_some_and(|(_, q)| q.split('&').any(|kv| kv.starts_with("ssh_password=") || kv.starts_with("key=")))
}

/// The files a database address names that the site must open itself (a Phai SQL file, an SSH
/// key file), each with what it is: under the wall a site reads and writes only its data
/// folder (and its own version), so each must be there.
fn files_of(db: &str) -> Vec<(&'static str, String)> {
    let mut out = Vec::new();
    let (body, query) = db.split_once('?').unwrap_or((db, ""));
    let lower = body.to_ascii_lowercase();
    if let Some(p) = ["phai-sql:", "phaisql:", "sqlite:", "file:"].iter().find(|p| lower.starts_with(*p)) {
        out.push(("the database file", body[p.len()..].trim_start_matches("//").to_string()));
    } else if !body.contains("://") {
        out.push(("the database file", body.to_string()));
    }
    for kv in query.split('&') {
        if let Some(v) = kv.strip_prefix("ssh_key_file=") {
            out.push(("the SSH key file", v.to_string()));
        }
    }
    out
}

/// A site's database settings checked before it starts: an address with a secret in a file
/// others may read is refused; a file the wall would keep the site from is refused too.
fn check_db(file: &Path, db: Option<&str>, db_key: Option<&str>, data: &Path, wall: Option<&str>) -> Result<(), String> {
    let Some(db) = db.or(db_key.map(|_| "")) else { return Ok(()) };
    if holds_secret(db) || db_key.is_some() {
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            let m = fs::metadata(file).map_err(|e| format!("{}: {e}", file.display()))?;
            if m.mode() & 0o077 != 0 {
                return Err(format!(
                    "{}: มีรหัสผ่านของฐานข้อมูล แต่ผู้อื่นอ่านไฟล์ได้: chmod 600 {0} / holds the database's password and others may read it: chmod 600",
                    file.display()
                ));
            }
        }
    }
    if wall != Some("0") {
        // the site starts in its data folder: a relative path is beneath it unless it climbs out
        let slash = |s: &str| s.replace('\\', "/");
        let inside = slash(&data.to_string_lossy()).trim_end_matches('/').to_string() + "/";
        for (what, path) in files_of(db) {
            let p = slash(&path);
            let absolute = p.starts_with('/') || Path::new(&path).is_absolute();
            let climbs = p.split('/').any(|c| c == "..");
            if climbs || (absolute && !p.starts_with(&inside)) {
                return Err(format!(
                    "{}: {path} ({what}) อยู่นอกโฟลเดอร์ข้อมูลของเว็บ {}: กำแพงของเว็บไม่ให้เปิด ย้ายไปไว้ในนั้น / is outside the site's data folder, which the wall keeps it to: move it there",
                    file.display(),
                    data.display()
                ));
            }
        }
    }
    Ok(())
}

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
    let data = c.str("data")?.map(PathBuf::from).unwrap_or_else(|| state.join("data").join(&name));
    let (db, db_key, wall) = (c.str("db")?, c.str("db_key")?, c.str("wall")?);
    check_db(file, db.as_deref(), db_key.as_deref(), &data, wall.as_deref())?;
    Ok(SiteConf {
        phsa: c.str("phsa")?.map(PathBuf::from).unwrap_or_else(|| state.join("sites").join(format!("{name}.phsa"))),
        data,
        db,
        db_key,
        package: c.str("package")?,
        allow_rollback: c.bool("allow_rollback")?.unwrap_or(false),
        name,
        listen,
        fastcgi: c.bool("fastcgi")?.unwrap_or(false),
        user: c.str("user")?,
        threads: c.int("threads")?,
        page_limit: c.int("page_limit")?,
        session_idle: c.int("session_idle")?,
        trust_proxy: c.str("trust_proxy")?,
        wall,
        max_per_ip: c.int("max_per_ip")?,
        rate_per_ip: c.int("rate_per_ip")?,
        max_upload: c.int("max_upload")?,
        max_memory: c.int("max_memory")?,
    })
}

/// A site's log: the engine writes it, so it can turn it over while the site runs.
pub(crate) struct Log {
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
            // a site's log may say what its people sent: read by root only
            let mut o = fs::OpenOptions::new();
            o.create(true).append(true);
            #[cfg(unix)]
            std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
            self.file = o.open(&self.path).ok();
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

pub(crate) type SharedLog = Arc<Mutex<Log>>;

pub(crate) fn say(log: &SharedLog, text: &str) {
    eprintln!("phs: {text}");
    log.lock().unwrap_or_else(|e| e.into_inner()).line(&format!("[phs] {text}"));
}

/// Sends a child's output into the log, a line at a time; `addr` hears the line that says where
/// it listens.
pub(crate) fn pipe_to_log(r: impl std::io::Read + Send + 'static, log: SharedLog, tag: String, addr: Option<std::sync::mpsc::Sender<String>>) {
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

/// A site's process: started by this engine, or by the one it was before `phs serve upgrade`.
pub(crate) enum Proc {
    Started(Child),
    #[cfg(target_os = "linux")]
    Kept(phs_keep::Kept),
}

impl Proc {
    #[cfg(target_os = "linux")]
    pub(crate) fn id(&self) -> u32 {
        match self {
            Proc::Started(c) => c.id(),
            Proc::Kept(k) => k.id(),
        }
    }
    fn try_wait(&mut self) -> std::io::Result<Option<ExitStatus>> {
        match self {
            Proc::Started(c) => c.try_wait(),
            #[cfg(target_os = "linux")]
            Proc::Kept(k) => k.try_wait(),
        }
    }
    pub(crate) fn wait(&mut self) -> std::io::Result<ExitStatus> {
        match self {
            Proc::Started(c) => c.wait(),
            #[cfg(target_os = "linux")]
            Proc::Kept(k) => k.wait(),
        }
    }
    fn kill(&mut self) -> std::io::Result<()> {
        match self {
            Proc::Started(c) => c.kill(),
            #[cfg(target_os = "linux")]
            Proc::Kept(k) => k.kill(),
        }
    }
}

pub(crate) struct Run {
    pub(crate) version: String,
    pub(crate) dir: PathBuf,
    pub(crate) child: Proc,
    pub(crate) started: Instant,
    /// Hears where it listens, once it does; none for one handed over (it listened).
    heard: Option<std::sync::mpsc::Receiver<String>>,
    /// Its errors and output (the log's threads read copies of these), to hand to a newer phs.
    #[cfg(target_os = "linux")]
    pub(crate) pipes: Vec<std::os::fd::OwnedFd>,
}

impl Run {
    /// One the engine before `phs serve upgrade` started.
    #[cfg(target_os = "linux")]
    pub(crate) fn handed(version: String, dir: PathBuf, child: Proc, started: Instant, pipes: Vec<std::os::fd::OwnedFd>) -> Run {
        Run { version, dir, child, started, heard: None, pipes }
    }
    fn stop_file(&self) -> PathBuf {
        self.dir.join("stop")
    }
    pub(crate) fn tell_to_stop(&self) {
        let _ = fs::write(self.stop_file(), b"stop\n");
    }
}

pub(crate) struct Site {
    pub(crate) conf: SiteConf,
    pub(crate) log: SharedLog,
    pub(crate) current: Option<Run>,
    pub(crate) stopping: Vec<(Run, Instant)>,
    failures: u32,
    next_try: Instant,
    /// The site's listening socket and the address it was made for (Linux; [`Site::socket`]).
    pub(crate) listener: Option<(String, std::net::TcpListener)>,
    /// A version that ended before it listened on the engine's socket: it binds its own.
    alone: Option<String>,
    /// The `.phsa` as last seen (size, time) and since when it has stayed so.
    seen: Option<(String, Instant)>,
    /// A version that did not start: not tried again until the `.phsa` changes.
    bad: Option<String>,
    said: String,
    /// The version this engine unpacked and checked, and its `built`: only its folder is used
    /// again (after a crash); a folder left by an engine before is unpacked and checked anew.
    checked: Option<(String, i64)>,
    /// The `built` of the version last started, from `.built`: an older signed one is refused.
    built: Option<i64>,
    /// What the `.phsa` of the version checked says (its build and pages).
    info: Option<(String, phsa::Info)>,
    /// What `phs serve status` shows: the version running, and the last one put in and what
    /// became of it.
    pub(crate) state: State,
}

/// A site's versions as `phs serve status` shows them (`run/<site>/.status`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct State {
    /// The version running: the `.phsa`'s version, its build, since when (seconds since 1970).
    pub running: Option<(String, String, i64)>,
    /// The last version put in: version, build, accepted or not, why not, when.
    pub last: Option<(String, String, bool, String, i64)>,
    /// How many pages the version running was checked on before it was started.
    pub pages: usize,
}

impl State {
    pub fn text(&self) -> String {
        use crate::conf::quote;
        let mut t = String::from("# phs serve: this site's versions (phs serve status)\n");
        if let Some((v, b, since)) = &self.running {
            t.push_str(&format!("running = {}\nrunning_build = {}\nrunning_since = {since}\nchecked_pages = {}\n", quote(v), quote(b), self.pages));
        }
        if let Some((v, b, ok, why, at)) = &self.last {
            t.push_str(&format!("last = {}\nlast_build = {}\nlast_ok = {ok}\nlast_why = {}\nlast_at = {at}\n", quote(v), quote(b), quote(why)));
        }
        t
    }

    pub fn parse(text: &str, file: &str) -> Result<State, String> {
        let c = Conf::parse(text, file)?;
        let running = match c.str("running")? {
            Some(v) => Some((v, c.str("running_build")?.unwrap_or_default(), c.int("running_since")?.unwrap_or(0))),
            None => None,
        };
        let last = match c.str("last")? {
            Some(v) => Some((v, c.str("last_build")?.unwrap_or_default(), c.bool("last_ok")?.unwrap_or(false), c.str("last_why")?.unwrap_or_default(), c.int("last_at")?.unwrap_or(0))),
            None => None,
        };
        Ok(State { running, last, pages: c.int("checked_pages")?.unwrap_or(0).max(0) as usize })
    }
}

/// Where a site's [`State`] is kept.
pub fn state_file(state: &Path, site: &str) -> PathBuf {
    state.join("run").join(site).join(".status")
}

fn unix_now() -> i64 {
    SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

/// Which `.phsa` this is: its time to the nanosecond, its size and (on Unix) its inode, so a new
/// file of the same size copied in within the same second is still seen as new (PHS-MED-03). A
/// file made to look the same in all of them is still checked before it runs: at the next start.
pub(crate) fn version_of(phsa: &Path) -> Option<String> {
    let m = fs::metadata(phsa).ok()?;
    let t = m.modified().ok()?.duration_since(SystemTime::UNIX_EPOCH).ok()?;
    #[cfg(unix)]
    let ino = std::os::unix::fs::MetadataExt::ino(&m);
    #[cfg(not(unix))]
    let ino = 0u64;
    Some(format!("{}-{:09}-{}-{ino}", t.as_secs(), t.subsec_nanos(), m.len()))
}

/// The most a `.phsa` may be (what unpacking allows, 4 GiB, and its tar headers).
const PHSA_MOST: u64 = (4 << 30) + (64 << 20);

/// Copies a `.phsa` into phs's own folder: only a plain file, at most [`PHSA_MOST`], and read from
/// the very handle checked. A FIFO put at its path held the engine, and every site with it, for
/// ever; a huge file filled the disk before the check (Fable's review F-14). Opened without
/// blocking, so a FIFO is refused rather than waited on.
fn copy_phsa(from: &Path, to: &Path) -> std::io::Result<u64> {
    let mut o = fs::OpenOptions::new();
    o.read(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::custom_flags(&mut o, 0o4000); // O_NONBLOCK
    let f = o.open(from)?;
    let m = f.metadata()?;
    if !m.is_file() {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, "ไม่ใช่ไฟล์ธรรมดา / not a plain file"));
    }
    if m.len() > PHSA_MOST {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, "ใหญ่เกิน 4 GiB / over 4 GiB"));
    }
    let mut out = fs::File::create(to)?;
    let n = std::io::copy(&mut std::io::Read::take(&f, PHSA_MOST + 1), &mut out)?;
    if n > PHSA_MOST {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, "ใหญ่เกิน 4 GiB / over 4 GiB"));
    }
    Ok(n)
}

/// Where a site's last started `built` is kept, across restarts of the engine.
fn built_file(state: &Path, site: &str) -> PathBuf {
    state.join("run").join(site).join(".built")
}

fn read_built(f: &Path) -> Option<i64> {
    fs::read_to_string(f).ok()?.trim().parse().ok()
}

/// Written beside and renamed into place: a stop half way leaves the old number, never none.
fn write_built(f: &Path, built: i64) -> std::io::Result<()> {
    write_whole(f, &format!("{built}\n"))
}

/// Written beside and renamed into place, root's alone (0600).
pub(crate) fn write_whole(f: &Path, text: &str) -> std::io::Result<()> {
    let tmp = f.with_extension("tmp");
    let mut o = fs::OpenOptions::new();
    o.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
    let mut file = o.open(&tmp)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()?;
    drop(file);
    fs::rename(&tmp, f)
}

/// The version phs unpacked is root's, and under the service's `UMask=0077` no one else's: the
/// site's user could not reach its own program (found on the first real server, 2026-12-13:
/// "Permission denied" for `run/<site>/<version>/site`). Its group may read and run it, never write
/// it: everything root's with the site's group, folders and programs 0750, other files 0640;
/// `run/` above only to pass through (0711, no listing of the other sites). A link is left as it
/// is (lchown changes the link itself, not what it points at).
#[cfg(unix)]
fn open_to_site(dir: &Path, gid: u32) -> Result<(), String> {
    use std::os::unix::fs::{lchown, MetadataExt, PermissionsExt};
    let set = |p: &Path, mode: u32| -> Result<(), String> {
        let m = fs::symlink_metadata(p).map_err(|e| format!("{}: {e}", p.display()))?;
        if m.file_type().is_symlink() {
            return Ok(());
        }
        lchown(p, Some(0), Some(gid)).map_err(|e| format!("{}: {e}", p.display()))?;
        let mode = match mode {
            0 if m.is_dir() || m.mode() & 0o100 != 0 => 0o750,
            0 => 0o640,
            m => m,
        };
        fs::set_permissions(p, fs::Permissions::from_mode(mode)).map_err(|e| format!("{}: {e}", p.display()))
    };
    let site = dir.parent().ok_or("run/<site>")?;
    if let Some(run) = site.parent() {
        let m = fs::symlink_metadata(run).map_err(|e| format!("{}: {e}", run.display()))?;
        if m.uid() == 0 && m.is_dir() {
            fs::set_permissions(run, fs::Permissions::from_mode(0o711)).map_err(|e| format!("{}: {e}", run.display()))?;
        }
    }
    set(site, 0o750)?;
    let mut todo = vec![dir.to_path_buf()];
    while let Some(d) = todo.pop() {
        set(&d, 0)?;
        if fs::symlink_metadata(&d).map(|m| m.is_dir()).unwrap_or(false) {
            for e in fs::read_dir(&d).map_err(|e| format!("{}: {e}", d.display()))?.flatten() {
                todo.push(e.path());
            }
        }
    }
    Ok(())
}

/// Every folder above a site's data folder, as it is now, may be changed by root alone (owned by
/// root, not writable by group or others), and a link on the way is root's: otherwise whoever may
/// change one could put a link there between the check and lchown, and be handed any folder of
/// the machine (lchown leaves only the last name's link alone; PHS-MED-03). A folder not there yet
/// is made by root.
#[cfg(unix)]
fn only_root_above(data: &Path) -> Result<(), String> {
    use std::os::unix::fs::MetadataExt;
    let full = if data.is_absolute() { data.to_path_buf() } else { std::env::current_dir().map_err(|e| e.to_string())?.join(data) };
    let parts: Vec<_> = full.components().collect();
    let mut at = PathBuf::new();
    for part in &parts[..parts.len().saturating_sub(1)] {
        at.push(part);
        let bad = |why: &str| format!("{}: {} ทุกโฟลเดอร์เหนือโฟลเดอร์ข้อมูลต้องเป็นของ root และคนอื่นเขียนไม่ได้ / every folder above the data folder must be root's and not writable by others ({why})", data.display(), at.display());
        let m = match fs::symlink_metadata(&at) {
            Ok(m) => m,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(format!("{}: {e}", at.display())),
        };
        let m = if m.file_type().is_symlink() {
            if m.uid() != 0 {
                return Err(bad("a link not root's"));
            }
            fs::metadata(&at).map_err(|e| format!("{}: {e}", at.display()))?
        } else {
            m
        };
        if !m.is_dir() {
            return Err(bad("not a folder"));
        }
        if m.uid() != 0 || m.mode() & 0o022 != 0 {
            return Err(bad("owner or mode"));
        }
    }
    Ok(())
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

/// Whether phs serve runs as root, from the kernel's own word (/proc/self belongs to the
/// effective uid). Not knowing is an error, never "no": a root engine that thought itself a user
/// would start its sites as root (Fable's review F-03).
#[cfg(unix)]
fn runs_as_root() -> Result<bool, String> {
    fs::metadata("/proc/self").map(|m| std::os::unix::fs::MetadataExt::uid(&m) == 0).map_err(|e| {
        format!("/proc/self: {e}: บอกไม่ได้ว่า phs serve รันเป็นใคร จึงไม่เริ่มเว็บ (ต้องมี /proc) / cannot tell who phs serve runs as, so no site starts (needs /proc)")
    })
}

/// A site binds its own port after it runs as its user, who may not bind below the kernel's
/// `ip_unprivileged_port_start` (1024 unless set): say so before starting it, not as EACCES in its
/// log (Fable's review F-11).
#[cfg(unix)]
fn low_port_allowed(listen: &str) -> Result<(), String> {
    let Ok(addr) = listen.parse::<std::net::SocketAddr>() else { return Ok(()) };
    let start = fs::read_to_string("/proc/sys/net/ipv4/ip_unprivileged_port_start").ok().and_then(|t| t.trim().parse::<u16>().ok()).unwrap_or(1024);
    // port 0 is "any free one" (the system gives one from the high range): phs serve tries a new
    // version there before it swaps; it was refused as "below 1024" (found on the real server
    // 2026-12-13: every new version kept out, the old one left running)
    if addr.port() != 0 && addr.port() < start {
        return Err(format!(
            "{listen}: เว็บรันเป็นผู้ใช้ธรรมดา bind พอร์ตต่ำกว่า {start} ไม่ได้ ใช้ nginx/Caddy ข้างหน้า (listen = \"127.0.0.1:8080\") หรือตั้ง sysctl net.ipv4.ip_unprivileged_port_start={} / a site runs as a plain user and cannot bind below port {start}: put nginx or Caddy in front, or set that sysctl",
            addr.port()
        ));
    }
    Ok(())
}

/// The whole environment a site starts with. On Unix the engine's own is cleared first, and
/// everything the site needs is set after that: PHS_WALL set before the clear never reached the
/// site, so its wall never went up (Fable's review F-01).
fn site_env(cmd: &mut Command, data: &Path, wall: &str, test_site: Option<String>, db: (Option<&str>, Option<&str>)) {
    #[cfg(unix)]
    {
        cmd.env_clear().env("PATH", "/usr/local/bin:/usr/bin:/bin").env("LANG", "C.UTF-8").env("HOME", data);
    }
    cmd.env("PHS_DATA", data).env("PHS_WALL", wall);
    // the site's database (phs-db): only the site's own process sees it (/proc/PID/environ is
    // its user's and root's), never its pages' visitors
    if let Some(a) = db.0 {
        cmd.env("PHS_DB", a);
    }
    if let Some(k) = db.1 {
        cmd.env("PHS_DB_KEY", k);
    }
    if let Some(k) = test_site {
        cmd.env("PHS_TEST_SITE", k);
    }
}

impl Site {
    pub(crate) fn new(eng: &Engine, conf: SiteConf) -> Site {
        let log = Arc::new(Mutex::new(Log::new(eng.log.join(format!("{}.log", conf.name)), eng.log_max)));
        let file = built_file(&eng.state, &conf.name);
        let built = read_built(&file);
        if built.is_none() && file.exists() {
            say(&log, &format!("{}: {} อ่านไม่ได้: ไม่รู้รุ่นที่เริ่มล่าสุด / cannot be read: the last version started is not known", conf.name, file.display()));
        }
        Site { conf, log, current: None, stopping: Vec::new(), failures: 0, next_try: Instant::now(), listener: None, alone: None, seen: None, bad: None, said: String::new(), checked: None, built, info: None, state: State::default() }
    }

    /// The socket the site listens on, for `version` to take as its standard input. The engine
    /// keeps it, so visitors who come while versions change (or while a site that died is started
    /// again) wait in its queue and are answered. `None`: the version binds the address itself.
    /// What if: built by an older PHS, which does not know of this (its program lacks the name of
    /// [`phs::server::LISTENER_ENV`]): the socket is closed, or the address would never come free;
    /// the version running holds the address itself (an older build): it is told to stop and the
    /// address taken as it comes free, the last time anyone is refused; the address cannot be had:
    /// the version tries itself and its log says why.
    #[cfg(target_os = "linux")]
    fn socket(&mut self, version: &str, program: &Path) -> Option<std::net::TcpListener> {
        let listen = self.conf.listen.clone();
        if self.alone.as_deref() == Some(version) || !knows_socket(program) {
            self.listener = None;
            return None;
        }
        if self.listener.as_ref().is_none_or(|(at, _)| *at != listen) {
            self.listener = None;
            let t = Instant::now();
            let l = loop {
                match phai_sys::listen::bind(listen.as_str(), phs::server::Config::default().backlog) {
                    Ok(l) => break l,
                    Err(e) if e.kind() == std::io::ErrorKind::AddrInUse && t.elapsed() < Duration::from_secs(2) => {
                        if let Some(old) = &self.current {
                            old.tell_to_stop();
                        }
                        std::thread::sleep(Duration::from_millis(5));
                    }
                    Err(_) => return None,
                }
            };
            l.set_nonblocking(true).ok()?;
            self.listener = Some((listen, l));
        }
        self.listener.as_ref()?.1.try_clone().ok()
    }

    fn start(&mut self, eng: &Engine, version: &str, dir: &Path, listen: &str, probe: bool) -> Result<Run, String> {
        let c = self.conf.clone();
        #[cfg(unix)]
        let as_root = runs_as_root()?;
        #[cfg(unix)]
        if as_root {
            only_root_above(&c.data)?;
        }
        fs::create_dir_all(&c.data).map_err(|e| format!("{}: {e}", c.data.display()))?;
        // the site's data is its own: no other user of the machine, and no other site run by
        // another user, reads its database through the folder (Fable's review F-04)
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&c.data, fs::Permissions::from_mode(0o700)).map_err(|e| format!("{}: {e}", c.data.display()))?;
        }
        let program = phsa::program(dir);
        let mut cmd = Command::new(&program);
        // Windows: no console window for a site (phs serve itself may have none, under Apache)
        #[cfg(windows)]
        std::os::windows::process::CommandExt::creation_flags(&mut cmd, 0x0800_0000); // CREATE_NO_WINDOW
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
        if let Some(n) = c.max_upload {
            cmd.arg("--max-upload").arg(n.max(0).to_string());
        }
        if let Some(n) = c.max_memory {
            cmd.arg("--max-memory").arg(n.max(0).to_string());
        }
        cmd.current_dir(&c.data).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
        site_env(&mut cmd, &c.data, c.wall.as_deref().unwrap_or("1"), std::env::var("PHS_TEST_SITE").ok(), (c.db.as_deref(), c.db_key.as_deref()));
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            match (as_root, &c.user) {
                (true, user) => {
                    let user = user.as_deref().unwrap_or("phs");
                    let (uid, gid) = user_ids(user)?;
                    if uid == 0 {
                        return Err("ไม่รันเว็บด้วย root: ตั้ง user ของเว็บ / a site never runs as root".into());
                    }
                    if gid == 0 {
                        return Err(format!("ผู้ใช้ {user} อยู่กลุ่ม root (gid 0): ใช้ผู้ใช้ที่มีกลุ่มของตัวเอง / {user}'s group is root (gid 0): use a user with a group of its own"));
                    }
                    low_port_allowed(listen)?;
                    open_to_site(dir, gid)?;
                    // chown follows a link: a data folder swapped for a link to /etc/shadow would
                    // hand that file to the site's user (the audit of 2026-12-12); and the folders
                    // above, now all there, again: none of them changed by anyone but root
                    only_root_above(&c.data)?;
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
        #[cfg(target_os = "linux")]
        if !probe {
            if let Some(l) = self.socket(version, &program) {
                cmd.stdin(Stdio::from(std::os::fd::OwnedFd::from(l))).env(phs::server::LISTENER_ENV, "1");
            }
        }
        let mut child = cmd.spawn().map_err(|e| format!("{}: {e}", program.display()))?;
        if !probe {
            // which process runs this version: for people looking, and for tests
            let _ = fs::write(dir.join("pid"), format!("{}\n", child.id()));
        }
        let tag = if probe { format!("{} {version} ลอง", c.name) } else { format!("{} {version}", c.name) };
        let (tx, rx) = std::sync::mpsc::channel();
        let (err, out) = (child.stderr.take().unwrap(), child.stdout.take().unwrap());
        // no copy (too many files open): this site runs, and an upgrade restarts the service
        #[cfg(target_os = "linux")]
        let pipes = {
            use std::os::fd::AsFd;
            [err.as_fd().try_clone_to_owned(), out.as_fd().try_clone_to_owned()].into_iter().flatten().collect()
        };
        pipe_to_log(err, self.log.clone(), tag.clone(), Some(tx));
        pipe_to_log(out, self.log.clone(), tag, None);
        let run = Run {
            version: version.to_string(),
            dir: dir.to_path_buf(),
            child: Proc::Started(child),
            started: Instant::now(),
            heard: Some(rx),
            #[cfg(target_os = "linux")]
            pipes,
        };
        Ok(run)
    }

    /// The new version on a port of its own, asked for each of its pages (`/` when it lists none):
    /// does it start, and does every page answer below 500? At most [`PROBE_TIME`] in all: a site
    /// whose pages take longer is started on those checked, and the log says how many.
    fn probe(&mut self, eng: &Engine, version: &str, dir: &Path, pages: &[String]) -> Result<usize, String> {
        let mut run = self.start(eng, version, dir, "127.0.0.1:0", true)?;
        let rx = run.heard.take().unwrap();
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
            let root = ["/".to_string()];
            let pages = if pages.is_empty() { &root[..] } else { pages };
            let t = Instant::now();
            for (n, page) in pages.iter().enumerate() {
                if t.elapsed() > PROBE_TIME {
                    say(&self.log, &format!("{} รุ่น {version}: ตรวจได้ {n} จาก {} หน้าใน {} วินาที / checked {n} of {} pages in time", self.conf.name, pages.len(), PROBE_TIME.as_secs(), pages.len()));
                    return Ok(n);
                }
                let r = phai_get(&addr, page).map_err(|e| format!("ถาม {page} ไม่ได้ / cannot ask for {page}: {e}"))?;
                if r >= 500 {
                    return Err(format!("หน้า {page} ตอบ {r} / page {page} answered {r}"));
                }
            }
            Ok(pages.len())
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
        self.round(eng);
        // no version runs and none is about to: visitors are refused at once, not kept waiting in
        // a queue no one takes from (a site that keeps dying, its .phsa gone)
        if self.current.is_none() && (self.failures > 1 || Instant::now() >= self.next_try) {
            self.listener = None;
        }
    }

    fn round(&mut self, eng: &Engine) {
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
                if quick && run.heard.as_ref().is_some_and(|rx| rx.try_recv().is_err()) {
                    self.alone = Some(run.version.clone());
                }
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

        // a version to start: unpack it beside the others. Its folder already there is used again
        // only when this engine checked it (the running one died); one left by an engine before
        // is unpacked and checked anew (and its stop file would end the site at once)
        let dir = eng.state.join("run").join(&self.conf.name).join(&version);
        let checked = self.checked.as_ref().filter(|(v, _)| *v == version && phsa::program(&dir).exists()).map(|(_, b)| *b);
        let built = match checked {
            Some(b) => b,
            None => {
                if fs::remove_dir_all(&dir).is_err() && dir.exists() {
                    // Windows: a site from before still runs from it; tried again next round
                    self.tell(&format!("{}: รอโปรแกรมเก่าออกจาก {} / waiting for the old program to leave {}", self.conf.name, dir.display(), dir.display()));
                    return;
                }
                // the file is copied into phs's own folder first, and that copy is checked and
                // unpacked: a swap of the original after the check changes nothing (p4)
                let copy = dir.with_extension("phsa");
                let keys_dir = eng.config.join("keys");
                let package = self.conf.package.clone().unwrap_or_else(|| self.conf.name.clone());
                let last_built = if self.conf.allow_rollback { None } else { self.built };
                let got = fs::create_dir_all(dir.parent().unwrap())
                    .and_then(|_| copy_phsa(&self.conf.phsa, &copy))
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
                        let signed = match crate::sign::check(&copy, &keys)? {
                            Some(who) => {
                                say(&self.log, &format!("{} รุ่น {version} ลงนามโดย {who} / signed by {who}", self.conf.name));
                                true
                            }
                            None if unsigned_ok => {
                                say(&self.log, &format!(
                                    "{} รุ่น {version} ไม่ได้ลงนาม และ {} ไม่มีกุญแจ: ใครเขียนไฟล์นี้ได้ก็เปลี่ยนเว็บได้ / not signed and no keys in {}: whoever can write the file can change the site",
                                    self.conf.name,
                                    keys_dir.display(),
                                    keys_dir.display()
                                ));
                                false
                            }
                            None => {
                                return Err(format!(
                                    "{}: ไม่ได้ลงนาม แต่เครื่องนี้รับแค่ที่ลงนาม (มี {}) / not signed, and this machine runs only signed ones ({} is there)",
                                    self.conf.phsa.display(),
                                    keys_dir.display(),
                                    keys_dir.display()
                                ))
                            }
                        };
                        let info = phsa::unpack(&copy, &dir)?;
                        info.runs_here()?;
                        // the signature says who made it, not for which site: the name inside does
                        if info.name != package {
                            return Err(format!(
                                "{}: .phsa นี้เป็นของเว็บ {:?} ไม่ใช่ {:?} (ตั้ง package = {:?} หากตั้งใจ) / the archive is {:?}'s, not {:?}",
                                self.conf.phsa.display(),
                                info.name,
                                package,
                                info.name,
                                info.name,
                                package
                            ));
                        }
                        // an older signed one put back (it still verifies): refused, unless the
                        // settings say allow_rollback. Unsigned ones prove nothing either way
                        if let Some(last) = last_built.filter(|_| signed) {
                            if info.built < last {
                                return Err(format!(
                                    "{}: รุ่นนี้ทำเมื่อ {} เก่ากว่ารุ่นที่เริ่มล่าสุด ({last}): ไม่ย้อนรุ่น (ตั้ง allow_rollback = true หากตั้งใจ) / built {} before the last one started ({last}): an older version is refused",
                                    self.conf.phsa.display(),
                                    info.built,
                                    info.built
                                ));
                            }
                        }
                        Ok(info)
                    });
                let _ = fs::remove_file(&copy);
                match got {
                    Ok(info) => {
                        self.checked = Some((version.clone(), info.built));
                        let b = info.built;
                        self.info = Some((version.clone(), info));
                        b
                    }
                    Err(e) => {
                        say(&self.log, &format!("{}: {e}", self.conf.name));
                        let _ = fs::remove_dir_all(&dir);
                        self.last_was(eng, &version, false, &e);
                        self.bad = Some(version);
                        return;
                    }
                }
            }
        };
        let pages = self.info.as_ref().filter(|(v, _)| *v == version).map(|(_, i)| i.pages.clone()).unwrap_or_default();
        let mut checked_pages = 0;
        if self.current.is_some() {
            match self.probe(eng, &version, &dir, &pages) {
                Ok(n) => checked_pages = n,
                Err(e) => {
                    say(&self.log, &format!("{} รุ่น {version} ใช้ไม่ได้: {e} คงรุ่น {} ไว้ / version does not start, keeping the running one", self.conf.name, running.unwrap_or_default()));
                    self.last_was(eng, &version, false, &e);
                    self.bad = Some(version);
                    let _ = fs::remove_dir_all(&dir);
                    return;
                }
            }
        }
        let listen = self.conf.listen.clone();
        match self.start(eng, &version, &dir, &listen, false) {
            Ok(run) => {
                if let Some(old) = self.current.take() {
                    old.tell_to_stop();
                    say(&self.log, &format!("{}: เปลี่ยนจาก {} เป็น {version} / switching versions", self.conf.name, old.version));
                    self.stopping.push((old, Instant::now()));
                } else {
                    say(&self.log, &format!("{} {version} เริ่มที่ {listen} / started", self.conf.name));
                }
                self.current = Some(run);
                self.bad = None;
                let build = self.build_of(&version);
                // the same version started again (it died): what was checked for it still holds
                let again = self.state.running.as_ref().is_some_and(|(v, _, _)| *v == version);
                if !again {
                    self.state.pages = checked_pages;
                }
                self.state.running = Some((version.clone(), build, unix_now()));
                self.last_was(eng, &version, true, "");
                if self.built != Some(built) {
                    self.built = Some(built);
                    if let Err(e) = write_built(&built_file(&eng.state, &self.conf.name), built) {
                        say(&self.log, &format!("{}: .built: {e}: รุ่นที่เริ่มล่าสุดจะถูกลืมเมื่อเริ่ม phs ใหม่ / the last version started is forgotten at a restart", self.conf.name));
                    }
                }
            }
            Err(e) => {
                say(&self.log, &format!("{}: {e}", self.conf.name));
                self.failures += 1;
                self.next_try = Instant::now() + Duration::from_secs((1u64 << self.failures.min(6)).min(60));
            }
        }
    }

    /// The build id the `.phsa` of `version` gave, if known.
    fn build_of(&self, version: &str) -> String {
        self.info.as_ref().filter(|(v, _)| v == version).map(|(_, i)| i.build.clone()).unwrap_or_default()
    }

    /// The last version put in and what became of it, written for `phs serve status`.
    fn last_was(&mut self, eng: &Engine, version: &str, ok: bool, why: &str) {
        let build = self.build_of(version);
        self.state.last = Some((version.to_string(), build, ok, why.to_string(), unix_now()));
        let f = state_file(&eng.state, &self.conf.name);
        if let Err(e) = f.parent().map_or(Ok(()), fs::create_dir_all).and_then(|_| write_whole(&f, &self.state.text())) {
            say(&self.log, &format!("{}: {}: {e}", self.conf.name, f.display()));
        }
    }

    fn tell(&mut self, text: &str) {
        if self.said != text {
            say(&self.log, text);
            self.said = text.to_string();
        }
    }

    /// Stops it: told to finish, then ended if it will not.
    pub(crate) fn stop(&mut self) {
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

/// Whether a site's program takes the engine's socket: the name it would look for is in it.
#[cfg(target_os = "linux")]
fn knows_socket(program: &Path) -> bool {
    use std::io::BufRead;
    let Ok(whole) = fs::read(program) else { return false };
    let (first, rest) = phs::server::LISTENER_ENV.as_bytes().split_first().unwrap();
    let mut left = &whole[..];
    while left.skip_until(*first).is_ok_and(|n| n > 0) {
        if left.starts_with(rest) {
            return true;
        }
    }
    false
}

/// How long the check of a new version's pages may take in all.
const PROBE_TIME: Duration = Duration::from_secs(120);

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
/// One engine for a state folder: the lock on `run/.engine`, held as long as the file is open and
/// let go by the system when the engine ends, however it ends. None: another engine has it.
/// Apache on Windows starts a piped log twice (it reads its settings in two processes): the
/// second engine must not take the sites of the first (it would tell them to stop).
pub fn engine_lock(eng: &Engine) -> Result<Option<fs::File>, String> {
    let run = eng.state.join("run");
    fs::create_dir_all(&run).map_err(|e| format!("{}: {e}", run.display()))?;
    let f = run.join(".engine");
    let file = fs::OpenOptions::new().create(true).write(true).truncate(false).open(&f).map_err(|e| format!("{}: {e}", f.display()))?;
    match file.try_lock() {
        Ok(()) => Ok(Some(file)),
        Err(fs::TryLockError::WouldBlock) => Ok(None),
        Err(fs::TryLockError::Error(e)) => Err(format!("{}: {e}", f.display())),
    }
}

pub fn serve(eng: &Engine, stop: &std::sync::atomic::AtomicBool) -> Result<(), String> {
    // which program this is, now: once a newer one is renamed over it the system only knows the
    // old one, "(deleted)"
    let me = std::env::current_exe().ok();
    // the sites of the engine this process was before `phs serve upgrade`: kept as they run
    let mut sites: BTreeMap<PathBuf, Site> = crate::handover::take(eng);
    let mine: Vec<PathBuf> = sites.values().flat_map(|s| s.current.iter().map(|r| r.dir.clone())).collect();
    for d in [eng.state.join("run"), eng.state.join("sites"), eng.state.join("data"), eng.log.clone()] {
        fs::create_dir_all(&d).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    // what an engine before this one left running: told to stop, so the address comes free
    if let Ok(sites) = fs::read_dir(eng.state.join("run")) {
        for s in sites.flatten() {
            for v in fs::read_dir(s.path()).into_iter().flatten().flatten() {
                if v.path().is_dir() && !mine.contains(&v.path()) {
                    let _ = fs::write(v.path().join("stop"), b"stop\n");
                }
            }
        }
    }
    let left_from_before = Instant::now();
    crate::handover::say_ready(eng);
    eprintln!("phs: serve {} (state {}, log {})", eng.config.display(), eng.state.display(), eng.log.display());
    // `phs serve stop` leaves this file: every site is told to finish what it is answering and
    // end, then phs ends (the service's stop; the audit of 2026-12-12: a plain kill gave the
    // sites no time). SIGTERM and SIGINT do the same (phai_sys::signal; Fable's review F-21)
    let stop_file = eng.state.join("stop");
    // one left from before this start; one that came while phs was being replaced is obeyed
    if mine.is_empty() {
        let _ = fs::remove_file(&stop_file);
    }
    while !stop.load(std::sync::atomic::Ordering::SeqCst) {
        if stop_file.exists() || phai_sys::signal::term_asked() {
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
            s.listener = None;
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
            // the same address under new settings: its visitors wait in the queue meanwhile
            let mut listener = None;
            if let Some(s) = sites.get_mut(&f) {
                if s.conf != conf {
                    say(&s.log, &format!("{}: ตั้งค่าเปลี่ยน เริ่มใหม่ / settings changed, starting again", s.conf.name));
                    s.listener = s.listener.take().filter(|(at, _)| *at == conf.listen);
                    s.stop();
                    listener = sites.remove(&f).and_then(|s| s.listener);
                }
            }
            sites.entry(f.clone()).or_insert_with(|| Site { listener, ..Site::new(eng, conf) });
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
        // a newer phs was put in this one's place: become it (returns only when it cannot)
        crate::handover::upgrade_if_asked(eng, me.as_deref(), &mut sites);
        std::thread::sleep(Duration::from_millis(500));
    }
    for s in sites.values_mut() {
        s.listener = None;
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
    #[test]
    fn relative_folders_are_made_whole() {
        let args: Vec<String> = ["serve", "--config", "etc", "--state", "lib", "--log", "log"].map(String::from).to_vec();
        let e = super::Engine::from_args(&args).unwrap();
        let here = std::env::current_dir().unwrap();
        assert_eq!((e.config, e.state, e.log), (here.join("etc"), here.join("lib"), here.join("log")));
        let whole = std::env::temp_dir().join("phs-state");
        let args: Vec<String> = vec!["serve".into(), "--config".into(), "etc-none".into(), "--state".into(), whole.display().to_string()];
        assert_eq!(super::Engine::from_args(&args).unwrap().state, whole, "a whole path stays as it is");
    }

    /// The try of a new version listens on port 0 ("any free one"): never refused as a low port
    /// (2026-12-13, the real server kept every new version out).
    #[cfg(unix)]
    #[test]
    fn port_0_is_not_a_low_port() {
        assert!(super::low_port_allowed("127.0.0.1:0").is_ok());
        assert!(super::low_port_allowed("127.0.0.1:9101").is_ok());
        assert!(super::low_port_allowed("not an address").is_ok());
    }

    #[test]
    fn a_site_s_versions_written_and_read_back() {
        let st = State {
            running: Some(("1797152614-1-2-3".into(), "a1b2c3d4e5f6".into(), 1_797_152_700)),
            last: Some(("1797152700-1-2-3".into(), "ffeeddccbbaa".into(), false, "หน้า /boom ตอบ 500 / page /boom answered 500 \"quoted\"".into(), 1_797_152_760)),
            pages: 26,
        };
        assert_eq!(State::parse(&st.text(), "t").unwrap(), st);
        let shown = crate::status::versions_text("site", &st);
        assert!(shown.contains("site: รันรุ่นเว็บ a1b2c3d4e5f6 ตั้งแต่ 2026-12-13 09:05 UTC ตรวจ 26 หน้า"), "{shown}");
        assert!(shown.contains("(ffeeddccbbaa) ถูกปฏิเสธเมื่อ 2026-12-13 09:06 UTC: หน้า /boom ตอบ 500"), "{shown}");
        assert_eq!(State::parse(&State::default().text(), "t").unwrap(), State::default());
        assert!(crate::status::versions_text("site", &State::default()).contains("none running"));
    }

    #[test]
    fn a_phsa_is_copied_only_as_a_plain_file() {
        // Fable's review F-14: a folder (or a FIFO, on Linux) at the path is refused, not waited on
        let d = std::env::temp_dir().join(format!("phs-copy-phsa-{}", std::process::id()));
        let _ = std::fs::create_dir_all(d.join("folder.phsa"));
        std::fs::write(d.join("ok.phsa"), b"bytes").unwrap();
        assert_eq!(super::copy_phsa(&d.join("ok.phsa"), &d.join("copy")).unwrap(), 5);
        assert!(super::copy_phsa(&d.join("folder.phsa"), &d.join("copy2")).is_err());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_site_is_given_its_wall_after_the_environment_is_cleared() {
        let mut cmd = std::process::Command::new("site");
        super::site_env(&mut cmd, std::path::Path::new("/var/lib/phs/data/a"), "strict", None, (Some("mysql://shop:pw@127.0.0.1/shop"), None));
        let env: Vec<(String, Option<String>)> =
            cmd.get_envs().map(|(k, v)| (k.to_string_lossy().into_owned(), v.map(|v| v.to_string_lossy().into_owned()))).collect();
        assert!(env.contains(&("PHS_WALL".into(), Some("strict".into()))), "{env:?}");
        assert!(env.contains(&("PHS_DATA".into(), Some("/var/lib/phs/data/a".into()))), "{env:?}");
        assert!(!env.iter().any(|(k, _)| k == "PHS_TEST_SITE"));
        assert!(env.contains(&("PHS_DB".into(), Some("mysql://shop:pw@127.0.0.1/shop".into()))), "{env:?}");
        assert!(!env.iter().any(|(k, _)| k == "PHS_DB_KEY"));
    }

    /// The database of a site's settings: given to the site; a password in a file others may
    /// read, or a file the wall keeps the site from, stops it before it starts.
    #[test]
    fn a_site_s_database_settings() {
        let d = std::env::temp_dir().join(format!("phs-conf-db-{}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        let f = d.join("shop.toml");
        let mode = |m: u32| {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(&f, fs::Permissions::from_mode(m)).unwrap();
            }
            let _ = m;
        };
        fs::write(&f, "listen = \"x\"\ndb = \"mysql://shop:pa%40ss@127.0.0.1/shop\"\n").unwrap();
        mode(0o600);
        let c = site_conf(&f, Path::new("/var/lib/phs")).unwrap();
        assert_eq!(c.db.as_deref(), Some("mysql://shop:pa%40ss@127.0.0.1/shop"));
        #[cfg(unix)]
        {
            mode(0o644);
            assert!(site_conf(&f, Path::new("/var/lib/phs")).unwrap_err().contains("chmod 600"));
        }
        // no secret: any mode
        fs::write(&f, "listen = \"x\"\ndb = \"mysql://shop@127.0.0.1/shop\"\n").unwrap();
        mode(0o644);
        assert!(site_conf(&f, Path::new("/var/lib/phs")).is_ok());
        // files the site opens itself: in its data folder, or refused while the wall stands
        fs::write(&f, "listen = \"x\"\ndb = \"phai-sql:/var/lib/phs/data/shop/shop.phdb\"\n").unwrap();
        assert!(site_conf(&f, Path::new("/var/lib/phs")).is_ok());
        fs::write(&f, "listen = \"x\"\ndb = \"phai-sql:/srv/shop.phdb\"\n").unwrap();
        assert!(site_conf(&f, Path::new("/var/lib/phs")).unwrap_err().contains("/srv/shop.phdb"));
        fs::write(&f, "listen = \"x\"\nwall = \"0\"\ndb = \"phai-sql:/srv/shop.phdb\"\n").unwrap();
        assert!(site_conf(&f, Path::new("/var/lib/phs")).is_ok(), "no wall, no limit");
        fs::write(&f, "listen = \"x\"\ndb = \"phai-sql:shop.phdb\"\n").unwrap();
        assert!(site_conf(&f, Path::new("/var/lib/phs")).is_ok(), "beneath the data folder, where the site starts");
        for out in ["phai-sql:../other/shop.phdb", "phai-sql:/var/lib/phs/data/shop/../other/x.phdb", "phai-sql:/var/lib/phs/data/shopping/x.phdb"] {
            fs::write(&f, format!("listen = \"x\"\ndb = \"{out}\"\n")).unwrap();
            assert!(site_conf(&f, Path::new("/var/lib/phs")).is_err(), "{out}");
        }
        fs::write(&f, "listen = \"x\"\ndb = \"mysql://shop@10.0.0.5/shop?ssh=deploy@db:22&ssh_key_file=/root/.ssh/id_ed25519\"\n").unwrap();
        assert!(site_conf(&f, Path::new("/var/lib/phs")).unwrap_err().contains("SSH key file"));
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn what_a_database_address_holds() {
        assert!(holds_secret("mysql://u:p@h/x") && holds_secret("postgres://u:p%40@[::1]:5432/x"));
        assert!(!holds_secret("mysql://u@h/x") && !holds_secret("mysql://u@h:3307/x") && !holds_secret("phai-sql:data/x.phdb"));
        assert!(holds_secret("phai-sql:/d/x.phdb?key=abc") && holds_secret("mysql://u@h/x?ssh=a@b&ssh_password=p"));
        assert_eq!(files_of("phai-sql:/d/x.phdb"), [("the database file", "/d/x.phdb".to_string())]);
        assert_eq!(files_of("/d/x.phdb"), [("the database file", "/d/x.phdb".to_string())]);
        assert_eq!(files_of("mysql://u@h/x?ssh=a@b&ssh_key_file=/k"), [("the SSH key file", "/k".to_string())]);
        assert!(files_of("mysql://u@h/x").is_empty());
    }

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
    fn package_and_rollback_settings() {
        let d = std::env::temp_dir().join(format!("phs-conf-pkg-{}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        let f = d.join("shop.toml");
        fs::write(&f, "listen = \"x\"\n").unwrap();
        let c = site_conf(&f, Path::new("/x")).unwrap();
        assert!(c.package.is_none() && !c.allow_rollback, "the site's own name, no going back");
        fs::write(&f, "listen = \"x\"\npackage = \"raan\"\nallow_rollback = true\n").unwrap();
        let c = site_conf(&f, Path::new("/x")).unwrap();
        assert!(c.package.as_deref() == Some("raan") && c.allow_rollback);
        let _ = fs::remove_dir_all(&d);
    }

    /// PHS-MED-03: a new file of the same size within the same second is another version.
    #[test]
    fn a_version_to_the_nanosecond() {
        let d = std::env::temp_dir().join(format!("phs-ver-{}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        let f = d.join("t.phsa");
        let at = |nanos: u32| SystemTime::UNIX_EPOCH + Duration::new(1_765_000_000, nanos);
        fs::write(&f, [1u8; 512]).unwrap();
        fs::File::options().write(true).open(&f).unwrap().set_modified(at(100_000_000)).unwrap();
        let a = version_of(&f).unwrap();
        fs::write(&f, [2u8; 512]).unwrap();
        fs::File::options().write(true).open(&f).unwrap().set_modified(at(600_000_000)).unwrap();
        assert_ne!(version_of(&f).unwrap(), a);
        // a name for a folder: no dot, which with_extension would cut at
        assert!(!a.contains('.') && !a.contains('/'));
        let _ = fs::remove_dir_all(&d);
    }

    /// The last version started is kept on disk, and a bad file is no number at all.
    #[test]
    fn built_is_kept_across_restarts() {
        let d = std::env::temp_dir().join(format!("phs-built-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let f = built_file(&d, "t");
        fs::create_dir_all(f.parent().unwrap()).unwrap();
        assert_eq!(read_built(&f), None);
        write_built(&f, 1_765_000_000).unwrap();
        write_built(&f, 1_765_000_123).unwrap();
        assert_eq!(read_built(&f), Some(1_765_000_123));
        assert!(!f.with_extension("tmp").exists());
        fs::write(&f, "not a number").unwrap();
        assert_eq!(read_built(&f), None);
        let _ = fs::remove_dir_all(&d);
    }

    #[cfg(unix)]
    #[test]
    fn data_folder_only_under_roots_folders() {
        // /tmp is everyone's (1777): someone could put a link in it
        assert!(only_root_above(Path::new("/tmp/phs-x/data")).is_err());
        // /usr is root's and 755; a folder not there yet is made by root
        assert!(only_root_above(Path::new("/usr/phs-not-there/data")).is_ok());
        assert!(only_root_above(Path::new("/")).is_ok());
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
