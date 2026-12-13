//! `phs convert-db`: a MySQL or MariaDB database made a phai-sql file (Phai Studio's
//! docs/phs_blueprint.md พ4 ก2), from a running server (`mysql://user@host/db`, the password in
//! `PHS_DB_PASSWORD`) or from a dump (mysqldump's, phpMyAdmin's `.sql`). Nothing is translated here:
//! phai-sql's own import does it (`phai_sql::server::import_mysql`, the same translation its MySQL
//! server makes), so a site's MySQL and phai-sql agree in one place. This reads the server, writes
//! what it read as the script mysqldump would, a part at a time, and checks the rows after.
//!
//! What if: the database is written while it is read (one consistent snapshot, InnoDB's); a table of
//! millions of rows (read one row at a time, written in parts of [`PART`] bytes: never the whole
//! table in memory); BLOBs and binary (`HEX`, written `X'..'`); BIT (as a number); TIMESTAMPs
//! (read and written in the zone the file is served in, so none moves); NULL; Thai and any UTF-8;
//! a quote, a backslash, NUL in a value; generated columns (left to phai-sql to compute); views on
//! views (made in the order they can be); triggers; stored procedures, functions and events
//! (phai-sql has none: each said with its code, for a person to look at); a dump in TIS-620; the
//! file there already (refused unless replaced); a failure part way (nothing left: the file is
//! written beside, as `.part`, and named only when whole); a password never on the command line.

#![forbid(unsafe_code)]

use std::path::{Path, PathBuf};

use phai_sql::server::{import_mysql, set_database_time_zone};
use phai_sql::{Database, Key, Value};

/// How much script is given to phai-sql's import at once.
pub const PART: usize = 8 * 1024 * 1024;
/// Rows in one INSERT.
pub const ROWS_PER_INSERT: usize = 500;

/// Where the database comes from.
#[derive(Clone, Debug, PartialEq)]
pub enum Source {
    /// A dump: mysqldump's or phpMyAdmin's script.
    Dump(PathBuf),
    /// A running server: `mysql://user@host:port/database` (or `mariadb://`).
    Server(String),
}

impl Source {
    pub fn from_arg(arg: &str) -> Source {
        let lower = arg.to_ascii_lowercase();
        if lower.starts_with("mysql://") || lower.starts_with("mariadb://") {
            Source::Server(arg.to_string())
        } else {
            Source::Dump(PathBuf::from(arg))
        }
    }
}

/// Something a person must look at: what, and its code.
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    pub what: String,
    pub code: String,
}

/// What a conversion did.
#[derive(Clone, Debug, Default)]
pub struct Report {
    /// Each table and its rows in the file (and, from a server, as read there).
    pub tables: Vec<(String, u64, Option<u64>)>,
    pub views: Vec<String>,
    pub triggers: Vec<String>,
    /// What phai-sql's import left out (`SET NAMES`, `LOCK TABLES`...), once each.
    pub skipped: Vec<String>,
    /// What a person must look at, with its code.
    pub look: Vec<Look>,
    /// Rows whose foreign key points at nothing.
    pub foreign_key_problems: u64,
    pub file: PathBuf,
}

impl Report {
    /// The tables whose rows are not as many as were read.
    pub fn short(&self) -> Vec<&(String, u64, Option<u64>)> {
        self.tables.iter().filter(|(_, n, read)| read.is_some_and(|r| r != *n)).collect()
    }
}

/// The settings of one conversion.
#[derive(Clone, Debug)]
pub struct Options {
    /// Seconds east of UTC the file is served in (TIMESTAMPs are kept in it); None: this computer's.
    pub time_zone: Option<i32>,
    /// A file there already is replaced (else refused).
    pub replace: bool,
    /// The file encrypted with this key (as a site's `db_key`).
    pub key: Option<String>,
    /// The server's password, when the address has none (from `PHS_DB_PASSWORD`).
    pub password: Option<String>,
}

