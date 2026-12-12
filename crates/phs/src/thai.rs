//! What every page sees for Thai: money, dates in the Buddhist era, Thai digits (docs/phs.md 4).

use std::borrow::Borrow;
use std::fmt::Display;

/// A number of any kind, as money: `baht(1234.5)` is `1,234.50 บาท`.
pub trait Money {
    /// The amount in satang, rounded half away from zero.
    fn satang(&self) -> i128;
}

macro_rules! money_int {
    ($($t:ty)*) => {$(
        impl Money for $t {
            fn satang(&self) -> i128 {
                *self as i128 * 100
            }
        }
    )*};
}
money_int!(i8 i16 i32 i64 i128 isize u8 u16 u32 u64 usize);

impl Money for f64 {
    fn satang(&self) -> i128 {
        if self.is_finite() {
            (self * 100.0).round() as i128
        } else {
            0
        }
    }
}
impl Money for f32 {
    fn satang(&self) -> i128 {
        (*self as f64).satang()
    }
}
impl<T: Money + ?Sized> Money for &T {
    fn satang(&self) -> i128 {
        (**self).satang()
    }
}

/// `1,234.50 บาท`; `-5.00 บาท`.
pub fn baht(n: impl Money) -> String {
    format!("{} บาท", money(n))
}

/// `1,234.50`, without the word.
pub fn money(n: impl Money) -> String {
    let s = n.satang();
    let neg = s < 0;
    let s = s.unsigned_abs();
    let whole = group(s / 100);
    format!("{}{}.{:02}", if neg { "-" } else { "" }, whole, s % 100)
}

fn group(n: u128) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// Arabic digits written as Thai: `๑๒๓`.
pub fn thai_digits(v: impl Display) -> String {
    v.to_string().chars().map(|c| if c.is_ascii_digit() { char::from_u32('๐' as u32 + (c as u32 - '0' as u32)).unwrap() } else { c }).collect()
}

/// Thai digits read back as Arabic (forms people fill in with Thai digits).
pub fn arabic_digits(s: &str) -> String {
    s.chars().map(|c| if ('๐'..='๙').contains(&c) { char::from_u32('0' as u32 + (c as u32 - '๐' as u32)).unwrap() } else { c }).collect()
}

const MONTHS: [&str; 12] = ["มกราคม", "กุมภาพันธ์", "มีนาคม", "เมษายน", "พฤษภาคม", "มิถุนายน", "กรกฎาคม", "สิงหาคม", "กันยายน", "ตุลาคม", "พฤศจิกายน", "ธันวาคม"];
const MONTHS_SHORT: [&str; 12] = ["ม.ค.", "ก.พ.", "มี.ค.", "เม.ย.", "พ.ค.", "มิ.ย.", "ก.ค.", "ส.ค.", "ก.ย.", "ต.ค.", "พ.ย.", "ธ.ค."];

/// A day as Thai write it: `thai_date(2026, 12, 12)` is `12 ธันวาคม 2569`. A month out of 1-12
/// is written as it is, never a panic.
pub fn thai_date(year: impl Borrow<i64>, month: impl Borrow<u32>, day: impl Borrow<u32>) -> String {
    let (year, month, day) = (*year.borrow(), *month.borrow(), *day.borrow());
    match MONTHS.get((month as usize).wrapping_sub(1)) {
        Some(m) => format!("{day} {m} {}", year + 543),
        None => format!("{day}/{month}/{}", year + 543),
    }
}

/// `12 ธ.ค. 69`.
pub fn thai_date_short(year: impl Borrow<i64>, month: impl Borrow<u32>, day: impl Borrow<u32>) -> String {
    let (year, month, day) = (*year.borrow(), *month.borrow(), *day.borrow());
    match MONTHS_SHORT.get((month as usize).wrapping_sub(1)) {
        Some(m) => format!("{day} {m} {:02}", (year + 543).rem_euclid(100)),
        None => format!("{day}/{month}/{}", year + 543),
    }
}

/// A moment (seconds since 1970, UTC) as a Thai date in Thailand's time (UTC+7).
pub fn thai_date_of(unix: impl Borrow<i64>) -> String {
    let unix = *unix.borrow();
    let days = (unix + 7 * 3600).div_euclid(86_400);
    let (y, m, d) = phai_http::date::civil_from_days(days);
    thai_date(y, m, d)
}

/// Words the page shows, through the site's translations when there are any (today: as written).
pub fn t(s: &str) -> &str {
    s
}

/// `t!("...")`, the one macro a page may use.
#[macro_export]
macro_rules! t {
    ($s:expr) => {
        $crate::t($s)
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn money_and_dates() {
        assert_eq!(baht(1234.5), "1,234.50 บาท");
        assert_eq!(baht(1_000_000u32), "1,000,000.00 บาท");
        assert_eq!(baht(-5), "-5.00 บาท");
        assert_eq!(baht(0.005), "0.01 บาท");
        assert_eq!(baht(f64::NAN), "0.00 บาท");
        assert_eq!(money(&999i64), "999.00");
        assert_eq!(thai_digits(2569), "๒๕๖๙");
        assert_eq!(arabic_digits("๑,๒๓๔"), "1,234");
        assert_eq!(thai_date(2026, 12, 12), "12 ธันวาคม 2569");
        assert_eq!(thai_date_short(2026, 1, 2), "2 ม.ค. 69");
        assert_eq!(thai_date(2026, 13, 1), "1/13/2569");
        assert_eq!(thai_date_of(1_765_558_800 - 3600 * 7 + 3600 * 7), thai_date_of(1_765_558_800));
        assert_eq!(thai_date_of(0), "1 มกราคม 2513");
        // a page's fields are references: these take them as they are
        let (y, m, d, u) = (2026i64, 12u32, 12u32, 0i64);
        assert_eq!(thai_date(&y, &m, &d), thai_date(y, m, d));
        assert_eq!(thai_date_of(&u), thai_date_of(u));
        assert_eq!(t!("ไผ่"), "ไผ่");
    }
}
