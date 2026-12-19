//! `phs serve upgrade` (Linux): a newer `phs` takes over from the running engine and no site stops.
//!
//! install.sh renames the new program over the old and asks with the file `<state>/upgrade`. The
//! engine writes down its sites (`run/.handover`: process numbers and the pipes their output comes
//! through) and replaces itself with the new program by `execve`. The process is the same one, so
//! the service manager sees nothing happen (systemd's KillMode=control-group would end the sites
//! with a restart), the sites are still its children, and their output still reaches their logs.
//!
//! What if: the running engine is too old to know this, or none runs (said at once: install.sh
//! restarts the service); the new program does not run here (asked for `--version` first; the old
//! engine goes on); execve fails (the same); the new one dies while starting (the service starts
//! it again, and it tells what was left to stop, as after any hard stop); a handover file from
//! another process or another time (its process number and each child are checked); a site's
//! settings changed in that moment (the site is started again with the new ones); a version was
//! being swapped (the old one, finishing, is handed over too). A log line being read in that
//! instant may be lost.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::serve::{Engine, Site};

/// The engine's words in `run/.engine`: that it can hand over, its process and its version.
const CAN: &str = "handover-1";

fn asked_file(eng: &Engine) -> PathBuf {
    eng.state.join("upgrade")
}

fn refused_file(eng: &Engine) -> PathBuf {
    eng.state.join("upgrade.refused")
}

/// This engine runs, with the sites it was handed: who asked may go.
pub fn say_ready(eng: &Engine) {
    let able = if cfg!(target_os = "linux") { CAN } else { "-" };
    let _ = fs::write(eng.state.join("run").join(".engine"), format!("{able} {} {}\n", std::process::id(), env!("CARGO_PKG_VERSION")));
    let _ = fs::remove_file(asked_file(eng));
}

/// `(process, version)` of an engine that can hand over, from `run/.engine`.
fn able(text: &str) -> Option<(u32, &str)> {
    let mut w = text.split_whitespace();
    if w.next()? != CAN {
        return None;
    }
    Some((w.next()?.parse().ok()?, w.next()?))
}