/// Makes `to` (a `.phdb` file) from `from`; `say` hears what is being done.
pub fn convert(from: &Source, to: &Path, o: &Options, say: &mut dyn FnMut(&str)) -> Result<Report, String> {
    if to.exists() && !o.replace {
        return Err(format!("{}: มีอยู่แล้ว / is there already (--replace to replace it)", to.display()));
    }
    if let Some(dir) = to.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    // written beside, named only when whole
    let part = PathBuf::from(format!("{}.part", to.display()));
    remove_db(&part);
    let zone = o.time_zone.unwrap_or_else(phai_sql::server::system_time_zone);
    let result = (|| {
        let db = match &o.key {
            Some(k) => Database::create_encrypted(&part, &Key::Password(k.clone())),
            None => Database::create(&part),
        }
        .map_err(|e| format!("{}: {e}", part.display()))?;
        db.execute("PRAGMA journal_mode = WAL", &[]).map_err(|e| e.to_string())?;
        set_database_time_zone(&db, zone).map_err(|e| e.to_string())?;
        let mut r = match from {
            Source::Dump(path) => from_dump(&db, path, zone, say)?,
            Source::Server(url) => from_server(&db, url, o.password.as_deref(), zone, say)?,
        };
        // every table's rows, counted in the file
        let tables: Vec<String> = db.tables().into_iter().map(|t| t.name).filter(|n| !phai_sql::server::is_internal_table(n)).collect();
        let mut counted = Vec::new();
        for t in tables {
            let n = count(&db, &t)?;
            let read = r.tables.iter().find(|(name, _, _)| *name == t).and_then(|(_, _, read)| *read);
            counted.push((t, n, read));
        }
        r.tables = counted;
        r.foreign_key_problems = db.query("PRAGMA foreign_key_check", &[]).map(|q| q.rows.len() as u64).unwrap_or(0);
        db.execute("PRAGMA wal_checkpoint(TRUNCATE)", &[]).map_err(|e| e.to_string())?;
        Ok(r)
    })();
    match result {
        Ok(mut r) => {
            if to.exists() {
                remove_db(to);
            }
            std::fs::rename(&part, to).map_err(|e| format!("{}: {e}", to.display()))?;
            for ext in ["-wal", "-shm"] {
                let _ = std::fs::remove_file(format!("{}{ext}", part.display()));
            }
            r.file = to.to_path_buf();
            Ok(r)
        }
        Err(e) => {
            remove_db(&part);
            Err(e)
        }
    }
}

fn remove_db(path: &Path) {
    for ext in ["", "-wal", "-shm", "-journal"] {
        let _ = std::fs::remove_file(format!("{}{ext}", path.display()));
    }
}

fn count(db: &Database, table: &str) -> Result<u64, String> {
    let q = db.query(&format!("SELECT COUNT(*) FROM \"{}\"", table.replace('"', "\"\"")), &[]).map_err(|e| format!("{table}: {e}"))?;
    Ok(match q.rows.first().and_then(|r| r.first()) {
        Some(Value::Integer(n)) => *n as u64,
        _ => 0,
    })
}

/// A dump, given to phai-sql's import whole (one transaction: all of it or nothing).
fn from_dump(db: &Database, path: &Path, zone: i32, say: &mut dyn FnMut(&str)) -> Result<Report, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let (text, tis) = phs_convert::text_of(&bytes);
    if tis {
        say("ไฟล์เป็น TIS-620 อ่านเป็นไทยแล้ว / the dump is TIS-620, read as Thai");
    }
    say(&format!("นำเข้า / importing {} ({} bytes)", path.display(), bytes.len()));
    let r = import_mysql(db, &text, zone).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut out = Report { skipped: r.skipped, ..Default::default() };
    out.tables = r.tables.into_iter().map(|t| (t, 0, None)).collect();
    out.look = routines_in_dump(&text);
    Ok(out)
}

/// A dump's stored procedures, functions and events: phai-sql has none, so each is shown with
/// its code (from `CREATE` to its `END`, as the dump wrote it).
fn routines_in_dump(text: &str) -> Vec<Look> {
    let upper = text.to_ascii_uppercase();
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(i) = upper[from..].find("CREATE").map(|i| i + from) {
        from = i + 6;
        // CREATE [DEFINER=`a`@`b`] PROCEDURE|FUNCTION|EVENT
        let mut rest = upper[i + 6..].trim_start();
        if let Some(d) = rest.strip_prefix("DEFINER") {
            let skip = d.find(char::is_whitespace).unwrap_or(d.len());
            rest = d[skip..].trim_start();
        }
        let Some(kind) = ["PROCEDURE", "FUNCTION", "EVENT"].into_iter().find(|k| rest.starts_with(k) && rest[k.len()..].starts_with(char::is_whitespace)) else { continue };
        let end = ["\nDELIMITER", ";;", "END$$", "END //"].iter().filter_map(|e| upper[i..].find(e).map(|x| i + x + if e.starts_with("END") { 3 } else { 0 })).min().unwrap_or(upper.len().min(i + 2000));
        out.push(Look { what: format!("{} (phai-sql ไม่มี / phai-sql has none)", kind.to_ascii_lowercase()), code: text[i..end].trim().to_string() });
        from = end.max(from);
    }
    out
}

