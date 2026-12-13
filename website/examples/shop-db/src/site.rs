//! สิ่งที่ทุกหน้าของร้านเห็น: ฐานข้อมูลไผ่ (Phai SQL) และชนิดของร้าน
use std::path::PathBuf;
use std::sync::Mutex;

use phai_sql::{Database, Value};
use phs::prelude::*;

pub fn site_name() -> &'static str {
    "ร้านของฉัน"
}

/// การเชื่อมต่อฐานข้อมูล: phs เปิดให้หนึ่งตัวต่อ thread ด้วย open_db()
pub struct Db(pub Database);

/// ที่เก็บข้อมูลของเว็บ: บนเซิร์ฟเวอร์ phs serve บอกผ่าน PHS_DATA ตอนเขียนใช้ data/
fn data_dir() -> PathBuf {
    std::env::var("PHS_DATA").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from("data"))
}

/// phs เรียกตอนเริ่มแต่ละ thread: ไฟล์ยังไม่มีก็สร้างและใส่สินค้าตั้งต้น
pub fn open_db() -> Result<Db> {
    // phs-audit: ok ให้ thread เดียวสร้างไฟล์ตอนเริ่ม ไม่ได้เก็บข้อมูลของคำขอใด
    static MAKING: Mutex<()> = Mutex::new(());
    let path = data_dir().join("shop.phdb");
    let _one_at_a_time = MAKING.lock().unwrap_or_else(|e| e.into_inner());
    if !path.exists() {
        std::fs::create_dir_all(data_dir())?;
        let db = Database::create(&path)?;
        db.execute(
            "CREATE TABLE product (id INTEGER PRIMARY KEY, name TEXT NOT NULL, price REAL NOT NULL);
             CREATE TABLE orders (id INTEGER PRIMARY KEY, product INTEGER NOT NULL, qty INTEGER NOT NULL);
             INSERT INTO product (name, price) VALUES ('ตะกร้าไผ่', 250), ('พัดไผ่', 89.5), ('โคมไฟไผ่', 1290);",
            &[],
        )?;
    }
    Ok(Db(Database::open_writable(&path)?))
}

pub struct Product {
    pub id: i64,
    pub name: String,
    pub price: f64,
}

/// แถวหนึ่งของ SELECT id, name, price เป็น Product
fn product_of(r: &[Value]) -> Product {
    let int = |v: &Value| if let Value::Integer(n) = v { *n } else { 0 };
    let text = |v: &Value| if let Value::Text(s) = v { s.clone() } else { String::new() };
    let real = |v: &Value| match v {
        Value::Real(x) => *x,
        Value::Integer(n) => *n as f64,
        _ => 0.0,
    };
    Product { id: int(&r[0]), name: text(&r[1]), price: real(&r[2]) }
}

impl Db {
    pub fn products(&self) -> Result<Vec<Product>> {
        let q = self.0.query("SELECT id, name, price FROM product ORDER BY id", &[])?;
        Ok(q.rows.iter().map(|r| product_of(r)).collect())
    }

    pub fn product(&self, id: i64) -> Result<Option<Product>> {
        let q = self.0.query("SELECT id, name, price FROM product WHERE id = ?", &[id.into()])?;
        Ok(q.rows.first().map(|r| product_of(r)))
    }

    pub fn order(&self, product: i64, qty: i64) -> Result<i64> {
        self.0.execute("INSERT INTO orders (product, qty) VALUES (?, ?)", &[product.into(), qty.into()])?;
        Ok(self.0.last_insert_rowid())
    }
}
