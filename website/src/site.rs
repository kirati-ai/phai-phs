//! phai-phs.monrak.net: สิ่งที่ทุกหน้าเห็น (ชื่อเว็บ รุ่น ตระกูลไผ่ และความเปลี่ยนแปลงจาก CHANGELOG.md)

use phs::prelude::*;

// the manual: its menu, the databases to choose from, the page before and after (src/manual.rs)
#[path = "manual.rs"] // phs-audit: ok ไฟล์ของเว็บนี้เองใน src/ ที่ phs audit ตรวจด้วย
mod manual;
pub use manual::*;

/// หนึ่งรอบที่วัด (docs/bench.md): หน้าเดียวกัน เครื่องเดียวกัน คำสั่งเดียวกัน ทีละรุ่นของเราเอง
pub struct Round {
    pub th: &'static str,
    pub en: &'static str,
    /// หน้าต่อวินาที (ค่ากลางของ 3 รอบ ปัดเป็นร้อย) และครึ่งหนึ่งตอบภายใน (ms)
    pub per_sec: u32,
    pub p50: &'static str,
}

impl Round {
    pub fn name(&self, lang: &str) -> &'static str {
        if lang == "en" { self.en } else { self.th }
    }
}

/// หน้า /products 100 แถว (bench/phs-mem) และหน้าที่อ่านฐานข้อมูลไผ่ทุกคำขอ (website/examples/shop-db),
/// Linux 4 core (Intel Xeon Skylake, 8 GB), 2026-12-13, `phs bench URL --conns 8 --seconds 4 --keep`
pub const SPEED_ROWS: [Round; 5] = [
    Round { th: "ก่อนเร่ง", en: "Before", per_sec: 1_500, p50: "5.1" },
    Round { th: "allocator ของไผ่", en: "Phai's allocator", per_sec: 11_600, p50: "0.61" },
    Round { th: "ตัดการคัดลอก", en: "Fewer copies", per_sec: 16_900, p50: "0.42" },
    Round { th: "ตัวเลขและ escape", en: "Numbers, escaping", per_sec: 19_200, p50: "0.36" },
    // the speed gate, 2026-12-13: +16.2 % on round three (7 rounds side by side), 19,200 x 1.162
    Round { th: "หัวคำตอบและเงิน", en: "Head and money", per_sec: 22_300, p50: "0.31" },
];
pub const SPEED_DB: [Round; 3] = [
    Round { th: "ก่อนเร่ง", en: "Before", per_sec: 5_700, p50: "1.3" },
    Round { th: "allocator ของไผ่", en: "Phai's allocator", per_sec: 32_300, p50: "0.23" },
    Round { th: "ตัดการคัดลอก", en: "Fewer copies", per_sec: 37_400, p50: "0.19" },
];

/// ความยาวแท่งของรอบหนึ่ง เทียบกับรอบที่เร็วที่สุดของชุดเดียวกัน (0 ถึง 100)
pub fn bar(r: &Round, all: &[Round]) -> u32 {
    let most = all.iter().map(|r| r.per_sec).max().unwrap_or(1).max(1);
    (r.per_sec as u64 * 100 / most as u64).max(1) as u32
}

/// `16,800`
/// The page someone clicked "วัดอย่างไร" on: PHS's signature links here with that page's time
/// (`/speed?ms=11.2&lang=th`, crates/phs/src/sign.rs), and the browser names the site in the Referer
/// (a PHS site sends only its origin to another site: strict-origin-when-cross-origin).
pub struct Came {
    /// The page's time as the signature wrote it, read again as a number: 0.44, 11.2, 148.
    pub ms: String,
    /// The site the page was on (`phai-os.monrak.net`), or empty when the browser did not say.
    pub site: String,
    /// It came over https: only then can this page (https) ask it from the visitor's machine.
    pub https: bool,
}

impl Came {
    /// Where the visitor's browser asks to measure: that site's home page, or this site's own when
    /// the site is not known or is this one.
    pub fn target(&self, req: &Request) -> String {
        let own = req.header("host").map(|h| h.split(':').next().unwrap_or(h).to_ascii_lowercase()).unwrap_or_default();
        if self.site.is_empty() || self.site == own {
            "/".to_string()
        } else if self.https {
            format!("https://{}/", self.site)
        } else {
            String::new()
        }
    }
}

/// This page's Content-Security-Policy when it measures another site: PHS's own (crates/phs
/// server.rs, page_fields) with `connect-src` opened to https sites, so the visitor's browser may
/// ask that site (no cookies, nothing read but the time). Scripts stay only this site's and the nonce's.
pub fn speed_csp(nonce: &str) -> String {
    format!(
        "default-src 'self'; script-src 'self' 'nonce-{nonce}'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; \
         font-src 'self' data:; connect-src 'self' https:; object-src 'none'; base-uri 'self'; form-action 'self' https:; frame-ancestors 'self'"
    )
}

