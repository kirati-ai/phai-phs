//! The server of a site: phai-http reads each request, a fixed number of threads answer
//! (docs/blueprint.md 4 and 6). What it bears: a queue with an end (full: 503 at once), time
//! limits on reading and writing, a page that panics (500, that request only), a page that never
//! ends (its connection gets 503 and is closed, a new thread takes its place), long runs (nothing
//! kept per request).

use std::io::{self, BufReader, BufWriter, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::{sync_channel, Receiver, SyncSender, TrySendError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::out::{Out, Wire};
use crate::request::{Body, NotFound, Reply, Request, Result};
use crate::route::{self, Route};

/// A site, as `phs build` writes it into `src/phs_site.rs`.
pub struct Site<D: 'static> {
    pub name: &'static str,
    pub routes: &'static [Route],
    /// Answers route `i`.
    pub call: fn(usize, &mut Request, &D, &mut Answer) -> Result<()>,
    /// Opens the site's database, once for each thread.
    pub open_db: fn() -> Result<D>,
}

impl<D> Clone for Site<D> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<D> Copy for Site<D> {}

/// How the server runs.
#[derive(Debug, Clone)]
pub struct Config {
    pub listen: String,
    /// Threads that answer; each holds its own database connection.
    pub threads: usize,
    /// Connections waiting for a thread; more get 503 at once.
    pub queue: usize,
    /// The site's folder (`public/` is in it).
    pub root: PathBuf,
    /// `phs dev`: pages reload themselves, `<?debug ?>` shows, errors are shown in full.
    pub dev: bool,
    /// How long a page may take before its connection is answered 503 and the thread replaced.
    pub page_limit: Duration,
    pub read_timeout: Duration,
    pub write_timeout: Duration,
    pub limits: phai_http::Limits,
    /// `listen` speaks FastCGI, for nginx or Apache in front (as php-fpm), not HTTP.
    pub fastcgi: bool,
    /// A session unused this long ends (2 hours).
    pub session_idle: Duration,
    /// The most sessions kept at once (100,000); past it the one unused the longest goes.
    pub session_max: usize,
    /// Where sessions are kept as files (`$PHS_DATA/.sessions`, else `data/.sessions`); `None`:
    /// in memory (tests).
    pub session_dir: Option<PathBuf>,
    /// When this file appears, stop taking connections, finish those taken and end
    /// (`phs serve` starts the new version of a site, then stops the old one this way).
    pub stop_file: Option<PathBuf>,
    /// The address is still held (by the version before): try again for this long.
    pub bind_wait: Duration,
    /// Proxies whose `X-Forwarded-Proto` is believed (the TLS in front of PHS); from anyone else
    /// it is dropped at the door, so a visitor cannot say "this came over HTTPS". Loopback by
    /// default (nginx or Caddy on the same machine); `--trust-proxy none` believes no one.
    pub trust_proxy: Vec<std::net::IpAddr>,
    /// The whole head of a request must come within this (10 s): a visitor who sends a byte
    /// now and then (slowloris) no longer holds a thread for ever (p5).
    pub head_timeout: Duration,
    /// The body must come at least this fast, after 10 s of grace (16 KB/s).
    pub min_body_rate: u64,
    /// Connections open at once from one address (32); more get 503. 0: no limit.
    pub max_per_ip: usize,
    /// Requests a second from one address after its first `burst` (100 and 200); more get 429.
    pub rate_per_ip: f64,
    pub burst_per_ip: f64,
    /// How long a connection is kept for its next request (HTTP/1.1 keep-alive; 5 s, 0: never).
    /// Given up when more connections wait than threads are free: a thread waiting on a quiet
    /// visitor must not keep others out.
    pub keep_alive: Duration,
    /// The most requests on one connection (1,000); the last is answered `Connection: close`.
    pub keep_alive_requests: usize,
}

/// `127.0.0.1,::1` or `none`, as `--trust-proxy` and `PHS_TRUST_PROXY` take it.
pub fn parse_trust(v: &str) -> std::result::Result<Vec<std::net::IpAddr>, String> {
    if v.trim().eq_ignore_ascii_case("none") {
        return Ok(Vec::new());
    }
    v.split(',').filter(|p| !p.trim().is_empty()).map(|p| p.trim().parse().map_err(|_| format!("--trust-proxy: {p} is not an IP address"))).collect()
}

impl Default for Config {
    fn default() -> Self {
        let threads = std::thread::available_parallelism().map(|n| n.get() * 2).unwrap_or(4).clamp(2, 64);
        Config {
            listen: "127.0.0.1:8080".into(),
            threads,
            queue: threads * 64,
            root: PathBuf::from("."),
            dev: false,
            page_limit: Duration::from_secs(30),
            read_timeout: Duration::from_secs(10),
            write_timeout: Duration::from_secs(30),
            limits: phai_http::Limits::default(),
            fastcgi: false,
            session_idle: Duration::from_secs(2 * 3600),
            session_max: 100_000,
            session_dir: None,
            stop_file: None,
            bind_wait: Duration::ZERO,
            trust_proxy: vec![std::net::Ipv4Addr::LOCALHOST.into(), std::net::Ipv6Addr::LOCALHOST.into()],
            head_timeout: Duration::from_secs(10),
            min_body_rate: 16 * 1024,
            max_per_ip: 32,
            rate_per_ip: 100.0,
            burst_per_ip: 200.0,
            keep_alive: Duration::from_secs(5),
            keep_alive_requests: 1000,
        }
    }
}

impl Config {
    /// From the command line and the environment: `--listen 0.0.0.0:80`, `--threads 8`,
    /// `--root DIR`, `--dev`, `--page-limit 30`, `--fastcgi`; `PHS_LISTEN`, `PHS_ROOT`, `PHS_DEV=1`,
    /// `PHS_FASTCGI=1`.
    pub fn from_args() -> std::result::Result<Config, String> {
        let mut c = Config::default();
        if let Ok(v) = std::env::var("PHS_LISTEN") {
            c.listen = v;
        }
        if let Ok(v) = std::env::var("PHS_ROOT") {
            c.root = v.into();
        }
        if std::env::var("PHS_DEV").is_ok_and(|v| v == "1") {
            c.dev = true;
        }
        if std::env::var("PHS_FASTCGI").is_ok_and(|v| v == "1") {
            c.fastcgi = true;
        }
        c.session_dir = Some(std::env::var_os("PHS_DATA").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("data")).join(".sessions"));
        if let Ok(v) = std::env::var("PHS_STOP_FILE") {
            c.stop_file = Some(v.into());
        }
        if let Ok(v) = std::env::var("PHS_TRUST_PROXY") {
            c.trust_proxy = parse_trust(&v)?;
        }
        let mut args = std::env::args().skip(1);
        while let Some(a) = args.next() {
            let mut value = |name: &str| args.next().ok_or(format!("{name} needs a value"));
            match a.as_str() {
                "--listen" => c.listen = value("--listen")?,
                "--root" => c.root = value("--root")?.into(),
                "--threads" => c.threads = value("--threads")?.parse().map_err(|_| "--threads takes a number")?,
                "--page-limit" => c.page_limit = Duration::from_secs(value("--page-limit")?.parse().map_err(|_| "--page-limit takes seconds")?),
                "--dev" => c.dev = true,
                "--fastcgi" => c.fastcgi = true,
                "--stop-file" => c.stop_file = Some(value("--stop-file")?.into()),
                "--bind-wait" => c.bind_wait = Duration::from_secs(value("--bind-wait")?.parse().map_err(|_| "--bind-wait takes seconds")?),
                "--max-body" => c.limits.body = value("--max-body")?.parse::<usize>().map_err(|_| "--max-body takes megabytes")?.max(1) << 20,
                "--trust-proxy" => c.trust_proxy = parse_trust(&value("--trust-proxy")?)?,
                "--max-per-ip" => c.max_per_ip = value("--max-per-ip")?.parse().map_err(|_| "--max-per-ip takes a number (0: no limit)")?,
                "--rate-per-ip" => {
                    c.rate_per_ip = value("--rate-per-ip")?.parse().map_err(|_| "--rate-per-ip takes requests a second")?;
                    c.burst_per_ip = (c.rate_per_ip * 2.0).max(1.0);
                }
                "--keep-alive" => c.keep_alive = Duration::from_secs(value("--keep-alive")?.parse().map_err(|_| "--keep-alive takes seconds (0: never)")?),
                "--session-idle" => c.session_idle = Duration::from_secs(value("--session-idle")?.parse().map_err(|_| "--session-idle takes seconds")?),
                other => return Err(format!("unknown argument {other} (--listen ADDR --root DIR --threads N --page-limit SECONDS --dev --fastcgi --stop-file FILE --bind-wait SECONDS --session-idle SECONDS --keep-alive SECONDS --max-body MB --trust-proxy IPS|none --max-per-ip N --rate-per-ip N)")),
            }
        }
        c.threads = c.threads.max(1);
        c.queue = c.queue.max(c.threads);
        Ok(c)
    }
}

