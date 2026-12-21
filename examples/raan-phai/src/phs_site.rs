// Written by phs from this site's pages/, parts/ and layouts/: do not edit (docs/phs.md 1).
#![allow(dead_code, unused_imports, unused_variables, non_snake_case, clippy::all)]

#[path = "site.rs"]
pub mod site;
pub use site::Db;

/// Which build of the site this is (phs build writes it from what the site is made of).
pub const BUILD: phs::Build = phs::Build { id: "f0c02d72c0fe", at: 1797841758 };

/// What every page and `.rs` of this site sees.
pub mod prelude {
    pub use phs::prelude::*;
    pub use super::Db;
    pub use super::site::*;
    pub use super::BUILD;
}

#[path = "../parts/card.rs"]
pub mod part_1_card;
#[path = "../parts/card_part.rs"]
pub mod part_1_card_part;
#[path = "../pages/index.rs"]
pub mod page_1_index;
#[path = "../pages/index_page.rs"]
pub mod page_1_index_page;
#[path = "../pages/api/stock.rs"]
pub mod page_2_stock;
#[path = "../pages/product/[id].rs"]
pub mod page_3_id;
#[path = "../pages/product/[id]_page.rs"]
pub mod page_3_id_page;
#[path = "../pages/products.rs"]
pub mod page_4_products;
#[path = "../pages/products_page.rs"]
pub mod page_4_products_page;

pub static ROUTES: &[phs::Route] = &[
    phs::Route { segs: &[], file: "pages/index.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("api"), phs::Seg::Lit("stock")], file: "pages/api/stock.rs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("product"), phs::Seg::Param("id")], file: "pages/product/[id].phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("products")], file: "pages/products.phs", open: false },
];

fn open_db() -> phs::Result<Db> {
    site::open_db()
}

fn call(i: usize, req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match i {
        0 => page_1(req, db, ans),
        1 => page_2(req, db, ans),
        2 => page_3(req, db, ans),
        3 => page_4(req, db, ans),
        _ => Err(phs::not_found()),
    }
}

fn page_1(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { let page = page_1_index::load(req, db)?;
ans.page(200, |out| page_1_index_page::render(&page, req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_2(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { let r = page_2_stock::get(req, db)?; ans.reply(r) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET")),
    }
}
fn page_3(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { let page = page_3_id::load(req, db)?;
ans.page(200, |out| page_3_id_page::render(&page, req, out)) }
        "POST" => match req.action() {
            Some("buy") => match phs::FromForm::from_form(req) {
                Ok(f) => { let r = page_3_id::post_buy(req, db, f)?; ans.reply(r) }
                Err(errors) => { req.set_form_errors(errors); let page = page_3_id::load(req, db)?;
ans.page(422, |out| page_3_id_page::render(&page, req, out)) }
            },
            _ => ans.reply(phs::Reply::status(404)),
        },
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD, POST")),
    }
}
fn page_4(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { let page = page_4_products::load(req, db)?;
ans.page(200, |out| page_4_products_page::render(&page, req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}

/// The site, for `phs::run(phs_site::SITE)`.
pub const SITE: phs::Site<Db> = phs::Site { name: "raan-phai", routes: ROUTES, call, open_db, sign: phs::sign::Seal { scheme: 1, documents: 3, signed: 3, on: true } };
