//! คู่มือภาษาไผ่ (ที่ /manual ของเว็บ): เมนูข้าง และหน้าก่อนหน้า/ถัดไป ที่ทุกหน้าเห็น (หน้าตาตามคู่มือ Phai Studio)

use phs::prelude::*;

pub fn manual_name() -> &'static str {
    "คู่มือภาษาไผ่"
}

/// หน้าหนึ่งในเมนู: ที่อยู่, ชื่อ, และรูปเส้น (ค่า `d` ของ svg 24x24)
pub struct Item {
    pub href: &'static str,
    pub title: &'static str,
    pub icon: &'static str,
    /// เลขบท แสดงแทนรูป (บทเรียน Rust) ว่างคือใช้รูป
    pub num: &'static str,
}

/// กลุ่มในเมนู
pub struct Group {
    pub name: &'static str,
    pub items: &'static [Item],
}

const DB_ICON: &str = "M5 6c0-1.7 3.1-3 7-3s7 1.3 7 3-3.1 3-7 3-7-1.3-7-3zM5 6v12c0 1.7 3.1 3 7 3s7-1.3 7-3V6M5 12c0 1.7 3.1 3 7 3s7-1.3 7-3";

/// ฐานข้อมูลหนึ่งในแถบเลือกบนหน้าฐานข้อมูล (parts/dbpick.phs) และการ์ดในหน้า /db
pub struct DbChoice {
    pub href: &'static str,
    pub name: &'static str,
    /// บรรทัดเดียว: เหมาะกับอะไร
    pub fit: &'static str,
    /// ที่อยู่แบบที่ใส่ใน PHS_DATABASE
    pub url: &'static str,
}

pub const DBS: &[DbChoice] = &[
    DbChoice { href: "/manual/database", name: "ฐานข้อมูลไผ่ในตัวเว็บ · Phai SQL", fit: "เว็บเดียวบนเครื่องเดียว ไม่ต้องตั้งเซิร์ฟเวอร์ เร็วที่สุด", url: "phai-sql:data/shop.phdb" },
    DbChoice { href: "/manual/db-phai-sql-server", name: "ฐานข้อมูลไผ่เซิร์ฟเวอร์ · Phai SQL Server", fit: "หลายเว็บหรือหลายโปรแกรมใช้ข้อมูลชุดเดียวกัน", url: "mysql://shop:รหัส@127.0.0.1:3307/shop" },
    DbChoice { href: "/manual/db-mysql", name: "MySQL · MariaDB", fit: "ฐานที่มีอยู่แล้วบนโฮสต์ทั่วไป, Percona, TiDB", url: "mysql://shop:รหัส@127.0.0.1:3306/shop" },
    DbChoice { href: "/manual/db-postgresql", name: "PostgreSQL", fit: "ฐานขององค์กร, CockroachDB, YugabyteDB, TimescaleDB", url: "postgres://shop:รหัส@127.0.0.1:5432/shop" },
    DbChoice { href: "/manual/db-sql-server", name: "SQL Server", fit: "ระบบเดิมบน Windows ของสำนักงาน", url: "sqlserver://shop:รหัส@127.0.0.1:1433/shop?trust_cert=1" },
    DbChoice { href: "/manual/db-firebird", name: "Firebird", fit: "โปรแกรมบัญชีและระบบเก่าที่ใช้ Firebird", url: "firebird://shop:รหัส@127.0.0.1:3050/shop" },
    DbChoice { href: "/manual/db-ssh", name: "ผ่าน SSH · via SSH", fit: "ฐานที่เปิดแค่ในเครื่องของมัน ไปถึงได้ทาง SSH เท่านั้น", url: "mysql://shop:รหัส@127.0.0.1:3306/shop?ssh=web@db.example:22&ssh_key_file=..." },
];

pub const HOME: Item = Item { href: "/manual", title: "หน้าแรกของคู่มือ", icon: "M3 11.5 12 4l9 7.5M5.5 9.5V20h13V9.5M10 20v-5h4v5", num: "" };

