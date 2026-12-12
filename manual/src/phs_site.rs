// Written by phs from this site's pages/, parts/ and layouts/: do not edit (docs/phs.md 1).
#![allow(dead_code, unused_imports, unused_variables, non_snake_case, clippy::all)]

#[path = "site.rs"]
pub mod site;
pub type Db = ();

/// What every page and `.rs` of this site sees.
pub mod prelude {
    pub use phs::prelude::*;
    pub use super::Db;
    pub use super::site::*;
}

#[path = "../pages/index.rs"]
pub mod page_1_index;
#[path = "../pages/index_page.rs"]
pub mod page_1_index_page;
#[path = "../pages/database.rs"]
pub mod page_2_database;
#[path = "../pages/database_page.rs"]
pub mod page_2_database_page;
#[path = "../pages/from-php.rs"]
pub mod page_3_from_php;
#[path = "../pages/from-php_page.rs"]
pub mod page_3_from_php_page;
#[path = "../pages/install.rs"]
pub mod page_4_install;
#[path = "../pages/install_page.rs"]
pub mod page_4_install_page;
#[path = "../pages/start_page.rs"]
pub mod page_5_start_page;
#[path = "../pages/tutorial.rs"]
pub mod page_6_tutorial;
#[path = "../pages/tutorial_page.rs"]
pub mod page_6_tutorial_page;

pub static ROUTES: &[phs::Route] = &[
    phs::Route { segs: &[], file: "pages/index.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("database")], file: "pages/database.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("from-php")], file: "pages/from-php.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("install")], file: "pages/install.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("start")], file: "pages/start.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("tutorial")], file: "pages/tutorial.phs", open: false },
];

fn open_db() -> phs::Result<Db> {
    Ok(())
}

fn call(i: usize, req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match i {
        0 => page_1(req, db, ans),
        1 => page_2(req, db, ans),
        2 => page_3(req, db, ans),
        3 => page_4(req, db, ans),
        4 => page_5(req, db, ans),
        5 => page_6(req, db, ans),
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
        "GET" | "HEAD" => { let page = page_2_database::load(req, db)?;
ans.page(200, |out| page_2_database_page::render(&page, req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_3(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { let page = page_3_from_php::load(req, db)?;
ans.page(200, |out| page_3_from_php_page::render(&page, req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_4(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { let page = page_4_install::load(req, db)?;
ans.page(200, |out| page_4_install_page::render(&page, req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_5(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { ans.page(200, |out| page_5_start_page::render(req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_6(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { let page = page_6_tutorial::load(req, db)?;
ans.page(200, |out| page_6_tutorial_page::render(&page, req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}

/// The site, for `phs::run(phs_site::SITE)`.
pub const SITE: phs::Site<Db> = phs::Site { name: "manual", routes: ROUTES, call, open_db };