/// What a route's code answers through: a page, or a [`Reply`].
pub struct Answer<'a> {
    wire: &'a mut dyn Wire,
    dev: bool,
    root: &'a std::path::Path,
    /// Fields the request asked for (cookies), added to whatever is answered.
    set: Option<std::rc::Rc<std::cell::RefCell<Vec<(String, String)>>>>,
    /// The request's CSP nonce, and whether it came over HTTPS (for HSTS).
    nonce: Option<String>,
    https: bool,
}

impl<'a> Answer<'a> {
    pub fn new(wire: &'a mut dyn Wire, dev: bool, root: &'a std::path::Path) -> Answer<'a> {
        Answer { wire, dev, root, set: None, nonce: None, https: false }
    }

    /// The answer to `req`: it carries the cookies `req` set.
    pub fn for_request(wire: &'a mut dyn Wire, dev: bool, root: &'a std::path::Path, req: &Request) -> Answer<'a> {
        Answer { wire, dev, root, set: Some(req.set.clone()), nonce: Some(req.nonce.clone()), https: crate::secure::is_https(&req.http) }
    }

    fn extra(&self) -> Vec<(String, String)> {
        self.set.as_ref().map(|s| s.borrow().clone()).unwrap_or_default()
    }

    /// A page made by `render`, sent as it is made.
    pub fn page(&mut self, status: u16, render: impl FnOnce(&mut Out<'_>) -> io::Result<()>) -> Result<()> {
        let extra = self.extra();
        let mut fields: Vec<(String, String)> = page_fields(self.dev, self.nonce.as_deref(), self.https)
            .into_iter()
            .filter(|(n, _)| !extra.iter().any(|(m, _)| m.eq_ignore_ascii_case(n)))
            .collect();
        fields.extend(extra);
        let mut out = Out::new(&mut *self.wire, status, fields, self.dev);
        render(&mut out)?;
        out.finish()?;
        Ok(())
    }

    pub fn reply(&mut self, mut r: Reply) -> Result<()> {
        r.fields.extend(self.extra());
        send_reply(self.wire, r, self.root)?;
        Ok(())
    }
}

/// The 403 page of a refused change, in Thai and English.
fn refusal(why: crate::secure::Refusal, set: Vec<(String, String)>) -> Reply {
    let body = format!(
        "<!DOCTYPE html><meta charset=\"utf-8\"><title>403</title><h1>403 {}</h1><p>{}</p>",
        crate::esc::text(why.th()),
        crate::esc::text(why.en())
    );
    let mut r = Reply::html(body);
    r.status = 403;
    r.fields.extend(set);
    r
}

/// Fields every page carries: safe by default (docs/blueprint.md 6).
fn page_fields(dev: bool, nonce: Option<&str>, https: bool) -> Vec<(String, String)> {
    let mut f = vec![
        ("Content-Type".to_string(), "text/html; charset=utf-8".to_string()),
        ("X-Content-Type-Options".to_string(), "nosniff".to_string()),
        ("Referrer-Policy".to_string(), "strict-origin-when-cross-origin".to_string()),
        ("X-Frame-Options".to_string(), "SAMEORIGIN".to_string()),
        // what a page may use of the device: nothing until it says so (req.set_header)
        ("Permissions-Policy".to_string(), "camera=(), microphone=(), geolocation=(), payment=(), usb=(), interest-cohort=()".to_string()),
    ];
    // scripts only from this site or written in the page (which carry the nonce): a value that
    // escaped its place still cannot run (docs/blueprint.md 6.1, p1)
    if let Some(n) = nonce {
        f.push((
            "Content-Security-Policy".to_string(),
            format!(
                "default-src 'self'; script-src 'self' 'nonce-{n}'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; \
                 font-src 'self' data:; object-src 'none'; base-uri 'self'; form-action 'self' https:; frame-ancestors 'self'"
            ),
        ));
    }
    if https {
        f.push(("Strict-Transport-Security".to_string(), "max-age=31536000".to_string()));
    }
    if dev {
        f.push(("Cache-Control".to_string(), "no-store".to_string()));
    }
    f
}