/// What if: no `ms`, or a word, a sign, NaN, inf, a huge or negative number in it (not shown: the
/// page is as before); no Referer, another scheme, a user in it, odd letters, an IPv6 address, too
/// long (shown without the site). Only digits come back as the time and only a host name as the
/// site, and both go through the page's escaping all the same.
pub fn came_from(req: &Request) -> Option<Came> {
    let v: f64 = req.query("ms")?.trim().parse().ok()?;
    if !v.is_finite() || !(0.0..=600_000.0).contains(&v) {
        return None;
    }
    let ms = if v < 10.0 {
        format!("{v:.2}")
    } else if v < 100.0 {
        format!("{v:.1}")
    } else {
        format!("{}", v.round() as u64)
    };
    let referer = req.header("referer").unwrap_or("");
    let site = site_of(referer).unwrap_or_default();
    Some(Came { ms, https: referer.starts_with("https://"), site })
}

/// The host of an `http(s)://` address, in lower case: letters, digits, dots and dashes only.
pub fn site_of(url: &str) -> Option<String> {
    let rest = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://"))?;
    let auth = rest.split(['/', '?', '#']).next()?;
    if auth.contains('@') {
        return None;
    }
    let host = match auth.rsplit_once(':') {
        Some((h, p)) if !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()) => h,
        Some(_) => return None,
        None => auth,
    };
    let host = host.to_ascii_lowercase();
    let ok = !host.is_empty()
        && host.len() <= 253
        && !host.starts_with(['.', '-'])
        && host.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-');
    ok.then_some(host)
}

pub fn grouped(n: u32) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

pub fn site_name() -> &'static str {
    "ภาษาไผ่ · PHS"
}

/// รุ่นและสถานะ จากหัวรุ่นแรกของ CHANGELOG.md ("0.1.0", "รุ่นทดสอบ")
pub fn version() -> (&'static str, &'static str) {
    CHANGELOG
        .lines()
        .find_map(|l| l.strip_prefix("## "))
        .and_then(|h| h.split_once('|'))
        .map(|(v, s)| (v.trim(), s.trim()))
        .unwrap_or(("0.1.0", "รุ่นทดสอบ"))
}

/// บันทึกความเปลี่ยนแปลงของโครงการ: ไฟล์เดียวที่ทุกรุ่นและทุกการแก้บั๊กเขียนลง
const CHANGELOG: &str = include_str!("../../CHANGELOG.md"); // phs-audit: ok ข้อความของบันทึกความเปลี่ยนแปลงที่แสดงในหน้า

/// หนึ่งเรื่องในวันหนึ่ง: ชนิด (ใหม่, แก้บั๊ก, ความปลอดภัย, ออกรุ่น) และข้อความ
pub struct Change {
    pub kind: &'static str,
    pub text: &'static str,
}

/// หนึ่งวัน
pub struct Day {
    pub date: &'static str,
    pub changes: Vec<Change>,
}

/// หนึ่งรุ่น และวันของมัน วันล่าสุดก่อน
pub struct Release {
    pub version: &'static str,
    pub status: &'static str,
    pub days: Vec<Day>,
}

/// CHANGELOG.md อ่านตามรูปแบบที่หัวไฟล์บอก: `## รุ่น | สถานะ`, `### วันที่`, `- ชนิด: ข้อความ`
/// บรรทัดอื่นไม่นับ (คำอธิบายที่หัวไฟล์)
pub fn releases() -> Vec<Release> {
    let mut out: Vec<Release> = Vec::new();
    for line in CHANGELOG.lines() {
        if let Some(h) = line.strip_prefix("## ") {
            let (v, s) = h.split_once('|').unwrap_or((h, ""));
            out.push(Release { version: v.trim(), status: s.trim(), days: Vec::new() });
        } else if let Some(d) = line.strip_prefix("### ") {
            if let Some(r) = out.last_mut() {
                r.days.push(Day { date: d.trim(), changes: Vec::new() });
            }
        } else if let Some(item) = line.strip_prefix("- ") {
            let Some(day) = out.last_mut().and_then(|r| r.days.last_mut()) else { continue };
            let (kind, text) = item.split_once(": ").unwrap_or(("ใหม่", item));
            day.changes.push(Change { kind: kind.trim(), text: text.trim() });
        }
    }
    out
}

