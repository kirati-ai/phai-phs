//! `phs serve upgrade` for real (Linux): the program replaced under a running engine while its site
//! is asked all the time. Run elsewhere than where it was built (a test machine): PHS_TEST_BIN is
//! where `phs` is. Not as root (a site of root's engine needs the user phs and root's folders).
#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

fn built() -> PathBuf {
    std::env::var_os("PHS_TEST_BIN").map(PathBuf::from).unwrap_or_else(|| env!("CARGO_BIN_EXE_phs").into())
}

fn get(addr: &str) -> Option<String> {
    get_slowly(addr, 0)
}

fn get_slowly(addr: &str, ms: u64) -> Option<String> {
    use std::io::{Read, Write};
    let mut s = std::net::TcpStream::connect(addr).ok()?;
    s.set_read_timeout(Some(Duration::from_secs(5))).ok()?;
    s.write_all(b"GET /version.txt HTTP/1.1\r\n").ok()?;
    std::thread::sleep(Duration::from_millis(ms));
    s.write_all(b"Host: x\r\nConnection: close\r\n\r\n").ok()?;
    let mut b = Vec::new();
    s.read_to_end(&mut b).ok()?;
    let t = String::from_utf8_lossy(&b).into_owned();
    t.starts_with("HTTP/1.1 200").then(|| t.split("\r\n\r\n").nth(1).map(str::to_string))?
}

