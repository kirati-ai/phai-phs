//! What every page of ร้านไผ่ sees: the database (phs-db: Phai SQL's file unless PHS_DB names
//! another) and the shop's types.

use phs::prelude::*;
use phs_db::Row;

/// The shop's database, one connection for each of the server's threads (phs-db keeps it).
pub struct Db(pub phs_db::Db);

/// Opens the shop's database: `PHS_DB` if it is set, else `shop.phdb` in the data folder
/// (`PHS_DATA` or `data/`); the first thread to come makes the tables and the products.
pub fn open_db() -> Result<Db> {
    let at = match std::env::var("PHS_DB") {
        Ok(a) if !a.trim().is_empty() => a,
        _ => phs_db::address().replace("site.phdb", "shop.phdb"),
    };
    let db = phs_db::open_at(&at)?;
    // phs-audit: ok one thread at a time makes the tables at start; it holds no request's data
    static MAKING: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _one_at_a_time = MAKING.lock().unwrap_or_else(|e| e.into_inner());
    if db.rows_max("SELECT id FROM product", &[], 1).is_err() {
        seed(&db)?;
    }
    Ok(Db(db))
}

const NAMES: [&str; 10] = ["ตะกร้าไผ่", "กระติ๊บข้าวเหนียว", "หมวกงอบ", "พัดไผ่", "เก้าอี้ไผ่", "โคมไฟไผ่", "แจกันไผ่", "ตะเกียบไผ่", "ชั้นวางไผ่", "แคนไม้ไผ่"];

/// 100 products and an empty table of orders.
fn seed(db: &phs_db::Db) -> Result<()> {
    db.execute("CREATE TABLE product (id INTEGER PRIMARY KEY, name TEXT NOT NULL, price REAL NOT NULL, stock INTEGER NOT NULL, about TEXT NOT NULL)", &[])?;
    db.execute("CREATE TABLE orders (id INTEGER PRIMARY KEY, product INTEGER NOT NULL, qty INTEGER NOT NULL, note TEXT NOT NULL)", &[])?;
    db.transaction(|| {
    for i in 1..=100i64 {
        let name = format!("{} รุ่น {}", NAMES[(i as usize - 1) % NAMES.len()], i);
        let price = 49.0 + (i * 37 % 900) as f64 + 0.5 * (i % 2) as f64;
        db.execute(
            "INSERT INTO product (id, name, price, stock, about) VALUES (?, ?, ?, ?, ?)",
            &[&i, &name, &price, &(i * 7 % 40), &"งานมือจากไผ่ไทย ทนและเบา"],
        )?;
    }
    Ok(())
    })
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

    fn from_row(r: &Row) -> Result<Product> {
        Ok(Product { id: r.get("id")?, name: r.get("name")?, price: r.get("price")?, stock: r.get("stock")?, about: r.get("about")? })
    }
}

impl Db {
    pub fn products(&self, limit: i64) -> Result<Vec<Product>> {
        self.0.rows("SELECT id, name, price, stock, about FROM product ORDER BY id LIMIT ?", &[&limit])?.iter().map(Product::from_row).collect()
    }

    pub fn product(&self, id: i64) -> Result<Option<Product>> {
        self.0.row("SELECT id, name, price, stock, about FROM product WHERE id = ?", &[&id])?.as_ref().map(Product::from_row).transpose()
    }

    /// An order: the stock goes down, never below nothing; both or neither.
    pub fn order(&self, product: i64, qty: i64, note: &str) -> Result<bool> {
        self.0.transaction(|| {
            let changed = self.0.execute("UPDATE product SET stock = stock - ? WHERE id = ? AND stock >= ?", &[&qty, &product, &qty])?;
            if changed == 1 {
                self.0.execute("INSERT INTO orders (product, qty, note) VALUES (?, ?, ?)", &[&product, &qty, &note])?;
            }
            Ok(changed == 1)
        })
    }
}

/// The shop's name, in every page's title.
pub fn shop_name() -> &'static str {
    t("ร้านไผ่")
}
