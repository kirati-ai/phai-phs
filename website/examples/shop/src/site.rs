//! สิ่งที่ทุกหน้าของร้านเห็น: ชื่อร้านและสินค้า (ยังเขียนไว้ในโค้ด หน้า "ต่อฐานข้อมูล" ย้ายไปไว้ใน Phai SQL)
use phs::prelude::*;

pub fn site_name() -> &'static str {
    "ร้านของฉัน"
}

pub struct Product {
    pub id: i64,
    pub name: String,
    pub price: f64,
}

pub fn products() -> Vec<Product> {
    vec![
        Product { id: 1, name: "ตะกร้าไผ่".into(), price: 250.0 },
        Product { id: 2, name: "พัดไผ่".into(), price: 89.5 },
        Product { id: 3, name: "โคมไฟไผ่".into(), price: 1290.0 },
    ]
}

pub fn product(id: i64) -> Option<Product> {
    products().into_iter().find(|p| p.id == id)
}