/// `phs serve upgrade`: asks the running engine to become this program, and waits for it.
pub fn ask(eng: &Engine, wait: Duration) -> Result<(), String> {
    let restart = "รีสตาร์ตบริการแทน / restart the service instead";
    let engine = eng.state.join("run").join(".engine");
    if !engine.exists() || crate::serve::engine_lock(eng)?.is_some() {
        return Err(format!("phs serve ไม่ได้รันอยู่ / phs serve is not running: {restart}"));
    }
    let who = || fs::read_to_string(&engine).unwrap_or_default();
    if able(&who()).is_none() {
        return Err(format!("phs serve ที่รันอยู่ยังรับช่วงต่อไม่ได้ / the phs serve running cannot hand over: {restart}"));
    }
    let _ = fs::remove_file(refused_file(eng));
    let f = asked_file(eng);
    fs::write(&f, b"upgrade\n").map_err(|e| format!("{}: {e}", f.display()))?;
    let t = Instant::now();
    while t.elapsed() < wait {
        if let Ok(why) = fs::read_to_string(refused_file(eng)) {
            let _ = fs::remove_file(refused_file(eng));
            return Err(format!("{}: {restart}", why.trim()));
        }
        if !f.exists() {
            let now = who();
            return match able(&now) {
                Some((_, v)) if v == env!("CARGO_PKG_VERSION") => {
                    eprintln!("phs: phs serve เป็นรุ่น {v} แล้ว ไม่มีเว็บไหนหยุด / is now {v}, no site stopped");
                    Ok(())
                }
                _ => Err(format!("phs serve ไม่ได้เป็นรุ่นนี้ ({}) / is not this version: {restart}", now.trim())),
            };
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    let _ = fs::remove_file(&f);
    Err(format!("phs serve ไม่ตอบใน {} วินาที / did not answer: {restart}", wait.as_secs()))
}

#[cfg(not(target_os = "linux"))]
pub fn take(_: &Engine) -> BTreeMap<PathBuf, Site> {
    BTreeMap::new()
}

#[cfg(not(target_os = "linux"))]
pub fn upgrade_if_asked(_: &Engine, _: Option<&Path>, _: &mut BTreeMap<PathBuf, Site>) {}

#[cfg(target_os = "linux")]
pub use linux::{take, upgrade_if_asked};

/// One process handed over: a line of `run/.handover`, its fields apart by tabs.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
struct Line {
    /// Seconds since it was told to stop; None: the version running.
    stopping: Option<u64>,
    /// The site's settings: the file's name in sites/, and which file it was.
    conf: String,
    conf_version: String,
    /// The folder's name in run/, and the version in it.
    site: String,
    version: String,
    pid: u32,
    /// Seconds since it was started.
    up: u64,
    /// Its errors and its output, as this process's descriptors.
    pipes: [i32; 2],
    /// The site's listening socket, with the version running.
    listener: Option<i32>,
}

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
impl Line {
    fn text(&self) -> String {
        let stopping = self.stopping.map_or("-".to_string(), |s| s.to_string());
        let listener = self.listener.map_or("-".to_string(), |s| s.to_string());
        format!("{stopping}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{listener}\n", self.conf, self.conf_version, self.site, self.version, self.pid, self.up, self.pipes[0], self.pipes[1])
    }

    fn parse(line: &str) -> Option<Line> {
        let f: Vec<&str> = line.split('\t').collect();
        let [stopping, conf, conf_version, site, version, pid, up, err, out, listener] = f[..] else { return None };
        // names of one file or folder: nothing here leads out of sites/ or run/
        let one = |s: &str| !s.is_empty() && s != "." && s != ".." && !s.contains(['/', '\\', '\0']);
        if ![conf, site, version].into_iter().all(one) {
            return None;
        }
        Some(Line {
            stopping: if stopping == "-" { None } else { Some(stopping.parse().ok()?) },
            conf: conf.into(),
            conf_version: conf_version.into(),
            site: site.into(),
            version: version.into(),
            pid: pid.parse().ok()?,
            up: up.parse().ok()?,
            pipes: [err.parse().ok()?, out.parse().ok()?],
            listener: if listener == "-" { None } else { Some(listener.parse().ok()?) },
        })
    }
}

#[cfg(target_os = "linux")]
mod linux {
    use super::*;
    use crate::serve::{pipe_to_log, say, site_conf, state_file, version_of, write_whole, Proc, Run, State};
    use std::os::fd::AsRawFd;
    use std::process::Command;

    fn file(eng: &Engine) -> PathBuf {
        eng.state.join("run").join(".handover")
    }

    fn ago(seconds: u64) -> Instant {
        Instant::now().checked_sub(Duration::from_secs(seconds)).unwrap_or_else(Instant::now)
    }

    fn line(conf: &Path, s: &Site, r: &Run, stopping: Option<u64>) -> Option<Line> {
        let [err, out] = &r.pipes[..] else { return None };
        let l = Line {
            stopping,
            conf: conf.file_name()?.to_str()?.into(),
            conf_version: version_of(conf)?,
            site: s.conf.name.clone(),
            version: r.version.clone(),
            pid: r.child.id(),
            up: r.started.elapsed().as_secs(),
            pipes: [err.as_raw_fd(), out.as_raw_fd()],
            listener: s.listener.as_ref().filter(|_| stopping.is_none()).map(|(_, l)| l.as_raw_fd()),
        };
        // what would not be read back the same (a tab in a name) is not handed over
        (Line::parse(l.text().trim_end_matches('\n')).as_ref() == Some(&l)).then_some(l)
    }

    /// Asked for: writes the sites down and becomes the program now at `me`. Returns when not
    /// asked, or when it cannot (said in the log and to who asked): the engine goes on as it was.
    pub fn upgrade_if_asked(eng: &Engine, me: Option<&Path>, sites: &mut BTreeMap<PathBuf, Site>) {
        if !asked_file(eng).exists() {
            return;
        }
        // a site being started again, its visitors waiting in its socket: the next round
        if sites.values().any(|s| s.current.is_none() && s.listener.is_some()) {
            return;
        }
        let why = become_new(eng, me, sites);
        eprintln!("phs: serve upgrade: {why}");
        let _ = fs::remove_file(file(eng));
        // the answer first, then the question taken away
        let _ = fs::write(refused_file(eng), why);
        let _ = fs::remove_file(asked_file(eng));
    }

    fn become_new(eng: &Engine, me: Option<&Path>, sites: &BTreeMap<PathBuf, Site>) -> String {
        use std::os::unix::process::CommandExt;
        let Some(me) = me else { return "ไม่รู้ว่า phs อยู่ที่ไหน / phs does not know where it is".into() };
        match Command::new(me).arg("--version").output() {
            Ok(o) if o.status.success() && o.stdout.starts_with(b"phs ") => {}
            Ok(o) => return format!("{} ใช้ไม่ได้ ({}) / does not run here", me.display(), o.status),
            Err(e) => return format!("{}: {e}", me.display()),
        }
        let mut text = format!("{CAN} {}\n", std::process::id());
        for (conf, s) in sites {
            for (r, stopping) in s.current.iter().map(|r| (r, None)).chain(s.stopping.iter().map(|(r, t)| (r, Some(t.elapsed().as_secs())))) {
                match line(conf, s, r, stopping) {
                    Some(l) => text.push_str(&l.text()),
                    None => return format!("{}: ส่งต่อไม่ได้ / cannot be handed over", s.conf.name),
                }
            }
        }
        if let Err(e) = write_whole(&file(eng), &text) {
            return format!("{}: {e}", file(eng).display());
        }
        let runs = || sites.values().flat_map(|s| s.current.iter().chain(s.stopping.iter().map(|(r, _)| r)));
        let leave = |stay: bool| {
            runs().flat_map(|r| &r.pipes).try_for_each(|p| phs_keep::leave_open(p, stay))?;
            sites.values().flat_map(|s| &s.listener).try_for_each(|(_, l)| phs_keep::leave_open(l, stay))
        };
        let e = match leave(true) {
            Ok(()) => {
                eprintln!("phs: serve upgrade: {} รับช่วงต่อ / takes over", me.display());
                // no log is left with half a line
                let _logs: Vec<_> = sites.values().map(|s| s.log.lock().unwrap_or_else(|e| e.into_inner())).collect();
                Command::new(me).args(std::env::args_os().skip(1)).exec()
            }
            Err(e) => e,
        };
        // still here: no site started from now on is given the others' pipes
        let _ = leave(false);
        format!("{}: {e}", me.display())
    }

    type Taken = (Run, Vec<fs::File>, Option<std::net::TcpListener>);

    /// The process, its pipes (a copy of each to read into the log) and its site's socket.
    fn taken(eng: &Engine, l: &Line) -> std::io::Result<Taken> {
        let listener = l.listener.map(phs_keep::take_listener).transpose()?;
        let (mut pipes, mut read) = (Vec::new(), Vec::new());
        for fd in l.pipes {
            let f = phs_keep::take_pipe(fd)?;
            read.push(f.try_clone()?);
            pipes.push(f.into());
        }
        let child = Proc::Kept(phs_keep::Kept::new(l.pid)?);
        let dir = eng.state.join("run").join(&l.site).join(&l.version);
        Ok((Run::handed(l.version.clone(), dir, child, ago(l.up), pipes), read, listener))
    }

    /// The sites the engine handed to this one, by their settings' file; empty after any other start.
    pub fn take(eng: &Engine) -> BTreeMap<PathBuf, Site> {
        let mut sites: BTreeMap<PathBuf, Site> = BTreeMap::new();
        let text = fs::read_to_string(file(eng)).unwrap_or_default();
        let _ = fs::remove_file(file(eng));
        let mut lines = text.lines();
        if lines.next() != Some(format!("{CAN} {}", std::process::id()).as_str()) {
            return sites;
        }
        // every pipe is taken before anything else is opened
        let runs: Vec<_> = lines.filter_map(Line::parse).map(|l| (taken(eng, &l), l)).collect();
        for (got, l) in runs {
            let (mut run, read, listener) = match got {
                Ok(r) => r,
                Err(e) => {
                    // told to stop with the rest of what is left in run/
                    eprintln!("phs: {} {}: รับช่วงต่อไม่ได้ / not taken over: {e}", l.site, l.version);
                    continue;
                }
            };
            let conf_file = eng.config.join("sites").join(&l.conf);
            if !sites.contains_key(&conf_file) {
                match site_conf(&conf_file, &eng.state) {
                    Ok(c) if c.name == l.site => {
                        let mut s = Site::new(eng, c);
                        let f = state_file(&eng.state, &l.site);
                        s.state = fs::read_to_string(&f).ok().and_then(|t| State::parse(&t, &f.display().to_string()).ok()).unwrap_or_default();
                        sites.insert(conf_file.clone(), s);
                    }
                    other => {
                        // its settings are gone, broken or now another site's: it finishes and ends
                        eprintln!("phs: {}: {}", l.site, other.err().unwrap_or_else(|| "ชื่อเว็บเปลี่ยน / its name changed".into()));
                        run.tell_to_stop();
                        std::thread::spawn(move || {
                            let _read = read;
                            let _ = run.child.wait();
                        });
                        continue;
                    }
                }
            }
            let Some(s) = sites.get_mut(&conf_file) else { continue };
            for r in read {
                pipe_to_log(r, s.log.clone(), format!("{} {}", l.site, l.version), None);
            }
            match l.stopping {
                Some(t) => s.stopping.push((run, ago(t))),
                None => {
                    s.current = Some(run);
                    let same = version_of(&conf_file).as_deref() == Some(l.conf_version.as_str());
                    // the address it was made for is the settings' own words: not known once they changed
                    s.listener = listener.filter(|_| same).map(|k| (s.conf.listen.clone(), k));
                    if same {
                        say(&s.log, &format!("{} {}: phs {} รับช่วงต่อ เว็บไม่หยุด / taken over, not stopped", l.site, l.version, env!("CARGO_PKG_VERSION")));
                    } else {
                        say(&s.log, &format!("{}: ตั้งค่าเปลี่ยน เริ่มใหม่ / settings changed, starting again", l.site));
                        s.stop();
                    }
                }
            }
        }
        sites
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_is_read_back_the_same_and_leads_nowhere_else() {
        let l = Line { stopping: None, conf: "ร้าน ไผ่.toml".into(), conf_version: "1-2-3".into(), site: "ร้าน ไผ่".into(), version: "17-0-5".into(), pid: 77, up: 9, pipes: [5, 6], listener: Some(8) };
        assert_eq!(Line::parse(l.text().trim_end()), Some(l.clone()));
        let old = Line { stopping: Some(3), listener: None, ..l.clone() };
        assert_eq!(Line::parse(old.text().trim_end()), Some(old));
        for bad in ["", "-\ta\tb", "-\t../x.toml\t1\ts\tv\t7\t1\t5\t6\t-", "-\tx.toml\t1\ts\t..\t7\t1\t5\t6\t-", "-\tx.toml\t1\ts\tv\tseven\t1\t5\t6\t-", "-\tx.toml\t1\ts\tv\t7\t1\t5\t6", "-\tx.toml\t1\ts\tv\t7\t1\t5\t6\tx"] {
            assert_eq!(Line::parse(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn only_an_engine_that_can_is_asked() {
        assert_eq!(able("handover-1 12 0.3.2\n"), Some((12, "0.3.2")));
        for t in ["", "- 12 0.3.2", "handover-1", "handover-1 x 0.3.2"] {
            assert_eq!(able(t), None, "{t:?}");
        }
    }

    /// No engine there, or one too old: said at once, and nothing is left that a later one acts on.
    #[test]
    fn nothing_running_is_said_at_once() {
        let d = std::env::temp_dir().join(format!("phs-handover-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(d.join("run")).unwrap();
        let eng = Engine { config: d.join("etc"), state: d.clone(), log: d.join("log"), log_max: 1 << 20 };
        let t = Instant::now();
        assert!(ask(&eng, Duration::from_secs(30)).unwrap_err().contains("not running"));
        say_ready(&eng);
        assert!(ask(&eng, Duration::from_secs(30)).unwrap_err().contains("not running"));
        // phs 0.3.1 and before leave the file empty
        fs::write(d.join("run/.engine"), "").unwrap();
        let lock = crate::serve::engine_lock(&eng).unwrap().unwrap();
        assert!(ask(&eng, Duration::from_secs(30)).unwrap_err().contains("cannot hand over"));
        assert!(t.elapsed() < Duration::from_secs(10) && !asked_file(&eng).exists());
        drop(lock);
        let _ = fs::remove_dir_all(&d);
    }
}
