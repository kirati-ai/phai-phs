use crate::phs_site::prelude::*;

pub struct Page;

pub fn load(_req: &Request, _db: &Db) -> Result<Page> {
    Ok(Page)
}

// โค้ดในหน้านี้ดึงมาจากร้านตัวอย่างที่ build และรันได้จริง (manual/examples/shop)
pub const SITE: &str = include_str!("../../examples/shop/src/site.rs"); // phs-audit: ok ตัวอย่างที่แสดงเป็นข้อความในหน้า ไม่ใช่โค้ดที่รัน
pub const INDEX_PHS: &str = include_str!("../../examples/shop/pages/index.phs"); // phs-audit: ok ตัวอย่างที่แสดงเป็นข้อความในหน้า ไม่ใช่โค้ดที่รัน
pub const INDEX_RS: &str = include_str!("../../examples/shop/pages/index.rs"); // phs-audit: ok ตัวอย่างที่แสดงเป็นข้อความในหน้า ไม่ใช่โค้ดที่รัน
pub const PRODUCT_PHS: &str = include_str!("../../examples/shop/pages/product/[id].phs"); // phs-audit: ok ตัวอย่างที่แสดงเป็นข้อความในหน้า ไม่ใช่โค้ดที่รัน
pub const PRODUCT_RS: &str = include_str!("../../examples/shop/pages/product/[id].rs"); // phs-audit: ok ตัวอย่างที่แสดงเป็นข้อความในหน้า ไม่ใช่โค้ดที่รัน
