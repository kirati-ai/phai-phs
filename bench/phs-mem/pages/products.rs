use crate::phs_site::prelude::*;

pub struct Page {
    pub products: Vec<&'static Product>,
}

pub fn load(_req: &Request, _db: &Db) -> Result<Page> {
    Ok(Page { products: products().iter().collect() })
}