fn send_reply(wire: &mut dyn Wire, r: Reply, root: &std::path::Path) -> io::Result<()> {
    let mut fields = r.fields;
    let has = |fields: &[(String, String)], name: &str| fields.iter().any(|(n, _)| n.eq_ignore_ascii_case(name));
    if !has(&fields, "x-content-type-options") {
        fields.push(("X-Content-Type-Options".into(), "nosniff".into()));
    }
    // HTML made by Reply::html (and phs's own 403, 404, 500) is a page too: the same fields as
    // a page, scripts only from the site's files since it has no nonce (the audit of 2026-12-12)
    let html = fields.iter().any(|(n, v)| n.eq_ignore_ascii_case("content-type") && v.to_ascii_lowercase().starts_with("text/html"));
    if html {
        for (n, v) in page_fields(false, None, false) {
            if !has(&fields, &n) {
                fields.push((n, v));
            }
        }
        if !has(&fields, "content-security-policy") {
            fields.push((
                "Content-Security-Policy".into(),
                "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; font-src 'self' data:; object-src 'none'; base-uri 'self'; form-action 'self' https:; frame-ancestors 'self'".into(),
            ));
        }
    }
    match r.body {
        Body::Bytes(b) => {
            wire.head(r.status, &fields, Some(b.len() as u64))?;
            wire.body(&b)?;
            wire.end()
        }
        Body::File(path) => send_beneath(wire, r.status, &fields, root, &path),
        Body::DataFile(path) => {
            let data = std::env::var_os("PHS_DATA").map(std::path::PathBuf::from).unwrap_or_else(|| root.join("data"));
            send_beneath(wire, r.status, &fields, &data, &path)
        }
        Body::AnyFile(path) => {
            let path = if path.is_relative() { root.join(path) } else { path };
            send_file(wire, r.status, &fields, std::fs::File::open(&path)?)
        }
    }
}

/// A file beneath `base`, opened as public files are (`files::file_beneath`), or 404.
fn send_beneath(wire: &mut dyn Wire, status: u16, fields: &[(String, String)], base: &std::path::Path, path: &std::path::Path) -> io::Result<()> {
    let rel = path.to_str().filter(|_| path.is_relative()).map(|p| p.replace('\\', "/"));
    match rel.and_then(|p| crate::files::public_file(base, &p)) {
        Some((f, _)) => send_file(wire, status, fields, f),
        None => {
            eprintln!("phs: Reply::file refused {} (outside {} or a hidden part)", path.display(), base.display());
            send_reply(wire, not_found_page(), base)
        }
    }
}

/// An opened file, sent a piece at a time.
fn send_file(wire: &mut dyn Wire, status: u16, fields: &[(String, String)], mut f: std::fs::File) -> io::Result<()> {
    let len = f.metadata()?.len();
    wire.head(status, fields, Some(len))?;
    let mut buf = vec![0u8; 64 * 1024];
    let mut left = len;
    while left > 0 {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break; // the file got shorter while sent: the connection ends short
        }
        let n = n.min(left as usize);
        wire.body(&buf[..n])?;
        left -= n as u64;
    }
    wire.end()
}

/// HTTP/1.1 through phai-http: the length when known, chunks otherwise (`Close` for HTTP/1.0).
struct HttpWire<'a> {
    w: BufWriter<&'a TcpStream>,
    /// The connection is kept for the next request (no `Connection: close`); false once a body
    /// is framed by the connection's end.
    keep: bool,
    head_only: bool,
    minor: u8,
    chunked: bool,
    started: bool,
    slot: Option<&'a Slot>,
}

fn now_unix() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

impl Wire for HttpWire<'_> {
    fn head(&mut self, status: u16, fields: &[(String, String)], len: Option<u64>) -> io::Result<()> {
        let framing = match len {
            Some(n) => phai_http::Framing::Length(n),
            None if self.minor >= 1 => phai_http::Framing::Chunked,
            None => phai_http::Framing::Close,
        };
        self.chunked = matches!(framing, phai_http::Framing::Chunked);
        if matches!(framing, phai_http::Framing::Close) {
            self.keep = false;
        }
        let mut r = phai_http::Response::new(status);
        r.headers = crate::out::clean_fields(fields);
        if r.header("Server").is_none() {
            r.headers.push(("Server".into(), "phs".into()));
        }
        self.started = true;
        if let Some(s) = self.slot {
            s.started.store(true, Ordering::SeqCst);
        }
        self.w.write_all(&r.head_framed_kept(now_unix(), framing, self.keep))
    }

    fn body(&mut self, bytes: &[u8]) -> io::Result<()> {
        if self.head_only || bytes.is_empty() {
            return Ok(());
        }
        if self.chunked {
            write!(self.w, "{:x}\r\n", bytes.len())?;
            self.w.write_all(bytes)?;
            self.w.write_all(b"\r\n")
        } else {
            self.w.write_all(bytes)
        }
    }

    fn end(&mut self) -> io::Result<()> {
        if self.chunked && !self.head_only {
            self.w.write_all(b"0\r\n\r\n")?;
        }
        self.w.flush()
    }

    fn started(&self) -> bool {
        self.started
    }
}

/// What a thread is doing, for the watch over pages that never end.
struct Slot {
    /// Milliseconds since the server began when the current request began; 0 when idle.
    busy_since: AtomicU64,
    started: AtomicBool,
    abandoned: AtomicBool,
    conn: Mutex<Option<TcpStream>>,
    page: Mutex<&'static str>,
}

impl Slot {
    fn new() -> Slot {
        Slot { busy_since: AtomicU64::new(0), started: AtomicBool::new(false), abandoned: AtomicBool::new(false), conn: Mutex::new(None), page: Mutex::new("") }
    }
}

/// A running server.
pub struct Server {
    pub addr: std::net::SocketAddr,
    stop: Arc<AtomicBool>,
    pub served: Arc<AtomicU64>,
    pub replaced: Arc<AtomicUsize>,
    /// Connections taken and waiting for a thread.
    pub waiting: Arc<AtomicUsize>,
    /// Connections a thread is answering now.
    pub busy: Arc<AtomicUsize>,
}

