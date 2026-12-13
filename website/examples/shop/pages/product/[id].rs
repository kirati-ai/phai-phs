use crate::phs_site::prelude::*;

pub struct Page {
    pub p: Product,
    pub ordered: Option<String>,
}

pub fn load(req: &Request, _db: &Db) -> Result<Page> {
    let id: i64 = req.param("id").parse().map_err(|_| not_found())?;
    let p = product(id).ok_or_else(not_found)?;
    Ok(Page { p, ordered: req.session("ordered") })
}

form! {
    pub struct Order { qty: u32 }
}

pub fn post_order(req: &Request, _db: &Db, f: Order) -> Result<Reply> {
    req.set_session("ordered", format!("{} ชิ้น", f.qty));
    Ok(Reply::redirect(&format!("/product/{}", req.param("id"))))
}
