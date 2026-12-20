//! A conversion run, away from the window's thread: the check (phs-convert reads the site here, in
//! this program, for the numbers and the places to look at), then `phs convert --out` as a program
//! of its own (so Stop can end it), then `phs convert-db` when the database moves into phai-sql.
//! `run_one` is lifted from Phai Studio's Tools > Convert a PHP Site (apps/studio/src/php_convert.rs).
//!
//! What if: phs is not installed (said, nothing runs); Stop during the check (the check cannot be
//! cut short; its result is thrown away and nothing is written); Stop during the conversion (the
//! program killed, said so); the window closed while it runs (stopped, never left behind); a
//! password (given to convert-db in its environment only, never on its command line, in a file or
//! in the log); output that is not UTF-8 (U+FFFD, never a stop); thousands of places to look at (the
//! list keeps the first `MAX_ROWS`, the count stays whole, every one is in CONVERT.md); a long log
//! (cut by the window, never growing without end); folders with spaces or Thai (each argument
//! passed as it is, no shell).

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};

/// The list shows this many places at most.
pub const MAX_ROWS: usize = 3000;

/// One place to look at: the file (under the site), its line, what, and the PHP there.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub file: String,
    pub line: u32,
    pub what: String,
    pub code: String,
}

/// One PHP file and what became of it: its numbers, why it could not be read, and its places to
/// look at (the reader's, then the writer's remarks once it is written).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FileRow {
    pub file: String,
    pub lines: usize,
    pub classes: usize,
    pub functions: usize,
    pub tis620: bool,
    /// Not read: the line and the reader's words.
    pub error: Option<(u32, String)>,
    /// Each place: line, why.
    pub spots: Vec<(u32, String)>,
    /// PHP's functions it calls that phs does not have and no pattern changes: name, how many
    /// arguments, line (what `เพิ่ม pattern` drafts).
    pub missing: Vec<(String, usize, u32)>,
}

impl FileRow {
    /// Its status as the grid shows it.
    pub fn status(&self) -> String {
        if self.error.is_some() {
            "✗ อ่านไม่ได้".into()
        } else if self.spots.is_empty() {
            "✓ แปลงได้".into()
        } else {
            "⚠ ต้องดู".into()
        }
    }
}

/// What the check found.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Checked {
    pub files: usize,
    pub lines: usize,
    pub tis620: usize,
    pub platform: String,
    /// Files that could not be read, each as a row (line, the reader's words).
    pub bad: usize,
    /// Every place to look at (the rows may be fewer).
    pub hard: usize,
    pub rows: Vec<Row>,
    /// Every file, one row each.
    pub files_rows: Vec<FileRow>,
}

/// What a run tells the window.
#[derive(Default)]
pub struct Shared {
    pub lines: Vec<String>,
    pub checked: Option<Checked>,
    /// The writer's remarks read back from the written site: file, line, why.
    pub remarks: Option<Vec<(String, u32, String)>>,
    /// The step running now: 1 check, 2 convert, 3 database.
    pub step: u8,
    /// `Some(true)`: every step finished well; `Some(false)`: one failed or was stopped.
    pub done: Option<bool>,
    /// The program running now, for Stop.
    pub child: Option<Child>,
    pub stopped: bool,
}

/// The database the converted program uses: only which one (the owner, 2026-12-14: no login on
/// this page). The site's own settings (config.php) say how it connects; the choice is kept in the
/// new site's Cargo.toml, `[package.metadata.phs] database`, for Studio and the next steps.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Database {
    PhaiSql,
    MySql,
}

impl Database {
    pub fn key(self) -> &'static str {
        match self {
            Database::PhaiSql => "phai-sql",
            Database::MySql => "mysql",
        }
    }

    pub fn note(self) -> &'static str {
        match self {
            Database::PhaiSql => "โปรแกรมใหม่ใช้ฐานข้อมูลไผ่: ต่อเครื่องฐานข้อมูลไผ่ตามค่าตั้งของเว็บ (config.php) ไม่ต้องใส่รหัสที่นี่",
            Database::MySql => "โปรแกรมใหม่ใช้ MySQL / MariaDB เดิม: ต่อตามค่าตั้งของเว็บ (config.php) ไม่ต้องใส่รหัสที่นี่",
        }
    }
}