/// A column as the rows are written.
#[derive(Clone, Debug)]
struct Col {
    name: String,
    /// How it is read and written.
    how: How,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum How {
    /// A number, written as read.
    Number,
    /// Bytes: read as HEX, written X'..'.
    Bytes,
    /// BIT: read as a number.
    Bit,
    /// Words: written quoted.
    Text,
}

fn how(data_type: &str) -> How {
    match data_type.to_ascii_lowercase().as_str() {
        "tinyint" | "smallint" | "mediumint" | "int" | "integer" | "bigint" | "decimal" | "numeric" | "float" | "double" | "real" | "year" => How::Number,
        "blob" | "tinyblob" | "mediumblob" | "longblob" | "binary" | "varbinary" | "geometry" | "point" | "linestring" | "polygon" | "multipoint" | "multilinestring" | "multipolygon" | "geometrycollection" => How::Bytes,
        "bit" => How::Bit,
        _ => How::Text,
    }
}

/// A generated column, by its EXTRA in information_schema: MySQL's `VIRTUAL GENERATED` and
/// `STORED GENERATED`, MariaDB's `PERSISTENT`; not MySQL 8's `DEFAULT_GENERATED`, which only
/// says the default is an expression (`DEFAULT CURRENT_TIMESTAMP`): that column's values are read.
fn generated(extra: &str) -> bool {
    let e = extra.to_ascii_uppercase();
    e.split_whitespace().any(|w| matches!(w, "VIRTUAL" | "STORED" | "PERSISTENT"))
}

/// `name` quoted as MySQL takes it.
fn tick(name: &str) -> String {
    format!("`{}`", name.replace('`', "``"))
}

/// A value as MySQL's script writes it.
fn literal(v: &Option<String>, how: How) -> String {
    let Some(v) = v else { return "NULL".into() };
    match how {
        // a number as read; anything else in it (never from a number column) quoted, not trusted
        How::Number | How::Bit if !v.is_empty() && v.bytes().all(|c| c.is_ascii_digit() || b"+-.eE".contains(&c)) => v.clone(),
        How::Bytes if v.is_empty() => "''".into(),
        How::Bytes if v.bytes().all(|c| c.is_ascii_hexdigit()) => format!("X'{v}'"),
        _ => quote(v),
    }
}

/// `'...'` with MySQL's escapes.
pub fn quote(v: &str) -> String {
    let mut o = String::with_capacity(v.len() + 2);
    o.push('\'');
    for c in v.chars() {
        match c {
            '\\' => o.push_str("\\\\"),
            '\'' => o.push_str("\\'"),
            '\0' => o.push_str("\\0"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\x1a' => o.push_str("\\Z"),
            c => o.push(c),
        }
    }
    o.push('\'');
    o
}

/// The script given to phai-sql a part at a time.
struct Script<'a> {
    db: &'a Database,
    zone: i32,
    text: String,
    skipped: Vec<String>,
}

impl Script<'_> {
    fn head(zone: i32) -> String {
        // the rows are read in the file's zone, so the script says it: no TIMESTAMP moves
        format!("SET time_zone = '{}';\n", phai_sql::server::time_zone_text(zone))
    }

    fn push(&mut self, s: &str) -> Result<(), String> {
        self.text.push_str(s);
        if self.text.len() >= PART {
            self.flush()?;
        }
        Ok(())
    }

    fn flush(&mut self) -> Result<(), String> {
        if self.text.trim().is_empty() {
            return Ok(());
        }
        let script = format!("{}{}", Self::head(self.zone), std::mem::take(&mut self.text));
        let r = import_mysql(self.db, &script, self.zone).map_err(|e| e.to_string())?;
        for s in r.skipped {
            if !self.skipped.contains(&s) && !s.to_ascii_uppercase().contains("TIME_ZONE") {
                self.skipped.push(s);
            }
        }
        Ok(())
    }
}

fn first(rows: &phai_data::Rows, col: usize) -> Vec<String> {
    rows.rows.iter().map(|r| r.get(col).cloned().flatten().unwrap_or_default()).collect()
}