impl Server {
    /// Stops taking connections (those under way finish).
    pub fn stop(&self) {
        self.stop.store(true, Ordering::SeqCst);
        let _ = TcpStream::connect(self.addr);
    }
}

struct Shared<D: 'static> {
    site: Site<D>,
    cfg: Config,
    epoch: Instant,
    build_id: String,
    served: Arc<AtomicU64>,
    replaced: Arc<AtomicUsize>,
    slots: Mutex<Vec<Arc<Slot>>>,
    rx: Mutex<Receiver<(TcpStream, crate::guard::Ticket)>>,
    waiting: Arc<AtomicUsize>,
    busy: Arc<AtomicUsize>,
    sessions: Arc<crate::secure::Sessions>,
    router: route::Router,
    backoff: Arc<crate::guard::Backoff>,
    /// Set when the server stops: a kept connection waiting for its next request ends.
    stop: Arc<AtomicBool>,
}

/// Starts serving `site` and returns at once.
pub fn serve<D: 'static>(site: Site<D>, cfg: Config) -> io::Result<Server> {
    // the site's data (sessions, uploads, its database) must never be a file the world can ask for
    let public = cfg.root.join("public");
    let data = std::env::var_os("PHS_DATA").map(PathBuf::from);
    for d in [data.as_deref(), cfg.session_dir.as_deref(), Some(crate::upload::folder().as_path())].into_iter().flatten() {
        if public.exists() && crate::secure::is_within(d, &public) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("{}: โฟลเดอร์ข้อมูลอยู่ใต้ public/ ซึ่งใครก็ขอได้ ย้ายออก / the data folder is inside public/, where anyone may fetch it", d.display()),
            ));
        }
    }
    let listener = bind(&cfg.listen, cfg.bind_wait)?;
    let addr = listener.local_addr()?;
    let (tx, rx) = sync_channel::<(TcpStream, crate::guard::Ticket)>(cfg.queue);
    let door = crate::guard::Door::new(cfg.max_per_ip, cfg.rate_per_ip, cfg.burst_per_ip, if cfg.fastcgi { Vec::new() } else { cfg.trust_proxy.clone() });
    let stop = Arc::new(AtomicBool::new(false));
    let served = Arc::new(AtomicU64::new(0));
    let replaced = Arc::new(AtomicUsize::new(0));
    let router = route::Router::new(site.routes);
    let waiting = Arc::new(AtomicUsize::new(0));
    let busy = Arc::new(AtomicUsize::new(0));
    let shared = Arc::new(Shared {
        site,
        cfg: cfg.clone(),
        epoch: Instant::now(),
        build_id: format!("{}-{}", std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0)),
        served: served.clone(),
        replaced: replaced.clone(),
        slots: Mutex::new(Vec::new()),
        rx: Mutex::new(rx),
        waiting: waiting.clone(),
        busy: busy.clone(),
        sessions: Arc::new(match &cfg.session_dir {
            Some(d) => crate::secure::Sessions::in_dir(d, cfg.session_idle, cfg.session_max),
            None => crate::secure::Sessions::new(cfg.session_idle, cfg.session_max),
        }),
        router,
        backoff: Arc::new(crate::guard::Backoff::default()),
        stop: stop.clone(),
    });
    for _ in 0..cfg.threads {
        start_worker(shared.clone());
    }
    {
        let shared = shared.clone();
        let stop = stop.clone();
        std::thread::Builder::new().name("phs-watch".into()).spawn(move || watch(shared, stop))?;
    }
    {
        let stop = stop.clone();
        let fastcgi = cfg.fastcgi;
        let waiting = waiting.clone();
        std::thread::Builder::new().name("phs-accept".into()).spawn(move || accept(listener, tx, stop, fastcgi, waiting, door))?;
    }
    Ok(Server { addr, stop, served, replaced, waiting, busy })
}

/// Serves until the process ends: what a site's `main` calls.
pub fn run<D: 'static>(site: Site<D>) {
    let cfg = match Config::from_args() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("phs: {e}");
            std::process::exit(2);
        }
    };
    // the wall goes up before the first thread (Landlock and seccomp hold for this thread and
    // those it starts after)
    crate::wall::enter_if_asked(&cfg.root);
    let dev = cfg.dev;
    let fastcgi = cfg.fastcgi;
    let stop_file = cfg.stop_file.clone();
    let page_limit = cfg.page_limit + Duration::from_secs(1);
    match serve(site, cfg) {
        Ok(s) => {
            let how = if fastcgi { "fastcgi://" } else { "http://" };
            eprintln!("phs: {} at {how}{}/{}", site.name, s.addr, if dev { " (dev)" } else { "" });
            let Some(stop_file) = stop_file else {
                loop {
                    std::thread::park();
                }
            };
            while !stop_file.exists() {
                std::thread::sleep(Duration::from_millis(50));
            }
            s.stop();
            let t = Instant::now();
            while (s.busy.load(Ordering::SeqCst) > 0 || s.waiting.load(Ordering::SeqCst) > 0) && t.elapsed() < page_limit {
                std::thread::sleep(Duration::from_millis(10));
            }
            eprintln!("phs: {} stopped ({} served)", site.name, s.served.load(Ordering::SeqCst));
            std::process::exit(0);
        }
        Err(e) => {
            eprintln!("phs: cannot listen: {e}");
            std::process::exit(1);
        }
    }
}

/// Binds, trying again while the address is held, for at most `wait`.
fn bind(addr: &str, wait: Duration) -> io::Result<TcpListener> {
    let until = Instant::now() + wait;
    loop {
        match TcpListener::bind(addr) {
            Err(e) if e.kind() == io::ErrorKind::AddrInUse && Instant::now() < until => std::thread::sleep(Duration::from_millis(20)),
            other => return other,
        }
    }
}

