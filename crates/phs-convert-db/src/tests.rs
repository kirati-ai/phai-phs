use super::*;

fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("phs-convert-db-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn opts() -> Options {
    Options { time_zone: Some(7 * 3600), replace: false, key: None, password: None }
}

fn rows(path: &Path, sql: &str) -> Vec<Vec<Value>> {
    Database::open(path).unwrap().query(sql, &[]).unwrap().rows
}

/// Values as MySQL's script writes them, and read back.
#[test]
fn values_written_as_mysql_takes_them() {
    assert_eq!(literal(&None, How::Text), "NULL");
    assert_eq!(literal(&Some("12.50".into()), How::Number), "12.50");
    assert_eq!(literal(&Some("1; DROP TABLE x".into()), How::Number), "'1; DROP TABLE x'", "not a number: quoted");
    assert_eq!(literal(&Some("00FF".into()), How::Bytes), "X'00FF'");
    assert_eq!(literal(&Some(String::new()), How::Bytes), "''");
    assert_eq!(quote("ไผ่'s \\ \0\n"), "'ไผ่\\'s \\\\ \\0\\n'");
    assert_eq!(how("DECIMAL"), How::Number);
    assert_eq!(how("longblob"), How::Bytes);
    assert_eq!(how("timestamp"), How::Text);
    assert!(generated("VIRTUAL GENERATED") && generated("STORED GENERATED") && generated("PERSISTENT"));
    assert!(!generated("DEFAULT_GENERATED") && !generated("DEFAULT_GENERATED on update CURRENT_TIMESTAMP") && !generated("auto_increment"));
}

/// A dump (mysqldump's form, MySQL's words phai-sql's import takes) made a file; all or nothing.
#[test]
fn a_dump_made_a_file() {
    let d = dir("dump");
    let dump = d.join("shop.sql");
    std::fs::write(
        &dump,
        "-- MySQL dump 10.13\n/*!40101 SET NAMES utf8mb4 */;\nSET time_zone = '+00:00';\n\
         CREATE TABLE `customer` (\n  `id` int NOT NULL AUTO_INCREMENT,\n  `name` varchar(100) NOT NULL,\n  `credit` decimal(12,2) DEFAULT '0.00',\n  `seen` timestamp NULL DEFAULT NULL,\n  PRIMARY KEY (`id`)\n) ENGINE=InnoDB AUTO_INCREMENT=3 DEFAULT CHARSET=utf8mb4;\n\
         LOCK TABLES `customer` WRITE;\nINSERT INTO `customer` VALUES (1,'ร้านไผ่ทอง','1250.50','2026-12-13 03:00:00'),(2,'O\\'Neil',NULL,NULL);\nUNLOCK TABLES;\n\
         DELIMITER ;;\nCREATE DEFINER=`root`@`localhost` PROCEDURE `close_day`()\nBEGIN\n  UPDATE customer SET credit = 0;\nEND ;;\nDELIMITER ;\n",
    )
    .unwrap();
    let to = d.join("data/shop.phdb");
    let r = convert(&Source::Dump(dump.clone()), &to, &opts(), &mut |_| {});
    // phai-sql refuses a procedure: nothing written, said
    let e = r.unwrap_err();
    assert!(!to.exists() && !PathBuf::from(format!("{}.part", to.display())).exists(), "{e}");
    // without it: made
    let text = std::fs::read_to_string(&dump).unwrap();
    let cut = text.find("DELIMITER ;;").unwrap();
    std::fs::write(&dump, &text[..cut]).unwrap();
    let r = convert(&Source::Dump(dump.clone()), &to, &opts(), &mut |_| {}).unwrap();
    assert_eq!(r.tables, vec![("customer".to_string(), 2, None)]);
    let got = rows(&to, "SELECT name, credit, seen FROM customer ORDER BY id");
    assert_eq!(got[0][0], Value::Text("ร้านไผ่ทอง".into()));
    assert_eq!(got[0][1], Value::Real(1250.5));
    assert_eq!(got[0][2], Value::Text("2026-12-13 10:00:00".into()), "the dump's UTC in the file's +07:00");
    assert_eq!(got[1][0], Value::Text("O'Neil".into()));
    // the file there: refused, unless replaced
    assert!(convert(&Source::Dump(dump.clone()), &to, &opts(), &mut |_| {}).unwrap_err().contains("--replace"));
    assert!(convert(&Source::Dump(dump.clone()), &to, &Options { replace: true, ..opts() }, &mut |_| {}).is_ok());
    // with a key: the file encrypted, read only with it
    let locked = d.join("locked.phdb");
    convert(&Source::Dump(dump.clone()), &locked, &Options { key: Some("ไผ่ key 1".into()), ..opts() }, &mut |_| {}).unwrap();
    assert!(Database::open(&locked).and_then(|db| db.query("SELECT * FROM customer", &[])).is_err(), "not read without the key");
    let db = Database::open_encrypted(&locked, &Key::Password("ไผ่ key 1".into())).unwrap();
    assert_eq!(db.query("SELECT name FROM customer WHERE id = 1", &[]).unwrap().rows, vec![vec![Value::Text("ร้านไผ่ทอง".into())]]);
    drop(db);
    // a procedure in a dump is found with its code, to be shown
    let looks = routines_in_dump(&text);
    assert_eq!(looks.len(), 1, "{looks:?}");
    assert!(looks[0].code.contains("UPDATE customer SET credit = 0") && looks[0].what.starts_with("procedure"), "{looks:?}");
    let _ = std::fs::remove_dir_all(d);
}

