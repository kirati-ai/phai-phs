//! Tests of Phai SQL (phai-sql) as a PHS site uses it, embedded in the program (docs/plan-manual-db.md, stage 2).
//! `cargo test` in this folder runs them. Each case is what a site meets on a server: many threads (phs opens one
//! connection per thread with open_db()), a failed transaction, an encrypted file, a backup while people order,
//! a big table read row by row, Thai text, NULL and BLOB, a broken file, a full disk, values that try to be SQL,
//! and a writer that waits for another.
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Barrier};
use std::time::{Duration, Instant};

use phai_sql::{Database, Error, Key, MemoryStorage, Storage, Value};

use crate::phs_site::site::{open_db, Db};

/// A new, empty folder for one test.
fn scratch(name: &str) -> PathBuf {
    static N: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "phs-shop-db-{}-{}-{}",
        std::process::id(),
        name,
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn int(v: &Value) -> i64 {
    match v {
        Value::Integer(n) => *n,
        other => panic!("not an integer: {other:?}"),
    }
}

fn one(db: &Database, sql: &str) -> Value {
    db.query(sql, &[]).unwrap().rows.remove(0).remove(0)
}

/// As phs serves: 8 threads, each with its own connection from open_db() (the first ones make the file at the same
/// moment), each taking 50 orders. Every order is there, each with its own id, and the products were put in once.
#[test]
fn many_threads_order_at_once() {
    let dir = scratch("threads");
    // The only test that sets PHS_DATA: open_db() reads it.
    std::env::set_var("PHS_DATA", &dir);
    const THREADS: usize = 8;
    const ORDERS: usize = 50;
    let start = Arc::new(Barrier::new(THREADS));
    let workers: Vec<_> = (0..THREADS)
        .map(|t| {
            let start = start.clone();
            std::thread::spawn(move || {
                start.wait();
                let db: Db = open_db().expect("open_db");
                db.0.set_busy_timeout(10_000);
                let mut ids = Vec::new();
                for i in 0..ORDERS {
                    ids.push(db.order(1 + (t + i) as i64 % 3, 1 + i as i64).expect("order"));
                }
                ids
            })
        })
        .collect();
    let mut ids: Vec<i64> = workers.into_iter().flat_map(|w| w.join().unwrap()).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), THREADS * ORDERS, "every order has its own id");

    let db = open_db().unwrap();
    assert_eq!(int(&one(&db.0, "SELECT count(*) FROM orders")), (THREADS * ORDERS) as i64);
    assert_eq!(db.products().unwrap().len(), 3, "the products were put in once, not once per thread");
    let total: i64 = (1..=ORDERS as i64).sum::<i64>() * THREADS as i64;
    assert_eq!(int(&one(&db.0, "SELECT sum(qty) FROM orders")), total);
    drop(db);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A transaction that fails half way leaves nothing behind, and the connection goes on working.
