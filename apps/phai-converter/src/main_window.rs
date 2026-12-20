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
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::run::{self, Checked, FileRow, Shared};

/// The log keeps this many lines at most (then its older half goes).
const LOG_LINES: usize = 2000;

#[derive(Default)]
pub struct MainWindow {
    from_ok: bool,
    to_ok: bool,
    /// The destination is the one this window proposed (it follows the source until someone types).
    to_proposed: bool,
    /// A box is being filled by this window, not typed in.
    filling: bool,
    /// The run going now.
    run: Option<Arc<Mutex<Shared>>>,
    /// The log's lines, kept to cut it to `LOG_LINES`.
    shown: usize,
    /// Every file and what became of it, the grid's rows.
    files: Vec<FileRow>,
    /// The source folder of the run shown (the code view reads its files).
    src: PathBuf,
    /// The step shown last (1 check, 2 convert, 3 database).
    step: u8,
    /// The file the code view shows (its name in the grid).
    chosen: Option<String>,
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

/// The database the converted program uses (the owner, 2026-12-14: "เลือก database คือต้องการจะใช้
/// database ไหน ไม่ต้องมี login database นั้นๆ"): only which one, no server, user or password here.
fn database(ui: &MainWindowUi) -> run::Database {
    match ui.db_kind.selected_index() {
        Some(1) => run::Database::MySql,
        _ => run::Database::PhaiSql,
    }
}

impl MainWindow {
    /// Every box looked at again; the start button and the line beside it say what is missing.
    fn update(&mut self, ui: &MainWindowUi) {
        let mut missing = Vec::new();
        if !self.from_ok {
            missing.push("โฟลเดอร์ต้นทาง");
        }
        if !self.to_ok {
            missing.push("ปลายทาง");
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

impl MainWindow {
    fn say(&mut self, ui: &MainWindowUi, line: &str) {
        if self.shown >= LOG_LINES {
            let all = ui.log.text();
            let keep: Vec<&str> = all.split("\r\n").collect();
            let from = keep.len().saturating_sub(LOG_LINES / 2);
            ui.log.set_text(&keep[from..].join("\r\n"));
            self.shown = keep.len() - from;
        }
        let first = ui.log.text().is_empty();
        ui.log.append_text(&format!("{}{line}", if first { "" } else { "\r\n" }));
        self.shown += 1;
    }

    fn page(&self, ui: &MainWindowUi, n: usize) {
        ui.pages.select_tab(n);
        ui.subheading.set_text(if n == 0 { "เลือกเว็บต้นทาง ที่เก็บผล และฐานข้อมูล แล้วกดเริ่มแปลง" } else { "แปลงให้ได้มากที่สุด บรรทัดที่แปลงไม่ได้มีคอมเมนต์ ⚠ phs convert ในโค้ดให้แก้เอง" });
    }

    /// Studio opens the converted project; without Studio, where to download it (the owner,
    /// 2026-12-14: "ถ้าไม่ได้ลง studio ก็บอกว่า ไม่มี studio ให้ไป download").
    fn open_studio(&mut self, ui: &MainWindowUi, out: &Path) {
        let Some(studio) = run::find_studio() else {
            let note = format!("ไม่มีสตูดิโอไผ่ (Phai Studio) ในเครื่องนี้: ดาวน์โหลดได้ที่ {}", run::STUDIO_SITE);
            ui.work_note.set_text(&note);
            self.say(ui, &note);
            ui.get_studio.set_visible(true);
            return;
        };
        ui.get_studio.set_visible(false);
        let what = run::project_file(out);
        let note = match std::process::Command::new(&studio).arg(&what).current_dir(out).spawn() {
            Ok(_) => format!("เปิดใน Studio แล้ว: {}", what.display()),
            Err(e) => format!("เปิด Studio ไม่ได้ ({}): {e}", studio.display()),
        };
        ui.work_note.set_text(&note);
        self.say(ui, &note);
    }

    fn set_running(&self, ui: &MainWindowUi, on: bool) {
        ui.stop.set_enabled(on);
        ui.back.set_enabled(!on);
        if on {
            ui.pump.start();
        } else {
            ui.pump.stop();
        }
    }

    fn show_checked(&mut self, ui: &MainWindowUi, c: Checked) {
        let n = |v: usize| {
            let s = v.to_string();
            let mut out = String::new();
            for (i, ch) in s.chars().enumerate() {
                if i > 0 && (s.len() - i) % 3 == 0 {
                    out.push(',');
                }
                out.push(ch);
            }
            out
        };
        ui.files_stat.set_text(&n(c.files));
        ui.lines_stat.set_text(&n(c.lines));
        ui.bad_stat.set_text(&n(c.bad));
        ui.hard_stat.set_text(&n(c.hard));
        let tis = if c.tis620 > 0 { format!(", TIS-620 {} ไฟล์ (แปลงเป็น UTF-8 ให้)", c.tis620) } else { String::new() };
        self.say(ui, &format!("ตรวจแล้ว: {} · {} ไฟล์{tis}", c.platform, c.files));
        self.files = c.files_rows;
        self.fill(ui);
    }

    /// The grid again from `files`: the files with something to say first, then by name.
    fn fill(&mut self, ui: &MainWindowUi) {
        self.files.sort_by(|a, b| {
            let rank = |f: &FileRow| if f.error.is_some() { 0 } else if f.spots.is_empty() { 2 } else { 1 };
            rank(a).cmp(&rank(b)).then_with(|| a.file.cmp(&b.file))
        });
        let rows: Vec<Vec<String>> = self
            .files
            .iter()
            .map(|f| {
                let look = f.spots.len() + f.error.is_some() as usize;
                vec![f.status(), f.file.clone(), f.lines.to_string(), if look == 0 { String::new() } else { look.to_string() }, f.classes.to_string(), f.functions.to_string()]
            })
            .collect();
        ui.files.fill(&rows);
        let look = self.files.iter().filter(|f| f.error.is_some() || !f.spots.is_empty()).count();
        ui.hard_stat.set_text(&self.files.iter().map(|f| f.spots.len()).sum::<usize>().to_string());
        ui.detail.set_text(&format!("{} ไฟล์ต้องดู จาก {} · คลิกไฟล์เพื่อดูโค้ดและจุดที่ต้องดู", look, self.files.len()));
        // the grid filled again: no file chosen until one is clicked
        self.chosen = None;
        ui.add_pattern.set_visible(false);
    }

    /// The writer's remarks added to their files' places (each once).
    fn add_remarks(&mut self, ui: &MainWindowUi, found: Vec<(String, u32, String)>) {
        let at: std::collections::HashMap<String, usize> = self.files.iter().enumerate().map(|(i, f)| (f.file.clone(), i)).collect();
        let mut added = 0;
        for (file, line, why) in found {
            if let Some(&i) = at.get(&file) {
                let spots = &mut self.files[i].spots;
                if !spots.iter().any(|(l, w)| *l == line && *w == why) {
                    spots.push((line, why));
                    added += 1;
                }
            }
        }
        for f in &mut self.files {
            f.spots.sort();
        }
        if added > 0 {
            self.say(ui, &format!("จุดที่เขียนเป็น Rust ไม่ได้: {added} จุด (มี remark ในไฟล์ .rs ตรงจุดนั้น)"));
        }
        self.fill(ui);
    }

    /// The code view: the file numbered, each place to look at marked with ▶ and its why under it;
    /// the first one chosen and scrolled to.
    fn show_file(&mut self, ui: &MainWindowUi, f: &FileRow) {
        let path = self.src.join(&f.file);
        let bytes = std::fs::read(&path).unwrap_or_default();
        let (text, _) = phs_convert::text_of(&bytes);
        let mut marks: std::collections::BTreeMap<u32, Vec<String>> = std::collections::BTreeMap::new();
        for (l, w) in &f.spots {
            marks.entry(*l).or_default().push(w.clone());
        }
        if let Some((l, w)) = &f.error {
            marks.entry(*l).or_default().push(format!("อ่านไม่ได้: {w}"));
        }
        let mut out = String::new();
        let mut first: Option<(usize, usize)> = None;
        // a file of tens of thousands of lines is shown up to 20,000 of them
        for (i, line) in text.lines().take(20_000).enumerate() {
            let n = i as u32 + 1;
            let here = marks.get(&n);
            let row = format!("{} {:>5}  {}\r\n", if here.is_some() { "▶" } else { " " }, n, line.trim_end());
            if here.is_some() && first.is_none() {
                first = Some((out.encode_utf16().count(), row.encode_utf16().count().saturating_sub(2)));
            }
            out.push_str(&row);
            for w in here.into_iter().flatten() {
                out.push_str(&format!("         ⚠ {w}\r\n"));
            }
        }
        ui.log.set_visible(false);
        ui.code.set_visible(true);
        ui.code.set_text(&out);
        if let Some((at, len)) = first {
            ui.code.select(at, len);
            ui.code.scroll_to_caret();
        }
        self.chosen = Some(f.file.clone());
        ui.add_pattern.set_visible(!f.missing.is_empty());
        let why = match (&f.error, f.spots.len()) {
            (Some((l, w)), _) => format!("{}: อ่านไม่ได้ที่บรรทัด {l}: {w}", f.file),
            (None, 0) => format!("{}: แปลงได้ ไม่มีจุดที่ต้องดู", f.file),
            (None, n) => format!("{}: {n} จุดต้องดู (▶ ในโค้ด) · remark อยู่ในไฟล์ .rs ที่แปลงแล้วด้วย", f.file),
        };
        ui.detail.set_text(&why);
    }
}

impl MainWindowEvents for MainWindow {
    fn loaded(&mut self, ui: &MainWindowUi) {
        self.page(ui, 0);
        ui.db_kind.set_selected_index(Some(0));
        ui.db_note.set_text(database(ui).note());
        ui.code.set_read_only(true);
        ui.log.set_read_only(true);
    }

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
        ui.db_note.set_text(database(ui).note());
    }

    fn start_clicked(&mut self, ui: &MainWindowUi) {
        if self.run.is_some() {
            return;
        }
        // looked at again: a folder may have gone since it was chosen
        self.look_from(ui);
        if !ui.start.enabled() {
            return;
        }
        let Some(phs) = run::find_phs() else {
            ui.ready_note.set_text(&run::not_found());
            return;
        };
        let src = ui.from_folder.text().trim().to_string();
        let out = ui.to_folder.text().trim().to_string();
        // a new run starts clean
        ui.log.set_text("");
        self.shown = 0;
        ui.files.fill(&[]);
        self.files.clear();
        self.src = PathBuf::from(&src);
        ui.code.set_visible(false);
        ui.log.set_visible(true);
        for l in [&ui.files_stat, &ui.lines_stat, &ui.bad_stat, &ui.hard_stat] {
            l.set_text("-");
        }
        ui.open_out.set_enabled(false);
        ui.open_report.set_enabled(false);
        ui.studio.set_enabled(false);
        ui.get_studio.set_visible(false);
        ui.work.set_value(0);
        ui.work.set_marquee(true);
        ui.work_note.set_text("ขั้นที่ 1: กำลังตรวจทุกไฟล์...");
        self.step = 1;
        self.page(ui, 1);
        let shared = Arc::new(Mutex::new(Shared::default()));
        self.run = Some(shared.clone());
        self.set_running(ui, true);
        let db = database(ui);
        std::thread::spawn(move || run::work(phs, src, out, db, shared));
    }

    fn file_chosen(&mut self, ui: &MainWindowUi) {
        // the row's file by its name: the grid may be sorted or filtered
        let Some(i) = ui.files.selected_row() else { return };
        let name = ui.files.cell(i, 1);
        let Some(f) = self.files.iter().find(|f| f.file == name).cloned() else { return };
        self.show_file(ui, &f);
    }

    /// The chosen file's calls to functions phs lacks, drafted into the site's phs-patterns.json
    /// (made when there is none; what is in it kept, an id already there not added again), then
    /// the file opened for `then` to be filled. Converting again uses them.
    fn add_pattern_clicked(&mut self, ui: &MainWindowUi) {
        let Some(f) = self.chosen.as_ref().and_then(|c| self.files.iter().find(|f| f.file == *c)).cloned() else { return };
        if self.run.is_some() {
            ui.detail.set_text("รอให้แปลงเสร็จก่อน แล้วจึงเพิ่ม pattern");
            return;
        }
        let drafts: Vec<phs_convert::patterns::Draft> = f.missing.iter().map(|(name, args, line)| phs_convert::patterns::Draft { name: name.clone(), args: *args, at: format!("{}:{line}", f.file) }).collect();
        let file = self.src.join(phs_convert::patterns::SITE_FILE);
        let existing = match std::fs::read(&file) {
            Ok(b) => match String::from_utf8(b) {
                Ok(t) => Some(t),
                Err(_) => {
                    ui.detail.set_text(&format!("{} ไม่ใช่ UTF-8: ไม่ได้แตะ", phs_convert::patterns::SITE_FILE));
                    return;
                }
            },
            Err(_) => None,
        };
        let said = match phs_convert::patterns::add_drafts(existing.as_deref(), &drafts) {
            Ok((_, 0)) => format!("pattern ของไฟล์นี้อยู่ใน {} แล้ว: เติม then แล้วแปลงใหม่", phs_convert::patterns::SITE_FILE),
            Ok((text, n)) => match std::fs::write(&file, text) {
                Ok(()) => format!("เพิ่ม {n} pattern ใน {}: เติม then แล้วแปลงใหม่", phs_convert::patterns::SITE_FILE),
                Err(e) => {
                    ui.detail.set_text(&format!("เขียน {} ไม่ได้: {e}", file.display()));
                    return;
                }
            },
            Err(e) => {
                ui.detail.set_text(&format!("ไม่ได้แตะ: {e}"));
                return;
            }
        };
        ui.detail.set_text(&said);
        self.say(ui, &format!("{said} ({})", file.display()));
        phai_ui::app::open_with_windows(&file.to_string_lossy());
    }

    fn show_log_clicked(&mut self, ui: &MainWindowUi) {
        ui.code.set_visible(false);
        ui.log.set_visible(true);
    }

    fn back_clicked(&mut self, ui: &MainWindowUi) {
        if self.run.is_none() {
            self.page(ui, 0);
        }
    }

    fn stop_clicked(&mut self, ui: &MainWindowUi) {
        if let Some(shared) = &self.run {
            run::stop(shared);
            ui.work_note.set_text("กำลังหยุด...");
        }
    }

    fn open_out_clicked(&mut self, ui: &MainWindowUi) {
        let out = ui.to_folder.text();
        if Path::new(out.trim()).is_dir() {
            phai_ui::app::open_with_windows(out.trim());
        }
    }

    fn open_report_clicked(&mut self, ui: &MainWindowUi) {
        let report = Path::new(ui.to_folder.text().trim()).join("CONVERT.md");
        if report.is_file() {
            phai_ui::app::open_with_windows(&report.to_string_lossy());
        }
    }

    /// After converting: the new site opened as a project in Phai Studio (the owner, 2026-12-14:
    /// "convert เสร็จไม่ต้องเปิดเว็บทดสอบนะ เปิด studio ของ project นี้มาเลย").
    fn studio_clicked(&mut self, ui: &MainWindowUi) {
        let out = PathBuf::from(ui.to_folder.text().trim());
        self.open_studio(ui, &out);
    }

    fn get_studio_clicked(&mut self, _ui: &MainWindowUi) {
        phai_ui::app::open_with_windows(run::STUDIO_SITE);
    }

    fn pump_ticked(&mut self, ui: &MainWindowUi) {
        let Some(shared) = self.run.clone() else { return };
        let (lines, checked, remarks, step, done, stopped) = {
            let mut s = shared.lock().unwrap();
            (std::mem::take(&mut s.lines), s.checked.take(), s.remarks.take(), s.step, s.done, s.stopped)
        };
        if let Some(c) = checked {
            self.show_checked(ui, c);
        }
        if let Some(r) = remarks {
            self.add_remarks(ui, r);
        }
        if step != self.step && !stopped {
            self.step = step;
            ui.work_note.set_text(match step {
                2 => "ขั้นที่ 2: กำลังเขียนเว็บ phs...",
                3 => "ขั้นที่ 3: กำลังย้ายฐานข้อมูลเข้าฐานข้อมูลไผ่...",
                _ => "ขั้นที่ 1: กำลังตรวจทุกไฟล์...",
            });
        }
        for l in &lines {
            self.say(ui, l);
        }
        let Some(ok) = done else { return };
        self.run = None;
        self.set_running(ui, false);
        ui.work.set_marquee(false);
        let out = ui.to_folder.text();
        let report = Path::new(out.trim()).join("CONVERT.md");
        let (note, value) = if stopped {
            ("หยุดแล้ว: ผลที่เขียนไปแล้วอาจไม่ครบ", 0)
        } else if ok {
            ("เสร็จแล้ว: บรรทัดที่แปลงไม่ได้อยู่ในตาราง และมีคอมเมนต์ ⚠ phs convert ในโค้ดให้แก้", 100)
        } else {
            ("ไม่สำเร็จ: ดูข้อความด้านล่าง", 0)
        };
        ui.work.set_value(value);
        ui.work_note.set_text(note);
        self.say(ui, note);
        ui.open_out.set_enabled(Path::new(out.trim()).is_dir());
        ui.open_report.set_enabled(report.is_file());
        ui.studio.set_enabled(ok && !stopped);
        if ok && !stopped {
            self.open_studio(ui, Path::new(out.trim()));
        }
    }

    fn closed(&mut self, ui: &MainWindowUi) {
        // never left running behind a closed window
        if let Some(shared) = &self.run {
            run::stop(shared);
        }
        ui.pump.stop();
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
}
