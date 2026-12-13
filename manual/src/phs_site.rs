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

#[path = "../parts/dbpick.rs"]
pub mod part_1_dbpick;
#[path = "../parts/dbpick_part.rs"]
pub mod part_1_dbpick_part;
#[path = "../pages/index.rs"]
pub mod page_1_index;
#[path = "../pages/index_page.rs"]
pub mod page_1_index_page;
#[path = "../pages/database.rs"]
pub mod page_2_database;
#[path = "../pages/database_page.rs"]
pub mod page_2_database_page;
#[path = "../pages/db.rs"]
pub mod page_3_db;
#[path = "../pages/db_page.rs"]
pub mod page_3_db_page;
#[path = "../pages/db-firebird_page.rs"]
pub mod page_4_db_firebird_page;
#[path = "../pages/db-mysql_page.rs"]
pub mod page_5_db_mysql_page;
#[path = "../pages/db-phai-sql-server_page.rs"]
pub mod page_6_db_phai_sql_server_page;
#[path = "../pages/db-postgresql_page.rs"]
pub mod page_7_db_postgresql_page;
#[path = "../pages/db-sql-server_page.rs"]
pub mod page_8_db_sql_server_page;
#[path = "../pages/db-ssh_page.rs"]
pub mod page_9_db_ssh_page;
#[path = "../pages/install.rs"]
pub mod page_10_install;
#[path = "../pages/install_page.rs"]
pub mod page_10_install_page;
#[path = "../pages/rust-01_page.rs"]
pub mod page_11_rust_01_page;
#[path = "../pages/rust-02_page.rs"]
pub mod page_12_rust_02_page;
#[path = "../pages/rust-03_page.rs"]
pub mod page_13_rust_03_page;
#[path = "../pages/rust-04_page.rs"]
pub mod page_14_rust_04_page;
#[path = "../pages/rust-05_page.rs"]
pub mod page_15_rust_05_page;
#[path = "../pages/rust-06_page.rs"]
pub mod page_16_rust_06_page;
#[path = "../pages/rust-07_page.rs"]
pub mod page_17_rust_07_page;
#[path = "../pages/rust-08_page.rs"]
pub mod page_18_rust_08_page;
#[path = "../pages/rust-09_page.rs"]
pub mod page_19_rust_09_page;
#[path = "../pages/rust-10_page.rs"]
pub mod page_20_rust_10_page;
#[path = "../pages/rust-11_page.rs"]
pub mod page_21_rust_11_page;
#[path = "../pages/start_page.rs"]
pub mod page_22_start_page;
#[path = "../pages/tutorial.rs"]
pub mod page_23_tutorial;
#[path = "../pages/tutorial_page.rs"]
pub mod page_23_tutorial_page;

pub static ROUTES: &[phs::Route] = &[
    phs::Route { segs: &[], file: "pages/index.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("database")], file: "pages/database.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("db")], file: "pages/db.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("db-firebird")], file: "pages/db-firebird.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("db-mysql")], file: "pages/db-mysql.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("db-phai-sql-server")], file: "pages/db-phai-sql-server.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("db-postgresql")], file: "pages/db-postgresql.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("db-sql-server")], file: "pages/db-sql-server.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("db-ssh")], file: "pages/db-ssh.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("install")], file: "pages/install.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("rust-01")], file: "pages/rust-01.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("rust-02")], file: "pages/rust-02.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("rust-03")], file: "pages/rust-03.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("rust-04")], file: "pages/rust-04.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("rust-05")], file: "pages/rust-05.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("rust-06")], file: "pages/rust-06.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("rust-07")], file: "pages/rust-07.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("rust-08")], file: "pages/rust-08.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("rust-09")], file: "pages/rust-09.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("rust-10")], file: "pages/rust-10.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("rust-11")], file: "pages/rust-11.phs", open: false },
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
        6 => page_7(req, db, ans),
        7 => page_8(req, db, ans),
        8 => page_9(req, db, ans),
        9 => page_10(req, db, ans),
        10 => page_11(req, db, ans),
        11 => page_12(req, db, ans),
        12 => page_13(req, db, ans),
        13 => page_14(req, db, ans),
        14 => page_15(req, db, ans),
        15 => page_16(req, db, ans),
        16 => page_17(req, db, ans),
        17 => page_18(req, db, ans),
        18 => page_19(req, db, ans),
        19 => page_20(req, db, ans),
        20 => page_21(req, db, ans),
        21 => page_22(req, db, ans),
        22 => page_23(req, db, ans),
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
        "GET" | "HEAD" => { let page = page_3_db::load(req, db)?;
ans.page(200, |out| page_3_db_page::render(&page, req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_4(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { ans.page(200, |out| page_4_db_firebird_page::render(req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_5(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { ans.page(200, |out| page_5_db_mysql_page::render(req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_6(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { ans.page(200, |out| page_6_db_phai_sql_server_page::render(req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_7(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { ans.page(200, |out| page_7_db_postgresql_page::render(req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_8(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { ans.page(200, |out| page_8_db_sql_server_page::render(req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_9(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { ans.page(200, |out| page_9_db_ssh_page::render(req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_10(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { let page = page_10_install::load(req, db)?;
ans.page(200, |out| page_10_install_page::render(&page, req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_11(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { ans.page(200, |out| page_11_rust_01_page::render(req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_12(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { ans.page(200, |out| page_12_rust_02_page::render(req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_13(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { ans.page(200, |out| page_13_rust_03_page::render(req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_14(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { ans.page(200, |out| page_14_rust_04_page::render(req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_15(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { ans.page(200, |out| page_15_rust_05_page::render(req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_16(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { ans.page(200, |out| page_16_rust_06_page::render(req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_17(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { ans.page(200, |out| page_17_rust_07_page::render(req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_18(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { ans.page(200, |out| page_18_rust_08_page::render(req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_19(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { ans.page(200, |out| page_19_rust_09_page::render(req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_20(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { ans.page(200, |out| page_20_rust_10_page::render(req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_21(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { ans.page(200, |out| page_21_rust_11_page::render(req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_22(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { ans.page(200, |out| page_22_start_page::render(req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_23(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { let page = page_23_tutorial::load(req, db)?;
ans.page(200, |out| page_23_tutorial_page::render(&page, req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}

/// The site, for `phs::run(phs_site::SITE)`.
pub const SITE: phs::Site<Db> = phs::Site { name: "manual", routes: ROUTES, call, open_db };