/// Writes the choice into the new site's Cargo.toml (`database = "..."` under
/// `[package.metadata.phs]`), once: a line there already is changed, not added again.
pub fn keep_database(out: &Path, db: Database) -> std::io::Result<()> {
    let path = out.join("Cargo.toml");
    let text = std::fs::read_to_string(&path)?;
    let line = format!("database = \"{}\"", db.key());
    let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
    let head = lines.iter().position(|l| l.trim() == "[package.metadata.phs]");
    let end = |from: usize, lines: &[String]| lines.iter().skip(from + 1).position(|l| l.trim_start().starts_with('[')).map_or(lines.len(), |i| from + 1 + i);
    match head {
        Some(h) => {
            let e = end(h, &lines);
            match (h + 1..e).find(|&i| lines[i].trim_start().starts_with("database")) {
                Some(i) => lines[i] = line,
                None => lines.insert(h + 1, line),
            }
        }
        None => {
            lines.push(String::new());
            lines.push("[package.metadata.phs]".into());
            lines.push(line);
        }
    }
    let mut new = lines.join("\n");
    new.push('\n');
    if new != text {
        std::fs::write(&path, new)?;
    }
    Ok(())
}

/// The `phs` program: `PHS` if set, then on PATH, then beside this program; in phai-phs's own
/// checkout (a developer's build) its target folder.
pub fn find_phs() -> Option<PathBuf> {
    let exe = if cfg!(windows) { "phs.exe" } else { "phs" };
    if let Some(p) = std::env::var_os("PHS").map(PathBuf::from).filter(|p| p.is_file()) {
        return Some(p);
    }
    let on_path = std::env::var_os("PATH").into_iter().flat_map(|p| std::env::split_paths(&p).collect::<Vec<_>>()).map(|d| d.join(exe));
    let beside = std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.join(exe)));
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target");
    let built = ["release", "debug"].map(|k| repo.join(k).join(exe));
    on_path.chain(beside).chain(built).find(|p| p.is_file())
}

/// Phai Studio on this machine: PHAI_STUDIO, where its installer puts it
/// (%LOCALAPPDATA%\Programs\Phai Studio), PATH, or beside this program.
pub fn find_studio() -> Option<PathBuf> {
    let exe = if cfg!(windows) { "phai-studio.exe" } else { "phai-studio" };
    if let Some(p) = std::env::var_os("PHAI_STUDIO").map(PathBuf::from).filter(|p| p.is_file()) {
        return Some(p);
    }
    let installed = std::env::var_os("LOCALAPPDATA").map(|d| PathBuf::from(d).join("Programs").join("Phai Studio").join(exe));
    let on_path = std::env::var_os("PATH").into_iter().flat_map(|p| std::env::split_paths(&p).collect::<Vec<_>>()).map(|d| d.join(exe));
    let beside = std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.join(exe)));
    installed.into_iter().chain(on_path).chain(beside).find(|p| p.is_file())
}

/// Where Phai Studio is downloaded from, for a machine that has none.
pub const STUDIO_SITE: &str = "https://phai-studio.monrak.net";

/// What Studio opens for a converted site: its project file (`<name>.phj`, phs convert writes it),
/// or the folder when there is none.
pub fn project_file(out: &Path) -> PathBuf {
    std::fs::read_dir(out)
        .ok()
        .and_then(|d| d.flatten().map(|e| e.path()).find(|p| p.is_file() && p.extension().is_some_and(|x| x.eq_ignore_ascii_case("phj"))))
        .unwrap_or_else(|| out.to_path_buf())
}

/// What to tell a person when `phs` is not there.
pub fn not_found() -> String {
    "ไม่พบภาษาไผ่ (phs): วาง phs.exe ไว้ใน PATH หรือข้างโปรแกรมนี้ หรือตั้ง PHS ให้ชี้ไปที่มัน (phai-phs: cargo build --release -p phs)".into()
}

/// `phs convert`'s arguments.
pub fn convert_args(src: &str, out: &str) -> Vec<String> {
    vec!["convert".into(), src.into(), "--out".into(), out.into()]
}

