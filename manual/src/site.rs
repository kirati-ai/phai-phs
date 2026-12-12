//! คู่มือภาษาไผ่: เมนูข้าง และหน้าก่อนหน้า/ถัดไป ที่ทุกหน้าเห็น (หน้าตาตามคู่มือ Phai Studio)

use phs::prelude::*;

pub fn site_name() -> &'static str {
    "คู่มือภาษาไผ่"
}

/// หน้าหนึ่งในเมนู: ที่อยู่, ชื่อ, และรูปเส้น (ค่า `d` ของ svg 24x24)
pub struct Item {
    pub href: &'static str,
    pub title: &'static str,
    pub icon: &'static str,
}

/// กลุ่มในเมนู
pub struct Group {
    pub name: &'static str,
    pub items: &'static [Item],
}

pub const HOME: Item = Item { href: "/", title: "หน้าแรก", icon: "M3 11.5 12 4l9 7.5M5.5 9.5V20h13V9.5M10 20v-5h4v5" };

pub const MENU: &[Group] = &[
    Group {
        name: "เริ่มต้น",
        items: &[
            Item { href: "/start", title: "ภาษาไผ่คืออะไร", icon: "M12 3l8 4.5v9L12 21l-8-4.5v-9zM4 7.5l8 4.5 8-4.5M12 12v9" },
            Item { href: "/install", title: "ติดตั้ง", icon: "M12 4v11M7.5 10.5 12 15l4.5-4.5M4 19h16" },
            Item { href: "/tutorial", title: "ร้านแรก ทีละขั้น", icon: "M8 8l-4 4 4 4M16 8l4 4-4 4M13.5 5l-3 14" },
        ],
    },
    Group {
        name: "ข้อมูล",
        items: &[Item { href: "/database", title: "ต่อฐานข้อมูล (Phai SQL)", icon: "M5 6c0-1.7 3.1-3 7-3s7 1.3 7 3-3.1 3-7 3-7-1.3-7-3zM5 6v12c0 1.7 3.1 3 7 3s7-1.3 7-3V6M5 12c0 1.7 3.1 3 7 3s7-1.3 7-3" }],
    },
    Group {
        name: "มาจากภาษาอื่น",
        items: &[Item { href: "/from-php", title: "มาจาก PHP", icon: "M4 12h13M13 7l5 5-5 5" }],
    },
];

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
