//! GET /api/stock: every product as JSON.
use crate::phs_site::prelude::*;

pub fn get(_req: &Request, db: &Db) -> Result<Reply> {
    Ok(Reply::json(&db.products(10_000)?))
}
