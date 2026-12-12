use crate::phs_site::prelude::*;

pub struct Page {
    pub products: Vec<Product>,
}

pub fn load(req: &Request, db: &Db) -> Result<Page> {
    let limit = req.query("limit").and_then(|l| l.parse().ok()).unwrap_or(100).clamp(1, 10_000);
    Ok(Page { products: db.products(limit)? })
}