/// Answers the connections turned away (every thread busy, the queue full) off the accept loop:
/// 503, the sending side closed, then what the visitor sent read off (at most 64 KB or one
/// second), so the answer is not lost to a reset (a socket closed with unread data resets).
/// Its own queue has an end: past it a connection is dropped as it is.
fn closer() -> SyncSender<(TcpStream, u16)> {
    let (tx, rx) = sync_channel::<(TcpStream, u16)>(256);
    let _ = std::thread::Builder::new().name("phs-closer".into()).spawn(move || {
        for (conn, status) in rx {
            let _ = conn.set_write_timeout(Some(Duration::from_secs(1)));
            let _ = conn.set_read_timeout(Some(Duration::from_millis(200)));
            let r = if status == 429 {
                phai_http::Response::text(429, "429 ขอถี่เกินไป ช้าลงหน่อย (too many requests)\n").with("Retry-After", "1")
            } else {
                phai_http::Response::text(503, "503 ไม่ว่าง ลองใหม่อีกครู่ (busy, try again shortly)\n").with("Retry-After", "2")
            };
            let _ = (&conn).write_all(&r.to_bytes(now_unix(), false));
            let _ = conn.shutdown(std::net::Shutdown::Write);
            let t = Instant::now();
            let mut buf = [0u8; 8192];
            let mut read = 0;
            while read < 64 * 1024 && t.elapsed() < Duration::from_secs(1) {
                match (&conn).read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => read += n,
                }
            }
        }
    });
    tx
}

fn accept(listener: TcpListener, tx: SyncSender<(TcpStream, crate::guard::Ticket)>, stop: Arc<AtomicBool>, fastcgi: bool, waiting: Arc<AtomicUsize>, door: Arc<crate::guard::Door>) {
    let turned_away = closer();
    for conn in listener.incoming() {
        let stopping = stop.load(Ordering::SeqCst);
        let Ok(conn) = conn else {
            if stopping {
                break;
            }
            continue;
        };
        if stopping {
            // a real one taken just as the stop came (or the stop's own wake-up): answer it
            waiting.fetch_add(1, Ordering::SeqCst);
            if tx.try_send((conn, crate::guard::Ticket::none())).is_err() {
                waiting.fetch_sub(1, Ordering::SeqCst);
            }
            break;
        }
        // one address may not take the site for itself (p5): not for FastCGI, where the one
        // connected is the web server in front
        let ticket = if fastcgi {
            crate::guard::Ticket::none()
        } else {
            match conn.peer_addr().map(|a| door.admit(a.ip())) {
                Ok(Ok(t)) => t,
                Ok(Err(why)) => {
                    let status = if why == crate::guard::TurnedAway::TooFast { 429 } else { 503 };
                    crate::log::refused(status, why_text(why), conn.peer_addr().ok().map(|a| a.ip()), "");
                    let _ = turned_away.try_send((conn, status));
                    continue;
                }
                Err(_) => crate::guard::Ticket::none(),
            }
        };
        // counted before it is sent, so a thread never takes away more than was counted
        waiting.fetch_add(1, Ordering::SeqCst);
        match tx.try_send((conn, ticket)) {
            Ok(()) => {}
            Err(e) => {
                waiting.fetch_sub(1, Ordering::SeqCst);
                match e {
            TrySendError::Full((conn, _)) if fastcgi => drop(conn), // the web server in front answers 502
            TrySendError::Full((conn, _)) => {
                // every thread busy and the queue full: say so now rather than keep them waiting
                crate::log::refused(503, "busy", conn.peer_addr().ok().map(|a| a.ip()), "");
                let _ = turned_away.try_send((conn, 503));
            }
            TrySendError::Disconnected(_) => break,
                }
            }
        }
    }
}

fn why_text(why: crate::guard::TurnedAway) -> &'static str {
    match why {
        crate::guard::TurnedAway::TooFast => "too many requests from one address",
        crate::guard::TurnedAway::TooMany => "too many connections from one address",
    }
}

fn start_worker<D: 'static>(shared: Arc<Shared<D>>) {
    let slot = Arc::new(Slot::new());
    shared.slots.lock().unwrap().push(slot.clone());
    let _ = std::thread::Builder::new().name("phs-worker".into()).spawn(move || worker(shared, slot));
}

fn worker<D: 'static>(shared: Arc<Shared<D>>, slot: Arc<Slot>) {
    let mut db: Option<D> = None;
    loop {
        // the ticket stays until the connection is done: its address's count goes down then
        let (conn, ticket) = {
            let rx = shared.rx.lock().unwrap();
            match rx.recv() {
                Ok(c) => c,
                Err(_) => return,
            }
        };
        shared.waiting.fetch_sub(1, Ordering::SeqCst);
        shared.busy.fetch_add(1, Ordering::SeqCst);
        if db.is_none() {
            match (shared.site.open_db)() {
                Ok(d) => db = Some(d),
                Err(e) => eprintln!("phs: database: {e}"),
            }
        }
        slot.started.store(false, Ordering::SeqCst);
        *slot.conn.lock().unwrap() = conn.try_clone().ok();
        slot.busy_since.store(shared.epoch.elapsed().as_millis() as u64 + 1, Ordering::SeqCst);
        handle(&shared, &conn, db.as_ref(), &slot, &ticket);
        shared.busy.fetch_sub(1, Ordering::SeqCst);
        slot.busy_since.store(0, Ordering::SeqCst);
        *slot.conn.lock().unwrap() = None;
        shared.served.fetch_add(1, Ordering::Relaxed);
        if slot.abandoned.load(Ordering::SeqCst) {
            return; // another thread took this one's place while it was stuck
        }
    }
}

/// Every half second: a page past its time limit gets 503 on its connection, and a new thread
/// takes its place (a thread cannot be stopped from outside; the stuck one ends when its page does).
fn watch<D: 'static>(shared: Arc<Shared<D>>, stop: Arc<AtomicBool>) {
    let limit = shared.cfg.page_limit.as_millis() as u64;
    let mut last_sweep = Instant::now();
    while !stop.load(Ordering::SeqCst) {
        std::thread::sleep(Duration::from_millis(500));
        if last_sweep.elapsed() >= Duration::from_secs(60) {
            shared.sessions.sweep();
            last_sweep = Instant::now();
        }
        let now = shared.epoch.elapsed().as_millis() as u64;
        let stuck: Vec<Arc<Slot>> = shared
            .slots
            .lock()
            .unwrap()
            .iter()
            .filter(|s| !s.abandoned.load(Ordering::SeqCst))
            .filter(|s| {
                let b = s.busy_since.load(Ordering::SeqCst);
                b != 0 && now.saturating_sub(b) > limit
            })
            .cloned()
            .collect();
        for s in stuck {
            s.abandoned.store(true, Ordering::SeqCst);
            let page = *s.page.lock().unwrap();
            eprintln!("phs: {page} ทำงานเกิน {} วินาที: ตอบ 503 และเริ่ม thread ใหม่แทน (a page ran past its limit; replaced)", limit / 1000);
            if let Some(c) = s.conn.lock().unwrap().take() {
                if !s.started.load(Ordering::SeqCst) && !shared.cfg.fastcgi {
                    let r = phai_http::Response::text(503, "503 หน้านี้ใช้เวลานานเกินไป (the page took too long)\n");
                    let _ = (&c).write_all(&r.to_bytes(now_unix(), false));
                }
                let _ = c.shutdown(std::net::Shutdown::Both);
            }
            shared.replaced.fetch_add(1, Ordering::Relaxed);
            let mut slots = shared.slots.lock().unwrap();
            slots.retain(|x| !Arc::ptr_eq(x, &s));
            drop(slots);
            start_worker(shared.clone());
        }
    }
}

