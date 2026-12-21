// Written by phs from this site's pages/, parts/ and layouts/: do not edit (docs/phs.md 1).
#![allow(dead_code, unused_imports, unused_variables, non_snake_case, clippy::all)]

#[path = "site.rs"]
pub mod site;
pub type Db = ();

/// Which build of the site this is (phs build writes it from what the site is made of).
pub const BUILD: phs::Build = phs::Build { id: "30c294b566af", at: 1797841745 };

/// What every page and `.rs` of this site sees.
pub mod prelude {
    pub use phs::prelude::*;
    pub use super::Db;
    pub use super::site::*;
    pub use super::BUILD;
}

#[path = "../parts/dbpick.rs"]
pub mod part_1_dbpick;
#[path = "../parts/dbpick_part.rs"]
pub mod part_1_dbpick_part;
#[path = "../parts/foot_part.rs"]
pub mod part_2_foot_part;
#[path = "../parts/shots_part.rs"]
pub mod part_3_shots_part;
#[path = "../parts/top.rs"]
pub mod part_4_top;
#[path = "../parts/top_part.rs"]
pub mod part_4_top_part;
#[path = "../pages/index_page.rs"]
pub mod page_1_index_page;
#[path = "../pages/changes_page.rs"]
pub mod page_2_changes_page;
#[path = "../pages/download_page.rs"]
pub mod page_3_download_page;
#[path = "../pages/manual/index.rs"]
pub mod page_4_manual;
#[path = "../pages/manual/index_page.rs"]
pub mod page_4_manual_page;
#[path = "../pages/manual/database.rs"]
pub mod page_5_database;
#[path = "../pages/manual/database_page.rs"]
pub mod page_5_database_page;
#[path = "../pages/manual/db.rs"]
pub mod page_6_db;
#[path = "../pages/manual/db_page.rs"]
pub mod page_6_db_page;
#[path = "../pages/manual/db-firebird_page.rs"]
pub mod page_7_db_firebird_page;
#[path = "../pages/manual/db-mysql_page.rs"]
pub mod page_8_db_mysql_page;
#[path = "../pages/manual/db-phai-sql-server_page.rs"]
pub mod page_9_db_phai_sql_server_page;
#[path = "../pages/manual/db-postgresql_page.rs"]
pub mod page_10_db_postgresql_page;
#[path = "../pages/manual/db-sql-server_page.rs"]
pub mod page_11_db_sql_server_page;
#[path = "../pages/manual/db-ssh_page.rs"]
pub mod page_12_db_ssh_page;
#[path = "../pages/manual/install.rs"]
pub mod page_13_install;
#[path = "../pages/manual/install_page.rs"]
pub mod page_13_install_page;
#[path = "../pages/manual/rust-01_page.rs"]
pub mod page_14_rust_01_page;
#[path = "../pages/manual/rust-02_page.rs"]
pub mod page_15_rust_02_page;
#[path = "../pages/manual/rust-03_page.rs"]
pub mod page_16_rust_03_page;
#[path = "../pages/manual/rust-04_page.rs"]
pub mod page_17_rust_04_page;
#[path = "../pages/manual/rust-05_page.rs"]
pub mod page_18_rust_05_page;
#[path = "../pages/manual/rust-06_page.rs"]
pub mod page_19_rust_06_page;
#[path = "../pages/manual/rust-07_page.rs"]
pub mod page_20_rust_07_page;
#[path = "../pages/manual/rust-08_page.rs"]
pub mod page_21_rust_08_page;
#[path = "../pages/manual/rust-09_page.rs"]
pub mod page_22_rust_09_page;
#[path = "../pages/manual/rust-10_page.rs"]
pub mod page_23_rust_10_page;
#[path = "../pages/manual/rust-11_page.rs"]
pub mod page_24_rust_11_page;
#[path = "../pages/manual/start_page.rs"]
pub mod page_25_start_page;
#[path = "../pages/manual/studio.rs"]
pub mod page_26_studio;
#[path = "../pages/manual/studio_page.rs"]
pub mod page_26_studio_page;
#[path = "../pages/manual/tutorial.rs"]
pub mod page_27_tutorial;
#[path = "../pages/manual/tutorial_page.rs"]
pub mod page_27_tutorial_page;
#[path = "../pages/manual/windows_page.rs"]
pub mod page_28_windows_page;
#[path = "../pages/speed.rs"]
pub mod page_29_speed;
#[path = "../pages/speed_page.rs"]
pub mod page_29_speed_page;
#[path = "../pages/speed-bytes.rs"]
pub mod page_30_speed_bytes;

