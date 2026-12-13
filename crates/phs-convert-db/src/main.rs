//! `phs-convert-db SOURCE FILE.phdb [--time-zone +07:00] [--replace]`: a MySQL / MariaDB database
//! (a running server `mysql://user@host/db`, or a dump `.sql`) made a phai-sql file. `phs
//! convert-db` runs this. The server's password from `PHS_DB_PASSWORD`, never on the command line;
//! the file encrypted when `PHS_DB_KEY` is set (as a site's `db_key`).

use std::path::Path;
use std::process::ExitCode;

use phs_convert_db::{convert, Options, Source};

const USAGE: &str = "phs convert-db SOURCE FILE.phdb [--time-zone +07:00] [--replace]
  SOURCE: mysql://user@host[:port]/database (รหัสผ่านใน PHS_DB_PASSWORD / the password in PHS_DB_PASSWORD)
          หรือ / or a dump: mysqldump's or phpMyAdmin's .sql
  PHS_DB_KEY: เข้ารหัสไฟล์ด้วยกุญแจนี้ / the file encrypted with this key (a site's db_key)
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let value = |f: &str| args.iter().position(|a| a == f).and_then(|i| args.get(i + 1)).cloned();
    let mut words = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--time-zone" {
            i += 2;
            continue;
        }
        if !args[i].starts_with("--") {
            words.push(args[i].clone());
        }
        i += 1;
    }
    let (Some(from), Some(to)) = (words.first(), words.get(1)) else {
        eprint!("{USAGE}");
        return ExitCode::from(2);
    };
    let time_zone = match value("--time-zone") {
        Some(z) => match phai_sql::server::parse_time_zone(&z) {
            Some(z) => Some(z),
            None => {
                eprintln!("--time-zone {z}: เช่น / such as +07:00 or UTC");
                return ExitCode::from(2);
            }
        },
        None => None,
    };
    let source = Source::from_arg(from);
    if let Source::Server(url) = &source {
        // a password written in the address is seen by every program that lists processes
        if url.split_once("://").and_then(|(_, r)| r.rsplit_once('@')).is_some_and(|(login, _)| login.contains(':')) {
            eprintln!("phs convert-db: อย่าใส่รหัสผ่านในที่อยู่ ใส่ใน PHS_DB_PASSWORD / keep the password out of the address: PHS_DB_PASSWORD");
            return ExitCode::from(2);
        }
    }
    let o = Options {
        time_zone,
        replace: args.iter().any(|a| a == "--replace"),
        key: std::env::var("PHS_DB_KEY").ok().filter(|k| !k.is_empty()),
        password: std::env::var("PHS_DB_PASSWORD").ok(),
    };
    let started = std::time::Instant::now();
    match convert(&source, Path::new(to), &o, &mut |s| eprintln!("phs convert-db: {s}")) {
        Ok(r) => {
            let rows: u64 = r.tables.iter().map(|t| t.1).sum();
            println!("{}: {} ตาราง / tables, {rows} แถว / rows, {} view, {} trigger", r.file.display(), r.tables.len(), r.views.len(), r.triggers.len());
            println!("  {}", phs_convert::clock::done(started, phai_sql::server::system_time_zone()));
            for (t, n, read) in &r.tables {
                match read {
                    Some(m) if m != n => println!("  {t}: {n} แถว แต่อ่านมา {m} / rows, read {m}  <-- ไม่ตรง / not the same"),
                    _ => println!("  {t}: {n}"),
                }
            }
            for s in &r.skipped {
                println!("  ข้าม / left out: {s}");
            }
            if r.foreign_key_problems > 0 {
                println!("  {} แถวชี้ไปที่ไม่มีผ่าน foreign key / rows point at nothing through a foreign key", r.foreign_key_problems);
            }
            if !r.look.is_empty() {
                println!("\nจุดนี้ต้องดู / to look at ({}):", r.look.len());
                for l in &r.look {
                    println!("  {}", l.what);
                    for line in l.code.lines().take(12) {
                        println!("      {line}");
                    }
                }
            }
            if r.short().is_empty() {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        Err(e) => {
            eprintln!("phs convert-db: {e}");
            eprintln!("phs convert-db: ไม่ได้เขียนอะไร / nothing written");
            ExitCode::from(1)
        }
    }
}