const DEV_JS: &str = "// phs dev: reload when the site is built again\n(function(){var id=null;function tick(){fetch('/__phs/id',{cache:'no-store'}).then(function(r){return r.text()}).then(function(t){if(id===null)id=t;else if(t!==id){location.reload();return}setTimeout(tick,300)}).catch(function(){setTimeout(tick,300)})}tick()})();\n";

/// A connection read against a deadline: each read waits at most until it, and none starts
/// after it. What a trickle of bytes cannot stretch.
struct Paced<'a> {
    conn: &'a TcpStream,
    until: Instant,
    idle: Duration,
}

impl Read for Paced<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let left = self.until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(io::Error::new(io::ErrorKind::TimedOut, "the request came too slowly"));
        }
        let _ = self.conn.set_read_timeout(Some(left.min(self.idle).max(Duration::from_millis(1))));
        (&*self.conn).read(buf)
    }
}

/// Whether the asker lets the connection be kept: HTTP/1.1 without `Connection: close` (RFC 9112
/// 9.3). HTTP/1.0 is always closed: its keep-alive is an old extension not worth a second way.
fn asks_to_keep(http: &phai_http::Request) -> bool {
    http.minor >= 1 && !http.header("connection").is_some_and(|v| v.split(',').any(|t| t.trim().eq_ignore_ascii_case("close")))
}

/// More connections wait for a thread than there are threads free: only then is a kept connection
/// given up. "Anyone waiting" was not enough: a visitor opening its connection again made one wait
/// for a moment, every thread finishing then let its own go, and those opened again in turn (32
/// visitors on 44 threads: 15,732 connections closed in 5 s, 2026-12-12).
fn crowded<D: 'static>(shared: &Shared<D>) -> bool {
    let free = shared.cfg.threads.saturating_sub(shared.busy.load(Ordering::SeqCst));
    shared.waiting.load(Ordering::SeqCst) > free
}

/// Waits for the next request on a kept connection: yes when its first byte is there (or was
/// sent with the last one); no when the visitor closes, `keep_alive` passes, the server stops, or
/// more connections wait than threads are free (this one is then given up, so a quiet visitor never
/// keeps someone else out). Looks every 50 ms; reads nothing, so the head's own deadline starts
/// with its first byte.
fn next_request<R: Read, D: 'static>(shared: &Shared<D>, conn: &TcpStream, reader: &BufReader<R>) -> bool {
    if !reader.buffer().is_empty() {
        return true;
    }
    let until = Instant::now() + shared.cfg.keep_alive;
    let mut one = [0u8; 1];
    while Instant::now() < until {
        if shared.stop.load(Ordering::SeqCst) || crowded(shared) {
            return false;
        }
        let _ = conn.set_read_timeout(Some(Duration::from_millis(50)));
        match conn.peek(&mut one) {
            Ok(0) => return false,
            Ok(_) => return true,
            Err(e) if matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut | io::ErrorKind::Interrupted) => {}
            Err(_) => return false,
        }
    }
    false
}

fn handle<D: 'static>(shared: &Shared<D>, conn: &TcpStream, db: Option<&D>, slot: &Slot, ticket: &crate::guard::Ticket) {
    let cfg = &shared.cfg;
    let _ = conn.set_read_timeout(Some(cfg.read_timeout));
    let _ = conn.set_write_timeout(Some(cfg.write_timeout));
    let _ = conn.set_nodelay(true);
    if cfg.fastcgi {
        return fastcgi_conn(shared, conn, db, slot);
    }
    let mut reader = BufReader::new(Paced { conn, until: Instant::now() + cfg.head_timeout, idle: cfg.read_timeout });
    let mut count = 0usize;
    loop {
        count += 1;
        if count > 1 {
            // waiting is no page at work: the watcher does not count it
            slot.started.store(false, Ordering::SeqCst);
            slot.busy_since.store(0, Ordering::SeqCst);
            if !next_request(shared, conn, &reader) {
                return;
            }
            if ticket.again().is_err() {
                // one more request than the address may send a second: as for a new connection
                let ip = conn.peer_addr().ok().map(|a| a.ip());
                crate::log::refused(429, why_text(crate::guard::TurnedAway::TooFast), ip, "");
                let r = phai_http::Response::text(429, "429 ขอถี่เกินไป ช้าลงหน่อย (too many requests)\n").with("Retry-After", "1");
                let _ = r.write_to(&mut &*conn, now_unix(), false);
                return;
            }
            slot.busy_since.store(shared.epoch.elapsed().as_millis() as u64 + 1, Ordering::SeqCst);
            let _ = conn.set_read_timeout(Some(cfg.read_timeout));
            reader.get_mut().until = Instant::now() + cfg.head_timeout;
        }
        let mut http = match phai_http::read_request_head(&mut reader, &cfg.limits) {
            Ok(Some(r)) => r,
            Ok(None) => return,
            Err(e) => {
                let ip = conn.peer_addr().ok().map(|a| a.ip());
                if let Some(r) = phai_http::error_response(&e) {
                    crate::log::refused(r.status, "a broken or slow head", ip, "");
                    let _ = r.write_to(&mut &*conn, now_unix(), false);
                } else {
                    crate::log::refused(0, "a broken or slow head", ip, "");
                }
                return;
            }
        };
        // "it came over HTTPS" is believed only from a proxy that was set (blueprint 6.1, p1)
        let peer = conn.peer_addr().map(|a| a.ip().to_canonical()).ok();
        if !peer.is_some_and(|ip| cfg.trust_proxy.contains(&ip)) {
            http.headers.retain(|(n, _)| !n.eq_ignore_ascii_case("x-forwarded-proto"));
        }
        // the body: 10 s, and its length at the slowest rate allowed (the limit's, when chunked)
        let len = http.header("content-length").and_then(|v| v.trim().parse::<u64>().ok()).unwrap_or(cfg.limits.body as u64).min(cfg.limits.body as u64);
        reader.get_mut().until = Instant::now() + Duration::from_secs(10) + Duration::from_secs(len / cfg.min_body_rate.max(1));
        if let Err(e) = phai_http::read_request_body(&mut reader, &mut http, &cfg.limits) {
            if let Some(r) = phai_http::error_response(&e) {
                crate::log::refused(r.status, "a broken, large or slow body", peer, &http.path);
                let _ = r.write_to(&mut &*conn, now_unix(), false);
            } else {
                crate::log::refused(0, "a broken, large or slow body", peer, &http.path);
            }
            return;
        }
        // kept only when the asker lets it, the connection has not served its most, no more
        // wait than threads are free, and the server is not stopping
        let keep = !cfg.keep_alive.is_zero()
            && count < cfg.keep_alive_requests
            && asks_to_keep(&http)
            && !crowded(shared)
            && !shared.stop.load(Ordering::SeqCst);
        let head_only = http.method == "HEAD";
        let mut wire = HttpWire { w: BufWriter::new(conn), keep, head_only, minor: http.minor, chunked: false, started: false, slot: Some(slot) };
        let whole = answer(shared, http, &mut wire, db, slot, peer);
        // a page the watcher gave up on has had its 503: the connection is done
        if !whole || !wire.keep || wire.w.flush().is_err() || slot.abandoned.load(Ordering::SeqCst) {
            return;
        }
        shared.served.fetch_add(1, Ordering::Relaxed);
    }
}