pub static ROUTES: &[phs::Route] = &[
    phs::Route { segs: &[], file: "pages/index.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("changes")], file: "pages/changes.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("download")], file: "pages/download.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("manual")], file: "pages/manual/index.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("manual"), phs::Seg::Lit("database")], file: "pages/manual/database.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("manual"), phs::Seg::Lit("db")], file: "pages/manual/db.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("manual"), phs::Seg::Lit("db-firebird")], file: "pages/manual/db-firebird.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("manual"), phs::Seg::Lit("db-mysql")], file: "pages/manual/db-mysql.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("manual"), phs::Seg::Lit("db-phai-sql-server")], file: "pages/manual/db-phai-sql-server.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("manual"), phs::Seg::Lit("db-postgresql")], file: "pages/manual/db-postgresql.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("manual"), phs::Seg::Lit("db-sql-server")], file: "pages/manual/db-sql-server.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("manual"), phs::Seg::Lit("db-ssh")], file: "pages/manual/db-ssh.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("manual"), phs::Seg::Lit("install")], file: "pages/manual/install.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("manual"), phs::Seg::Lit("rust-01")], file: "pages/manual/rust-01.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("manual"), phs::Seg::Lit("rust-02")], file: "pages/manual/rust-02.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("manual"), phs::Seg::Lit("rust-03")], file: "pages/manual/rust-03.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("manual"), phs::Seg::Lit("rust-04")], file: "pages/manual/rust-04.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("manual"), phs::Seg::Lit("rust-05")], file: "pages/manual/rust-05.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("manual"), phs::Seg::Lit("rust-06")], file: "pages/manual/rust-06.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("manual"), phs::Seg::Lit("rust-07")], file: "pages/manual/rust-07.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("manual"), phs::Seg::Lit("rust-08")], file: "pages/manual/rust-08.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("manual"), phs::Seg::Lit("rust-09")], file: "pages/manual/rust-09.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("manual"), phs::Seg::Lit("rust-10")], file: "pages/manual/rust-10.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("manual"), phs::Seg::Lit("rust-11")], file: "pages/manual/rust-11.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("manual"), phs::Seg::Lit("start")], file: "pages/manual/start.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("manual"), phs::Seg::Lit("studio")], file: "pages/manual/studio.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("manual"), phs::Seg::Lit("tutorial")], file: "pages/manual/tutorial.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("manual"), phs::Seg::Lit("windows")], file: "pages/manual/windows.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("speed")], file: "pages/speed.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("speed-bytes")], file: "pages/speed-bytes.rs", open: false },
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
        23 => page_24(req, db, ans),
        24 => page_25(req, db, ans),
        25 => page_26(req, db, ans),
        26 => page_27(req, db, ans),
        27 => page_28(req, db, ans),
        28 => page_29(req, db, ans),
        29 => page_30(req, db, ans),
        _ => Err(phs::not_found()),
    }
}

fn page_1(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { ans.page(200, |out| page_1_index_page::render(req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_2(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { ans.page(200, |out| page_2_changes_page::render(req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_3(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { ans.page(200, |out| page_3_download_page::render(req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_4(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { let page = page_4_manual::load(req, db)?;
ans.page(200, |out| page_4_manual_page::render(&page, req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_5(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { let page = page_5_database::load(req, db)?;
ans.page(200, |out| page_5_database_page::render(&page, req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_6(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { let page = page_6_db::load(req, db)?;
ans.page(200, |out| page_6_db_page::render(&page, req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_7(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { ans.page(200, |out| page_7_db_firebird_page::render(req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_8(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { ans.page(200, |out| page_8_db_mysql_page::render(req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_9(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { ans.page(200, |out| page_9_db_phai_sql_server_page::render(req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_10(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { ans.page(200, |out| page_10_db_postgresql_page::render(req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_11(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { ans.page(200, |out| page_11_db_sql_server_page::render(req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_12(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { ans.page(200, |out| page_12_db_ssh_page::render(req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_13(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { let page = page_13_install::load(req, db)?;
ans.page(200, |out| page_13_install_page::render(&page, req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_14(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { ans.page(200, |out| page_14_rust_01_page::render(req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_15(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { ans.page(200, |out| page_15_rust_02_page::render(req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_16(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { ans.page(200, |out| page_16_rust_03_page::render(req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_17(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { ans.page(200, |out| page_17_rust_04_page::render(req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_18(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { ans.page(200, |out| page_18_rust_05_page::render(req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_19(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { ans.page(200, |out| page_19_rust_06_page::render(req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_20(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { ans.page(200, |out| page_20_rust_07_page::render(req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_21(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { ans.page(200, |out| page_21_rust_08_page::render(req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_22(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { ans.page(200, |out| page_22_rust_09_page::render(req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_23(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { ans.page(200, |out| page_23_rust_10_page::render(req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_24(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { ans.page(200, |out| page_24_rust_11_page::render(req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_25(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { ans.page(200, |out| page_25_start_page::render(req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_26(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { let page = page_26_studio::load(req, db)?;
ans.page(200, |out| page_26_studio_page::render(&page, req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_27(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { let page = page_27_tutorial::load(req, db)?;
ans.page(200, |out| page_27_tutorial_page::render(&page, req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_28(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { ans.page(200, |out| page_28_windows_page::render(req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_29(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { let page = page_29_speed::load(req, db)?;
ans.page(200, |out| page_29_speed_page::render(&page, req, out)) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, HEAD")),
    }
}
fn page_30(req: &mut phs::Request, db: &Db, ans: &mut phs::Answer) -> phs::Result<()> {
    match req.method() {
        "GET" | "HEAD" => { let r = page_30_speed_bytes::get(req, db)?; ans.reply(r) }
        "POST" => { let r = page_30_speed_bytes::post(req, db)?; ans.reply(r) }
        _ => ans.reply(phs::Reply::status(405).with("Allow", "GET, POST")),
    }
}

/// The site, for `phs::run(phs_site::SITE)`.
pub const SITE: phs::Site<Db> = phs::Site { name: "phai-phs-website", routes: ROUTES, call, open_db, sign: phs::sign::Seal { scheme: 1, documents: 29, signed: 29, on: true } };