/// The site read by phs-convert, as the window shows it.
pub fn check(src: &Path) -> Checked {
    let r = phs_convert::read_site(src, None, false);
    let shown = |p: &Path| p.strip_prefix(src).unwrap_or(p).display().to_string().replace('\\', "/");
    let mut c = Checked {
        files: r.files.len(),
        lines: r.lines(),
        tis620: r.files.iter().filter(|f| f.tis620).count(),
        platform: r.platform.title().to_string(),
        ..Checked::default()
    };
    for f in &r.files {
        c.files_rows.push(FileRow {
            file: shown(&f.path),
            lines: f.lines,
            classes: f.classes,
            functions: f.functions,
            tis620: f.tis620,
            error: f.error.as_ref().map(|e| (e.line as u32, e.msg.to_string())),
            spots: f.hard.iter().map(|h| (h.line, h.what.clone())).collect(),
            missing: f.hard.iter().filter_map(|h| h.missing.as_ref().map(|(n, a)| (n.clone(), *a, h.line))).collect(),
        });
    }
    // the site's own phs-patterns.json is wrong: first, with its line (converting stops on it)
    if let Some(e) = &r.patterns_error {
        c.bad += 1;
        let mut parts = e.splitn(3, ':');
        let (file, line, what) = (parts.next().unwrap_or_default(), parts.next().and_then(|l| l.trim().parse().ok()).unwrap_or(0), parts.next().unwrap_or(e).trim());
        c.rows.push(Row { file: file.to_string(), line, what: format!("pattern ผิด: {what}"), code: String::new() });
    }
    for f in &r.files {
        if let Some(e) = &f.error {
            c.bad += 1;
            if c.rows.len() < MAX_ROWS {
                c.rows.push(Row { file: shown(&f.path), line: e.line as u32, what: format!("อ่านไม่ได้: {}", e.msg), code: String::new() });
            }
        }
    }
    for f in &r.files {
        for h in &f.hard {
            c.hard += 1;
            if c.rows.len() < MAX_ROWS {
                c.rows.push(Row { file: shown(&f.path), line: h.line, what: h.what.clone(), code: h.code.clone() });
            }
        }
    }
    c
}

/// The whole run, on a thread of its own: check, convert, then the chosen database written down.
pub fn work(phs: PathBuf, src: String, out: String, db: Database, shared: Arc<Mutex<Shared>>) {
    shared.lock().unwrap().step = 1;
    let checked = check(Path::new(&src));
    {
        let mut s = shared.lock().unwrap();
        if s.stopped {
            s.done = Some(false);
            return;
        }
        s.checked = Some(checked);
        s.step = 2;
    }
    let args = convert_args(&src, &out);
    shared.lock().unwrap().lines.push(format!("> phs {}", args.join(" ")));
    let ok = run_one(&phs, &args, &[], &shared);
    if ok && !shared.lock().unwrap().stopped {
        let said = match keep_database(Path::new(&out), db) {
            Ok(()) => format!("ฐานข้อมูลของโปรแกรมใหม่: {} (Cargo.toml [package.metadata.phs] database)", db.key()),
            Err(e) => format!("เขียนฐานข้อมูลที่เลือกลง Cargo.toml ไม่ได้: {e}"),
        };
        shared.lock().unwrap().lines.push(said);
    }
    if !shared.lock().unwrap().stopped {
        let found = remarks(Path::new(&out));
        shared.lock().unwrap().remarks = Some(found);
    }
    shared.lock().unwrap().done = Some(ok);
}

/// The remarks phs convert left in the written Rust (`/* ⚠ phs convert: FILE:LINE: WHY */`), from
/// `src/code/*.rs` of the site written: file, line, why. A file too big to be Rust that people
/// write (over 20 MB) is passed over, never read whole.
pub fn remarks(out: &Path) -> Vec<(String, u32, String)> {
    const MARK: &str = "/* ⚠ phs convert: ";
    let mut found = Vec::new();
    let Ok(dir) = std::fs::read_dir(out.join("src").join("code")) else { return found };
    let mut paths: Vec<PathBuf> = dir.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "rs")).collect();
    paths.sort();
    for p in paths {
        if std::fs::metadata(&p).map_or(true, |m| m.len() > 20 << 20) {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&p) else { continue };
        let mut rest = text.as_str();
        while let Some(at) = rest.find(MARK) {
            rest = &rest[at + MARK.len()..];
            let Some(end) = rest.find(" */") else { break };
            let one = &rest[..end];
            rest = &rest[end..];
            // FILE:LINE: WHY
            let Some((file, more)) = one.split_once(':') else { continue };
            let Some((line, why)) = more.split_once(": ") else { continue };
            if let Ok(line) = line.parse::<u32>() {
                found.push((file.to_string(), line, why.to_string()));
            }
        }
    }
    found
}