/// Both halves of a connection, for FastCGI's records both ways.
struct Duplex<'a> {
    r: BufReader<&'a TcpStream>,
    w: BufWriter<&'a TcpStream>,
}

impl Read for Duplex<'_> {
    fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
        self.r.read(b)
    }
}

impl Write for Duplex<'_> {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        self.w.write(b)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.w.flush()
    }
}

/// FastCGI from nginx or Apache: requests one after another on the connection while the web
/// server keeps it (`fastcgi_keep_conn on`), each answered as a CGI response.
fn fastcgi_conn<D: 'static>(shared: &Shared<D>, conn: &TcpStream, db: Option<&D>, slot: &Slot) {
    use crate::fastcgi::{self, Refused};
    let cfg = &shared.cfg;
    let mut d = Duplex { r: BufReader::new(conn), w: BufWriter::new(conn) };
    let mut first = true;
    loop {
        if !first {
            // waiting for the next request on a kept connection is not a page at work: the
            // watcher must not count it against the page's time limit (the audit of 2026-12-12)
            slot.started.store(false, Ordering::SeqCst);
            slot.busy_since.store(0, Ordering::SeqCst);
        }
        match fastcgi::read_request(&mut d, cfg.limits.body, cfg.limits.header_bytes * 4) {
            Ok(None) => return,
            Ok(Some(inc)) => {
                if !first {
                    slot.busy_since.store(shared.epoch.elapsed().as_millis() as u64 + 1, Ordering::SeqCst);
                }
                first = false;
                let head_only = inc.request.method == "HEAD";
                let keep = inc.keep;
                let whole = {
                    let mut wire = fastcgi::FcgiWire::new(&mut d.w, inc.id, head_only);
                    answer(shared, inc.request, &mut wire, db, slot, inc.remote)
                };
                if d.w.flush().is_err() || !whole || !keep {
                    return;
                }
                shared.served.fetch_add(1, Ordering::Relaxed);
            }
            Err(Refused::Gone(_)) => return,
            Err(Refused::TooLarge(id, _)) => {
                // the rest of the body is still on the way: answer, then end the connection
                let mut wire = fastcgi::FcgiWire::new(&mut d.w, id, false);
                let _ = send_reply(&mut wire, text_reply(413, "ส่งมาใหญ่เกินไป (too large)"), &cfg.root);
                let _ = d.w.flush();
                return;
            }
            Err(Refused::Role(id, status)) => {
                let _ = fastcgi::end_request(&mut d.w, id, 0, status);
                return;
            }
        }
    }
}

fn text_reply(status: u16, th: &str) -> Reply {
    let mut r = Reply::text(format!("{status} {th}\n"));
    r.status = status;
    r
}

