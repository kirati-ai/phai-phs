//! phai-phs.monrak.net: สิ่งที่ทุกหน้าเห็น (ชื่อเว็บ รุ่น ตระกูลไผ่ และความเปลี่ยนแปลงจาก CHANGELOG.md)

use phs::prelude::*;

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

/// โปรแกรมหนึ่งของตระกูลไผ่: ที่อยู่, ชื่อไทย · อังกฤษ, ทำอะไร, รูป
pub struct Kin {
    pub href: &'static str,
    pub name: &'static str,
    pub about: &'static str,
    pub logo: &'static str,
}

pub const FAMILY: &[Kin] = &[
    Kin { href: "https://phai-sql.monrak.net/", name: "ฐานข้อมูลไผ่ · Phai SQL", about: "ฐานข้อมูลที่เว็บภาษาไผ่ใช้ในตัว เข้ารหัสได้ทั้งไฟล์", logo: "/family/phai-sql.png" },
    Kin { href: "https://phai-studio.monrak.net/", name: "สตูดิโอไผ่ · Phai Studio", about: "ออกแบบหน้าจอและเขียนโปรแกรมด้วย Rust สร้างเว็บภาษาไผ่ได้", logo: "/family/phai-studio.svg" },
    Kin { href: "https://phai-dbstudio.monrak.net/", name: "สตูดิโอฐานข้อมูลไผ่ · Phai DB Studio", about: "ดูและออกแบบฐานข้อมูล หน้าจอภาษาไทย", logo: "/family/phai-dbstudio.png" },
    Kin { href: "https://phai-erp.monrak.net/", name: "บัญชีไผ่ · Phai ERP", about: "ERP ภาษาไทย จัดซื้อ ขาย คลัง บัญชี และภาษีไทย", logo: "/family/phai-erp.svg" },
    Kin { href: "https://phai-desk.monrak.net/", name: "รีโมทไผ่ · Phai Desk", about: "รีโมทและดูแลเครื่องในสำนักงาน", logo: "/family/phai-desk.svg" },
    Kin { href: "https://phai-suite.monrak.net/", name: "ชุดรวมไผ่ · Phai Suite", about: "เซิร์ฟเวอร์สำนักงานสำเร็จรูป ลงครั้งเดียว", logo: "/family/phai-suite.svg" },
];

/// ฐานข้อมูลที่ต่อได้: ชื่อ และหน้าในคู่มือ
pub const DBS: &[(&str, &str)] = &[
    ("ฐานข้อมูลไผ่ในตัวเว็บ", "/manual/database.html"),
    ("ฐานข้อมูลไผ่แบบเซิร์ฟเวอร์", "/manual/db-phai-sql-server.html"),
    ("MySQL · MariaDB", "/manual/db-mysql.html"),
    ("PostgreSQL", "/manual/db-postgresql.html"),
    ("SQL Server", "/manual/db-sql-server.html"),
    ("Firebird", "/manual/db-firebird.html"),
    ("ผ่าน SSH", "/manual/db-ssh.html"),
];

#[cfg(test)]
mod tests {
    use super::*;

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
    fn thai_dates() {
        assert_eq!(day_name("2026-12-13"), "13 ธันวาคม 2569");
        assert_eq!(day_name("2026-01-02"), "2 มกราคม 2569");
        assert_eq!(day_name("nonsense"), "nonsense");
        assert_eq!(day_name("2026-13-01"), "2026-13-01");
        assert_eq!(day_name("2026-12-13-1"), "2026-12-13-1");
    }
}