/// ชื่อของชนิดใน class ของ css
pub fn kind_class(kind: &str) -> &'static str {
    match kind {
        "แก้บั๊ก" => "fix",
        "ความปลอดภัย" => "sec",
        "ออกรุ่น" => "rel",
        _ => "new",
    }
}

/// วันที่ของบันทึก (2026-12-13) เขียนแบบไทยด้วย `thai_date` ของ phs: 13 ธันวาคม 2569
/// วันที่ที่อ่านไม่ได้ แสดงตามที่เขียน
pub fn day_name(d: &str) -> String {
    let p: Vec<&str> = d.split('-').collect();
    match (p.first().and_then(|y| y.parse::<i64>().ok()), p.get(1).and_then(|m| m.parse::<u32>().ok()), p.get(2).and_then(|x| x.parse::<u32>().ok())) {
        (Some(y), Some(m), Some(day)) if p.len() == 3 && (1..=12).contains(&m) && (1..=31).contains(&day) => thai_date(y, m, day),
        _ => d.to_string(),
    }
}

/// วันที่ในภาษาของหน้า: ไทย `13 ธันวาคม 2569`, อังกฤษ `13 December 2026`
pub fn day_name_in(d: &str, lang: &str) -> String {
    const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
    if lang != "en" {
        return day_name(d);
    }
    let p: Vec<&str> = d.split('-').collect();
    match (p.first().and_then(|y| y.parse::<i64>().ok()), p.get(1).and_then(|m| m.parse::<usize>().ok()), p.get(2).and_then(|x| x.parse::<u32>().ok())) {
        (Some(y), Some(m), Some(day)) if p.len() == 3 && (1..=12).contains(&m) && (1..=31).contains(&day) => format!("{day} {} {y}", MONTHS[m - 1]),
        _ => d.to_string(),
    }
}