/// A running MySQL read in one snapshot and made a file, every row checked: needs
/// PHS_TEST_PASSWORD (user phs_test on 127.0.0.1:3306, database phs_test); its tables are
/// pcdb_* and are dropped after.
#[test]
fn a_server_made_a_file() {
    let Ok(pw) = std::env::var("PHS_TEST_PASSWORD") else { return };
    let url = "mysql://phs_test@127.0.0.1:3306/phs_test";
    let mut c = phai_data::Connection::from_url(url).unwrap();
    c.password = pw.clone();
    let mut s = c.session().unwrap();
    let drop_all = |s: &mut phai_data::Session| {
        for v in ["pcdb_v2", "pcdb_v1"] {
            s.execute(&format!("DROP VIEW IF EXISTS {v}"), &[]).unwrap();
        }
        for t in ["pcdb_line", "pcdb_doc", "pcdb_big"] {
            s.execute(&format!("DROP TABLE IF EXISTS {t}"), &[]).unwrap();
        }
    };
    drop_all(&mut s);
    s.execute("SET time_zone = '+07:00'", &[]).unwrap();
    s.execute("CREATE TABLE pcdb_doc (id INT NOT NULL AUTO_INCREMENT PRIMARY KEY, nbr VARCHAR(20) NOT NULL UNIQUE, total DECIMAL(15,2) NOT NULL DEFAULT 0, made TIMESTAMP NULL DEFAULT CURRENT_TIMESTAMP, flag BIT(1) NOT NULL DEFAULT b'0', pic BLOB, note TEXT, kind ENUM('IV','CN') NOT NULL DEFAULT 'IV', twice DECIMAL(16,2) AS (total * 2) STORED) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4", &[]).unwrap();
    s.execute("CREATE TABLE pcdb_line (id INT NOT NULL AUTO_INCREMENT PRIMARY KEY, doc_id INT NOT NULL, item VARCHAR(50), qty DECIMAL(12,3), KEY (doc_id), CONSTRAINT pcdb_fk FOREIGN KEY (doc_id) REFERENCES pcdb_doc (id)) ENGINE=InnoDB", &[]).unwrap();
    s.execute("CREATE TABLE pcdb_big (id INT NOT NULL PRIMARY KEY, v VARCHAR(40))", &[]).unwrap();
    s.execute("INSERT INTO pcdb_doc (nbr, total, made, flag, pic, note, kind) VALUES ('IV-0001', 1250.50, '2026-12-13 10:00:00', b'1', X'00FF10', 'ไผ่ \\'quote\\' back\\\\slash\nnew line', 'IV'), ('CN-0001', -0.05, NULL, b'0', NULL, NULL, 'CN')", &[]).unwrap();
    s.execute("INSERT INTO pcdb_line (doc_id, item, qty) VALUES (1, 'ไม้ไผ่', 3.5), (1, NULL, 0.125), (2, 'คืน', -1)", &[]).unwrap();
    // more rows than one INSERT holds
    let many: Vec<String> = (1..=1234).map(|i| format!("({i}, 'แถว {i}')")).collect();
    s.execute(&format!("INSERT INTO pcdb_big VALUES {}", many.join(",")), &[]).unwrap();
    s.execute("CREATE VIEW pcdb_v1 AS SELECT d.nbr, SUM(l.qty) AS q FROM pcdb_doc d JOIN pcdb_line l ON l.doc_id = d.id GROUP BY d.nbr", &[]).unwrap();
    s.execute("CREATE VIEW pcdb_v2 AS SELECT nbr FROM pcdb_v1 WHERE q > 0", &[]).unwrap();
    let d = dir("server");
    let to = d.join("shop.phdb");
    let o = Options { password: Some(pw), ..opts() };
    let r = convert(&Source::Server(url.into()), &to, &o, &mut |_| {});
    // the test's tables gone from the server whatever happened
    drop_all(&mut s);
    let r = r.unwrap();
    for t in ["pcdb_doc", "pcdb_line", "pcdb_big"] {
        let (_, n, read) = r.tables.iter().find(|x| x.0 == t).unwrap();
        assert_eq!(Some(*n), *read, "{t}");
    }
    assert_eq!(r.tables.iter().find(|x| x.0 == "pcdb_big").unwrap().1, 1234);
    assert!(r.views.contains(&"pcdb_v1".to_string()) && r.views.contains(&"pcdb_v2".to_string()), "a view on a view: {:?} {:?}", r.views, r.look);
    assert_eq!(r.foreign_key_problems, 0);
    let got = rows(&to, "SELECT nbr, total, made, flag, hex(pic), note, kind, twice FROM pcdb_doc ORDER BY id");
    assert_eq!(got[0][0], Value::Text("IV-0001".into()));
    assert_eq!(got[0][1], Value::Real(1250.5));
    assert_eq!(got[0][2], Value::Text("2026-12-13 10:00:00".into()), "a TIMESTAMP as it was, in +07:00");
    assert_eq!(got[0][3], Value::Integer(1));
    assert_eq!(got[0][4], Value::Text("00FF10".into()));
    assert_eq!(got[0][5], Value::Text("ไผ่ 'quote' back\\slash\nnew line".into()));
    assert_eq!(got[0][6], Value::Text("IV".into()));
    assert!(matches!(got[0][7], Value::Integer(2501)) || got[0][7] == Value::Real(2501.0), "the generated column computed by phai-sql: {:?}", got[0][7]);
    assert_eq!(got[1][1], Value::Real(-0.05));
    assert_eq!(got[1][2], Value::Null);
    let lines = rows(&to, "SELECT item, qty FROM pcdb_line ORDER BY id");
    assert_eq!(lines[1], vec![Value::Null, Value::Real(0.125)]);
    let v = rows(&to, "SELECT nbr FROM pcdb_v2 ORDER BY nbr");
    assert_eq!(v, vec![vec![Value::Text("IV-0001".into())]]);
    let _ = std::fs::remove_dir_all(d);
}

