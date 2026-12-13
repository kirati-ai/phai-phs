//! How long a conversion takes, and when it will be done (the owner, 2026-12-13: "น่าจะมีเวลาที่จะ
//! convert เสร็จด้วยน่าจะดี"): while it runs, how far it is and about how long is left; at the
//! end, how long it took and the clock time it finished. Thai first, as everything a person reads.
//!
//! What if: the total is only an estimate (MySQL's TABLE_ROWS for InnoDB is): more read than the
//! total says "เกือบเสร็จ" with no time left made up; nothing read yet, or too soon to tell (under
//! 3 seconds): no estimate; millions of rows: a line at most every 5 seconds, never one per row;
//! a clock turned back: no negative time.

use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// `4.0 วินาที`, `3 นาที 12 วินาที`, `2 ชั่วโมง 5 นาที`.
pub fn span(d: Duration) -> String {
    let s = d.as_secs_f64();
    if s < 60.0 {
        return format!("{s:.1} วินาที");
    }
    let s = s.round() as u64;
    if s < 3600 {
        format!("{} นาที {} วินาที", s / 60, s % 60)
    } else {
        format!("{} ชั่วโมง {} นาที", s / 3600, s % 3600 / 60)
    }
}

/// Seconds since 1970 now (0 for a clock before it).
pub fn now_unix() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

/// `20:15` at `unix` in a zone `zone` seconds east of UTC.
pub fn clock(unix: i64, zone: i32) -> String {
    let s = (unix + zone as i64).rem_euclid(86_400);
    format!("{:02}:{:02}", s / 3600, s % 3600 / 60)
}

/// `13/12/2569 20:15` (the Thai year) at `unix` in `zone`.
pub fn date_time(unix: i64, zone: i32) -> String {
    let t = unix + zone as i64;
    let (y, m, d) = civil(t.div_euclid(86_400));
    format!("{d}/{m}/{} {}", y + 543, clock(unix, zone))
}

/// Days since 1970-01-01 as (year, month, day) (Howard Hinnant's civil_from_days).
fn civil(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (era * 400 + yoe + i64::from(m <= 2), m, d)
}

/// The end of a conversion: `เสร็จ 20:15 ใช้เวลา 3 นาที 12 วินาที / done at 20:15 in 192.0 s`.
pub fn done(started: Instant, zone: i32) -> String {
    let d = started.elapsed();
    format!("เสร็จ {} ใช้เวลา {} / done at {} in {:.1} s", clock(now_unix(), zone), span(d), clock(now_unix(), zone), d.as_secs_f64())
}

/// How far a long piece of work is: `step` as it goes, a line now and then to show.
pub struct Progress {
    started: Instant,
    total: u64,
    done: u64,
    zone: i32,
    every: Duration,
    last: Option<Instant>,
}

impl Progress {
    /// `total`: how many there are to do (an estimate may be low or high).
    pub fn new(total: u64, zone: i32) -> Progress {
        Progress { started: Instant::now(), total, done: 0, zone, every: Duration::from_secs(5), last: None }
    }

    /// `n` more done; a line to show when one is due.
    pub fn step(&mut self, n: u64) -> Option<String> {
        self.done += n;
        let now = Instant::now();
        let due = match self.last {
            Some(l) => now.duration_since(l) >= self.every,
            None => now.duration_since(self.started) >= self.every,
        };
        if !due {
            return None;
        }
        self.last = Some(now);
        Some(self.line(now.duration_since(self.started)))
    }

    /// The line for `elapsed` after the start.
    pub fn line(&self, elapsed: Duration) -> String {
        let (done, total) = (self.done, self.total);
        if total == 0 || done >= total {
            return format!("ไปแล้ว {done} แถว เกือบเสร็จ ({}) / {done} rows, nearly done", span(elapsed));
        }
        let pct = done as f64 * 100.0 / total as f64;
        if done == 0 || elapsed < Duration::from_secs(3) {
            return format!("ไปแล้ว {done} จากราว {total} แถว ({pct:.0}%) / {done} of about {total} rows");
        }
        let rate = done as f64 / elapsed.as_secs_f64();
        let left = Duration::from_secs_f64((total - done) as f64 / rate);
        let at = now_unix() + left.as_secs() as i64;
        format!(
            "ไปแล้ว {done} จากราว {total} แถว ({pct:.0}%) อีกราว {} เสร็จราว {} / {done} of about {total} rows, about {} s left, done near {}",
            span(left),
            clock(at, self.zone),
            left.as_secs(),
            clock(at, self.zone)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_as_people_read_them() {
        assert_eq!(span(Duration::from_millis(4040)), "4.0 วินาที");
        assert_eq!(span(Duration::from_secs(192)), "3 นาที 12 วินาที");
        assert_eq!(span(Duration::from_secs(7500)), "2 ชั่วโมง 5 นาที");
        // 2026-12-13 13:15 UTC = 20:15 in Thailand
        let t = 1_797_167_700;
        assert_eq!(clock(t, 7 * 3600), "20:15");
        assert_eq!(clock(t, 0), "13:15");
        assert_eq!(date_time(t, 7 * 3600), "13/12/2569 20:15");
        // across midnight, west of UTC
        assert_eq!(date_time(1_797_120_000, -5 * 3600), "12/12/2569 19:00");
        assert_eq!(civil(0), (1970, 1, 1));
        assert_eq!(civil(-1), (1969, 12, 31));
    }

    #[test]
    fn an_estimate_of_what_is_left() {
        let mut p = Progress::new(1000, 7 * 3600);
        p.done = 250;
        // 250 rows in 10 s: 750 more take 30 s
        let l = p.line(Duration::from_secs(10));
        assert!(l.contains("(25%)") && l.contains("อีกราว 30.0 วินาที") && l.contains("about 30 s left"), "{l}");
        // too soon: no guess
        assert!(!p.line(Duration::from_secs(1)).contains("อีกราว"));
        // more than the estimate: nearly done, no time made up
        p.done = 1200;
        assert!(p.line(Duration::from_secs(10)).contains("เกือบเสร็จ"));
        // a step at most every 5 s: a million steps give no line at once
        let mut q = Progress::new(10, 0);
        assert!((0..1_000_000).all(|_| q.step(1).is_none()));
    }
}
