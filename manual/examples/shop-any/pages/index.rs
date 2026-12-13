use crate::phs_site::prelude::*;

pub struct Page {
    pub items: Vec<Product>,
}

pub fn load(_req: &Request, db: &Db) -> Result<Page> {
    Ok(Page { items: db.products()? })
}
