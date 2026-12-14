//! MainWindow, the first page of แปลงโค้ดไผ่ · Phai Converter: where the website is (and in which
//! language), where the phs site goes, and its database. Phai Studio made this file once; it is
//! ours. The window itself is in main_window_ui.rs, which Phai Studio writes from main_window.phf.
//!
//! What if:
//! - a path is half typed (`D:\`): a folder is looked into only when it looks like a website
//!   (index.php, composer.json, public/, package.json, tsconfig.json at its top), never a whole drive;
//! - the destination is the source or inside it: refused (the converter would read what it writes);
//! - the destination has files already: said, as the converter writes over what is its own;
//! - the database does not answer: the test gives up after 3 seconds, the window never hangs;
//! - the password: kept only in its box, written nowhere, not shown in any message.

#![allow(unused_variables, unused_imports)]

use crate::main_window_ui::{MainWindowEvents, MainWindowUi};
use phai_ui::prelude::*;
use std::io::Read;
use std::net::{TcpStream, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Default)]
pub struct MainWindow {
    from_ok: bool,
    to_ok: bool,
    /// The destination is the one this window proposed (it follows the source until someone types).
    to_proposed: bool,
    /// A box is being filled by this window, not typed in.
    filling: bool,
}

/// Which language the source is in, as the box says.
#[derive(PartialEq)]
enum Lang {
    Auto,
    Php,
    TypeScript,
}

fn lang(ui: &MainWindowUi) -> Lang {
    match ui.language.selected_index() {
        Some(1) => Lang::Php,
        Some(2) => Lang::TypeScript,
        _ => Lang::Auto,
    }
}

/// Whether a folder looks like a website's (only then is it walked).
fn looks_like_site(p: &Path) -> bool {
    ["index.php", "composer.json", "public", "package.json", "tsconfig.json", "artisan"].iter().any(|n| p.join(n).exists())
}

fn is_typescript(p: &Path) -> bool {
    p.join("tsconfig.json").is_file() || p.join("package.json").is_file()
}

/// The source looked at: whether it can be converted, and what to say about it.
fn look_from(p: &str, lang: Lang) -> (bool, String) {
    let p = p.trim();
    if p.is_empty() {
        return (false, "ยังไม่ได้เลือกโฟลเดอร์ของเว็บ".into());
    }
    let dir = Path::new(p);
    if !dir.is_dir() {
        return (false, "ไม่พบโฟลเดอร์นี้".into());
    }
    if !looks_like_site(dir) {
        return (false, "ไม่เหมือนโฟลเดอร์ของเว็บ: ไม่มี index.php, composer.json หรือ public/ อยู่ข้างบนสุด".into());
    }
    if lang == Lang::TypeScript || (lang == Lang::Auto && is_typescript(dir) && !dir.join("composer.json").is_file() && !dir.join("index.php").is_file()) {
        return (false, "TypeScript กำลังมา: ตอนนี้แปลงได้เฉพาะเว็บ PHP".into());
    }
    let files = phs_convert::php_files(dir, false);
    if files.is_empty() {
        return (false, "ไม่พบไฟล์ PHP ในโฟลเดอร์นี้".into());
    }
    let bytes: u64 = files.iter().filter_map(|f| std::fs::metadata(f).ok()).map(|m| m.len()).sum();
    let (platform, _) = phs_convert::platform::detect(dir);
    let ready = if platform.ready() { "" } else { " (framework นี้ยังแปลงได้ไม่ครบ: ดูรายงานหลังแปลง)" };
    let size = if bytes < 1_048_576 { format!("{} KB", bytes.div_ceil(1024)) } else { format!("{:.1} MB", bytes as f64 / 1_048_576.0) };
    (true, format!("PHP · {} · {} ไฟล์ · {size}{ready}", platform.title(), files.len()))
}

