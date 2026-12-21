// Written by phs from this site's pages/, parts/ and layouts/: do not edit (docs/phs.md 1).
#![allow(dead_code, unused_imports, unused_variables, non_snake_case, clippy::all)]

#[path = "site.rs"]
pub mod site;
pub type Db = ();

/// Which build of the site this is (phs build writes it from what the site is made of).
pub const BUILD: phs::Build = phs::Build { id: "4dd460ee6ca9", at: 1797841756 };

/// What every page and `.rs` of this site sees.
pub mod prelude {
    pub use phs::prelude::*;
    pub use super::Db;
    pub use super::site::*;
    pub use super::BUILD;
}

#[path = "../pages/products.rs"]
pub mod page_1_products;
#[path = "../pages/products_page.rs"]
pub mod page_1_products_page;

pub static ROUTES: &[phs::Route] = &[
    phs::Route { segs: &[phs::Seg::Lit("products")], file: "pages/products.phs", open: false },
];

fn open_db() -> phs::Result<Db> {
    Ok(())
}

fn call(i: usize, req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match i {
        0 => page_1(req, db, ans),
        _ => Err(phs::not_found()),
    }
}

fn page_1(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { let page = page_1_products::load(req, db)?;
ans.page(200, |out| page_1_products_page::render(&page, req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}

/// The site, for `phs::run(phs_site::SITE)`.
pub const SITE: phs::Site<Db> = phs::Site { name: "bench-phs-mem", routes: ROUTES, call, open_db, sign: phs::sign::Seal { scheme: 1, documents: 1, signed: 1, on: true } };
