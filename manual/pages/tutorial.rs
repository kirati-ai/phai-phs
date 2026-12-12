use crate::phs_site::prelude::*;

pub struct Page;

pub fn load(_req: &Request, _db: &Db) -> Result<Page> {
    Ok(Page)
}

// โค้ดในหน้านี้ดึงมาจากร้านตัวอย่างที่ build และรันได้จริง (manual/examples/shop)
pub const SITE: &str = include_str!("../examples/shop/src/site.rs");
pub const INDEX_PHS: &str = include_str!("../examples/shop/pages/index.phs");
pub const INDEX_RS: &str = include_str!("../examples/shop/pages/index.rs");
pub const PRODUCT_PHS: &str = include_str!("../examples/shop/pages/product/[id].phs");
pub const PRODUCT_RS: &str = include_str!("../examples/shop/pages/product/[id].rs");