/// ชนิดของความเปลี่ยนแปลงในภาษาของหน้า
pub fn kind_in(kind: &'static str, lang: &str) -> &'static str {
    if lang != "en" {
        return kind;
    }
    match kind {
        "แก้บั๊ก" => "Fix",
        "ความปลอดภัย" => "Security",
        "ออกรุ่น" => "Release",
        "ใหม่" => "New",
        k => k,
    }
}

/// สถานะของรุ่นในภาษาของหน้า (`รุ่นทดสอบ` → `test version`)
pub fn status_in(status: &'static str, lang: &str) -> &'static str {
    match (lang, status) {
        ("en", "รุ่นทดสอบ") => "test version",
        ("en", "รุ่นจริง") => "release",
        _ => status,
    }
}

/// โปรแกรมหนึ่งของตระกูลไผ่: ที่อยู่, ชื่อไทย · อังกฤษ, ทำอะไร, รูป
pub struct Kin {
    pub href: &'static str,
    pub name: &'static str,
    pub about: &'static str,
    pub logo: &'static str,
}

pub const FAMILY: &[Kin] = &[
    Kin { href: "https://phai-os.monrak.net/", name: "ระบบปฏิบัติการไผ่ · Phai OS", about: "ระบบปฏิบัติการของตระกูลไผ่ ทั้งเซิร์ฟเวอร์และเดสก์ท็อป", logo: "/family/phai-os.svg" },
    Kin { href: "https://phai-sql.monrak.net/", name: "ฐานข้อมูลไผ่ · Phai SQL", about: "ฐานข้อมูลที่เว็บภาษาไผ่ใช้ในตัว เข้ารหัสได้ทั้งไฟล์", logo: "/family/phai-sql.png" },
    Kin { href: "https://phai-studio.monrak.net/", name: "สตูดิโอไผ่ · Phai Studio", about: "ออกแบบหน้าจอและเขียนโปรแกรมด้วย Rust สร้างเว็บภาษาไผ่ได้", logo: "/family/phai-studio.svg" },
    Kin { href: "https://phai-dbstudio.monrak.net/", name: "สตูดิโอฐานข้อมูลไผ่ · Phai DB Studio", about: "ดูและออกแบบฐานข้อมูล หน้าจอภาษาไทย", logo: "/family/phai-dbstudio.png" },
    Kin { href: "https://phai-erp.monrak.net/", name: "บัญชีไผ่ · Phai ERP", about: "ERP ภาษาไทย จัดซื้อ ขาย คลัง บัญชี และภาษีไทย", logo: "/family/phai-erp.svg" },
    Kin { href: "https://phai-desk.monrak.net/", name: "รีโมทไผ่ · Phai Desk", about: "รีโมทและดูแลเครื่องในสำนักงาน", logo: "/family/phai-desk.svg" },
    Kin { href: "https://phai-suite.monrak.net/", name: "ชุดรวมไผ่ · Phai Suite", about: "เซิร์ฟเวอร์สำนักงานสำเร็จรูป ลงครั้งเดียว", logo: "/family/phai-suite.svg" },
];

/// ชื่อโปรแกรมของตระกูลไผ่ในภาษาของหน้า: ไทยก่อนแล้วอังกฤษ (`บัญชีไผ่ · Phai ERP`) หน้าอังกฤษแสดงแค่อังกฤษ
pub fn kin_name_in(k: &Kin, lang: &str) -> &'static str {
    match (lang, k.name.split_once(" · ")) {
        ("en", Some((_, en))) => en,
        _ => k.name,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speed_bars() {
        assert_eq!(grouped(16_900), "16,900");
        assert_eq!(grouped(999), "999");
        assert_eq!(grouped(1_000_000), "1,000,000");
        for all in [&SPEED_ROWS[..], &SPEED_DB[..]] {
            assert_eq!(bar(all.last().unwrap(), all), 100);
            assert!(all.iter().all(|r| (1..=100).contains(&bar(r, all))));
        }
        let none = [Round { th: "", en: "", per_sec: 0, p50: "" }];
        assert_eq!(bar(&none[0], &none), 1);
    }

    #[test]
    fn what_the_button_measures() {
        let req = Request::get("/speed?ms=1");
        let c = |site: &str, https: bool| Came { ms: "1".into(), site: site.into(), https };
        assert_eq!(c("phai-os.monrak.net", true).target(&req), "https://phai-os.monrak.net/");
        assert_eq!(c("phai-os.monrak.net", false).target(&req), "", "an https page cannot ask an http site");
        assert_eq!(c("", true).target(&req), "/");
        assert_eq!(c("localhost", false).target(&req), "/", "this site itself");
        let csp = speed_csp("abc");
        assert!(csp.contains("connect-src 'self' https:;") && csp.contains("script-src 'self' 'nonce-abc';"), "{csp}");
    }

    #[test]
    fn the_site_a_visitor_came_from() {
        assert_eq!(site_of("https://phai-os.monrak.net/").as_deref(), Some("phai-os.monrak.net"));
        assert_eq!(site_of("http://Shop.Example:8080/a?b#c").as_deref(), Some("shop.example"));
        assert_eq!(site_of("https://127.0.0.1:8041/phai/").as_deref(), Some("127.0.0.1"));
        for bad in ["", "ftp://x.y/", "javascript:alert(1)", "https://", "https://a@b.c/", "https://[::1]/", "https://x.y:z/",
            "https://<b>/", "https://x\u{e44}.y/", "https://-x.y/", "//x.y/", "data:text/html,x"] {
            assert_eq!(site_of(bad), None, "{bad}");
        }
        assert_eq!(site_of(&format!("https://{}/", "a".repeat(254))), None);
    }

    #[test]
    fn the_changelog_reads_whole() {
        let r = releases();
        assert!(!r.is_empty(), "no release in CHANGELOG.md");
        assert_eq!(version(), (r[0].version, r[0].status));
        for rel in &r {
            assert!(!rel.days.is_empty(), "{} has no day", rel.version);
            for d in &rel.days {
                assert!(d.date.len() == 10 && day_name(d.date) != d.date, "a date not YYYY-MM-DD: {}", d.date);
                assert!(!d.changes.is_empty(), "{} has no change", d.date);
                for c in &d.changes {
                    assert!(["ใหม่", "แก้บั๊ก", "ความปลอดภัย", "ออกรุ่น"].contains(&c.kind), "unknown kind {:?} on {}", c.kind, d.date);
                }
            }
            // newest first
            assert!(rel.days.windows(2).all(|w| w[0].date > w[1].date), "{}: days not newest first", rel.version);
        }
    }

    #[test]
    fn dates_and_words_in_english() {
        assert_eq!(day_name_in("2026-12-13", "en"), "13 December 2026");
        assert_eq!(day_name_in("2026-12-13", "th"), "13 ธันวาคม 2569");
        assert_eq!(day_name_in("2026-13-01", "en"), "2026-13-01");
        assert_eq!((kind_in("แก้บั๊ก", "en"), kind_in("แก้บั๊ก", "th")), ("Fix", "แก้บั๊ก"));
        assert_eq!(status_in("รุ่นทดสอบ", "en"), "test version");
    }

    #[test]
    fn thai_dates() {
        assert_eq!(day_name("2026-12-13"), "13 ธันวาคม 2569");
        assert_eq!(day_name("2026-01-02"), "2 มกราคม 2569");
        assert_eq!(day_name("nonsense"), "nonsense");
        assert_eq!(day_name("2026-13-01"), "2026-13-01");
        assert_eq!(day_name("2026-12-13-1"), "2026-12-13-1");
    }
}