#[test]
fn a_failed_transaction_leaves_nothing() {
    let dir = scratch("rollback");
    let db = Database::create(dir.join("t.phdb")).unwrap();
    db.execute("CREATE TABLE stock (name TEXT NOT NULL UNIQUE, qty INTEGER NOT NULL CHECK (qty >= 0))", &[])
        .unwrap();
    db.execute("INSERT INTO stock VALUES ('ตะกร้า', 5)", &[]).unwrap();

    // The page's code: take 3, then 4 more, which would go below zero.
    db.execute("BEGIN", &[]).unwrap();
    db.execute("UPDATE stock SET qty = qty - 3 WHERE name = 'ตะกร้า'", &[]).unwrap();
    let err = db.execute("UPDATE stock SET qty = qty - 4 WHERE name = 'ตะกร้า'", &[]);
    assert!(err.is_err(), "the CHECK refuses it");
    db.execute("ROLLBACK", &[]).unwrap();
    assert_eq!(int(&one(&db, "SELECT qty FROM stock")), 5);

    // A failing statement outside BEGIN takes back only itself.
    assert!(db.execute("INSERT INTO stock VALUES ('ตะกร้า', 1)", &[]).is_err(), "UNIQUE");
    assert!(db.execute("INSERT INTO stock VALUES (NULL, 1)", &[]).is_err(), "NOT NULL");
    assert_eq!(int(&one(&db, "SELECT count(*) FROM stock")), 1);

    // A connection dropped inside a transaction: the next one sees the file as it was.
    db.execute("BEGIN", &[]).unwrap();
    db.execute("DELETE FROM stock", &[]).unwrap();
    drop(db);
    let db = Database::open_writable(dir.join("t.phdb")).unwrap();
    assert_eq!(int(&one(&db, "SELECT qty FROM stock")), 5);
    db.execute("UPDATE stock SET qty = 4", &[]).unwrap();
    assert_eq!(int(&one(&db, "SELECT qty FROM stock")), 4, "and it still writes");
    drop(db);
    let _ = std::fs::remove_dir_all(&dir);
}