/// Answers one request on any wire. `false` when the answer was cut short (the connection must
/// end, so the other side does not take a half page for a whole one).
fn answer<D: 'static>(shared: &Shared<D>, http: phai_http::Request, wire: &mut dyn Wire, db: Option<&D>, slot: &Slot, ip: Option<std::net::IpAddr>) -> bool {
    let cfg = &shared.cfg;
    let plain = |wire: &mut dyn Wire, status: u16, th: &str| send_reply(wire, text_reply(status, th), &cfg.root).is_ok();
    if !matches!(http.method.as_str(), "GET" | "HEAD" | "POST" | "PUT" | "PATCH" | "DELETE" | "OPTIONS") {
        return plain(wire, 501, "ไม่รู้จักคำสั่งนี้ (method not implemented)");
    }
    if cfg.dev && http.path == "/__phs/id" {
        return send_reply(wire, Reply::text(shared.build_id.clone()).with("Cache-Control", "no-store"), &cfg.root).is_ok();
    }
    if cfg.dev && http.path == "/__phs/dev.js" {
        return send_reply(wire, Reply::text(DEV_JS).with("Content-Type", "text/javascript; charset=utf-8").with("Cache-Control", "no-store"), &cfg.root).is_ok();
    }
    let Some(path) = route::decode_path(&http.path) else {
        return plain(wire, 400, "ที่อยู่นี้ใช้ไม่ได้ (bad path)");
    };
    // one URL for each page: `/shop/` and `//shop` go to `/shop`
    let as_sent = String::from_utf8_lossy(&phai_http::url::percent_decode(http.path.as_bytes())).into_owned();
    if as_sent != path {
        let mut to = route::encode_path(&path);
        if !http.query.is_empty() {
            to.push('?');
            to.push_str(&http.query);
        }
        return send_reply(wire, Reply::status(308).with("Location", &to), &cfg.root).is_ok();
    }
    if matches!(http.method.as_str(), "GET" | "HEAD") {
        if let Some((f, file)) = crate::files::public_file(&cfg.root.join("public"), &path) {
            let mut fields = vec![
                ("Content-Type".to_string(), crate::files::content_type(&file).to_string()),
                ("X-Content-Type-Options".to_string(), "nosniff".to_string()),
            ];
            if cfg.dev {
                fields.push(("Cache-Control".to_string(), "no-cache".to_string()));
            }
            return send_file(wire, 200, &fields, f).is_ok();
        }
    }
    let Some((i, params)) = shared.router.find(&path) else {
        crate::log::refused(404, "no such page", ip, &path);
        return send_reply(wire, not_found_page(), &cfg.root).is_ok();
    };
    let file = shared.site.routes[i].file;
    *slot.page.lock().unwrap() = file;
    let Some(db) = db else {
        return plain(wire, 503, "ฐานข้อมูลยังเปิดไม่ได้ (the database cannot be opened)");
    };
    let changes = matches!(http.method.as_str(), "POST" | "PUT" | "PATCH" | "DELETE");
    let guarded = changes && !shared.site.routes[i].open;
    // the head first: a request from another site is refused before its body becomes a form,
    // so it never writes a file (docs/blueprint.md 6.1, p1)
    let mut gate = None;
    if guarded {
        match crate::secure::check_origin(&http) {
            Ok(token) => gate = Some(token),
            Err(why) if why != crate::secure::Refusal::NoToken => {
                crate::log::refused(403, why.en(), ip, &format!("{path} ({file})"));
                return send_reply(wire, refusal(why, Vec::new()), &cfg.root).is_ok();
            }
            // no cookie yet: no token can open the gate (a fresh random one stands in), and the
            // check below refuses with a cookie to use next time
            Err(_) => gate = Some(crate::secure::token()),
        }
    }
    let mut req = Request::new_gated(http, path, cfg.dev, gate.as_deref());
    req.params = params;
    req.sessions = Some(shared.sessions.clone());
    req.ip = ip;
    req.backoff = Some(shared.backoff.clone());
    if guarded {
        if let Err(why) = crate::secure::check_csrf(&req.http, &req.form) {
            crate::log::refused(403, why.en(), ip, &format!("{} ({file})", req.path()));
            return send_reply(wire, refusal(why, req.set.borrow().clone()), &cfg.root).is_ok();
        }
    }
    let result = catch_unwind(AssertUnwindSafe(|| {
        let mut ans = Answer::for_request(&mut *wire, cfg.dev, &cfg.root, &req);
        (shared.site.call)(i, &mut req, db, &mut ans)
    }));
    let failure = match result {
        Ok(Ok(())) => return true,
        Ok(Err(e)) => {
            if e.is::<NotFound>() {
                if !wire.started() {
                    return send_reply(wire, not_found_page(), &cfg.root).is_ok();
                }
                return false;
            }
            if e.downcast_ref::<io::Error>().is_some() && wire.started() {
                return false; // the other side went away while the page was sent
            }
            format!("{e}")
        }
        Err(p) => {
            let msg = p.downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| p.downcast_ref::<String>().cloned()).unwrap_or_default();
            format!("panic: {msg}")
        }
    };
    eprintln!("phs: {file} {}: {failure}", req.path());
    if wire.started() {
        // the head went out: the connection ends with the page cut short, which the browser
        // (or the web server in front) shows as an error, never as a whole page
        return false;
    }
    let body = if cfg.dev {
        format!("<!DOCTYPE html><meta charset=\"utf-8\"><title>500</title><h1>500 หน้านี้ผิดพลาด</h1><p>{}</p><pre>{}</pre>", crate::esc::text(file), crate::esc::text(&failure))
    } else {
        "<!DOCTYPE html><meta charset=\"utf-8\"><title>500</title><h1>500 ขออภัย หน้านี้ผิดพลาด</h1><p>Sorry, this page failed.</p>".to_string()
    };
    let mut r = Reply::html(body);
    r.status = 500;
    send_reply(wire, r, &cfg.root).is_ok()
}

fn not_found_page() -> Reply {
    let mut r = Reply::html("<!DOCTYPE html><html lang=\"th\"><meta charset=\"utf-8\"><title>404</title><h1>404 ไม่พบหน้านี้</h1><p>Not found.</p></html>");
    r.status = 404;
    r
}

#[cfg(test)]
mod reply_tests {
    use super::*;
    use crate::out::MemoryWire;

    fn sent(r: Reply, root: &std::path::Path) -> MemoryWire {
        let mut w = MemoryWire::default();
        send_reply(&mut w, r, root).unwrap();
        w
    }

    #[test]
    fn a_file_reply_stays_inside_the_site() {
        // the audit of 2026-12-12: Reply::file opened whatever path it was given
        let dir = std::env::temp_dir().join(format!("phs-reply-file-{}", std::process::id()));
        let site = dir.join("site");
        std::fs::create_dir_all(site.join("files")).unwrap();
        std::fs::create_dir_all(site.join(".sessions")).unwrap();
        std::fs::write(site.join("files/a.txt"), "a").unwrap();
        std::fs::write(site.join(".sessions/s"), "secret").unwrap();
        std::fs::write(dir.join("outside.txt"), "outside").unwrap();
        let ok = sent(Reply::file("files/a.txt"), &site);
        assert_eq!((ok.status, ok.body.as_slice()), (200, &b"a"[..]));
        for bad in ["../outside.txt", "files/../../outside.txt", ".sessions/s", "files/./a.txt"] {
            let w = sent(Reply::file(bad), &site);
            assert_eq!(w.status, 404, "{bad}");
        }
        let abs = dir.join("outside.txt");
        assert_eq!(sent(Reply::file(&abs), &site).status, 404, "an absolute path");
        assert_eq!(sent(Reply::file_anywhere(&abs), &site).body, b"outside", "only when said on purpose");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn html_replies_carry_a_page_s_fields() {
        let w = sent(Reply::html("<p>x</p>"), std::path::Path::new("."));
        let field = |n: &str| w.fields.iter().find(|(k, _)| k.eq_ignore_ascii_case(n)).map(|(_, v)| v.clone());
        assert_eq!(field("X-Frame-Options").as_deref(), Some("SAMEORIGIN"));
        assert!(field("Content-Security-Policy").is_some_and(|v| v.contains("script-src 'self';")));
        assert!(field("Referrer-Policy").is_some());
        let w = sent(Reply::text("x"), std::path::Path::new("."));
        assert!(!w.fields.iter().any(|(k, _)| k == "Content-Security-Policy"), "not on plain text");
    }
}