pub const MENU: &[Group] = &[
    Group {
        name: "เริ่มต้น",
        items: &[
            Item { href: "/manual/start", title: "ภาษาไผ่คืออะไร", icon: "M12 3l8 4.5v9L12 21l-8-4.5v-9zM4 7.5l8 4.5 8-4.5M12 12v9", num: "" },
            Item { href: "/manual/install", title: "ติดตั้ง", icon: "M12 4v11M7.5 10.5 12 15l4.5-4.5M4 19h16", num: "" },
            Item { href: "/manual/studio", title: "เขียนจากไหน: สตูดิโอไผ่", icon: "M4 5h16v14H4zM4 9h16M8 13h4v3H8zM15 13h2", num: "" },
            Item { href: "/manual/windows", title: "Windows กับ XAMPP, DesktopServer", icon: "M3 5.5 10.5 4.5v7H3zM12 4.3 21 3v8.5h-9zM3 12.5h7.5v7L3 18.5zM12 12.5h9V21l-9-1.3z", num: "" },
            Item { href: "/manual/tutorial", title: "ร้านแรก ทีละขั้น", icon: "M8 8l-4 4 4 4M16 8l4 4-4 4M13.5 5l-3 14", num: "" },
        ],
    },
    Group {
        name: "ฐานข้อมูล",
        items: &[
            Item { href: "/manual/db", title: "เลือกฐานข้อมูล", icon: DB_ICON, num: "" },
            Item { href: "/manual/database", title: "ฐานข้อมูลไผ่ในตัวเว็บ", icon: DB_ICON, num: "" },
            Item { href: "/manual/db-phai-sql-server", title: "ฐานข้อมูลไผ่แบบเซิร์ฟเวอร์", icon: DB_ICON, num: "" },
            Item { href: "/manual/db-mysql", title: "MySQL และ MariaDB", icon: DB_ICON, num: "" },
            Item { href: "/manual/db-postgresql", title: "PostgreSQL", icon: DB_ICON, num: "" },
            Item { href: "/manual/db-sql-server", title: "SQL Server", icon: DB_ICON, num: "" },
            Item { href: "/manual/db-firebird", title: "Firebird", icon: DB_ICON, num: "" },
            Item { href: "/manual/db-ssh", title: "ต่อผ่าน SSH", icon: DB_ICON, num: "" },
        ],
    },
    // เรียน Rust: written by apps/phs/tests/from_studio.rs from Phai Studio's lessons; do not edit here
    Group {
        name: "เรียน Rust",
        items: &[
            Item { href: "/manual/rust-01", title: "เริ่มต้นกับ Rust", icon: "", num: "1" },
            Item { href: "/manual/rust-02", title: "ตัวแปร ชนิดข้อมูล ฟังก์ชัน", icon: "", num: "2" },
            Item { href: "/manual/rust-03", title: "เงื่อนไขและการวนซ้ำ", icon: "", num: "3" },
            Item { href: "/manual/rust-04", title: "Ownership และการยืม", icon: "", num: "4" },
            Item { href: "/manual/rust-05", title: "struct, enum และ match", icon: "", num: "5" },
            Item { href: "/manual/rust-06", title: "จัดการข้อผิดพลาด", icon: "", num: "6" },
            Item { href: "/manual/rust-07", title: "Vec, String, HashMap", icon: "", num: "7" },
            Item { href: "/manual/rust-08", title: "trait และ generic", icon: "", num: "8" },
            Item { href: "/manual/rust-09", title: "โมดูล crate และเทสต์", icon: "", num: "9" },
            Item { href: "/manual/rust-10", title: "อ่าน error ของคอมไพเลอร์", icon: "", num: "10" },
            Item { href: "/manual/rust-11", title: "เธรด และก้าวต่อไป", icon: "", num: "11" },
        ],
    },
    // end of เรียน Rust
];

/// ชื่อของคู่มือในภาษาของหน้า
pub fn manual_name_in(lang: &str) -> &'static str {
    if lang == "en" {
        "PHS manual"
    } else {
        manual_name()
    }
}

/// ชื่อหน้าในเมนูในภาษาของหน้า (บทเรียน Rust มาจาก Phai Studio เป็นภาษาไทย ชื่ออังกฤษอยู่ที่นี่)
pub fn title_in(it: &Item, lang: &str) -> &'static str {
    if lang != "en" {
        return it.title;
    }
    match it.href {
        "/manual" => "Manual home",
        "/manual/start" => "What PHS is",
        "/manual/install" => "Install",
        "/manual/studio" => "Where to write: Phai Studio",
        "/manual/windows" => "Windows with XAMPP, DesktopServer",
        "/manual/tutorial" => "A first shop, step by step",
        "/manual/db" => "Choose a database",
        "/manual/database" => "Phai SQL in the site",
        "/manual/db-phai-sql-server" => "Phai SQL Server",
        "/manual/db-mysql" => "MySQL and MariaDB",
        "/manual/db-ssh" => "Through SSH",
        "/manual/rust-01" => "Starting with Rust",
        "/manual/rust-02" => "Variables, types, functions",
        "/manual/rust-03" => "Conditions and loops",
        "/manual/rust-04" => "Ownership and borrowing",
        "/manual/rust-05" => "struct, enum and match",
        "/manual/rust-06" => "Handling errors",
        "/manual/rust-07" => "Vec, String, HashMap",
        "/manual/rust-08" => "trait and generic",
        "/manual/rust-09" => "Modules, crates and tests",
        "/manual/rust-10" => "Reading the compiler's errors",
        "/manual/rust-11" => "Threads, and what next",
        _ => it.title,
    }
}