/// Runs `phs` with `args` to its end, each line it prints (out and err) given to `shared`;
/// `env` given to it alone. True when it ended well. (Phai Studio's php_convert.rs.)
pub fn run_one(phs: &Path, args: &[String], env: &[(&str, String)], shared: &Arc<Mutex<Shared>>) -> bool {
    let mut cmd = Command::new(phs);
    cmd.args(args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    for (k, v) in env {
        cmd.env(k, v);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW: no console flashing up
    }
    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            shared.lock().unwrap().lines.push(format!("{}: {e}", phs.display()));
            return false;
        }
    };
    let readers: Vec<_> = [child.stdout.take().map(|o| Box::new(o) as Box<dyn std::io::Read + Send>), child.stderr.take().map(|e| Box::new(e) as Box<dyn std::io::Read + Send>)]
        .into_iter()
        .flatten()
        .map(|r| {
            let shared = shared.clone();
            std::thread::spawn(move || {
                use std::io::BufRead;
                let mut r = std::io::BufReader::new(r);
                let mut line = Vec::new();
                while r.read_until(b'\n', &mut line).is_ok_and(|n| n > 0) {
                    let text = String::from_utf8_lossy(&line).trim_end_matches(['\r', '\n']).to_string();
                    shared.lock().unwrap().lines.push(text);
                    line.clear();
                }
            })
        })
        .collect();
    {
        let mut s = shared.lock().unwrap();
        if s.stopped {
            let _ = child.kill();
        }
        s.child = Some(child);
    }
    // waited for a little at a time, so Stop can take the program away meanwhile
    let ok = loop {
        let mut s = shared.lock().unwrap();
        let Some(c) = s.child.as_mut() else { break false };
        match c.try_wait() {
            Ok(Some(status)) => {
                s.child = None;
                break status.success();
            }
            Ok(None) => {}
            Err(_) => {
                s.child = None;
                break false;
            }
        }
        drop(s);
        std::thread::sleep(std::time::Duration::from_millis(100));
    };
    for r in readers {
        let _ = r.join();
    }
    ok
}

