//! /speed's values, read before its head goes out: who sent the visitor here (the signature's
//! `?ms=` and the Referer), which site the visitor's browser measures, and the page's
//! Content-Security-Policy, opened to `connect-src https:` only when it measures another site
//! (the owner, 2026-12-18: "แสดงการคำนวนของ เครื่องนั้นๆ กับเว็บนั้นๆ เลยได้ไหม").
use crate::phs_site::prelude::*;

pub struct Page {
    /// The page the visitor just opened, when they came from a signature.
    pub came: Option<Came>,
    /// What the button asks: `/`, `https://SITE/`, or empty (that site cannot be asked from here).
    pub target: String,
    /// The site's name as shown.
    pub place: String,
}

pub fn load(req: &Request, _db: &Db) -> Result<Page> {
    let came = came_from(req);
    let target = came.as_ref().map_or("/".to_string(), |c| c.target(req));
    let place = came
        .as_ref()
        .map(|c| c.site.clone())
        .filter(|s| !s.is_empty() && target != "/")
        .unwrap_or_else(|| "phai-phs.monrak.net".to_string());
    if target.starts_with("https://") {
        req.set_header("Content-Security-Policy", &speed_csp(req.nonce()));
    }
    Ok(Page { came, target, place })
}