/// ชื่อกลุ่มในเมนูในภาษาของหน้า
pub fn group_in(name: &'static str, lang: &str) -> &'static str {
    match (lang, name) {
        ("en", "เริ่มต้น") => "Start",
        ("en", "ฐานข้อมูล") => "Databases",
        ("en", "เรียน Rust") => "Learn Rust",
        _ => name,
    }
}

/// ชื่อฐานข้อมูลในแถบเลือกในภาษาของหน้า
pub fn db_name_in(d: &DbChoice, lang: &str) -> &'static str {
    match (lang, d.href) {
        ("en", "/manual/database") => "Phai SQL in the site",
        ("en", "/manual/db-phai-sql-server") => "Phai SQL Server",
        ("en", "/manual/db-ssh") => "Through SSH",
        _ => d.name,
    }
}

/// เหมาะกับอะไร ในภาษาของหน้า
pub fn db_fit_in(d: &DbChoice, lang: &str) -> &'static str {
    if lang != "en" {
        return d.fit;
    }
    match d.href {
        "/manual/database" => "One site on one machine, no server to set up, the fastest",
        "/manual/db-phai-sql-server" => "Several sites or programs sharing the same data",
        "/manual/db-mysql" => "The database most hosts already have, Percona, TiDB",
        "/manual/db-postgresql" => "An organisation's database, CockroachDB, YugabyteDB, TimescaleDB",
        "/manual/db-sql-server" => "An office's older system on Windows",
        "/manual/db-firebird" => "Accounting programs and older systems on Firebird",
        "/manual/db-ssh" => "A database open only on its own machine, reached through SSH",
        _ => d.fit,
    }
}

/// ที่อยู่ตัวอย่างในภาษาของหน้า (`รหัส` เป็น `password`)
pub fn db_url_in(d: &DbChoice, lang: &str) -> String {
    if lang == "en" {
        d.url.replace("รหัส", "password")
    } else {
        d.url.to_string()
    }
}

/// ทุกหน้าเรียงตามเมนู
fn all() -> impl Iterator<Item = &'static Item> {
    std::iter::once(&HOME).chain(MENU.iter().flat_map(|g| g.items.iter()))
}

/// หน้าก่อนหน้าของหน้านี้ตามเมนู
pub fn prev_of(path: &str) -> Option<&'static Item> {
    let list: Vec<_> = all().collect();
    let i = list.iter().position(|it| it.href == path)?;
    i.checked_sub(1).map(|j| list[j])
}

/// หน้าถัดไปของหน้านี้ตามเมนู
pub fn next_of(path: &str) -> Option<&'static Item> {
    let list: Vec<_> = all().collect();
    let i = list.iter().position(|it| it.href == path)?;
    list.get(i + 1).copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every page of the menu and every database has its English, so the English site shows no
    /// Thai name by mistake (names the same in both, as PostgreSQL, are allowed).
    #[test]
    fn every_name_in_english() {
        let same = ["PostgreSQL", "SQL Server", "Firebird", "MySQL · MariaDB"];
        for it in all() {
            let en = title_in(it, "en");
            assert!(!en.chars().any(|c| ('\u{0e00}'..='\u{0e7f}').contains(&c)), "{} has no English title", it.href);
        }
        for g in MENU {
            assert_ne!(group_in(g.name, "en"), g.name, "group {}", g.name);
        }
        for d in DBS {
            let n = db_name_in(d, "en");
            assert!(same.contains(&n) || !n.chars().any(|c| ('\u{0e00}'..='\u{0e7f}').contains(&c)), "{}", d.href);
            assert!(!db_fit_in(d, "en").chars().any(|c| ('\u{0e00}'..='\u{0e7f}').contains(&c)), "{}", d.href);
            assert!(!db_url_in(d, "en").contains("รหัส"));
        }
        assert_eq!(title_in(&HOME, "th"), "หน้าแรกของคู่มือ");
    }
}
