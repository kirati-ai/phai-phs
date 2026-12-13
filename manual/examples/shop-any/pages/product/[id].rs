use crate::phs_site::prelude::*;

pub struct Page {
    pub p: Product,
    pub ordered: Option<String>,
}

pub fn load(req: &Request, db: &Db) -> Result<Page> {
    let id: i64 = req.param("id").parse().map_err(|_| not_found())?;
    let p = db.product(id)?.ok_or_else(not_found)?;
    Ok(Page { p, ordered: req.session("ordered") })
}

form! {
    pub struct Order { qty: u32 }
}

pub fn post_order(req: &Request, db: &Db, f: Order) -> Result<Reply> {
    let id: i64 = req.param("id").parse().map_err(|_| not_found())?;
    let no = db.order(id, f.qty as i64)?;
    req.set_session("ordered", format!("{} ชิ้น (ใบสั่งที่ {no})", f.qty));
    Ok(Reply::redirect(&format!("/product/{id}")))
}
