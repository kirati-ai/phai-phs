//! `phs gate BEFORE AFTER`: the speed gate (docs/bench.md). Two builds of the same site, run side
//! by side on this machine and measured in turns; AFTER may not be more than `--slower` percent
//! (5 by default) slower than BEFORE, nor fail a single request.
//!
//! Why side by side: the same build measured on two days differs by 8 % on a shared server
//! (2026-12-13), more than the gate allows; two builds measured in turns in the same minutes see
//! the same machine. Each round measures both, the order turned every round (A B, B A, A B...),
//! so a machine that slows or speeds up during the run weighs on both alike; the median of the
//! rounds is what is compared, so one disturbed round does not decide.
//!
//! What it also says, without failing on it: whether the two give the same bytes (the nonce of
//! each answer and tokens put aside), since a change meant for speed should change no page, and
//! whether the machine was steady (the rounds of one build spread wider than the gate itself).

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use crate::{measure, Measured};

/// What the gate is asked.
pub struct Ask {
    pub before: PathBuf,
    pub after: PathBuf,
    /// the site's folder (public/ and its data), given to both as `--root`
    pub root: PathBuf,
    pub paths: Vec<String>,
    pub rounds: usize,
    pub seconds: u64,
    pub conns: usize,
    /// the most AFTER may be slower, in percent
    pub slower: f64,
}

/// One path's numbers: requests a second of each round, BEFORE and AFTER.
#[derive(Debug, Clone, Default)]
pub struct Rounds {
    pub before: Vec<f64>,
    pub after: Vec<f64>,
    pub before_p99: Vec<f64>,
    pub after_p99: Vec<f64>,
    pub errors_after: u64,
    pub errors_before: u64,
}

/// What the gate decides for one path.
#[derive(Debug, Clone, PartialEq)]
pub struct Verdict {
    pub before: f64,
    pub after: f64,
    /// AFTER against BEFORE, percent (+ faster, - slower)
    pub change: f64,
    pub passed: bool,
    /// the widest spread of one build's rounds, percent of its median
    pub spread: f64,
    pub why: Option<String>,
}

pub fn median(v: &[f64]) -> f64 {
    let mut s: Vec<f64> = v.iter().copied().filter(|x| x.is_finite()).collect();
    if s.is_empty() {
        return 0.0;
    }
    s.sort_by(|a, b| a.total_cmp(b));
    let n = s.len();
    if n % 2 == 1 { s[n / 2] } else { (s[n / 2 - 1] + s[n / 2]) / 2.0 }
}

fn spread(v: &[f64]) -> f64 {
    let m = median(v);
    if m <= 0.0 || v.len() < 2 {
        return 0.0;
    }
    let (lo, hi) = v.iter().fold((f64::MAX, f64::MIN), |(lo, hi), x| (lo.min(*x), hi.max(*x)));
    (hi - lo) / m * 100.0
}

/// The decision for one path, from its rounds alone (tested without any server).
pub fn decide(r: &Rounds, slower: f64) -> Verdict {
    let (before, after) = (median(&r.before), median(&r.after));
    let change = if before > 0.0 { (after / before - 1.0) * 100.0 } else { 0.0 };
    let spread = spread(&r.before).max(spread(&r.after));
    let why = if r.errors_after > 0 {
        Some(format!("AFTER ตอบผิด {} ครั้ง / AFTER failed {} requests", r.errors_after, r.errors_after))
    } else if r.before.is_empty() || r.after.is_empty() || before <= 0.0 || after <= 0.0 {
        Some("วัดไม่ได้ / nothing measured".to_string())
    } else if change < -slower {
        Some(format!("ช้าลง {:.1}% เกิน {slower}% ที่ยอมได้ / {:.1}% slower, more than the {slower}% allowed", -change, -change))
    } else {
        None
    };
    Verdict { before, after, change, passed: why.is_none(), spread, why }
}

/// A build of the site running on its own port; stopped when dropped, however the gate ends.
struct Running {
    child: Child,
    listen: String,
}

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn free_port() -> Result<String, String> {
    let l = std::net::TcpListener::bind("127.0.0.1:0").map_err(|e| format!("phs gate: {e}"))?;
    Ok(l.local_addr().map_err(|e| format!("phs gate: {e}"))?.to_string())
}