/// The destination looked at against the source.
fn look_to(to: &str, from: &str) -> (bool, String) {
    let to = to.trim();
    if to.is_empty() {
        return (false, "ยังไม่ได้เลือกที่เก็บเว็บที่แปลงแล้ว".into());
    }
    let t = PathBuf::from(to);
    let parent_ok = t.parent().is_some_and(|d| d.as_os_str().is_empty() || d.is_dir());
    if !parent_ok {
        return (false, "ไม่พบโฟลเดอร์ที่จะสร้างปลายทางไว้ข้างใน".into());
    }
    let full = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    if !from.trim().is_empty() {
        let f = full(Path::new(from.trim()));
        let tt = t.parent().map(|d| full(d).join(t.file_name().unwrap_or_default())).unwrap_or_else(|| full(&t));
        if tt == f || tt.starts_with(&f) {
            return (false, "ปลายทางต้องไม่อยู่ในโฟลเดอร์ต้นทาง".into());
        }
    }
    if t.is_dir() && std::fs::read_dir(&t).map(|mut r| r.next().is_some()).unwrap_or(false) {
        return (true, "มีไฟล์อยู่แล้ว: ไฟล์ที่ phs เขียนจะถูกเขียนใหม่ ไฟล์อื่นอยู่เหมือนเดิม".into());
    }
    (true, "จะสร้างโฟลเดอร์นี้ตอนเริ่มแปลง".into())
}

/// The destination proposed for a source: beside it, `<name>-phs`.
fn propose(from: &str) -> Option<String> {
    let f = Path::new(from.trim());
    let name = f.file_name()?.to_string_lossy().to_string();
    Some(f.with_file_name(format!("{name}-phs")).to_string_lossy().to_string())
}

/// What the database boxes say: ready or what is missing.
fn look_db(ui: &MainWindowUi) -> (bool, &'static str) {
    if ui.db_none.checked() {
        return (true, "");
    }
    if ui.db_host.text().trim().is_empty() {
        return (false, "เครื่องของฐานข้อมูล");
    }
    if ui.db_port.text().trim().parse::<u16>().map_or(true, |p| p == 0) {
        return (false, "พอร์ต (ตัวเลข 1-65535)");
    }
    if ui.db_name.text().trim().is_empty() {
        return (false, "ชื่อฐาน");
    }
    if ui.db_user.text().trim().is_empty() {
        return (false, "ผู้ใช้ของฐาน");
    }
    (true, "")
}

/// A MySQL or MariaDB server's greeting (its version), read within 3 seconds; no password is sent.
fn greet(host: &str, port: u16) -> Result<String, String> {
    let addr = (host, port).to_socket_addrs().map_err(|e| format!("หาเครื่อง {host} ไม่พบ"))?.next().ok_or("หาเครื่องไม่พบ")?;
    let mut s = TcpStream::connect_timeout(&addr, Duration::from_secs(3)).map_err(|_| format!("ต่อ {host}:{port} ไม่ได้ภายใน 3 วินาที"))?;
    let _ = s.set_read_timeout(Some(Duration::from_secs(3)));
    let mut b = [0u8; 128];
    let n = s.read(&mut b).map_err(|_| "เครื่องต่อได้ แต่ไม่ตอบอย่างฐานข้อมูล".to_string())?;
    // the handshake (MySQL protocol 10): 4 bytes of packet head, 10, then the version ending in 0
    if n > 5 && b[4] == 10 {
        let end = b[5..n].iter().position(|&c| c == 0).map_or(n, |i| 5 + i);
        return Ok(String::from_utf8_lossy(&b[5..end]).to_string());
    }
    Err("เครื่องตอบ แต่ไม่ใช่ MySQL หรือ MariaDB".into())
}