/// An encrypted file: none of its text can be read from the disk, the wrong password opens nothing, the right one
/// opens all of it, and a backup is encrypted too.
#[test]
fn an_encrypted_file_keeps_its_secrets() {
    let dir = scratch("crypt");
    let path = dir.join("secret.phdb");
    let key = Key::Password("ไผ่ลำนี้ยาว 12 ปล้อง".into());
    let db = Database::create_encrypted(&path, &key).unwrap();
    db.execute("CREATE TABLE customer (name TEXT, phone TEXT)", &[]).unwrap();
    db.execute("INSERT INTO customer VALUES (?, ?)", &["สมชาย ใจดี".into(), "0812345678".into()]).unwrap();
    db.backup_to(dir.join("backup.phdb")).unwrap();
    drop(db);

    for file in ["secret.phdb", "backup.phdb"] {
        let bytes = std::fs::read(dir.join(file)).unwrap();
        let has = |needle: &[u8]| bytes.windows(needle.len()).any(|w| w == needle);
        assert!(!has("สมชาย".as_bytes()), "{file}: the name is not on the disk");
        assert!(!has(b"0812345678"), "{file}: nor the phone number");
        assert!(!has(b"SQLite format 3"), "{file}: nor even what kind of file it is");
    }

    let wrong = Key::Password("ไผ่ลำนี้ยาว 13 ปล้อง".into());
    assert!(Database::open_encrypted(&path, &wrong).is_err(), "the wrong password opens nothing");
    assert!(Database::open(&path).is_err(), "no password opens nothing");

    for file in ["secret.phdb", "backup.phdb"] {
        let db = Database::open_encrypted(dir.join(file), &key).unwrap();
        let q = db.query("SELECT name, phone FROM customer", &[]).unwrap();
        assert_eq!(q.rows, vec![vec![Value::Text("สมชาย ใจดี".into()), Value::Text("0812345678".into())]]);
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// backup_to while another thread keeps ordering: every backup opens, is whole, and holds a moment of the shop
/// (ids 1..=n, a count no smaller than the one before it), at least 3 of them taken part way; the shop's own file is
/// whole at the end.
#[test]
fn backup_while_people_order() {
    let dir = scratch("backup");
    let path = dir.join("shop.phdb");
    {
        let db = Database::create(&path).unwrap();
        db.execute("CREATE TABLE orders (id INTEGER PRIMARY KEY, note TEXT NOT NULL)", &[]).unwrap();
    }
    // The writer goes on until the backups have seen it part way (or 4,000 orders, whichever is first).
    let seen_part_way = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let writer = {
        let (path, seen) = (path.clone(), seen_part_way.clone());
        std::thread::spawn(move || {
            let db = Database::open_writable(&path).unwrap();
            db.set_busy_timeout(10_000);
            let mut i = 0;
            while i < 4000 && (i < 50 || !seen.load(Ordering::Relaxed)) {
                db.execute("INSERT INTO orders (note) VALUES (?)", &[format!("สั่งครั้งที่ {i} {}", "ไผ่".repeat(20)).into()])
                    .unwrap();
                i += 1;
                // A shop's orders come one by one, not in one burst.
                std::thread::sleep(Duration::from_millis(1));
            }
            i
        })
    };
    let reader = Database::open_writable(&path).unwrap();
    reader.set_busy_timeout(10_000);
    let (mut last, mut b, mut part_way) = (0, 0, 0);
    while !writer.is_finished() {
        let copy = dir.join(format!("copy-{b}.phdb"));
        reader.backup_to(&copy).unwrap();
        let c = Database::open(&copy).unwrap();
        assert_eq!(one(&c, "PRAGMA integrity_check"), Value::Text("ok".into()), "backup {b} is whole");
        let n = int(&one(&c, "SELECT count(*) FROM orders"));
        assert!(n >= last, "backup {b}: {n} orders, fewer than the backup before it ({last})");
        // Rows of one moment: ids 1..=n with nothing missing.
        assert_eq!(int(&one(&c, "SELECT coalesce(max(id), 0) FROM orders")), n);
        if n > last && last > 0 {
            part_way += 1;
            if part_way >= 3 {
                seen_part_way.store(true, Ordering::Relaxed);
            }
        }
        last = n;
        drop(c);
        let _ = std::fs::remove_file(&copy);
        b += 1;
    }
    let written = writer.join().unwrap();
    assert!(part_way >= 3, "{b} backups, only {part_way} of them taken while orders came in");
    std::fs::write(dir.join("there.phdb"), b"x").unwrap();
    assert!(reader.backup_to(dir.join("there.phdb")).is_err(), "backup_to never writes over a file");
    assert_eq!(std::fs::read(dir.join("there.phdb")).unwrap(), b"x", "and leaves it as it was");
    assert_eq!(one(&reader, "PRAGMA integrity_check"), Value::Text("ok".into()));
    assert_eq!(int(&one(&reader, "SELECT count(*) FROM orders")), written);
    eprintln!("backup while ordering: {b} backups, {part_way} part way, {written} orders");
    drop(reader);
    let _ = std::fs::remove_dir_all(&dir);
}

/// query_each over 200,000 rows: every row comes, in order, and stopping early stops at once.
#[test]
fn query_each_over_a_big_table() {
    let db = Database::in_memory().unwrap();
    db.execute("CREATE TABLE log (id INTEGER PRIMARY KEY, page TEXT, ms INTEGER)", &[]).unwrap();
    db.execute(
        "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 200000)
         INSERT INTO log SELECT i, '/product/' || (i % 97), i % 1000 FROM n",
        &[],
    )
    .unwrap();

    let (mut rows, mut sum, mut next) = (0u64, 0i64, 1i64);
    let columns = db
        .query_each("SELECT id, page, ms FROM log ORDER BY id", &[], &mut |r| {
            assert_eq!(int(&r[0]), next, "in order, none missing");
            next += 1;
            rows += 1;
            sum += int(&r[2]);
            true
        })
        .unwrap();
    assert_eq!(columns, ["id", "page", "ms"]);
    assert_eq!(rows, 200_000);
    assert_eq!(sum, int(&one(&db, "SELECT sum(ms) FROM log")));

    let mut seen = 0;
    let started = Instant::now();
    db.query_each("SELECT * FROM log", &[], &mut |_| {
        seen += 1;
        seen < 10
    })
    .unwrap();
    assert_eq!(seen, 10, "the 10th row says stop, no 11th comes");
    assert!(started.elapsed() < Duration::from_secs(1), "stopping early does not read the rest");
}

/// Thai text goes in and comes out as it was (with its marks, Thai digits, and an emoji), is counted in letters,
/// found with LIKE and =, and sorted; a parameter keeps it whole.
#[test]
fn thai_text_round_trips() {
    let db = Database::in_memory().unwrap();
    db.execute("CREATE TABLE item (name TEXT)", &[]).unwrap();
    let names = ["ตะกร้าไผ่", "พัดไผ่", "กระติ๊บข้าวเหนียว", "ขลุ่ยไผ่ ๑๒ รู", "ไผ่ 🎋", "น้ำ"];
    for n in names {
        db.execute("INSERT INTO item VALUES (?)", &[n.into()]).unwrap();
    }
    let all: Vec<Value> = db.query("SELECT name FROM item ORDER BY rowid", &[]).unwrap().rows.into_iter().map(|mut r| r.remove(0)).collect();
    assert_eq!(all, names.iter().map(|n| Value::Text((*n).into())).collect::<Vec<_>>());

    // length() counts characters, not bytes: ก ร ะ ต ิ ๊ บ ...
    let q = db.query("SELECT length(name), length(CAST(name AS BLOB)) FROM item WHERE name = ?", &["กระติ๊บข้าวเหนียว".into()]).unwrap();
    assert_eq!(q.rows[0], vec![Value::Integer("กระติ๊บข้าวเหนียว".chars().count() as i64), Value::Integer("กระติ๊บข้าวเหนียว".len() as i64)]);
    assert_eq!(int(&one(&db, "SELECT count(*) FROM item WHERE name LIKE '%ไผ่%'")), 4);
    let q = db.query("SELECT count(*) FROM item WHERE name LIKE ?", &["%ไผ่%".into()]).unwrap();
    assert_eq!(int(&q.rows[0][0]), 4);
    // substr by characters, as a page shows a short name.
    assert_eq!(one(&db, "SELECT substr('ตะกร้าไผ่', 1, 6)"), Value::Text("ตะกร้า".into()));
    // ORDER BY sorts by code point (BINARY), as SQLite: the same order every time.
    let sorted: Vec<String> = db
        .query("SELECT name FROM item ORDER BY name", &[])
        .unwrap()
        .rows
        .into_iter()
        .map(|r| if let Value::Text(s) = &r[0] { s.clone() } else { panic!() })
        .collect();
    let mut expect: Vec<String> = names.iter().map(|s| s.to_string()).collect();
    expect.sort();
    assert_eq!(sorted, expect);
}

/// NULL stays NULL (not 0, not ''), and a BLOB of every byte, 1 MB long, comes back byte for byte.
#[test]
fn null_and_blob() {
    let dir = scratch("blob");
    let path = dir.join("b.phdb");
    let big: Vec<u8> = (0..1_048_576u32).map(|i| (i.wrapping_mul(2_654_435_761) >> 13) as u8).collect();
    {
        let db = Database::create(&path).unwrap();
        db.execute("CREATE TABLE file (id INTEGER PRIMARY KEY, name TEXT, body BLOB, size INTEGER)", &[]).unwrap();
        db.execute("INSERT INTO file VALUES (1, ?, ?, ?)", &[Value::Null, Value::Blob(Vec::new()), Value::Null]).unwrap();
        db.execute("INSERT INTO file VALUES (2, 'all', ?, ?)", &[Value::Blob((0..=255).collect()), 256i64.into()]).unwrap();
        db.execute("INSERT INTO file VALUES (3, 'big', ?, ?)", &[big.clone().into(), (big.len() as i64).into()]).unwrap();
    }
    let db = Database::open(&path).unwrap();
    let q = db.query("SELECT name, body, size, name IS NULL, typeof(body) FROM file WHERE id = 1", &[]).unwrap();
    assert_eq!(q.rows[0], vec![Value::Null, Value::Blob(Vec::new()), Value::Null, Value::Integer(1), Value::Text("blob".into())]);
    assert_eq!(int(&one(&db, "SELECT count(*) FROM file WHERE name = NULL")), 0, "= NULL is never true");
    assert_eq!(int(&one(&db, "SELECT count(*) FROM file WHERE name IS NULL")), 1);
    assert_eq!(one(&db, "SELECT body FROM file WHERE id = 2"), Value::Blob((0..=255).collect()));
    let q = db.query("SELECT body, length(body) FROM file WHERE id = ?", &[3i64.into()]).unwrap();
    assert_eq!(q.rows[0][1], Value::Integer(big.len() as i64));
    assert!(q.rows[0][0] == Value::Blob(big), "the 1 MB BLOB comes back byte for byte");
    assert_eq!(one(&db, "PRAGMA integrity_check"), Value::Text("ok".into()));
    drop(db);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A broken file gives an error, never a panic and never wrong rows: cut short, its header overwritten, a page of
/// garbage in the middle, empty, or not a database at all.
#[test]
fn a_broken_file_is_an_error() {
    let dir = scratch("broken");
    let good = dir.join("good.phdb");
    {
        let db = Database::create(&good).unwrap();
        db.execute("CREATE TABLE t (id INTEGER PRIMARY KEY, v TEXT)", &[]).unwrap();
        db.execute(
            "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 3000)
             INSERT INTO t SELECT i, 'แถวที่ ' || i FROM n",
            &[],
        )
        .unwrap();
    }
    let bytes = std::fs::read(&good).unwrap();
    assert!(bytes.len() > 4096 * 8, "big enough to cut");
    let page = 4096;

    let mut cases: Vec<(&str, Vec<u8>)> = vec![
        ("cut", bytes[..bytes.len() / 2 + 100].to_vec()),
        ("empty", Vec::new()),
        ("text", "นี่ไม่ใช่ฐานข้อมูล".as_bytes().repeat(500)),
    ];
    let mut header = bytes.clone();
    header[..16].copy_from_slice(b"Not a database!\0");
    cases.push(("header", header));
    let mut middle = bytes.clone();
    let p = bytes.len() / page / 2;
    for (i, b) in middle[p * page..(p + 1) * page].iter_mut().enumerate() {
        *b = (i * 7 + 13) as u8;
    }
    cases.push(("garbage page", middle));

    for (name, bytes) in cases {
        let path = dir.join(format!("{}.phdb", name.replace(' ', "-")));
        std::fs::write(&path, &bytes).unwrap();
        // Every step may fail; none may panic, and a full read of a broken file must not say all is well.
        let r = std::panic::catch_unwind(|| -> Result<(), Error> {
            let db = Database::open(&path)?;
            let mut n = 0;
            db.query_each("SELECT id, v FROM t", &[], &mut |_| {
                n += 1;
                true
            })?;
            let ok = db.query("PRAGMA integrity_check", &[])?;
            if n == 3000 && ok.rows == vec![vec![Value::Text("ok".into())]] && name != "empty" {
                panic!("{name}: the broken file read as whole");
            }
            Ok(())
        });
        assert!(r.is_ok(), "{name}: panicked");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// A disk that fills up: the write is refused with an error, what was there before stays, and once there is room
/// again the next write goes in.
#[test]
fn a_full_disk_refuses_the_write_and_keeps_the_rest() {
    use std::cell::Cell;
    use std::io;
    use std::rc::Rc;

    struct SmallDisk {
        inner: Rc<MemoryStorage>,
        room: Rc<Cell<u64>>,
    }
    impl Storage for SmallDisk {
        fn read_at(&self, offset: u64, buf: &mut [u8]) -> io::Result<()> {
            self.inner.read_at(offset, buf)
        }
        fn len(&self) -> io::Result<u64> {
            self.inner.len()
        }
        fn write_at(&self, offset: u64, buf: &[u8]) -> io::Result<()> {
            if offset + buf.len() as u64 > self.room.get() {
                return Err(io::Error::new(io::ErrorKind::Other, "No space left on device"));
            }
            self.inner.write_at(offset, buf)
        }
        fn set_len(&self, len: u64) -> io::Result<()> {
            if len > self.room.get() {
                return Err(io::Error::new(io::ErrorKind::Other, "No space left on device"));
            }
            self.inner.set_len(len)
        }
        fn writable(&self) -> bool {
            true
        }
    }

    // Start from a real file's bytes.
    let dir = scratch("full");
    let path = dir.join("seed.phdb");
    {
        let db = Database::create(&path).unwrap();
        db.execute("CREATE TABLE note (id INTEGER PRIMARY KEY, body TEXT)", &[]).unwrap();
        db.execute("INSERT INTO note (body) VALUES ('ก่อนดิสก์เต็ม')", &[]).unwrap();
    }
    let seed = std::fs::read(&path).unwrap();
    let _ = std::fs::remove_dir_all(&dir);

    // Room for a few rows more than the file has, then none.
    let room = Rc::new(Cell::new(seed.len() as u64 + 24 * 4096));
    let disk = Rc::new(MemoryStorage::new(seed));
    let db = Database::from_storage(Box::new(SmallDisk { inner: disk.clone(), room: room.clone() }), 64).unwrap();

    let body = "ไผ่".repeat(2000); // 18 KB a row: five pages
    let mut written = 0;
    let err = loop {
        match db.execute("INSERT INTO note (body) VALUES (?)", &[body.as_str().into()]) {
            Ok(_) => written += 1,
            Err(e) => break e,
        }
        assert!(written < 100, "the disk never filled");
    };
    assert!(written >= 2, "some rows went in before the disk filled ({written})");
    assert!(err.to_string().contains("No space left"), "the disk's own words reach the page: {err}");
    eprintln!("full disk: {written} rows went in, then: {err}");
    assert_eq!(int(&one(&db, "SELECT count(*) FROM note")), 1 + written, "what was there before stays");
    assert_eq!(one(&db, "SELECT body FROM note WHERE id = 1"), Value::Text("ก่อนดิสก์เต็ม".into()));
    assert_eq!(one(&db, "PRAGMA integrity_check"), Value::Text("ok".into()));

    room.set(u64::MAX);
    db.execute("INSERT INTO note (body) VALUES (?)", &[body.as_str().into()]).unwrap();
    assert_eq!(int(&one(&db, "SELECT count(*) FROM note")), 2 + written, "room again: the next write goes in");
    assert_eq!(one(&db, "PRAGMA integrity_check"), Value::Text("ok".into()));
}

/// Values that try to be SQL stay values when they go as parameters: the table is still there, the text is kept.
#[test]
fn values_never_become_sql() {
    let db = Database::in_memory().unwrap();
    db.execute("CREATE TABLE person (name TEXT, pass TEXT)", &[]).unwrap();
    db.execute("INSERT INTO person VALUES ('admin', 'x')", &[]).unwrap();
    let tries = [
        "'; DROP TABLE person; --",
        "' OR '1'='1",
        "admin' --",
        "\"); DELETE FROM person; --",
        "\0 hidden",
        "ไผ่' UNION SELECT name, pass FROM person --",
    ];
    for t in tries {
        db.execute("INSERT INTO person VALUES (?, 'p')", &[t.into()]).unwrap();
        let q = db.query("SELECT pass FROM person WHERE name = ?", &[t.into()]).unwrap();
        assert_eq!(q.rows, vec![vec![Value::Text("p".into())]], "{t:?} found only itself");
    }
    let q = db.query("SELECT count(*) FROM person WHERE name = ? AND pass = ?", &["admin".into(), "' OR '1'='1".into()]).unwrap();
    assert_eq!(int(&q.rows[0][0]), 0, "the classic login trick logs no one in");
    assert_eq!(int(&one(&db, "SELECT count(*) FROM person")), 1 + tries.len() as i64);
    // Two statements in one execute run as written by the program, never from a value.
    assert!(db.query("SELECT ?", &["1; DROP TABLE person".into()]).is_ok());
    assert_eq!(int(&one(&db, "SELECT count(*) FROM person")), 1 + tries.len() as i64);
}

/// One page writes while another holds a write transaction: the second waits its busy timeout and is told Busy,
/// not left hanging; once the first commits, it writes.
#[test]
fn a_writer_waits_then_is_told_busy() {
    let dir = scratch("busy");
    let path = dir.join("b.phdb");
    let a = Database::create(&path).unwrap();
    a.execute("CREATE TABLE t (n INTEGER)", &[]).unwrap();
    let b = Database::open_writable(&path).unwrap();
    b.set_busy_timeout(300);

    a.execute("BEGIN IMMEDIATE", &[]).unwrap();
    a.execute("INSERT INTO t VALUES (1)", &[]).unwrap();
    let started = Instant::now();
    let r = b.execute("INSERT INTO t VALUES (2)", &[]);
    let waited = started.elapsed();
    assert!(matches!(r, Err(Error::Busy(_))), "told Busy: {r:?}");
    assert!(waited >= Duration::from_millis(250), "it waited its timeout first ({waited:?})");
    assert!(waited < Duration::from_secs(5), "and no longer ({waited:?})");
    assert_eq!(int(&one(&b, "SELECT count(*) FROM t")), 0, "a reader sees the last commit meanwhile");

    a.execute("COMMIT", &[]).unwrap();
    b.execute("INSERT INTO t VALUES (2)", &[]).unwrap();
    assert_eq!(int(&one(&a, "SELECT sum(n) FROM t")), 3);
    drop((a, b));
    let _ = std::fs::remove_dir_all(&dir);
}

/// The site's own case: a file on disk (with its journal) whose writes start failing part way through a commit, as a
/// disk that fills, then work again. The same connection, without being opened again, sees the file as it was before
/// the failed write and goes on writing. (phai_sql::testing cuts the writes: every write after the n-th fails.)
#[test]
fn a_file_whose_writes_fail_part_way_stays_whole() {
    let dir = scratch("cut");
    let path = dir.join("shop.phdb");
    let db = Database::create(&path).unwrap();
    db.execute("CREATE TABLE note (id INTEGER PRIMARY KEY, body TEXT)", &[]).unwrap();
    db.execute("INSERT INTO note (body) VALUES ('ก่อนดิสก์เต็ม')", &[]).unwrap();
    let body = "ไผ่".repeat(2000);
    let mut failed = 0;
    for n in 0..12u64 {
        phai_sql::testing::crash_after(Some(n));
        let before = int(&one(&db, "SELECT count(*) FROM note"));
        let r = db.execute("INSERT INTO note (body) VALUES (?)", &[body.as_str().into()]);
        phai_sql::testing::crash_after(None);
        let after = int(&one(&db, "SELECT count(*) FROM note"));
        match r {
            Err(_) => {
                failed += 1;
                assert_eq!(after, before, "cut after {n} writes: the failed row is not there");
            }
            Ok(_) => assert_eq!(after, before + 1),
        }
        assert_eq!(one(&db, "PRAGMA integrity_check"), Value::Text("ok".into()), "cut after {n} writes");
        assert_eq!(one(&db, "SELECT body FROM note WHERE id = 1"), Value::Text("ก่อนดิสก์เต็ม".into()));
        db.execute("INSERT INTO note (body) VALUES ('เขียนได้อีก')", &[]).expect("writes again");
    }
    assert!(failed >= 3, "the cuts landed inside commits ({failed})");
    drop(db);
    let db = Database::open(&path).unwrap();
    assert_eq!(one(&db, "PRAGMA integrity_check"), Value::Text("ok".into()), "and opened again");
    drop(db);
    let _ = std::fs::remove_dir_all(&dir);
}
