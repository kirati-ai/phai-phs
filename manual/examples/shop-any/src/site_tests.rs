//! The same shop on every database: what the manual's /db pages say, run. `cargo test` here.
//!
//! Always: a Phai SQL file, and phai-sql-server started in this process. A server of this computer only when its
//! address is given (the password stays in the environment, never in a file):
//! `PHS_TEST_MYSQL=mysql://phs_test:...@127.0.0.1:3306/phs_test`, `PHS_TEST_PG=postgres://...`,
//! `PHS_TEST_MSSQL=sqlserver://phs_test:...@127.0.0.1:PORT/phs_test?trust_cert=1`, `PHS_TEST_FIREBIRD=firebird://...`.
//! Each prints what it did (`cargo test -- --nocapture`), or that it was skipped.
use std::time::Instant;

use crate::phs_site::site::{open_at, Db};

fn scratch(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("phs-shop-any-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The tables of an earlier run gone, so each run starts as a new site does.
fn fresh(url: &str) {
    let db = phs_db::open_at(url).unwrap();
    for t in ["orders", "product"] {
        let _ = db.execute(&format!("DROP TABLE {t}"), &[]);
    }
}

/// What the shop does, on the database at `url`: the tables made with its three products, Thai names whole,
/// an order's number, several orders kept or undone together, a value that tries to be SQL, 4 threads each with
/// its own connection, and the time a page's reads take.
fn the_shop_works(what: &str, url: &str) {
    fresh(url);
    let db = open_at(url).unwrap_or_else(|e| panic!("{what}: {e}"));
    let p = db.products().unwrap();
    assert_eq!(p.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["ตะกร้าไผ่", "พัดไผ่", "โคมไฟไผ่"], "{what}");
    assert_eq!(p[1].price, 89.5, "{what}");
    let first = p[0].id;
    assert_eq!(db.product(first).unwrap().unwrap().name, "ตะกร้าไผ่");
    assert!(db.product(999_999).unwrap().is_none());

    let a = db.order(first, 2).unwrap();
    let b = db.order(first + 1, 1).unwrap();
    assert!(b > a && a > 0, "{what}: order numbers {a}, {b}");

    let count = |db: &Db| db.0.value::<i64>("SELECT count(*) FROM orders", &[]).unwrap().unwrap();
    assert_eq!(count(&db), 2);
    // three at once: all in
    assert_eq!(db.order_all(&[(first, 1), (first + 1, 1), (first + 2, 1)]).unwrap().len(), 3, "{what}");
    assert_eq!(count(&db), 5);
    // the third is no product: none in, and the connection goes on
    assert!(db.order_all(&[(first, 1), (first + 1, 1), (999_999, 1)]).is_err());
    assert_eq!(count(&db), 5, "{what}: the two before the bad one were undone");

    // a value is a value
    let n: i64 = db.0.value("SELECT count(*) FROM product WHERE name = ?", &[&"x' OR '1'='1"]).unwrap().unwrap();
    assert_eq!(n, 0, "{what}");

    // 4 threads, each its own connection, as phs runs
    let threads: Vec<_> = (0..4)
        .map(|_| {
            let url = url.to_string();
            std::thread::spawn(move || {
                let db = open_at(&url).unwrap();
                (0..25).map(|_| db.order(first, 1).unwrap()).collect::<Vec<_>>()
            })
        })
        .collect();
    let mut ids: Vec<i64> = threads.into_iter().flat_map(|t| t.join().unwrap()).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), 100, "{what}: every order its own number");
    assert_eq!(count(&db), 105);

    // a page's reads, the connection held: 200 times the shop's front page
    let t = Instant::now();
    for _ in 0..200 {
        assert_eq!(db.products().unwrap().len(), 3);
    }
    let per = t.elapsed() / 200;
    println!("{what}: ok; the front page's read {per:?} on a held connection");
    drop(db);
    fresh(url);
}

fn given(var: &str, what: &str) -> Option<String> {
    let v = std::env::var(var).ok().filter(|v| !v.is_empty());
    if v.is_none() {
        println!("{what}: skipped ({var} not set)");
    }
    v
}

#[test]
fn a_phai_sql_file() {
    let dir = scratch("file");
    the_shop_works("Phai SQL file", &format!("phai-sql:{}", dir.join("shop.phdb").display()));
    let _ = std::fs::remove_dir_all(&dir);
}

/// phai-sql-server in this process, on a port of its own, with a user of its own.
#[test]
fn phai_sql_server() {
    let dir = scratch("server");
    phai_sql::server::set_password(&dir, "shop", "ไผ่-รหัส-ทดสอบ").unwrap();
    let mut cfg = phai_sql::server::Config::new(&dir);
    cfg.addr = "127.0.0.1:0".parse().unwrap();
    let server = phai_sql::server::Server::bind(cfg).unwrap();
    let port = server.local_addr().unwrap().port();
    std::thread::spawn(move || server.run());
    let admin = phs_db::open_at(&format!("mysql://shop:%E0%B9%84%E0%B8%9C%E0%B9%88-%E0%B8%A3%E0%B8%AB%E0%B8%B1%E0%B8%AA-%E0%B8%97%E0%B8%94%E0%B8%AA%E0%B8%AD%E0%B8%9A@127.0.0.1:{port}")).unwrap();
    admin.execute("CREATE DATABASE shop", &[]).unwrap();
    the_shop_works("phai-sql-server", &format!("mysql://shop:%E0%B9%84%E0%B8%9C%E0%B9%88-%E0%B8%A3%E0%B8%AB%E0%B8%B1%E0%B8%AA-%E0%B8%97%E0%B8%94%E0%B8%AA%E0%B8%AD%E0%B8%9A@127.0.0.1:{port}/shop"));
}

#[test]
fn mysql() {
    if let Some(url) = given("PHS_TEST_MYSQL", "MySQL") {
        the_shop_works("MySQL", &url);
        connection_cut_by_the_server(&url);
    }
}

#[test]
fn postgresql() {
    if let Some(url) = given("PHS_TEST_PG", "PostgreSQL") {
        the_shop_works("PostgreSQL", &url);
    }
}

#[test]
fn sql_server() {
    if let Some(url) = given("PHS_TEST_MSSQL", "SQL Server") {
        the_shop_works("SQL Server", &url);
    }
}

#[test]
fn firebird() {
    if let Some(url) = given("PHS_TEST_FIREBIRD", "Firebird") {
        the_shop_works("Firebird", &url);
    }
}

/// MySQL closes a connection (KILL, wait_timeout, a restart): the statement that meets the cut fails, the
/// next one opens a new connection by itself.
fn connection_cut_by_the_server(url: &str) {
    fresh(url);
    let db = open_at(url).unwrap();
    let id: i64 = db.0.value("SELECT CONNECTION_ID()", &[]).unwrap().unwrap();
    let other = phs_db::open_at(url).unwrap();
    // phs-audit: ok the id is the server's own number, read just above
    other.execute(&format!("KILL {id}"), &[]).unwrap();
    let first = db.products();
    let second = db.products().expect("the next statement opens a new connection");
    assert_eq!(second.len(), 3);
    let id2: i64 = db.0.value("SELECT CONNECTION_ID()", &[]).unwrap().unwrap();
    assert_ne!(id, id2);
    println!("MySQL: cut by the server: the next statement {}, the one after found a new connection", if first.is_err() { "failed" } else { "already reconnected" });
    drop(db);
    fresh(url);
}
