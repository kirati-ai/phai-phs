//! What every page of ร้านไผ่ sees: the database (phai-sql) and the shop's types.

use std::path::PathBuf;
use std::sync::Mutex;

use phai_sql::{Database, Value};
use phs::prelude::*;

/// One connection to the shop's database, for each of the server's threads.
pub struct Db(pub Database);

/// Where the data lives: `PHS_DATA` or `data/` in the site's folder.
fn data_dir() -> PathBuf {
    std::env::var("PHS_DATA").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from("data"))
}

/// Opens the shop's database; the first thread to come makes it, with its products.
pub fn open_db() -> Result<Db> {
    // phs-audit: ok one thread at a time makes the database file at start; it holds no request's data
    static MAKING: Mutex<()> = Mutex::new(());
    let path = data_dir().join("shop.phdb");
    let _one_at_a_time = MAKING.lock().unwrap_or_else(|e| e.into_inner());
    if !path.exists() {
        std::fs::create_dir_all(data_dir())?;
        let db = Database::create(&path)?;
        seed(&db)?;
    }
    Ok(Db(Database::open_writable(&path)?))
}

const NAMES: [&str; 10] = ["ตะกร้าไผ่", "กระติ๊บข้าวเหนียว", "หมวกงอบ", "พัดไผ่", "เก้าอี้ไผ่", "โคมไฟไผ่", "แจกันไผ่", "ตะเกียบไผ่", "ชั้นวางไผ่", "แคนไม้ไผ่"];

/// 100 products and an empty table of orders.
fn seed(db: &Database) -> Result<()> {
    db.execute("CREATE TABLE product (id INTEGER PRIMARY KEY, name TEXT NOT NULL, price REAL NOT NULL, stock INTEGER NOT NULL, about TEXT NOT NULL)", &[])?;
    db.execute("CREATE TABLE orders (id INTEGER PRIMARY KEY, product INTEGER NOT NULL, qty INTEGER NOT NULL, note TEXT NOT NULL)", &[])?;
    db.execute("BEGIN", &[])?;
    for i in 1..=100i64 {
        let name = format!("{} รุ่น {}", NAMES[(i as usize - 1) % NAMES.len()], i);
        let price = 49.0 + (i * 37 % 900) as f64 + 0.5 * (i % 2) as f64;
        db.execute(
            "INSERT INTO product (id, name, price, stock, about) VALUES (?, ?, ?, ?, ?)",
            &[Value::Integer(i), Value::Text(name), Value::Real(price), Value::Integer(i * 7 % 40), Value::Text("งานมือจากไผ่ไทย ทนและเบา".into())],
        )?;
    }
    db.execute("COMMIT", &[])?;
    Ok(())
}

#[derive(Debug, Clone)]
pub struct Product {
    pub id: i64,
    pub name: String,
    pub price: f64,
    pub stock: i64,
    pub about: String,
}

impl_json!(Product { id, name, price, stock, about });

impl Product {
    pub fn url(&self) -> String {
        format!("/product/{}", self.id)
    }

    pub fn in_stock(&self) -> bool {
        self.stock > 0
    }

    fn from_row(r: &[Value]) -> Product {
        let int = |v: &Value| if let Value::Integer(n) = v { *n } else { 0 };
        let text = |v: &Value| if let Value::Text(s) = v { s.clone() } else { String::new() };
        let real = |v: &Value| match v {
            Value::Real(x) => *x,
            Value::Integer(n) => *n as f64,
            _ => 0.0,
        };
        Product { id: int(&r[0]), name: text(&r[1]), price: real(&r[2]), stock: int(&r[3]), about: text(&r[4]) }
    }
}

impl Db {
    pub fn products(&self, limit: i64) -> Result<Vec<Product>> {
        let q = self.0.query("SELECT id, name, price, stock, about FROM product ORDER BY id LIMIT ?", &[Value::Integer(limit)])?;
        Ok(q.rows.iter().map(|r| Product::from_row(r)).collect())
    }

    pub fn product(&self, id: i64) -> Result<Option<Product>> {
        let q = self.0.query("SELECT id, name, price, stock, about FROM product WHERE id = ?", &[Value::Integer(id)])?;
        Ok(q.rows.first().map(|r| Product::from_row(r)))
    }

    /// An order: the stock goes down, never below nothing.
    pub fn order(&self, product: i64, qty: i64, note: &str) -> Result<bool> {
        self.0.execute("BEGIN IMMEDIATE", &[])?;
        let changed = self.0.execute("UPDATE product SET stock = stock - ? WHERE id = ? AND stock >= ?", &[Value::Integer(qty), Value::Integer(product), Value::Integer(qty)])?;
        if changed == 1 {
            self.0.execute("INSERT INTO orders (product, qty, note) VALUES (?, ?, ?)", &[Value::Integer(product), Value::Integer(qty), Value::Text(note.to_string())])?;
        }
        self.0.execute("COMMIT", &[])?;
        Ok(changed == 1)
    }
}

/// The shop's name, in every page's title.
pub fn shop_name() -> &'static str {
    t("ร้านไผ่")
}