/// Stops a run: the program running now killed; a check still going is thrown away.
pub fn stop(shared: &Arc<Mutex<Shared>>) {
    let mut s = shared.lock().unwrap();
    s.stopped = true;
    if let Some(c) = s.child.as_mut() {
        let _ = c.kill();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn studio_opens_the_project_file() {
        let d = std::env::temp_dir().join(format!("phai-converter-phj-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        assert_eq!(project_file(&d), d, "no .phj: the folder");
        std::fs::write(d.join("Cargo.toml"), "").unwrap();
        std::fs::write(d.join("site.phj"), "").unwrap();
        assert_eq!(project_file(&d), d.join("site.phj"));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_function_phs_lacks_is_a_row_to_draft_from() {
        let d = std::env::temp_dir().join(format!("phai-converter-missing-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let php = "<?php\nfunction mine($a) { return $a; }\n$r = mysql_query('SELECT 1', $l);\n$s = mine(ereg('a', 'b'));\n$t = strlen('x');\n";
        std::fs::write(d.join("index.php"), php).unwrap();
        let c = check(&d);
        let f = &c.files_rows[0];
        // mysql_query has no pattern; ereg has one, mine() is the site's, strlen is phs's
        assert_eq!(f.missing, [("mysql_query".to_string(), 2, 3)]);
        assert!(f.spots.iter().any(|(l, w)| *l == 3 && w.contains("ยังไม่มี pattern")), "{:?}", f.spots);
        // drafted, the site's file says the empty then on the next check, and stops nothing else
        let (text, n) = phs_convert::patterns::add_drafts(None, &[phs_convert::patterns::Draft { name: "mysql_query".into(), args: 2, at: "index.php:3".into() }]).unwrap();
        assert_eq!(n, 1);
        std::fs::write(d.join(phs_convert::patterns::SITE_FILE), text).unwrap();
        let c = check(&d);
        assert_eq!(c.rows[0].file, "phs-patterns.json");
        assert!(c.rows[0].what.contains("then"), "{:?}", c.rows[0]);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn what_phs_is_told() {
        assert_eq!(convert_args(r"D:\www\ร้าน ค้า", r"D:\www\ร้าน ค้า-phs"), ["convert", r"D:\www\ร้าน ค้า", "--out", r"D:\www\ร้าน ค้า-phs"]);
        let out = std::env::temp_dir().join(format!("phai-converter-db-{}", std::process::id()));
        std::fs::create_dir_all(&out).unwrap();
        std::fs::write(out.join("Cargo.toml"), "[package]\nname = \"x\"\n\n[package.metadata.phs]\ntitle = \"x\"\n\n[dependencies]\n").unwrap();
        keep_database(&out, Database::MySql).unwrap();
        keep_database(&out, Database::PhaiSql).unwrap();
        let t = std::fs::read_to_string(out.join("Cargo.toml")).unwrap();
        assert_eq!(t.matches("database = ").count(), 1, "{t}");
        assert!(t.contains("[package.metadata.phs]\ndatabase = \"phai-sql\"\ntitle"), "{t}");
        let _ = std::fs::remove_dir_all(&out);
    }

    #[test]
    fn the_check_counts_and_lists() {
        let d = std::env::temp_dir().join(format!("phai-converter-check-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("public")).unwrap();
        std::fs::write(d.join("public/index.php"), "<?php\n$x = 1;\neval('$x = 2;');\necho $x;\n").unwrap();
        std::fs::write(d.join("public/bad.php"), "<?php\nfunction (\n").unwrap();
        let c = check(&d);
        assert_eq!(c.files, 2);
        assert_eq!(c.bad, 1, "{c:?}");
        assert!(c.hard >= 1, "{c:?}");
        assert!(c.rows.iter().any(|r| r.file == "public/bad.php" && r.what.starts_with("อ่านไม่ได้")), "{:?}", c.rows);
        assert!(c.rows.iter().any(|r| r.file == "public/index.php" && r.line == 3 && r.code.contains("eval")), "{:?}", c.rows);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn remarks_are_read_back_and_files_say_their_state() {
        let d = std::env::temp_dir().join(format!("phai-converter-remarks-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("src/code")).unwrap();
        std::fs::write(
            d.join("src/code/src_a.rs"),
            "fn a() { /* ⚠ phs convert: src/a.php:3: class ไม่มีชื่อ / an anonymous class · $o = new class {}; */ x(); }\n/* ⚠ phs convert: src/a.php:9: eval: โค้ด / code · eval($s); */",
        )
        .unwrap();
        std::fs::write(d.join("src/code/notes.txt"), "/* ⚠ phs convert: no.php:1: not rust */").unwrap();
        let r = remarks(&d);
        assert_eq!(r.len(), 2, "{r:?}");
        assert_eq!(r[0], ("src/a.php".to_string(), 3, "class ไม่มีชื่อ / an anonymous class · $o = new class {};".to_string()));
        assert_eq!(r[1].1, 9);
        // no folder: nothing, never a stop
        assert!(remarks(&d.join("nowhere")).is_empty());
        let _ = std::fs::remove_dir_all(&d);
        let mut f = FileRow { file: "a.php".into(), ..FileRow::default() };
        assert_eq!(f.status(), "✓ แปลงได้");
        f.spots.push((3, "x".into()));
        assert_eq!(f.status(), "⚠ ต้องดู");
        f.error = Some((1, "y".into()));
        assert_eq!(f.status(), "✗ อ่านไม่ได้");
    }

    #[test]
    fn a_program_that_is_not_there_is_said_not_hung() {
        let shared = Arc::new(Mutex::new(Shared::default()));
        assert!(!run_one(Path::new("Z:/no/such/phs.exe"), &["convert".into()], &[], &shared));
        assert!(shared.lock().unwrap().lines[0].contains("phs.exe"));
    }

    #[test]
    fn stop_ends_a_program_that_runs() {
        // a program that would run for a minute, stopped after a moment
        let (prog, args): (&str, Vec<String>) = if cfg!(windows) { ("powershell", vec!["-NoProfile".into(), "-Command".into(), "Start-Sleep 60".into()]) } else { ("sleep", vec!["60".into()]) };
        let shared = Arc::new(Mutex::new(Shared::default()));
        let s2 = shared.clone();
        let t = std::time::Instant::now();
        let h = std::thread::spawn(move || run_one(Path::new(prog), &args, &[], &s2));
        while shared.lock().unwrap().child.is_none() && t.elapsed().as_secs() < 20 {
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        stop(&shared);
        assert!(!h.join().unwrap());
        assert!(t.elapsed().as_secs() < 30);
    }
}
