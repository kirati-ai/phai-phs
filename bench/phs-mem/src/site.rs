//! ร้านไผ่'s 100 products, made once at start and kept in memory (the same rows as its seed).

use std::sync::OnceLock;

use phs::prelude::*;

pub struct Product {
    pub id: i64,
    pub name: String,
    pub price: f64,
    pub stock: i64,
}

impl Product {
    pub fn url(&self) -> String {
        format!("/product/{}", self.id)
    }

    pub fn in_stock(&self) -> bool {
        self.stock > 0
    }
}

const NAMES: [&str; 10] = ["ตะกร้าไผ่", "กระติ๊บข้าวเหนียว", "หมวกงอบ", "พัดไผ่", "เก้าอี้ไผ่", "โคมไฟไผ่", "แจกันไผ่", "ตะเกียบไผ่", "ชั้นวางไผ่", "แคนไม้ไผ่"];

pub fn products() -> &'static [Product] {
    static ALL: OnceLock<Vec<Product>> = OnceLock::new();
    ALL.get_or_init(|| {
        (1..=100i64)
            .map(|i| Product { id: i, name: format!("{} รุ่น {}", NAMES[(i as usize - 1) % NAMES.len()], i), price: 49.0 + (i * 37 % 900) as f64 + 0.5 * (i % 2) as f64, stock: i * 7 % 40 })
            .collect()
    })
}

pub fn shop_name() -> &'static str {
    t("ร้านไผ่")
}
