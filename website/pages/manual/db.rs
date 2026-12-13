use crate::phs_site::prelude::*;

pub struct Page;

pub fn load(_req: &Request, _db: &Db) -> Result<Page> {
    Ok(Page)
}

// โค้ดในหน้านี้ดึงมาจากร้านตัวอย่างที่ build และเทสต์กับฐานข้อมูลจริงทุกตัว (manual/examples/shop-any)
pub const SITE: &str = include_str!("../../examples/shop-any/src/site.rs"); // phs-audit: ok ตัวอย่างที่แสดงเป็นข้อความในหน้า ไม่ใช่โค้ดที่รัน

pub const CARGO: &str = r##"[dependencies]
phs = { path = "../phai-phs/crates/phs" }
phs-db = { path = "../phai-phs/crates/phs-db" }   # ต้องมี phai-studio วางข้าง phai-phs"##;

pub const USE: &str = r##"// แถวทั้งหมด: ค่าทุกตัวไปเป็น parameter (?) ไม่ต่อเข้าไปในข้อความของ SQL
let rows = db.0.rows("SELECT id, name, price FROM product WHERE price < ?", &[&max])?;
for r in &rows {
    let id: i64 = r.get("id")?;            // ชนิดที่ต้องการ: i64, f64, String, bool ...
    let note: Option<String> = r.get(3)?;  // NULL ได้ ต้องเป็น Option
}

// แถวเดียว / ค่าเดียว
let p = db.0.row("SELECT * FROM product WHERE id = ?", &[&id])?;          // Option<Row>
let n: Option<i64> = db.0.value("SELECT count(*) FROM orders", &[])?;

// เขียน: คืนจำนวนแถวที่เปลี่ยน
db.0.execute("UPDATE product SET price = ? WHERE id = ?", &[&price, &id])?;

// หลายคำสั่งที่ต้องสำเร็จพร้อมกัน: Err ข้างใน = ย้อนทั้งหมด
db.0.transaction(|| {
    db.0.execute("UPDATE product SET stock = stock - ? WHERE id = ?", &[&qty, &id])?;
    db.0.execute("INSERT INTO orders (product, qty) VALUES (?, ?)", &[&id, &qty])?;
    Ok(())
})?;"##;
