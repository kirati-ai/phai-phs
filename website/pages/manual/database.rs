use crate::phs_site::prelude::*;

pub struct Page;

pub fn load(_req: &Request, _db: &Db) -> Result<Page> {
    Ok(Page)
}

// โค้ดในหน้านี้ดึงมาจากร้านตัวอย่างบนฐานข้อมูลไผ่ที่ build และรันได้จริง (manual/examples/shop-db)
pub const SITE: &str = include_str!("../../examples/shop-db/src/site.rs"); // phs-audit: ok ตัวอย่างที่แสดงเป็นข้อความในหน้า ไม่ใช่โค้ดที่รัน
pub const PRODUCT_RS: &str = include_str!("../../examples/shop-db/pages/product/[id].rs"); // phs-audit: ok ตัวอย่างที่แสดงเป็นข้อความในหน้า ไม่ใช่โค้ดที่รัน

pub const CARGO: &str = r##"[dependencies]
phs = { path = "../phai-phs/crates/phs" }
phai-sql = { path = "../phai-sql" }"##;

pub const PARAMS: &str = r##"// ถูก: ค่าไปเป็น parameter ฐานข้อมูลไม่มีวันอ่านมันเป็นคำสั่ง
db.0.query("SELECT * FROM product WHERE name = ?", &[name.into()])?;

// ผิด: ต่อสตริงเอง คนพิมพ์ ' OR 1=1 -- ในช่องค้นหาก็อ่านได้ทั้งตาราง
db.0.query(&format!("SELECT * FROM product WHERE name = '{name}'"), &[])?;"##;

pub const TX: &str = r##"db.0.execute("BEGIN", &[])?;
db.0.execute("UPDATE product SET stock = stock - ? WHERE id = ?", &[qty.into(), id.into()])?;
db.0.execute("INSERT INTO orders (product, qty) VALUES (?, ?)", &[id.into(), qty.into()])?;
db.0.execute("COMMIT", &[])?;   // ทั้งสองคำสั่งลงพร้อมกัน หรือไม่ลงเลย"##;