fn start(exe: &Path, root: &Path) -> Result<Running, String> {
    if !exe.is_file() {
        return Err(format!("phs gate: ไม่มีไฟล์ / no such file {}", exe.display()));
    }
    let listen = free_port()?;
    let child = Command::new(exe)
        .arg("--listen")
        .arg(&listen)
        .arg("--root")
        .arg(root)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("phs gate: {}: {e}", exe.display()))?;
    let mut r = Running { child, listen };
    let t = Instant::now();
    loop {
        if std::net::TcpStream::connect(&r.listen).is_ok() {
            return Ok(r);
        }
        if let Ok(Some(st)) = r.child.try_wait() {
            return Err(format!("phs gate: {} จบเอง / ended ({st})", exe.display()));
        }
        if t.elapsed() > Duration::from_secs(30) {
            return Err(format!("phs gate: {} ไม่ตอบใน 30 วินาที / did not answer in 30 s", exe.display()));
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// The body of one answer, with what differs on every request put aside: a nonce, and long hex
/// tokens (a CSRF field's value).
fn page(listen: &str, path: &str) -> Result<Vec<u8>, String> {
    use std::io::{Read, Write};
    let mut s = std::net::TcpStream::connect(listen).map_err(|e| e.to_string())?;
    s.set_read_timeout(Some(Duration::from_secs(10))).map_err(|e| e.to_string())?;
    s.write_all(format!("GET {path} HTTP/1.1\r\nHost: {listen}\r\nConnection: close\r\n\r\n").as_bytes()).map_err(|e| e.to_string())?;
    let mut all = Vec::new();
    let _ = s.read_to_end(&mut all);
    let body = all.windows(4).position(|w| w == b"\r\n\r\n").map(|i| all[i + 4..].to_vec()).unwrap_or_default();
    Ok(mask(&body))
}

/// Runs of 32 or more hex digits become `#`: nonces and tokens, new on every answer. A `\r` before
/// `\n` is dropped: a page whose .phs was saved with Windows line ends shows the same.
pub fn mask(b: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'\r' && b.get(i + 1) == Some(&b'\n') {
            i += 1;
            continue;
        }
        let run = b[i..].iter().take_while(|c| c.is_ascii_hexdigit()).count();
        if run >= 32 {
            out.push(b'#');
            i += run;
        } else if run > 0 {
            out.extend_from_slice(&b[i..i + run]);
            i += run;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    out
}

pub fn run(ask: &Ask) -> Result<bool, String> {
    let rounds = ask.rounds.max(1);
    let seconds = ask.seconds.max(1);
    let before = start(&ask.before, &ask.root)?;
    let after = start(&ask.after, &ask.root)?;
    println!(
        "phs gate: BEFORE {} · AFTER {} · {} รอบ / rounds × {} วินาที / s · {} การเชื่อมต่อ / connections · ช้าลงได้ไม่เกิน / at most {}% slower",
        ask.before.display(),
        ask.after.display(),
        rounds,
        seconds,
        ask.conns,
        ask.slower
    );
    let mut passed = true;
    for path in &ask.paths {
        let url = |r: &Running| format!("http://{}{path}", r.listen);
        let same = page(&before.listen, path)? == page(&after.listen, path)?;
        // a short warm-up of each: the first requests open connections and fill the caches
        for r in [&before, &after] {
            measure(&url(r), ask.conns, 1, true)?;
        }
        let mut got = Rounds::default();
        for i in 0..rounds {
            let order: [(&Running, bool); 2] = if i % 2 == 0 { [(&before, false), (&after, true)] } else { [(&after, true), (&before, false)] };
            for (r, is_after) in order {
                let m: Measured = measure(&url(r), ask.conns, seconds, true)?;
                if is_after {
                    got.after.push(m.per_sec);
                    got.after_p99.push(m.p99);
                    got.errors_after += m.errors;
                } else {
                    got.before.push(m.per_sec);
                    got.before_p99.push(m.p99);
                    got.errors_before += m.errors;
                }
            }
        }
        let v = decide(&got, ask.slower);
        let list = |v: &[f64]| v.iter().map(|x| format!("{x:.0}")).collect::<Vec<_>>().join(" · ");
        println!("{path}");
        println!("  BEFORE {:>9.0}/s  p99 {:.2} ms   ({})", v.before, median(&got.before_p99), list(&got.before));
        println!("  AFTER  {:>9.0}/s  p99 {:.2} ms   ({})", v.after, median(&got.after_p99), list(&got.after));
        println!("  {:+.1}%  {}", v.change, if v.passed { "ผ่าน / passed".to_string() } else { format!("ไม่ผ่าน / failed: {}", v.why.clone().unwrap_or_default()) });
        if !same {
            println!("  หมายเหตุ: หน้าที่ได้ไม่เหมือนกัน (นอกจาก nonce และ token) ตั้งใจหรือไม่ / note: the pages differ (nonce and tokens aside): meant?");
        }
        if got.errors_before > 0 {
            println!("  หมายเหตุ: BEFORE ตอบผิด {} ครั้ง / note: BEFORE failed {} requests", got.errors_before, got.errors_before);
        }
        if v.spread > ask.slower {
            println!("  หมายเหตุ: เครื่องไม่นิ่ง รอบต่างกันถึง {:.0}% เพิ่ม --rounds หรือวัดตอนเครื่องว่าง / note: the machine was unsteady (rounds {:.0}% apart): more --rounds, or a quieter time", v.spread, v.spread);
        }
        passed &= v.passed;
    }
    Ok(passed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(before: &[f64], after: &[f64]) -> Rounds {
        Rounds { before: before.to_vec(), after: after.to_vec(), ..Rounds::default() }
    }

    #[test]
    fn the_gate_decides_by_medians() {
        // the same: passes
        assert!(decide(&r(&[100.0, 101.0, 99.0], &[100.0, 99.0, 101.0]), 5.0).passed);
        // faster: passes
        let v = decide(&r(&[100.0; 3], &[124.0; 3]), 5.0);
        assert!(v.passed && (v.change - 24.0).abs() < 1e-9);
        // 4.9 % slower passes, 5.1 % does not
        assert!(decide(&r(&[1000.0; 3], &[951.0; 3]), 5.0).passed);
        let v = decide(&r(&[1000.0; 3], &[949.0; 3]), 5.0);
        assert!(!v.passed && v.why.unwrap().contains("5.1% slower"));
        // one disturbed round does not decide: the median does
        assert!(decide(&r(&[100.0, 100.0, 100.0], &[100.0, 40.0, 100.0]), 5.0).passed);
        assert!(!decide(&r(&[100.0, 100.0, 100.0], &[90.0, 140.0, 90.0]), 5.0).passed);
        // a single failed request fails it, however fast
        let mut e = r(&[100.0; 3], &[200.0; 3]);
        e.errors_after = 1;
        assert!(!decide(&e, 5.0).passed);
        // nothing measured is never a pass
        assert!(!decide(&r(&[], &[]), 5.0).passed);
        assert!(!decide(&r(&[100.0], &[0.0]), 5.0).passed);
        assert!(!decide(&r(&[f64::NAN], &[f64::NAN]), 5.0).passed);
        // the spread is said
        assert!((decide(&r(&[90.0, 100.0, 110.0], &[100.0; 3]), 5.0).spread - 20.0).abs() < 1e-9);
    }

    #[test]
    fn medians_and_masks() {
        assert_eq!(median(&[3.0, 1.0, 2.0]), 2.0);
        assert_eq!(median(&[4.0, 1.0, 2.0, 3.0]), 2.5);
        assert_eq!(median(&[]), 0.0);
        let a = mask(b"<script nonce=\"be3d5c5a25453fb9f7a00b8f29fbb533\">x = 100;</script><input value=\"ffaebe386b2b44bc602c0f22cba5ef79c7890a6d7d63a5fd2c9fbe8dd51235b0\">cafe 12ab");
        assert_eq!(a, b"<script nonce=\"#\">x = 100;</script><input value=\"#\">cafe 12ab".to_vec());
        assert_eq!(mask(b"<p>\r\nx\r</p>\n"), b"<p>\nx\r</p>\n".to_vec());
    }
}
