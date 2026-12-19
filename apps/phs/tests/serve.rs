//! `phs serve` for real: a site packed, started, killed and brought back, a new version swapped in
//! while it is being asked, a broken version refused, the settings removed.

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// `phs`: the one just built, or PHS_TEST_BIN on a test machine it was copied to.
fn phs() -> &'static str {
    static AT: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    AT.get_or_init(|| std::env::var("PHS_TEST_BIN").unwrap_or_else(|_| env!("CARGO_BIN_EXE_phs").into()))
}

fn get(addr: &str, path: &str) -> Option<String> {
    use std::io::{Read, Write};
    let mut s = std::net::TcpStream::connect(addr).ok()?;
    s.set_read_timeout(Some(Duration::from_secs(5))).ok()?;
    s.write_all(format!("GET {path} HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n").as_bytes()).ok()?;
    let mut b = Vec::new();
    s.read_to_end(&mut b).ok()?;
    let t = String::from_utf8_lossy(&b).into_owned();
    if !t.starts_with("HTTP/1.1 200") {
        return None;
    }
    t.split("\r\n\r\n").nth(1).map(str::to_string)
}

fn until(what: &str, secs: u64, mut f: impl FnMut() -> bool) {
    let t = Instant::now();
    while !f() {
        assert!(t.elapsed() < Duration::from_secs(secs), "never: {what}");
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn pack(site: &Path, version: &str, out: &Path) {
    std::fs::write(site.join("public/version.txt"), version).unwrap();
    let tmp = out.with_extension("new");
    let st = Command::new(phs()).args(["pack"]).arg(site).args(["--program", phs(), "--out"]).arg(&tmp).status().unwrap();
    assert!(st.success());
    // copied in as one: a rename
    std::fs::rename(&tmp, out).unwrap();
}

/// The engine, ended with the test, and every site it started told to stop: a site left
/// running would keep the test's output open and cargo test would never end.
struct Kill(Child, PathBuf);
impl Drop for Kill {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
        for v in std::fs::read_dir(self.1.join("run/t")).into_iter().flatten().flatten() {
            let _ = std::fs::write(v.path().join("stop"), "stop");
        }
        std::thread::sleep(Duration::from_millis(300));
    }
}

fn free_port() -> String {
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    l.local_addr().unwrap().to_string()
}

#[test]
fn serve_keeps_a_site_running_through_crashes_and_new_versions() {
    let root: PathBuf = std::env::temp_dir().join(format!("phs-serve-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let (conf, state, log, site) = (root.join("etc"), root.join("lib"), root.join("log"), root.join("src"));
    for d in [conf.join("sites"), state.join("sites"), site.join("public")] {
        std::fs::create_dir_all(d).unwrap();
    }
    std::fs::write(site.join("Cargo.toml"), "[package]\nname = \"t\"\n").unwrap();
    // two pages, asked for by phs serve before each swap: / and /boom
    std::fs::create_dir_all(site.join("pages")).unwrap();
    std::fs::write(site.join("pages/index.phs"), "<p>หน้าแรก</p>\n").unwrap();
    std::fs::write(site.join("pages/boom.phs"), "<p>boom</p>\n").unwrap();
    let phsa = state.join("sites/t.phsa");
    pack(&site, "1", &phsa);
    let addr = free_port();
    std::fs::write(conf.join("sites/t.toml"), format!("listen = \"{addr}\"\nthreads = 2\n")).unwrap();

    let start_engine = || {
        Command::new(phs())
            .arg("serve")
            .arg("--config")
            .arg(&conf)
            .arg("--state")
            .arg(&state)
            .arg("--log")
            .arg(&log)
            .env("PHS_TEST_SITE", "1")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap()
    };
    let mut engine = Kill(start_engine(), state.clone());
    until("version 1 served", 30, || get(&addr, "/version.txt").as_deref() == Some("1"));

    // the site dies: it is started again
    let run = std::fs::read_dir(state.join("run/t")).unwrap().flatten().find(|e| e.path().is_dir() && !e.path().to_string_lossy().ends_with(".part")).unwrap().path();
    let pid = std::fs::read_to_string(run.join("pid")).unwrap().trim().to_string();
    let killed = if cfg!(windows) {
        Command::new("taskkill").args(["/F", "/PID", &pid]).stdout(Stdio::null()).stderr(Stdio::null()).status().unwrap()
    } else {
        Command::new("kill").args(["-9", &pid]).status().unwrap()
    };
    assert!(killed.success(), "could not kill {pid}");
    // started again: another process for the same version, answering
    until("a new process", 30, || std::fs::read_to_string(run.join("pid")).is_ok_and(|p| p.trim() != pid));
    until("back after a crash", 30, || get(&addr, "/version.txt").as_deref() == Some("1"));

    // a second engine on the same folders never takes the first one's sites: refused at once, or
    // (a second piped log of Apache, --until-stdin-closes) waits, and ends with its pipe
    let again = Command::new(phs()).arg("serve").arg("--config").arg(&conf).arg("--state").arg(&state).arg("--log").arg(&log).stdin(Stdio::null()).output().unwrap();
    assert!(!again.status.success() && String::from_utf8_lossy(&again.stderr).contains("another phs serve"), "{again:?}");
    let t = Instant::now();
    let piped = Command::new(phs()).arg("serve").arg("--config").arg(&conf).arg("--state").arg(&state).arg("--log").arg(&log).arg("--until-stdin-closes").stdin(Stdio::null()).output().unwrap();
    assert!(piped.status.success() && t.elapsed() < Duration::from_secs(10), "{piped:?}");
    std::thread::sleep(Duration::from_secs(2));
    assert_eq!(get(&addr, "/version.txt").as_deref(), Some("1"), "the first engine's site was stopped");

    // a new version while being asked all the time
    let stop = Arc::new(AtomicBool::new(false));
    let (ok, failed) = (Arc::new(AtomicU64::new(0)), Arc::new(AtomicU64::new(0)));
    let askers: Vec<_> = (0..4)
        .map(|_| {
            let (stop, ok, failed, addr) = (stop.clone(), ok.clone(), failed.clone(), addr.clone());
            std::thread::spawn(move || {
                while !stop.load(Ordering::SeqCst) {
                    match get(&addr, "/version.txt") {
                        Some(_) => ok.fetch_add(1, Ordering::SeqCst),
                        None => failed.fetch_add(1, Ordering::SeqCst),
                    };
                }
            })
        })
        .collect();
    std::thread::sleep(Duration::from_millis(500));
    let t = Instant::now();
    pack(&site, "2", &phsa);
    until("version 2 served", 60, || get(&addr, "/version.txt").as_deref() == Some("2"));
    let took = t.elapsed();
    std::thread::sleep(Duration::from_millis(500));
    stop.store(true, Ordering::SeqCst);
    for a in askers {
        a.join().unwrap();
    }
    let (ok, failed) = (ok.load(Ordering::SeqCst), failed.load(Ordering::SeqCst));
    eprintln!("swap: {took:?}, {ok} answered, {failed} not answered while swapping");
    assert!(ok > 50);
    // Linux: both versions take from the engine's socket. Windows: refused between the two
    assert!(failed == 0 || !cfg!(target_os = "linux"), "{failed} not answered while swapping");

    // the version running and the last one put in, as phs status shows them
    let st = Command::new(phs()).arg("status").arg("--config").arg(&conf).arg("--state").arg(&state).arg("--log").arg(&log).output().unwrap();
    let said = String::from_utf8_lossy(&st.stdout).into_owned();
    assert!(st.status.success() && said.contains("t: รันรุ่นเว็บ") && said.contains("ตรวจ 2 หน้าก่อนเริ่ม") && said.contains("the last one put in is this one"), "{said}");

    // `phs put` (what `phs deploy` runs on the server): a good version, given on stdin, put in
    // and waited for; it says it runs
    let put = |version: &str| {
        std::fs::write(site.join("public/version.txt"), version).unwrap();
        let file = root.join("put.phsa");
        assert!(Command::new(phs()).args(["pack"]).arg(&site).args(["--program", phs(), "--out"]).arg(&file).status().unwrap().success());
        let mut c = Command::new(phs())
            .args(["put", "t", "-", "--wait", "60", "--config"])
            .arg(&conf)
            .arg("--state")
            .arg(&state)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        std::io::copy(&mut std::fs::File::open(&file).unwrap(), &mut c.stdin.take().unwrap()).unwrap();
        let o = c.wait_with_output().unwrap();
        (o.status.success(), String::from_utf8_lossy(&o.stdout).into_owned() + &String::from_utf8_lossy(&o.stderr))
    };
    let (ok, said) = put("2p");
    assert!(ok && said.contains("now running build"), "{said}");
    assert_eq!(get(&addr, "/version.txt").as_deref(), Some("2p"));
    // not the site's own archive, nothing, a site not on this machine: refused before anything moves
    let not_t = Command::new(phs()).args(["put", "t", "-", "--config"]).arg(&conf).arg("--state").arg(&state).stdin(Stdio::null()).output().unwrap();
    assert!(!not_t.status.success() && String::from_utf8_lossy(&not_t.stderr).contains("nothing came"));
    let other = Command::new(phs()).args(["put", "nosuch", "-", "--config"]).arg(&conf).arg("--state").arg(&state).stdin(Stdio::null()).output().unwrap();
    assert!(!other.status.success() && String::from_utf8_lossy(&other.stderr).contains("no such site"));
    let odd = Command::new(phs()).args(["put", "../t", "-", "--config"]).arg(&conf).arg("--state").arg(&state).stdin(Stdio::null()).output().unwrap();
    assert!(!odd.status.success() && String::from_utf8_lossy(&odd.stderr).contains("bad site name"));
    assert_eq!(get(&addr, "/version.txt").as_deref(), Some("2p"));

    // a version one of whose pages answers 500, through phs put: refused with that page named,
    // put says so (exit 1), version 2p goes on
    std::fs::write(site.join("public/boom.txt"), "boom").unwrap();
    let (ok, said) = put("2pb");
    assert!(!ok && said.contains("refused") && said.contains("/boom"), "{said}");
    assert!(std::fs::read_to_string(log.join("t.log")).unwrap_or_default().contains("page /boom answered 500"));
    assert_eq!(get(&addr, "/version.txt").as_deref(), Some("2p"), "a version whose page answers 500 ran");
    let st = Command::new(phs()).arg("status").arg("--config").arg(&conf).arg("--state").arg(&state).arg("--log").arg(&log).output().unwrap();
    let said = String::from_utf8_lossy(&st.stdout).into_owned();
    assert!(said.contains("ถูกปฏิเสธ") && said.contains("/boom"), "{said}");
    std::fs::remove_file(site.join("public/boom.txt")).unwrap();

    // a broken version: refused, version 2 goes on
    std::fs::write(&phsa, b"not an archive").unwrap();
    std::thread::sleep(Duration::from_secs(4));
    assert_eq!(get(&addr, "/version.txt").as_deref(), Some("2p"));
    let text = std::fs::read_to_string(log.join("t.log")).unwrap();
    assert!(text.contains("phsa"), "{text}");

    // keys on the machine: only signed versions run (p4)
    let keys_made = Command::new(phs()).args(["key", "new", "owner"]).arg(root.join("mykeys")).status().unwrap();
    assert!(keys_made.success());
    let signed = |version: &str| {
        std::fs::write(site.join("public/version.txt"), version).unwrap();
        let tmp = phsa.with_extension("new");
        let st = Command::new(phs()).args(["pack"]).arg(&site).args(["--program", phs(), "--out"]).arg(&tmp).arg("--sign").arg(root.join("mykeys/owner.key")).status().unwrap();
        assert!(st.success());
        tmp
    };
    // signed now, put back later: built seconds before version 4
    let old = root.join("old.phsa");
    std::fs::rename(signed("old"), &old).unwrap();
    // a keys folder whose only key cannot be read still means signed ones only (fail closed)
    std::fs::create_dir_all(conf.join("keys")).unwrap();
    std::fs::write(conf.join("keys/broken.pub"), "not a key").unwrap();
    pack(&site, "3", &phsa);
    std::thread::sleep(Duration::from_secs(4));
    assert_eq!(get(&addr, "/version.txt").as_deref(), Some("2p"), "an unsigned version ran beside a broken key");
    std::fs::remove_file(conf.join("keys/broken.pub")).unwrap();
    std::fs::copy(root.join("mykeys/owner.pub"), conf.join("keys/owner.pub")).unwrap();
    pack(&site, "3", &phsa);
    std::thread::sleep(Duration::from_secs(4));
    assert_eq!(get(&addr, "/version.txt").as_deref(), Some("2p"), "an unsigned version ran");
    assert!(std::fs::read_to_string(log.join("t.log")).unwrap().contains("not signed"));
    let four = signed("4");
    std::fs::rename(&four, &phsa).unwrap();
    until("signed version 4 served", 60, || get(&addr, "/version.txt").as_deref() == Some("4"));
    // version 5 signed, then one byte of it changed: refused, 4 goes on
    let five = signed("5");
    let mut b = std::fs::read(&five).unwrap();
    let at = b.len() / 2;
    b[at] ^= 1;
    std::fs::write(&five, &b).unwrap();
    std::fs::rename(&five, &phsa).unwrap();
    std::thread::sleep(Duration::from_secs(4));
    assert_eq!(get(&addr, "/version.txt").as_deref(), Some("4"), "a changed version ran");
    assert!(std::fs::read_to_string(log.join("t.log")).unwrap().contains("changed after signing"));

    // another site's package, signed with the same key: refused, 4 goes on (PHS-MED-03)
    let cargo = std::fs::read_to_string(site.join("Cargo.toml")).unwrap();
    std::fs::write(site.join("Cargo.toml"), "[package]\nname = \"other\"\n").unwrap();
    let other = signed("other");
    std::fs::write(site.join("Cargo.toml"), cargo).unwrap();
    std::fs::rename(&other, &phsa).unwrap();
    std::thread::sleep(Duration::from_secs(4));
    assert_eq!(get(&addr, "/version.txt").as_deref(), Some("4"), "another site's package ran");
    assert!(std::fs::read_to_string(log.join("t.log")).unwrap().contains("\"other\"'s"));

    // the engine stopped hard and an older signed version put back: after the restart it is
    // still refused, as the last version started is kept on disk
    let _ = engine.0.kill();
    let _ = engine.0.wait();
    std::fs::copy(&old, &phsa).unwrap();
    engine.0 = start_engine();
    until("an older version refused after a restart", 30, || std::fs::read_to_string(log.join("t.log")).unwrap().contains("an older version is refused"));
    assert_ne!(get(&addr, "/version.txt").as_deref(), Some("old"), "an older version ran after a restart");
    let six = signed("6");
    std::fs::rename(&six, &phsa).unwrap();
    until("signed version 6 served after the restart", 60, || get(&addr, "/version.txt").as_deref() == Some("6"));

    // only one version's folder left
    until("old folders gone", 30, || std::fs::read_dir(state.join("run/t")).unwrap().flatten().filter(|e| e.path().is_dir()).count() == 1);

    // settings removed: the site stops
    std::fs::remove_file(conf.join("sites/t.toml")).unwrap();
    until("stopped", 40, || get(&addr, "/version.txt").is_none());
    // `phs serve stop`: the engine ends by itself
    let asked = Command::new(phs()).args(["serve", "stop", "--config"]).arg(&conf).arg("--state").arg(&state).arg("--log").arg(&log).status().unwrap();
    assert!(asked.success(), "phs serve stop");
    until("the engine ended", 20, || engine.0.try_wait().unwrap().is_some());
    drop(engine);
    let _ = std::fs::remove_dir_all(&root);
}