/// A running server, read in one snapshot and written a part at a time.
fn from_server(db: &Database, url: &str, password: Option<&str>, zone: i32, say: &mut dyn FnMut(&str)) -> Result<Report, String> {
    let mut c = phai_data::Connection::from_url(url)?;
    if c.kind != phai_data::Kind::MySql {
        return Err(format!("{url}: phs convert-db อ่าน MySQL และ MariaDB / reads MySQL and MariaDB"));
    }
    if c.database.is_empty() {
        return Err(format!("{url}: บอกชื่อฐานข้อมูลด้วย / name the database: mysql://user@host/database"));
    }
    if c.password.is_empty() {
        if let Some(p) = password {
            c.password = p.to_string();
        }
    }
    let mut s = c.session()?;
    say(&format!("ต่อ / connected: {}@{}:{}/{}", c.user, c.host, c.port, c.database));
    // sent as written (phai-data's text): MySQL will not prepare a snapshot's start
    s.text(&format!("SET time_zone = '{}'", phai_sql::server::time_zone_text(zone)))?;
    s.text("SET NAMES utf8mb4")?;
    // one snapshot: what is written while this reads is not half seen
    s.text("SET SESSION TRANSACTION ISOLATION LEVEL REPEATABLE READ")?;
    s.text("START TRANSACTION WITH CONSISTENT SNAPSHOT")?;
    let list = s.rows("SELECT TABLE_NAME, TABLE_TYPE FROM information_schema.TABLES WHERE TABLE_SCHEMA = DATABASE() ORDER BY TABLE_NAME", &[])?;
    let tables: Vec<String> = list.rows.iter().filter(|r| r.get(1).cloned().flatten().as_deref() == Some("BASE TABLE")).map(|r| r[0].clone().unwrap_or_default()).collect();
    let views: Vec<String> = list.rows.iter().filter(|r| r.get(1).cloned().flatten().as_deref() == Some("VIEW")).map(|r| r[0].clone().unwrap_or_default()).collect();
    // how many rows, about (InnoDB's own estimate): how far it is and about how long is left
    let about = s.rows("SELECT SUM(TABLE_ROWS) FROM information_schema.TABLES WHERE TABLE_SCHEMA = DATABASE() AND TABLE_TYPE = 'BASE TABLE'", &[])?;
    let about: u64 = about.rows.first().and_then(|r| r.first().cloned().flatten()).and_then(|n| n.parse().ok()).unwrap_or(0);
    let mut progress = phs_convert::clock::Progress::new(about, phai_sql::server::system_time_zone());
    let cols = s.rows("SELECT TABLE_NAME, COLUMN_NAME, DATA_TYPE, EXTRA FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = DATABASE() ORDER BY TABLE_NAME, ORDINAL_POSITION", &[])?;
    let mut script = Script { db, zone, text: String::new(), skipped: Vec::new() };
    let mut report = Report::default();
    for t in &tables {
        let create = s.text(&format!("SHOW CREATE TABLE {}", tick(t)))?;
        let ddl = create.rows.first().and_then(|r| r.get(1).cloned().flatten()).ok_or_else(|| format!("{t}: SHOW CREATE TABLE gave nothing"))?;
        script.push(&format!("{ddl};\n"))?;
        // the columns written: not the generated ones, which phai-sql computes
        let cs: Vec<Col> = cols
            .rows
            .iter()
            .filter(|r| r.first().cloned().flatten().as_deref() == Some(t.as_str()))
            .filter(|r| !generated(&r.get(3).cloned().flatten().unwrap_or_default()))
            .map(|r| Col { name: r[1].clone().unwrap_or_default(), how: how(&r[2].clone().unwrap_or_default()) })
            .collect();
        if cs.is_empty() {
            report.tables.push((t.clone(), 0, Some(0)));
            continue;
        }
        let select: Vec<String> = cs
            .iter()
            .map(|c| match c.how {
                How::Bytes => format!("HEX({})", tick(&c.name)),
                How::Bit => format!("CAST({} AS UNSIGNED)", tick(&c.name)),
                _ => tick(&c.name),
            })
            .collect();
        let insert = format!("INSERT INTO {} ({}) VALUES\n", tick(t), cs.iter().map(|c| tick(&c.name)).collect::<Vec<_>>().join(","));
        say(&format!("  {t}"));
        let mut rows_read = 0u64;
        let mut in_insert = 0usize;
        let mut failed: Option<String> = None;
        let sql = format!("SELECT {} FROM {}", select.join(", "), tick(t));
        {
            let mut sink = |_: &[String], row: Vec<Option<String>>| -> bool {
                let values: Vec<String> = row.iter().zip(&cs).map(|(v, c)| literal(v, c.how)).collect();
                let mut piece = String::new();
                if in_insert == 0 {
                    piece.push_str(&insert);
                } else {
                    piece.push_str(",\n");
                }
                piece.push('(');
                piece.push_str(&values.join(","));
                piece.push(')');
                in_insert += 1;
                rows_read += 1;
                if let Some(line) = progress.step(1) {
                    say(&line);
                }
                let close = in_insert >= ROWS_PER_INSERT;
                if close {
                    piece.push_str(";\n");
                    in_insert = 0;
                }
                // a part given to phai-sql only after a whole INSERT
                script.text.push_str(&piece);
                if close && script.text.len() >= PART {
                    if let Err(e) = script.flush() {
                        failed = Some(e);
                        return false;
                    }
                }
                true
            };
            s.each(&sql, &[], &mut sink)?;
        }
        if let Some(e) = failed {
            return Err(format!("{t}: {e}"));
        }
        if in_insert > 0 {
            script.push(";\n")?;
        }
        report.tables.push((t.clone(), 0, Some(rows_read)));
    }
    script.flush()?;
    // views: each when what it reads is there (a view on a view after it)
    let mut waiting: Vec<(String, String)> = Vec::new();
    for v in &views {
        let r = s.text(&format!("SHOW CREATE VIEW {}", tick(v)))?;
        let ddl = r.rows.first().and_then(|r| r.get(1).cloned().flatten()).unwrap_or_default();
        waiting.push((v.clone(), ddl));
    }
    let mut last_error = String::new();
    while !waiting.is_empty() {
        let before = waiting.len();
        let mut still = Vec::new();
        for (v, ddl) in waiting {
            match import_mysql(db, &format!("{}{ddl};\n", Script::head(zone)), zone) {
                Ok(_) => report.views.push(v),
                Err(e) => {
                    last_error = format!("{v}: {e}");
                    still.push((v, ddl));
                }
            }
        }
        waiting = still;
        if waiting.len() == before {
            for (v, ddl) in &waiting {
                report.look.push(Look { what: format!("view {v}: phai-sql ไม่รับ / not taken ({last_error})"), code: ddl.clone() });
            }
            break;
        }
    }
    // triggers, after the rows (as mysqldump puts them)
    let trig = s.rows("SELECT TRIGGER_NAME FROM information_schema.TRIGGERS WHERE TRIGGER_SCHEMA = DATABASE() ORDER BY EVENT_OBJECT_TABLE, ACTION_ORDER", &[])?;
    for name in first(&trig, 0) {
        let r = s.text(&format!("SHOW CREATE TRIGGER {}", tick(&name)))?;
        let ddl = r.rows.first().and_then(|r| r.get(2).cloned().flatten()).unwrap_or_default();
        match import_mysql(db, &format!("{}DELIMITER ;;\n{ddl};;\nDELIMITER ;\n", Script::head(zone)), zone) {
            Ok(_) => report.triggers.push(name),
            Err(e) => report.look.push(Look { what: format!("trigger {name}: phai-sql ไม่รับ / not taken ({e})"), code: ddl }),
        }
    }
    // procedures, functions, events: phai-sql has none; each shown for a person
    let routines = s.rows("SELECT ROUTINE_TYPE, ROUTINE_NAME, ROUTINE_DEFINITION FROM information_schema.ROUTINES WHERE ROUTINE_SCHEMA = DATABASE() ORDER BY ROUTINE_NAME", &[])?;
    for r in &routines.rows {
        let kind = r.first().cloned().flatten().unwrap_or_default().to_ascii_lowercase();
        let name = r.get(1).cloned().flatten().unwrap_or_default();
        report.look.push(Look { what: format!("{kind} {name}: phai-sql ไม่มี / phai-sql has none"), code: r.get(2).cloned().flatten().unwrap_or_default() });
    }
    if let Ok(events) = s.rows("SELECT EVENT_NAME, EVENT_DEFINITION FROM information_schema.EVENTS WHERE EVENT_SCHEMA = DATABASE()", &[]) {
        for r in &events.rows {
            report.look.push(Look { what: format!("event {}: phai-sql ไม่มี / phai-sql has none", r.first().cloned().flatten().unwrap_or_default()), code: r.get(1).cloned().flatten().unwrap_or_default() });
        }
    }
    let _ = s.text("COMMIT");
    report.skipped = script.skipped;
    Ok(report)
}

#[cfg(test)]
mod tests;