fn until(what: &str, mut f: impl FnMut() -> bool) {
    let t = Instant::now();
    while !f() {
        assert!(t.elapsed() < Duration::from_secs(40), "never: {what}");
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// The engine, ended with the test, its sites told to stop.
struct Engine(Child, PathBuf);
impl Drop for Engine {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
        for v in std::fs::read_dir(self.1.join("run/t")).into_iter().flatten().flatten() {
            let _ = std::fs::write(v.path().join("stop"), "stop");
        }
    }
}

#[test]
fn a_newer_phs_takes_over_and_no_site_stops() {
    let root = std::env::temp_dir().join(format!("phs-upgrade-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let (conf, state, log, site, bin) = (root.join("etc"), root.join("lib"), root.join("log"), root.join("src"), root.join("bin"));
    for d in [conf.join("sites"), state.join("sites"), site.join("public"), bin.clone()] {
        std::fs::create_dir_all(d).unwrap();
    }
    std::fs::write(site.join("Cargo.toml"), "[package]\nname = \"t\"\n").unwrap();
    let phs = bin.join("phs");
    // as install.sh does: written beside, renamed over
    let put_in = |from: &Path| {
        std::fs::copy(from, bin.join("phs.new")).unwrap();
        std::fs::rename(bin.join("phs.new"), &phs).unwrap();
    };
    put_in(&built());
    let pack = |version: &str| {
        std::fs::write(site.join("public/version.txt"), version).unwrap();
        let tmp = root.join("t.phsa");
        let o = Command::new(built()).arg("pack").arg(&site).arg("--program").arg(built()).arg("--out").arg(&tmp).output().unwrap();
        assert!(o.status.success(), "{o:?}");
        std::fs::rename(&tmp, state.join("sites/t.phsa")).unwrap();
    };
    pack("1");
    let addr = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().to_string();
    let settings = conf.join("sites/t.toml");
    std::fs::write(&settings, format!("listen = \"{addr}\"\nthreads = 2\n")).unwrap();
    let serve = |what: &[&str]| {
        let mut c = Command::new(&phs);
        c.arg("serve").args(what).arg("--config").arg(&conf).arg("--state").arg(&state).arg("--log").arg(&log).env("PHS_TEST_SITE", "1");
        c
    };
    let upgrade = || -> Output { serve(&["upgrade"]).output().unwrap() };
    let said = |o: &Output| String::from_utf8_lossy(&o.stderr).into_owned();
    assert!(said(&upgrade()).contains("not running"));
    let mut engine = Engine(serve(&[]).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap(), state.clone());
    until("version 1 served", || get(&addr).as_deref() == Some("1"));
    // empty while there is none: a version started again is unpacked anew
    let pid = || {
        let at = std::fs::read_dir(state.join("run/t")).unwrap().flatten().find_map(|e| std::fs::read_to_string(e.path().join("pid")).ok());
        at.unwrap_or_default().trim().to_string()
    };
    let first = pid();

    // replaced three times while asked all the time: every answer comes, the site is the same process
    let (stop, ok, failed) = (Arc::new(AtomicBool::new(false)), Arc::new(AtomicU64::new(0)), Arc::new(AtomicU64::new(0)));
    let ask = |stop: &Arc<AtomicBool>, ok: &Arc<AtomicU64>, failed: &Arc<AtomicU64>| -> Vec<_> {
        (0..4)
            .map(|n| {
                let (stop, ok, failed, addr) = (stop.clone(), ok.clone(), failed.clone(), addr.clone());
                std::thread::spawn(move || {
                    while !stop.load(Ordering::SeqCst) {
                        // one of them is slow to send: its connection is taken, its request not whole yet
                        if get_slowly(&addr, if n == 0 { 150 } else { 0 }).is_some() { &ok } else { &failed }.fetch_add(1, Ordering::SeqCst);
                        std::thread::sleep(Duration::from_millis(2));
                    }
                })
            })
            .collect()
    };
    let askers = ask(&stop, &ok, &failed);
    let fds = || std::fs::read_dir(format!("/proc/{}/fd", engine.0.id())).unwrap().count();
    let mut open = Vec::new();
    for round in 0..3 {
        put_in(&built());
        let o = upgrade();
        assert!(o.status.success(), "round {round}: {}", said(&o));
        assert!(!std::fs::read_link(format!("/proc/{}/exe", engine.0.id())).unwrap().to_string_lossy().contains("deleted"), "the engine is still the old program");
        std::thread::sleep(Duration::from_millis(700));
        open.push(fds());
    }
    // a new program that does not run here: refused, and everything goes on
    std::fs::write(root.join("broken"), "#!/bin/sh\nexit 3\n").unwrap();
    std::fs::set_permissions(root.join("broken"), std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    put_in(&root.join("broken"));
    let o = Command::new(built()).args(["serve", "upgrade", "--config"]).arg(&conf).arg("--state").arg(&state).output().unwrap();
    assert!(!o.status.success() && said(&o).contains("does not run here"), "{}", said(&o));
    put_in(&built());
    assert!(upgrade().status.success(), "after a refusal");
    stop.store(true, Ordering::SeqCst);
    askers.into_iter().for_each(|a| a.join().unwrap());
    let (ok, failed) = (ok.load(Ordering::SeqCst), failed.load(Ordering::SeqCst));
    eprintln!("upgrade: {ok} answered, {failed} not answered; open files after each round {open:?}");
    assert!(ok > 100 && failed == 0, "{ok} answered, {failed} not");
    assert_eq!(pid(), first, "the site was started again");
    assert!(engine.0.try_wait().unwrap().is_none(), "the engine ended");
    assert_eq!(open[0], open[2], "an upgrade leaves files open");

    // the new engine is the site's parent: it sees it die and starts it again
    assert!(Command::new("kill").args(["-9", &first]).status().unwrap().success());
    until("a new process", || !pid().is_empty() && pid() != first && get(&addr).as_deref() == Some("1"));
    // a new version, and an upgrade right after: the one finishing is handed over too. Then another
    // version, new settings, and the site killed: no one asking meanwhile goes unanswered
    let (stop, ok, failed) = (Arc::new(AtomicBool::new(false)), Arc::new(AtomicU64::new(0)), Arc::new(AtomicU64::new(0)));
    let askers = ask(&stop, &ok, &failed);
    let lost = |what: &str| assert_eq!(failed.load(Ordering::SeqCst), 0, "not answered: {what}");
    pack("2a");
    until("version 2a served", || get(&addr).as_deref() == Some("2a"));
    assert!(upgrade().status.success());
    lost("a new version and an upgrade");
    pack("2");
    until("version 2 served", || get(&addr).as_deref() == Some("2"));
    until("one version left", || std::fs::read_dir(state.join("run/t")).unwrap().flatten().filter(|e| e.path().is_dir()).count() == 1);
    lost("a new version after an upgrade");
    let was = pid();
    std::fs::write(&settings, format!("listen = \"{addr}\"\nthreads = 4\n")).unwrap();
    until("started with new settings", || !pid().is_empty() && pid() != was && get(&addr).is_some());
    lost("new settings");
    stop.store(true, Ordering::SeqCst);
    askers.into_iter().for_each(|a| a.join().unwrap());
    lost("in the end");
    eprintln!("versions and settings: {} answered, 0 not", ok.load(Ordering::SeqCst));
    assert!(upgrade().status.success());
    until("one version left", || std::fs::read_dir(state.join("run/t")).unwrap().flatten().filter(|e| e.path().is_dir()).count() == 1);
    assert_eq!(get(&addr).as_deref(), Some("2"));
    // its output still reaches its log: the last words of a site that was handed over
    let words = || std::fs::read_to_string(log.join("t.log")).unwrap().matches(" served)").count();
    let before = words();
    std::fs::write(&settings, format!("listen = \"{addr}\"\nthreads = 3\n")).unwrap();
    until("its last words in the log", || words() > before);
    until("served with the new settings", || get(&addr).as_deref() == Some("2"));

    assert!(upgrade().status.success());
    assert!(serve(&["stop"]).status().unwrap().success());
    until("the engine ended", || engine.0.try_wait().unwrap().is_some());
    assert!(get(&addr).is_none(), "a site goes on after serve stop");
    drop(engine);
    let _ = std::fs::remove_dir_all(&root);
}