impl MainWindow {
    /// Every box looked at again; the start button and the line beside it say what is missing.
    fn update(&mut self, ui: &MainWindowUi) {
        let none = ui.db_none.checked();
        for b in [&ui.db_host, &ui.db_port, &ui.db_name, &ui.db_user, &ui.db_pass] {
            b.set_enabled(!none);
        }
        ui.db_test.set_enabled(!none);
        let (db_ok, db_missing) = look_db(ui);
        let mut missing = Vec::new();
        if !self.from_ok {
            missing.push("โฟลเดอร์ต้นทาง");
        }
        if !self.to_ok {
            missing.push("ปลายทาง");
        }
        if !db_ok {
            missing.push(db_missing);
        }
        ui.start.set_enabled(missing.is_empty());
        ui.ready_note.set_text(&if missing.is_empty() { "พร้อมแปลงแล้ว".to_string() } else { format!("ยังขาด: {}", missing.join(", ")) });
    }

    fn look_to(&mut self, ui: &MainWindowUi) {
        let (ok, note) = look_to(&ui.to_folder.text(), &ui.from_folder.text());
        self.to_ok = ok;
        ui.to_note.set_text(&note);
    }

    fn look_from(&mut self, ui: &MainWindowUi) {
        let (ok, note) = look_from(&ui.from_folder.text(), lang(ui));
        self.from_ok = ok;
        ui.from_note.set_text(&note);
        if ok && (self.to_proposed || ui.to_folder.text().trim().is_empty()) {
            if let Some(p) = propose(&ui.from_folder.text()) {
                self.filling = true;
                ui.to_folder.set_text(&p);
                self.filling = false;
                self.to_proposed = true;
            }
        }
        self.look_to(ui);
        self.update(ui);
    }
}

impl MainWindowEvents for MainWindow {
    fn language_changed(&mut self, ui: &MainWindowUi) {
        self.look_from(ui);
    }

    fn from_changed(&mut self, ui: &MainWindowUi) {
        if !self.filling {
            self.look_from(ui);
        }
    }

    fn from_browse_clicked(&mut self, ui: &MainWindowUi) {
        let start = ui.from_folder.text();
        if let Some(p) = phai_ui::components::FolderBrowserDialog::new(ui.hwnd, "เลือกโฟลเดอร์ของเว็บ", &start).show_dialog() {
            self.filling = true;
            ui.from_folder.set_text(&p.to_string_lossy());
            self.filling = false;
            self.look_from(ui);
        }
    }

    fn to_changed(&mut self, ui: &MainWindowUi) {
        if !self.filling {
            self.to_proposed = false;
            self.look_to(ui);
            self.update(ui);
        }
    }

    fn to_browse_clicked(&mut self, ui: &MainWindowUi) {
        let start = ui.to_folder.text();
        if let Some(p) = phai_ui::components::FolderBrowserDialog::new(ui.hwnd, "เลือกที่เก็บเว็บที่แปลงแล้ว", &start).show_dialog() {
            self.filling = true;
            ui.to_folder.set_text(&p.to_string_lossy());
            self.filling = false;
            self.to_proposed = false;
            self.look_to(ui);
            self.update(ui);
        }
    }

    fn db_kind_changed(&mut self, ui: &MainWindowUi) {
        ui.db_note.set_text(if ui.db_move.checked() {
            "คัดลอกตารางและข้อมูลจากฐานเดิมเข้าไฟล์ .phdb ของฐานข้อมูลไผ่ ฐานเดิมไม่ถูกแตะ"
        } else if ui.db_none.checked() {
            "แปลงเฉพาะโค้ด ตั้งฐานข้อมูลทีหลังได้"
        } else {
            "รหัสผ่านใช้ตอนแปลงเท่านั้น ไม่เขียนลงไฟล์ใด"
        });
        self.update(ui);
    }

    fn db_changed(&mut self, ui: &MainWindowUi) {
        self.update(ui);
    }

    fn db_test_clicked(&mut self, ui: &MainWindowUi) {
        let port = ui.db_port.text().trim().parse::<u16>().unwrap_or(0);
        ui.db_note.set_text("กำลังลองต่อ...");
        let said = match greet(ui.db_host.text().trim(), port) {
            Ok(v) => format!("เครื่องตอบแล้ว: {v} (ยังไม่ได้ลองรหัสผ่าน: ลองตอนเริ่มแปลง)"),
            Err(e) => e,
        };
        ui.db_note.set_text(&said);
    }

