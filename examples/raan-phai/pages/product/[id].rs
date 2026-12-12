use crate::phs_site::prelude::*;

pub struct Page {
    pub p: Product,
    pub done: Option<String>,
}

pub fn load(req: &Request, db: &Db) -> Result<Page> {
    let id: i64 = req.param("id").parse().map_err(|_| not_found())?;
    let p = db.product(id)?.ok_or_else(not_found)?;
    let done = req.query("ok").map(|_| "สั่งแล้ว ขอบคุณครับ".to_string());
    Ok(Page { p, done })
}

form! {
    pub struct Buy { qty: u32, note: Option<String> }
}

pub fn post_buy(req: &Request, db: &Db, f: Buy) -> Result<Reply> {
    let id: i64 = req.param("id").parse().map_err(|_| not_found())?;
    if f.qty == 0 || !db.order(id, f.qty as i64, f.note.as_deref().unwrap_or(""))? {
        return Ok(Reply::redirect(&format!("/product/{id}?full")));
    }
    Ok(Reply::redirect(&format!("/product/{id}?ok")))
}
