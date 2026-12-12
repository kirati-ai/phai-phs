use crate::phs_site::prelude::*;

pub struct Page {
    pub count: usize,
    pub picks: Vec<Product>,
}

pub fn load(_req: &Request, db: &Db) -> Result<Page> {
    let all = db.products(100)?;
    let picks = all.iter().filter(|p| p.in_stock()).take(4).cloned().collect();
    Ok(Page { count: all.len(), picks })
}