    fn start_clicked(&mut self, ui: &MainWindowUi) {
        ui.ready_note.set_text("หน้าถัดไป (ตรวจ, แปลง, ลองรัน) กำลังทำ");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn site(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("phai-converter-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("public")).unwrap();
        std::fs::write(d.join("public/index.php"), "<?php echo 'สวัสดี';").unwrap();
        std::fs::write(d.join("composer.json"), "{}").unwrap();
        d
    }

    #[test]
    fn the_source_is_looked_at() {
        let d = site("from");
        let (ok, note) = look_from(&d.to_string_lossy(), Lang::Auto);
        assert!(ok && note.starts_with("PHP ·") && note.contains("1 ไฟล์"), "{note}");
        assert!(!look_from("", Lang::Auto).0);
        assert!(!look_from(&d.join("nowhere").to_string_lossy(), Lang::Php).0);
        // a folder that is not a website's is not walked (a whole drive typed half way)
        std::fs::create_dir_all(d.join("docs")).unwrap();
        let (ok, note) = look_from(&d.join("docs").to_string_lossy(), Lang::Auto);
        assert!(!ok && note.contains("ไม่เหมือน"), "{note}");
        // TypeScript is said to be coming, chosen or seen
        assert!(look_from(&d.to_string_lossy(), Lang::TypeScript).1.contains("TypeScript"));
        let ts = d.with_file_name(format!("{}-ts", d.file_name().unwrap().to_string_lossy()));
        std::fs::create_dir_all(&ts).unwrap();
        std::fs::write(ts.join("tsconfig.json"), "{}").unwrap();
        assert!(look_from(&ts.to_string_lossy(), Lang::Auto).1.contains("TypeScript"));
        let _ = std::fs::remove_dir_all(&ts);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn the_destination_is_looked_at() {
        let d = site("to");
        let from = d.to_string_lossy().to_string();
        let to = propose(&from).unwrap();
        assert!(to.ends_with("-phs"), "{to}");
        assert!(look_to(&to, &from).0);
        // the source itself, or a folder inside it: refused
        assert!(!look_to(&from, &from).0);
        assert!(!look_to(&d.join("out").to_string_lossy(), &from).0);
        // a folder with files: allowed, said
        let (ok, note) = look_to(&d.join("public").to_string_lossy(), &d.join("other").to_string_lossy());
        assert!(ok && note.contains("มีไฟล์"), "{note}");
        // nowhere to make it in
        assert!(!look_to(&d.join("a/b/c").to_string_lossy(), &from).0);
        assert!(!look_to("", &from).0);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_database_that_does_not_answer_is_said_within_seconds() {
        // a port nothing listens on: refused at once, never a hang
        let t = std::time::Instant::now();
        assert!(greet("127.0.0.1", 1).is_err());
        assert!(t.elapsed() < Duration::from_secs(5));
        // something that answers but is not MySQL
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        std::thread::spawn(move || {
            use std::io::Write;
            if let Ok((mut s, _)) = l.accept() {
                let _ = s.write_all(b"HTTP/1.1 400 Bad Request\r\n\r\n");
            }
        });
        assert!(greet("127.0.0.1", port).unwrap_err().contains("ไม่ใช่"));
        // a MySQL greeting: protocol 10 and its version
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        std::thread::spawn(move || {
            use std::io::Write;
            if let Ok((mut s, _)) = l.accept() {
                let mut p = vec![0u8, 0, 0, 0, 10];
                p.extend_from_slice(b"8.0.36\0");
                p[0] = (p.len() - 4) as u8;
                let _ = s.write_all(&p);
            }
        });
        assert_eq!(greet("127.0.0.1", port).unwrap(), "8.0.36");
    }
}
