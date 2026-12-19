//! `phs`: the program people use (docs/blueprint.md 3.1). Works with any editor, without Studio;
//! Phai Studio calls the same.
//!
//! - `phs new DIR [NAME]`  a new site: pages/index.phs, a layout, public/, src/
//! - `phs build [DIR] [--release] [--no-window]`  pages checked and written as Rust, then cargo build
//!   (`--no-window`, Windows: a program with no console window, for Apache or a task to start;
//!   it goes to `target/no-window/`)
//! - `phs check [DIR]`  pages checked; the files phs writes must be up to date
//! - `phs dev [DIR] [--listen ADDR]`  build, run, and build again when a file changes; the page in
//!   the browser reloads itself

#![forbid(unsafe_code)]

use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitCode, Stdio};
use std::time::{Duration, Instant, SystemTime};

mod audit;
mod conf;
mod convert;
mod deploy;
mod gate;
mod handover;
mod phsa;
mod serve;
mod sign;
mod status;

use phs_compile::site::{self, Built};
use phs_compile::Pos;

const USAGE: &str = "ภาษาไผ่ · PHS (Phai Hypertext Server)
  phs new DIR [NAME]              สร้างเว็บใหม่ / a new site
  phs build [DIR] [--release] [--no-window]
                                  ตรวจหน้าและ build / check the pages and build
                                  (--no-window: Windows ไม่มีหน้าต่างดำ ไว้ให้ Apache เปิด / no console window)
  phs check [DIR]                 ตรวจหน้าอย่างเดียว / only check the pages
  phs audit [DIR]                 ตรวจความปลอดภัยของโค้ดเว็บ / check the site's code for what is unsafe
  phs dev [DIR] [--listen ADDR]   รัน แก้แล้วเห็นผล / run, rebuilt on every change
  phs bench URL [--conns N] [--seconds S] [--keep]   วัดคำขอต่อวินาที (--keep: ถือการเชื่อมต่อไว้แบบเบราว์เซอร์) / requests per second (--keep: connections kept, as a browser does)
  phs gate BEFORE AFTER --root DIR [--path P]... [--rounds N] [--seconds S] [--conns N] [--slower PCT]
                                  ด่านตรวจความเร็ว: สอง build ของเว็บเดียวกัน วัดสลับกันบนเครื่องนี้ AFTER ช้าลงเกิน 5% หรือตอบผิด = ไม่ผ่าน
                                  / the speed gate: two builds of one site measured in turns here; AFTER more than 5% slower, or failing, fails
  phs export [DIR] [--out OUT]    ทุกหน้าเป็นไฟล์ .html เปิดได้โดยไม่ต้องมีเซิร์ฟเวอร์ / every page as plain .html files
  phs pack [DIR] [--target T] [--program FILE] [--out FILE] [--sign NAME.key]   เว็บทั้งเว็บเป็นไฟล์ .phsa / the site as one .phsa
  phs deploy [DIR] [--to NAME] [--dry-run | --watch]   build ลงนาม ส่งขึ้นเซิร์ฟเวอร์ที่ Cargo.toml บอก แล้วรอจนรันหรือถูกปฏิเสธ
                                 / build, sign, send to the server Cargo.toml names, wait until it runs or is refused
  phs put SITE [FILE | -] [--wait S]   (บนเซิร์ฟเวอร์) วางรุ่นใหม่แล้วรอ phs serve / (on the server) put a version in and wait
  phs serve stop [--config /etc/phs]     ให้ทุกเว็บตอบที่ค้างให้จบแล้วหยุด / every site finishes its answers, then stops
  phs serve upgrade [--config /etc/phs]  (Linux) phs ตัวใหม่รับช่วงต่อ เว็บไม่หยุด / the new phs takes over, no site stops
  phs status [--config /etc/phs]  แต่ละเว็บรันรุ่นไหน รุ่นล่าสุดที่วางถูกรับหรือไม่ เพราะอะไร แล้วใครถูกปฏิเสธ ใครยิงหนัก
                                  (phs serve status เหมือนกัน) / each site's version running, the last one put in and
                                  what became of it, then refusals, who presses hardest, what is scanned for
  phs firewall [--config /etc/phs]       บรรทัดสำหรับ /etc/phai/firewall.conf / the lines for phai-fw
  phs key new NAME [DIR]          กุญแจลงนาม .phsa (NAME.key เก็บไว้เอง, NAME.pub ไปไว้ที่ /etc/phs/keys/) / a signing key
  phs verify FILE.phsa [KEYS_DIR] ใครลงนาม / who signed it
  phs convert SRC [--platform pure|yii|...] [--vendor] [--out DIR]   อ่านเว็บ PHP ทั้งเว็บ บอกแพลตฟอร์ม ไฟล์ที่อ่านไม่ได้ และจุดที่ต้องดูพร้อม code;
                                  --out เขียนหน้าจอ (views) เป็น .phs ใน DIR / read a PHP site; --out writes its views as .phs in DIR
  phs convert-db SOURCE FILE.phdb [--time-zone +07:00] [--replace]   ฐานข้อมูล MySQL / MariaDB (mysql://user@host/db
                                  รหัสผ่านใน PHS_DB_PASSWORD หรือไฟล์ dump .sql) เป็นไฟล์ phai-sql ตรวจทุกตาราง
                                  / a MySQL database (a server, or a dump) made a phai-sql file, every table checked
  phs web-app [DIR] [--name N] [--short N] [--color #hex] [--icon img/logo.svg] [--off]   ติดตั้งเป็นแอปได้ (PWA) / make the site installable
  phs serve [--config /etc/phs] [--state /var/lib/phs] [--log /var/log/phs] [--until-stdin-closes]   รันทุกเว็บของเครื่อง / run every site
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // for phs's own tests of `phs serve`: this program acting as a site with only public/
    // (in a debug build only: an installed phs never acts as a site, whatever its environment;
    // Fable's review F-21)
    if cfg!(debug_assertions) && std::env::var_os("PHS_TEST_SITE").is_some() && args.first().is_some_and(|a| a == "--listen") {
        // /boom answers 500 while public/boom.txt is there: a version phs serve must refuse
        fn boom(_: usize, _: &mut phs::Request, _: &(), ans: &mut phs::Answer) -> phs::Result<()> {
            let args: Vec<String> = std::env::args().collect();
            let root = args.iter().position(|a| a == "--root").and_then(|i| args.get(i + 1)).map(PathBuf::from).unwrap_or_default();
            if root.join("public/boom.txt").exists() {
                return ans.reply(phs::Reply::status(500));
            }
            Err(phs::not_found())
        }
        static ROUTES: &[phs::Route] = &[phs::Route { segs: &[phs::Seg::Lit("boom")], file: "pages/boom.phs", open: false }];
        phs::run(phs::Site { name: "test-site", routes: ROUTES, call: boom, open_db: || Ok(()), sign: phs::sign::Seal::CODE });
        return ExitCode::SUCCESS;
    }
    let Some(cmd) = args.first() else {
        eprint!("{USAGE}");
        return ExitCode::from(2);
    };
    let rest = &args[1..];
    let flag = |f: &str| rest.iter().any(|a| a == f);
    let value = |f: &str| rest.iter().position(|a| a == f).and_then(|i| rest.get(i + 1)).cloned();
    let dir = |skip_values: &[&str]| -> PathBuf {
        let mut i = 0;
        while i < rest.len() {
            if skip_values.contains(&rest[i].as_str()) {
                i += 2;
                continue;
            }
            if !rest[i].starts_with("--") {
                return PathBuf::from(&rest[i]);
            }
            i += 1;
        }
        PathBuf::from(".")
    };
    let result = match cmd.as_str() {
        "new" => {
            let words: Vec<&String> = rest.iter().filter(|a| !a.starts_with("--")).collect();
            match words.first() {
                Some(d) if flag("--form") => new_form_site(Path::new(d.as_str()), words.get(1).map(|s| s.as_str())),
                Some(d) => new_site(Path::new(d.as_str()), words.get(1).map(|s| s.as_str()), !flag("--no-db")),
                None => Err("phs new DIR [NAME] [--no-db | --form]".into()),
            }
        }
        "build" => build(&dir(&[]), flag("--release"), flag("--no-window")).map(|_| ()),
        "check" => check(&dir(&[])),
        "audit" => audit_cmd(&dir(&[])),
        "dev" => dev(&dir(&["--listen"]), &value("--listen").unwrap_or_else(|| "127.0.0.1:8080".into())),
        "bench" => match rest.first() {
            Some(url) => bench(url, value("--conns").and_then(|v| v.parse().ok()).unwrap_or(16), value("--seconds").and_then(|v| v.parse().ok()).unwrap_or(10), rest.iter().any(|a| a == "--keep")),
            None => Err("phs bench http://HOST:PORT/PATH [--conns N] [--seconds S] [--keep]".into()),
        },
        "gate" => match (rest.first(), rest.get(1)) {
            (Some(before), Some(after)) if !before.starts_with("--") && !after.starts_with("--") => {
                let paths: Vec<String> = rest.windows(2).filter(|w| w[0] == "--path").map(|w| w[1].clone()).collect();
                let num = |f: &str, d: f64| value(f).and_then(|v| v.parse::<f64>().ok()).filter(|v| v.is_finite() && *v >= 0.0).unwrap_or(d);
                let ask = gate::Ask {
                    before: PathBuf::from(before),
                    after: PathBuf::from(after),
                    root: PathBuf::from(value("--root").unwrap_or_else(|| ".".into())),
                    paths: if paths.is_empty() { vec!["/".into()] } else { paths },
                    rounds: num("--rounds", 5.0) as usize,
                    seconds: num("--seconds", 4.0) as u64,
                    conns: (num("--conns", 8.0) as usize).max(1),
                    slower: num("--slower", 5.0),
                };
                match gate::run(&ask) {
                    Ok(true) => {
                        println!("phs gate: ผ่าน / passed");
                        Ok(())
                    }
                    Ok(false) => Err("phs gate: ไม่ผ่าน / failed".into()),
                    Err(e) => Err(e),
                }
            }
            _ => Err("phs gate BEFORE AFTER --root DIR [--path P]... [--rounds N] [--seconds S] [--conns N] [--slower PCT]".into()),
        },
        "export" => export(&dir(&["--out"]), value("--out").map(PathBuf::from)),
        "pack" => pack(&dir(&["--target", "--program", "--out", "--sign"]), value("--target"), value("--program"), value("--out"), value("--sign")),
        "key" => match (rest.first().map(String::as_str), rest.get(1)) {
            (Some("new"), Some(name)) => sign::new_key(name, Path::new(rest.get(2).map(String::as_str).unwrap_or("."))).map(|(k, p)| {
                eprintln!("phs: กุญแจลับ / secret key {} (เก็บไว้เอง ห้ามเอาขึ้นเซิร์ฟเวอร์ / keep it, never on a server)", k.display());
                eprintln!("phs: กุญแจสาธารณะ / public key {} (วางที่ /etc/phs/keys/ ของเครื่องที่รันเว็บ / put in /etc/phs/keys/)", p.display());
            }),
            _ => Err("phs key new NAME [DIR]".into()),
        },
        "verify" => match rest.first() {
            Some(f) => {
                let (keys, bad) = sign::keys(Path::new(rest.get(1).map(String::as_str).unwrap_or("/etc/phs/keys")));
                for b in bad {
                    eprintln!("phs: {b}");
                }
                match sign::check(Path::new(f), &keys) {
                    Ok(Some(who)) => {
                        println!("ลงนามโดย / signed by {who}");
                        Ok(())
                    }
                    Ok(None) => Err(format!("{f}: ไม่ได้ลงนาม / not signed")),
                    Err(e) => Err(e),
                }
            }
            None => Err("phs verify FILE.phsa [KEYS_DIR]".into()),
        },
        "serve" if rest.first().map(String::as_str) == Some("stop") => serve::Engine::from_args(rest).and_then(|e| serve::ask_to_stop(&e, Duration::from_secs(30))),
        "serve" if rest.first().map(String::as_str) == Some("upgrade") => serve::Engine::from_args(rest).and_then(|e| handover::ask(&e, Duration::from_secs(60))),
        "serve" if rest.first().map(String::as_str) == Some("status") => serve::Engine::from_args(rest).and_then(|e| {
            status::versions(&e.state)?;
            status::status(&e.log)
        }),
        "deploy" if flag("--watch") => deploy::watch(&dir(&["--to"]), value("--to").as_deref()),
        "deploy" => deploy::deploy(&dir(&["--to"]), value("--to").as_deref(), flag("--dry-run")),
        "put" => deploy::put(rest),
        "web-app" => web_app(&dir(&["--name", "--short", "--color", "--icon"]), value("--name"), value("--short"), value("--color"), value("--icon"), flag("--off")),
        "convert-db" => convert::convert_db(rest),
        "convert" => convert::convert(&dir(&["--platform", "--out"]), value("--platform").as_deref(), flag("--vendor"), value("--out").as_deref().map(Path::new)),
        "status" => serve::Engine::from_args(rest).and_then(|e| {
            status::versions(&e.state)?;
            status::status(&e.log)
        }),
        "firewall" => serve::Engine::from_args(rest).and_then(|e| {
            let mut files: Vec<PathBuf> = std::fs::read_dir(e.config.join("sites")).map_err(|er| format!("{}: {er}", e.config.join("sites").display()))?.flatten().map(|d| d.path()).filter(|p| p.extension().is_some_and(|x| x == "toml")).collect();
            files.sort();
            let sites: Vec<serve::SiteConf> = files.iter().filter_map(|f| serve::site_conf(f, &e.state).map_err(|er| eprintln!("phs: {er}")).ok()).collect();
            print!("{}", status::firewall_lines(&sites));
            Ok(())
        }),
        "serve" => serve::Engine::from_args(rest).and_then(|e| {
            use std::sync::atomic::{AtomicBool, Ordering};
            // SIGTERM/SIGINT stop every site gently, as `phs serve stop` does (Fable's review F-21)
            phai_sys::signal::catch_term();
            let stop = std::sync::Arc::new(AtomicBool::new(false));
            let until_stdin = flag("--until-stdin-closes");
            if until_stdin {
                // started by a program that holds a pipe to it (Apache's piped log): its end, or
                // an error of the pipe, stops every site gently, so they start and stop with it
                let s = stop.clone();
                std::thread::spawn(move || {
                    let _ = std::io::copy(&mut std::io::stdin().lock(), &mut std::io::sink());
                    s.store(true, Ordering::SeqCst);
                });
            }
            let mut said = false;
            let _lock = loop {
                match serve::engine_lock(&e)? {
                    Some(l) => break l,
                    None if !until_stdin => return Err(format!("phs serve อีกตัวใช้ {} อยู่ / another phs serve runs on {}", e.state.display(), e.state.display())),
                    None => {
                        // the second copy Apache starts: waits, and takes over if the first ends
                        if !said {
                            eprintln!("phs: phs serve อีกตัวใช้ {} อยู่ รอจนกว่าจะว่าง / another engine has it: waiting", e.state.display());
                            said = true;
                        }
                        if stop.load(Ordering::SeqCst) {
                            return Ok(());
                        }
                        std::thread::sleep(Duration::from_secs(1));
                    }
                }
            };
            serve::serve(&e, &stop)
        }),
        "--help" | "-h" | "help" => {
            print!("{USAGE}");
            Ok(())
        }
        "--version" | "-V" => {
            println!("phs {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        other => Err(format!("ไม่รู้จักคำสั่ง {other} / unknown command {other}\n{USAGE}")),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            if !e.is_empty() {
                eprintln!("{e}");
            }
            ExitCode::FAILURE
        }
    }
}

/// The site's name, from its Cargo.toml.
fn package_name(root: &Path) -> Result<String, String> {
    let toml = std::fs::read_to_string(root.join("Cargo.toml")).map_err(|e| format!("ไม่มี Cargo.toml ใน {} / no Cargo.toml: {e}", root.display()))?;
    let mut in_package = false;
    for line in toml.lines() {
        let l = line.trim();
        if l.starts_with('[') {
            in_package = l == "[package]";
        } else if in_package {
            if let Some(v) = l.strip_prefix("name").map(str::trim).and_then(|v| v.strip_prefix('=')) {
                return Ok(v.trim().trim_matches('"').to_string());
            }
        }
    }
    Err("Cargo.toml ไม่มี [package] name / no [package] name".into())
}

/// The site's `BUILD`: its id from what it is made of, and when that id was first built. The time
/// is kept from `src/phs_site.rs` while the id stays the same, so a build after no change writes
/// nothing, builds nothing, and `phs check` agrees; a change gives a new id and now.
fn build_stamp(root: &Path) -> Result<(String, i64), String> {
    let id = phsa::build_id(root).map_err(|e| format!("phs: {}: {e}", root.display()))?;
    let at = std::fs::read_to_string(root.join("src").join("phs_site.rs")).ok().and_then(|t| stamp_at(&t, &id));
    let now = SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
    Ok((id.clone(), at.unwrap_or(now)))
}

/// The `at` of `BUILD` in a `phs_site.rs`, when its id is `id`.
fn stamp_at(text: &str, id: &str) -> Option<i64> {
    let line = text.lines().find(|l| l.starts_with("pub const BUILD: phs::Build"))?;
    if !line.contains(&format!("id: \"{id}\",")) {
        return None;
    }
    let rest = &line[line.find("at: ")? + 4..];
    rest[..rest.find(|c: char| !c.is_ascii_digit())?].parse().ok()
}

/// Checks and writes the pages: the errors, Thai then English, if any.
fn generate(root: &Path, release: bool) -> Result<Built, String> {
    let name = package_name(root)?;
    let mut s = site::scan(root).map_err(|e| e.to_string())?;
    s.build = Some(build_stamp(root)?);
    for w in &s.warnings {
        eprintln!("phs: เตือน / warning: {w}");
    }
    let built = site::build(&s, &name, release).map_err(|errs| {
        let mut out = String::new();
        for e in &errs {
            out.push_str(&format!("{e}\n"));
        }
        out.push_str(&format!("phs: ผิด {} ที่ / {} error(s)", errs.len(), errs.len()));
        out
    })?;
    site::write(root, &built).map_err(|e| format!("phs: {e}"))?;
    Ok(built)
}

/// `cargo build`, its errors shown at the `.phs` line they came from.
fn cargo_build(root: &Path, built: &Built, release: bool) -> Result<(), String> {
    cargo_build_as(root, built, release, false)
}

/// The link arguments that make a Windows program with no console window (MSVC's linker): Windows
/// opens a black window for a console program that another starts, as Apache starts a piped log,
/// and closing that window stops the site (found 2026-12-13 with Apache on Windows).
const NO_WINDOW_FLAGS: &str = "-C link-arg=/SUBSYSTEM:WINDOWS -C link-arg=/ENTRY:mainCRTStartup";

fn cargo_build_as(root: &Path, built: &Built, release: bool, no_window: bool) -> Result<(), String> {
    let mut cmd = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()));
    cmd.arg("build").arg("--offline").arg("--color=never").current_dir(root).stdout(Stdio::null()).stderr(Stdio::piped());
    if release {
        cmd.arg("--release");
    }
    if no_window {
        if !cfg!(all(windows, target_env = "msvc")) {
            return Err("phs: --no-window ใช้ได้บน Windows (MSVC) เท่านั้น / --no-window is for Windows (MSVC) only".into());
        }
        // its own folder: the flags change every crate, and the usual build stays as it is
        let flags = match std::env::var("RUSTFLAGS") {
            Ok(f) if !f.trim().is_empty() => format!("{f} {NO_WINDOW_FLAGS}"),
            _ => NO_WINDOW_FLAGS.to_string(),
        };
        cmd.env("RUSTFLAGS", flags).env("CARGO_TARGET_DIR", root.join("target").join("no-window"));
    }
    let out = cmd.output().map_err(|e| format!("phs: เรียก cargo ไม่ได้ / cannot run cargo: {e}"))?;
    let text = String::from_utf8_lossy(&out.stderr);
    if out.status.success() {
        return Ok(());
    }
    Err(map_errors(&text, built))
}

/// `--> pages/shop_page.rs:12:30` becomes `--> pages/shop.phs:3:9`, the place the writer wrote.
pub fn map_errors(text: &str, built: &Built) -> String {
    let mut out = String::new();
    for line in text.lines() {
        if line.trim_start().starts_with("Compiling") || line.trim_start().starts_with("Blocking") {
            continue;
        }
        let mapped = line.find("--> ").and_then(|i| {
            let place = &line[i + 4..];
            let mut parts = place.rsplitn(3, ':');
            let col: u32 = parts.next()?.trim().parse().ok()?;
            let ln: u32 = parts.next()?.parse().ok()?;
            let file = parts.next()?;
            let (src, pos) = built.source_of(file, Pos::new(ln, col))?;
            Some(format!("{}--> {src}:{}:{}   (phs: {file}:{ln}:{col})", &line[..i], pos.line, pos.col))
        });
        out.push_str(mapped.as_deref().unwrap_or(line));
        out.push('\n');
    }
    out
}

fn build(root: &Path, release: bool, no_window: bool) -> Result<Built, String> {
    let t = Instant::now();
    let built = generate(root, release)?;
    cargo_build_as(root, &built, release, no_window)?;
    eprintln!("phs: build เสร็จใน {:.2} วินาที / built in {:.2} s", t.elapsed().as_secs_f64(), t.elapsed().as_secs_f64());
    if no_window {
        let at = root.join("target").join("no-window").join(if release { "release" } else { "debug" });
        eprintln!("phs: โปรแกรมไม่มีหน้าต่างอยู่ที่ / the program with no window is in {}", at.display());
    }
    Ok(built)
}

/// The linker for a static Linux program (`*-linux-musl`) built on a machine that is not Linux:
/// Rust's own `rust-lld`, which comes with Rust, as phai-phs's own `.cargo/config.toml` says for
/// itself. Without it cargo asks for `cc`, which Windows does not have, and a site made with
/// `phs new` anywhere else could not be packed or deployed for Linux (found 2026-12-18 packing a new
/// site in an empty folder). On Linux nothing is set (`cc` is the usual linker there); a linker the
/// person named in `CARGO_TARGET_<TRIPLE>_LINKER` is kept.
fn musl_linker(target: &str, has_var: &dyn Fn(&str) -> bool, not_linux: bool) -> Option<(String, &'static str)> {
    if !not_linux || !target.ends_with("-linux-musl") {
        return None;
    }
    let var = format!("CARGO_TARGET_{}_LINKER", target.to_ascii_uppercase().replace(['-', '.'], "_"));
    (!has_var(&var)).then_some((var, "rust-lld"))
}

/// The site as one `.phsa`: built for release (for `--target`, e.g. x86_64-unknown-linux-musl),
/// or the program given with `--program` as it is.
fn pack(root: &Path, target: Option<String>, program: Option<String>, out: Option<String>, key: Option<String>) -> Result<(), String> {
    let name = package_name(root)?;
    let target_dir = root.join("target");
    // the build is known only for a program built here; one given as it is (--program) has none.
    // The pages are the folder's: phs serve asks a new version for each before the swap (a page
    // the program does not have answers 404, which passes; none at all: / alone)
    let pages = |root: &Path| -> Result<Vec<String>, String> {
        let s = site::scan(root).map_err(|e| e.to_string())?;
        Ok(s.pages.iter().filter(|p| p.phs.is_some() && !p.route.iter().any(|r| r.starts_with('['))).map(|p| phsa::page_path(&p.route)).take(phsa::PAGES_MOST).collect())
    };
    let mut stamp = (String::new(), Vec::new());
    let (program, triple) = match program {
        Some(p) => {
            if root.join("pages").is_dir() {
                stamp.1 = pages(root)?;
            }
            (PathBuf::from(p), target.clone())
        }
        None => {
            let built = generate(root, true)?;
            stamp = (build_stamp(root)?.0, pages(root)?);
            let mut cmd = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()));
            cmd.args(["build", "--offline", "--release", "--color=never"]).current_dir(root).stdout(Stdio::null()).stderr(Stdio::piped());
            if let Some(t) = &target {
                cmd.args(["--target", t]);
                if let Some((var, linker)) = musl_linker(t, &|v| std::env::var_os(v).is_some(), !cfg!(target_os = "linux")) {
                    cmd.env(var, linker);
                }
            }
            let o = cmd.output().map_err(|e| format!("phs: เรียก cargo ไม่ได้ / cannot run cargo: {e}"))?;
            if !o.status.success() {
                return Err(map_errors(&String::from_utf8_lossy(&o.stderr), &built));
            }
            let windows = target.as_deref().map_or(cfg!(windows), |t| t.contains("windows"));
            let exe = if windows { format!("{name}.exe") } else { name.clone() };
            let dir = match &target {
                Some(t) => target_dir.join(t).join("release"),
                None => target_dir.join("release"),
            };
            (dir.join(exe), target.clone())
        }
    };
    let (arch, os) = match &triple {
        Some(t) => phsa::arch_os(t),
        None => (std::env::consts::ARCH.to_string(), std::env::consts::OS.to_string()),
    };
    let built = SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
    let info = phsa::Info { name: name.clone(), arch: arch.clone(), os: os.clone(), built, build: stamp.0, pages: stamp.1 };
    let out = out.map(PathBuf::from).unwrap_or_else(|| target_dir.join(format!("{name}.phsa")));
    let size = phsa::pack(root, &program, &info, &out)?;
    if let Some(k) = key {
        let who = sign::sign(&out, Path::new(&k))?;
        eprintln!("phs: ลงนามด้วยกุญแจ / signed with {who}");
    }
    phsa::read_info(&out)?; // read back: what was written opens
    eprintln!("phs: {} ({:.1} MB, {arch}-{os})", out.display(), size as f64 / 1e6);
    if !info.build.is_empty() {
        eprintln!("phs: รุ่นเว็บ / build {} · {} หน้าที่ phs serve จะตรวจก่อนสลับ / pages checked before the swap", info.build, info.pages.len());
    }
    Ok(())
}

fn check(root: &Path) -> Result<(), String> {
    let name = package_name(root)?;
    let mut s = site::scan(root).map_err(|e| e.to_string())?;
    s.build = Some(build_stamp(root)?);
    let built = site::build(&s, &name, false).map_err(|errs| errs.iter().map(|e| format!("{e}\n")).collect::<String>() + &format!("phs: ผิด {} ที่ / {} error(s)", errs.len(), errs.len()))?;
    let mut stale = Vec::new();
    for (f, code) in &built.files {
        if std::fs::read_to_string(root.join(f)).ok().as_deref() != Some(code.as_str()) {
            stale.push(f.clone());
        }
    }
    if !stale.is_empty() {
        return Err(format!("phs: ไฟล์ที่ phs เขียนไม่ตรงกับหน้า (run phs build) / out of date: {}", stale.join(", ")));
    }
    eprintln!("phs: หน้าถูกทั้งหมด {} หน้า / all {} pages check", s.pages.len(), s.pages.len());
    // the audit's errors fail the check; its warnings and notes are for phs audit
    let found = audit::audit(root);
    let errors: Vec<_> = found.iter().filter(|f| f.level == audit::Level::Error && !f.accepted).collect();
    if !errors.is_empty() {
        return Err(errors.iter().map(|f| format!("{f}\n")).collect::<String>() + "phs: แก้ก่อน หรือดู phs audit / fix these first, or see phs audit");
    }
    let rest = found.iter().filter(|f| f.level != audit::Level::Note && !f.accepted).count();
    if rest > 0 {
        eprintln!("phs: มีคำเตือน {rest} ข้อ ดูด้วย phs audit / {rest} warning(s): see phs audit");
    }
    Ok(())
}

/// `phs audit`: every finding, and 1 when an error or a warning is not accepted.
fn audit_cmd(root: &Path) -> Result<(), String> {
    let found = audit::audit(root);
    for f in &found {
        println!("{f}");
    }
    let open = found.iter().filter(|f| f.level != audit::Level::Note && !f.accepted).count();
    let notes = found.iter().filter(|f| f.level == audit::Level::Note).count();
    if open > 0 {
        return Err(format!("phs audit: ต้องแก้ {open} ข้อ (หรือเขียน phs-audit: ok พร้อมเหตุผล) / {open} to fix (or accept with phs-audit: ok and why)"));
    }
    eprintln!("phs audit: ผ่าน, จุดที่เปิดค่าปลอดภัยเอง {notes} ที่ / passed, {notes} place(s) a safe default is opened on purpose");
    Ok(())
}

/// The newest change under the folders a site is made of (not the files phs writes, not target/).
fn newest(root: &Path) -> SystemTime {
    fn walk(dir: &Path, newest: &mut SystemTime) {
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        for e in rd.flatten() {
            let p = e.path();
            let name = e.file_name();
            let name = name.to_string_lossy();
            if name.starts_with('.') || name.ends_with("_page.rs") || name.ends_with("_part.rs") || name == "phs_site.rs" || name.ends_with(".phs-tmp") {
                continue;
            }
            if p.is_dir() {
                walk(&p, newest);
            } else if let Ok(m) = e.metadata().and_then(|m| m.modified()) {
                *newest = (*newest).max(m);
            }
        }
    }
    let mut t = SystemTime::UNIX_EPOCH;
    for d in ["pages", "parts", "layouts", "src", "public"] {
        walk(&root.join(d), &mut t);
    }
    if let Ok(m) = std::fs::metadata(root.join("Cargo.toml")).and_then(|m| m.modified()) {
        t = t.max(m);
    }
    t
}

/// Starts the site from a copy of what cargo built: Windows does not let a running program's file
/// be written over, so the next build would fail while this one runs. `run` numbers the copies.
fn start(root: &Path, name: &str, listen: &str, run: u64, dev: bool) -> Result<(Child, PathBuf), String> {
    let exe = root.join("target").join("debug").join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
    let dir = root.join("target").join("phs-dev");
    std::fs::create_dir_all(&dir).map_err(|e| format!("phs: {}: {e}", dir.display()))?;
    let copy = dir.join(format!("{name}-{run}{}", std::env::consts::EXE_SUFFIX));
    std::fs::copy(&exe, &copy).map_err(|e| format!("phs: คัดลอก {} ไม่ได้ / cannot copy: {e}", exe.display()))?;
    let child = Command::new(&copy)
        .args(if dev { &["--dev"][..] } else { &[] })
        .args(["--listen", listen, "--root", "."])
        // run in the site's folder, as phs serve runs a site in its own: its `data/` (sessions,
        // the database, a converted PHP site's files) is the site's, not where phs was started
        // (2026-12-13: sessions and a database had gone to the folder phs dev was run from)
        .current_dir(root)
        .env_remove("PHS_DEV")
        .spawn()
        .map_err(|e| format!("phs: เริ่ม {} ไม่ได้ / cannot start: {e}", copy.display()))?;
    Ok((child, copy))
}

/// Waits until the site answers on `listen` (at most 10 seconds).
fn wait_listening(listen: &str) -> bool {
    let t = Instant::now();
    while t.elapsed() < Duration::from_secs(10) {
        if std::net::TcpStream::connect(listen).is_ok() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    false
}

fn dev(root: &Path, listen: &str) -> Result<(), String> {
    let name = package_name(root)?;
    let mut child: Option<(Child, PathBuf)> = None;
    let mut seen = SystemTime::UNIX_EPOCH;
    let mut run = 0u64;
    loop {
        let now = newest(root);
        if now != seen {
            seen = now;
            let t = Instant::now();
            match generate(root, false).and_then(|b| cargo_build(root, &b, false)) {
                Ok(()) => {
                    let built_in = t.elapsed();
                    if let Some((mut c, old)) = child.take() {
                        let _ = c.kill();
                        let _ = c.wait();
                        let _ = std::fs::remove_file(old);
                    }
                    run += 1;
                    child = Some(start(root, &name, listen, run, true)?);
                    let up = wait_listening(listen);
                    eprintln!(
                        "phs dev: พร้อมใน {:.2} วินาที (build {:.2}) ที่ http://{listen}/ / ready in {:.2} s{}",
                        t.elapsed().as_secs_f64(),
                        built_in.as_secs_f64(),
                        t.elapsed().as_secs_f64(),
                        if up { "" } else { " (not answering yet)" }
                    );
                }
                Err(e) => {
                    eprintln!("{e}\nphs dev: แก้แล้วบันทึก จะ build ใหม่เอง (the last good build keeps running)");
                }
            }
        }
        if let Some((c, _)) = child.as_mut() {
            if let Ok(Some(status)) = c.try_wait() {
                eprintln!("phs dev: เว็บหยุด ({status}) จะเริ่มใหม่เมื่อมีการแก้ไฟล์ / the site stopped; it starts again on the next change");
                child = None;
            }
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// Asks `url` again and again from `conns` connections at once for `seconds`, each request on its
/// own connection (as phai-http answers today), and says how many were answered and how fast.
/// Reads one answer as a browser does: up to the end its head promises (Content-Length, or the
/// last chunk), not until the server hangs up, so a server that closes late is not timed for it.
fn read_answer(s: &mut impl std::io::Read, buf: &mut Vec<u8>) -> std::io::Result<()> {
    let mut piece = [0u8; 16 * 1024];
    let mut head_end = None;
    loop {
        let n = s.read(&mut piece)?;
        if n == 0 {
            return Ok(());
        }
        buf.extend_from_slice(&piece[..n]);
        if head_end.is_none() {
            head_end = buf.windows(4).position(|w| w == b"\r\n\r\n").map(|i| i + 4);
        }
        let Some(h) = head_end else { continue };
        let head = String::from_utf8_lossy(&buf[..h]).to_ascii_lowercase();
        let field = |name: &str| head.lines().find_map(|l| l.strip_prefix(name).map(|v| v.trim().to_string()));
        if let Some(len) = field("content-length:").and_then(|v| v.parse::<usize>().ok()) {
            if buf.len() >= h + len {
                return Ok(());
            }
        } else if field("transfer-encoding:").is_some_and(|v| v.contains("chunked")) {
            if buf[h..].ends_with(b"0\r\n\r\n") && (buf.len() - h == 5 || buf[..buf.len() - 5].ends_with(b"\r\n")) {
                return Ok(());
            }
        }
    }
}

/// `--keep`: each of the `conns` holds its connection for the next request, as a browser does
/// (HTTP/1.1 keep-alive); one the server closes (it said `Connection: close`, or it let a quiet one
/// go) is opened again, and a request that found its kept connection already closed is asked once
/// more on a new one, as browsers do for a GET. Without it every request opens its own connection.
fn bench(url: &str, conns: usize, seconds: u64, keep: bool) -> Result<(), String> {
    let m = measure(url, conns, seconds, keep)?;
    println!(
        "{url}: {} คำขอใน {:.1} วินาที = {:.0} ต่อวินาที, {conns} การเชื่อมต่อพร้อมกัน, ผิด {}, เฉลี่ย {:.1} KB/คำขอ, p50 {:.2} ms, p99 {:.2} ms\n  ({} requests, {:.0}/s, p50 {:.2} ms, p99 {:.2} ms, {} failed)",
        m.requests, m.secs, m.per_sec, m.errors, m.kb, m.p50, m.p99, m.requests, m.per_sec, m.p50, m.p99, m.errors,
    );
    Ok(())
}

/// What one run of [`measure`] saw.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Measured {
    pub requests: usize,
    pub secs: f64,
    pub per_sec: f64,
    pub errors: u64,
    /// KB a request, on average
    pub kb: f64,
    /// milliseconds within which half, and 99 in 100, were answered
    pub p50: f64,
    pub p99: f64,
}

/// `conns` connections asking for `url` as fast as it answers, for `seconds`; `keep` holds each
/// connection open between requests (as a browser does). Used by `phs bench` and `phs gate`.
pub(crate) fn measure(url: &str, conns: usize, seconds: u64, keep: bool) -> Result<Measured, String> {
    use std::io::Write;
    let rest = url.strip_prefix("http://").ok_or("phs bench: http:// only")?;
    let (host, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };
    let request = if keep { format!("GET {path} HTTP/1.1\r\nHost: {host}\r\n\r\n") } else { format!("GET {path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n") };
    let end = Instant::now() + Duration::from_secs(seconds);
    let workers: Vec<_> = (0..conns.max(1))
        .map(|_| {
            let host = host.to_string();
            let request = request.clone();
            std::thread::spawn(move || {
                let mut times = Vec::new();
                let (mut errors, mut bytes) = (0u64, 0u64);
                let mut buf = Vec::with_capacity(64 * 1024);
                let mut held: Option<std::net::TcpStream> = None;
                while Instant::now() < end {
                    let t = Instant::now();
                    let ask = |held: &mut Option<std::net::TcpStream>, buf: &mut Vec<u8>| -> std::io::Result<()> {
                        if held.is_none() {
                            let s = std::net::TcpStream::connect(&host)?;
                            s.set_read_timeout(Some(Duration::from_secs(10)))?;
                            s.set_nodelay(true)?;
                            *held = Some(s);
                        }
                        let s = held.as_mut().unwrap();
                        s.write_all(request.as_bytes())?;
                        buf.clear();
                        read_answer(s, buf)
                    };
                    let reused = held.is_some();
                    let mut got = ask(&mut held, &mut buf);
                    if reused && (got.is_err() || buf.is_empty()) {
                        held = None;
                        got = ask(&mut held, &mut buf);
                    }
                    let ok = got.map(|()| buf.starts_with(b"HTTP/1.") && buf.get(9) == Some(&b'2'));
                    let head_end = buf.windows(4).position(|w| w == b"\r\n\r\n").unwrap_or(buf.len());
                    if !keep || !matches!(ok, Ok(true)) || String::from_utf8_lossy(&buf[..head_end]).to_ascii_lowercase().contains("\r\nconnection: close") {
                        held = None;
                    }
                    match ok {
                        Ok(true) => {
                            times.push(t.elapsed());
                            bytes += buf.len() as u64;
                        }
                        other => {
                            if errors == 0 && std::env::var_os("PHS_BENCH_DEBUG").is_some() {
                                eprintln!("first failure: {other:?} {:?}", String::from_utf8_lossy(&buf[..buf.len().min(120)]));
                            }
                            errors += 1
                        }
                    }
                }
                (times, errors, bytes)
            })
        })
        .collect();
    let started = Instant::now();
    let mut times = Vec::new();
    let (mut errors, mut bytes) = (0, 0);
    for w in workers {
        let (t, e, b) = w.join().map_err(|_| "phs bench: a worker failed")?;
        times.extend(t);
        errors += e;
        bytes += b;
    }
    let secs = started.elapsed().as_secs_f64().max(0.001);
    times.sort();
    let pct = |p: f64| times.get(((times.len() as f64 * p) as usize).min(times.len().saturating_sub(1))).map(|d| d.as_secs_f64() * 1000.0).unwrap_or(0.0);
    Ok(Measured {
        requests: times.len(),
        secs,
        per_sec: times.len() as f64 / secs,
        errors,
        kb: bytes as f64 / times.len().max(1) as f64 / 1024.0,
        p50: pct(0.5),
        p99: pct(0.99),
    })
}

/// `phs export`: builds the site, runs it on a free port, asks it for every page that has no
/// `[name]` part, and writes each answer as an `.html` file beside a copy of `public/`, with the
/// site's own links (`/start`, `/help.css`) made relative (`start.html`, `help.css`) so the files
/// open from a disk, a USB stick or any static host. A page that does not answer 200 (it needs a
/// sign-in, a form, a parameter) is skipped and named. Only plain pages make sense this way: a page
/// that reads the database is written as it was at that moment.
fn export(root: &Path, out: Option<PathBuf>) -> Result<(), String> {
    let out = out.unwrap_or_else(|| root.join("html"));
    let abs = |p: &Path| std::path::absolute(p).unwrap_or_else(|_| p.to_path_buf());
    let (out_abs, root_abs) = (abs(&out), abs(root));
    for inside in ["pages", "parts", "layouts", "src", "public"] {
        if out_abs.starts_with(root_abs.join(inside)) {
            return Err(format!("phs export: --out ต้องไม่อยู่ใน {inside}/ / must not be inside {inside}/"));
        }
    }
    let name = package_name(root)?;
    let scanned = site::scan(root).map_err(|e| e.to_string())?;
    let built = generate(root, false)?;
    cargo_build(root, &built, false)?;
    let port = std::net::TcpListener::bind("127.0.0.1:0").and_then(|l| l.local_addr()).map_err(|e| format!("phs export: {e}"))?.port();
    let listen = format!("127.0.0.1:{port}");
    let (mut child, copy) = start(root, &name, &listen, 0, false)?;
    let result = (|| {
        if !wait_listening(&listen) {
            return Err("phs export: เว็บไม่ตอบ / the site does not answer".to_string());
        }
        let mut pages: Vec<Vec<String>> = Vec::new();
        for p in &scanned.pages {
            if p.route.iter().any(|r| r.starts_with('[')) {
                eprintln!("phs export: ข้าม / skipped /{} (มี [ชื่อ] / has a [name] part)", p.route.join("/"));
            } else {
                pages.push(p.route.clone());
            }
        }
        let public = root.join("public");
        let mut written = 0;
        for route in &pages {
            let url = format!("/{}", route.join("/"));
            let (status, body) = fetch(&listen, &url)?;
            if status != 200 {
                eprintln!("phs export: ข้าม / skipped {url} (ตอบ / answered {status})");
                continue;
            }
            let file = export_file(route);
            let html = without_nonces(&relative_links(&String::from_utf8_lossy(&body), &file, &pages, &public));
            let dest = out.join(&file);
            if let Some(d) = dest.parent() {
                std::fs::create_dir_all(d).map_err(|e| format!("phs export: {}: {e}", d.display()))?;
            }
            std::fs::write(&dest, html).map_err(|e| format!("phs export: {}: {e}", dest.display()))?;
            written += 1;
        }
        let copied = copy_tree(&public, &out)?;
        eprintln!("phs export: {written} หน้า และไฟล์ใน public/ {copied} ไฟล์ ที่ {} / {written} page(s), {copied} public file(s)", out.display());
        Ok(())
    })();
    let _ = child.kill();
    let _ = child.wait();
    let _ = std::fs::remove_file(copy);
    result
}

/// `["guide", "start"]` → `guide/start.html`; `[]` → `index.html`.
fn export_file(route: &[String]) -> String {
    if route.is_empty() { "index.html".into() } else { format!("{}.html", route.join("/")) }
}

/// One GET; the status and the body (chunks joined).
fn fetch(listen: &str, path: &str) -> Result<(u16, Vec<u8>), String> {
    use std::io::Write;
    let err = |e: std::io::Error| format!("phs export: {path}: {e}");
    let mut s = std::net::TcpStream::connect(listen).map_err(err)?;
    s.set_read_timeout(Some(Duration::from_secs(60))).map_err(err)?;
    // it is its own proxy here: said so, or the site's log warns of a proxy that tells it nothing
    // (the visitor, 127.0.0.1, is in trust_proxy too: counted as before, no limit for it)
    s.write_all(format!("GET {path} HTTP/1.1\r\nHost: {listen}\r\nX-Forwarded-For: 127.0.0.1\r\nX-Forwarded-Proto: http\r\nConnection: close\r\n\r\n").as_bytes()).map_err(err)?;
    let mut buf = Vec::new();
    read_answer(&mut s, &mut buf).map_err(err)?;
    let h = buf.windows(4).position(|w| w == b"\r\n\r\n").ok_or(format!("phs export: {path}: no answer"))? + 4;
    let head = String::from_utf8_lossy(&buf[..h]).to_ascii_lowercase();
    let status = head.get(9..12).and_then(|c| c.parse().ok()).unwrap_or(0);
    let mut body = buf[h..].to_vec();
    if head.lines().any(|l| l.starts_with("transfer-encoding:") && l.contains("chunked")) {
        let mut joined = Vec::new();
        let mut i = 0;
        while let Some(e) = body[i..].windows(2).position(|w| w == b"\r\n") {
            let size = usize::from_str_radix(String::from_utf8_lossy(&body[i..i + e]).split(';').next().unwrap_or("").trim(), 16).unwrap_or(0);
            let start = i + e + 2;
            if size == 0 || start + size > body.len() {
                break;
            }
            joined.extend_from_slice(&body[start..start + size]);
            i = start + size + 2;
            if i > body.len() {
                break;
            }
        }
        body = joined;
    }
    Ok((status, body))
}

/// The site's own links in `href`, `src` and `action` (`/x`, never `//host`) made relative to
/// `file`: a page's path → its `.html`, a file in public/ → itself; `?query` is dropped (a static
/// file cannot read it), `#place` kept. Anything else is left as it was.
fn relative_links(html: &str, file: &str, pages: &[Vec<String>], public: &Path) -> String {
    let up = "../".repeat(file.matches('/').count());
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    loop {
        let found = ["href=\"", "src=\"", "action=\""].iter().filter_map(|a| rest.find(a).map(|i| (i, a.len()))).min();
        let Some((i, n)) = found else {
            out.push_str(rest);
            return out;
        };
        out.push_str(&rest[..i + n]);
        rest = &rest[i + n..];
        let end = rest.find('"').unwrap_or(rest.len());
        let value = &rest[..end];
        out.push_str(&local_link(value, &up, pages, public).unwrap_or_else(|| value.to_string()));
        rest = &rest[end..];
    }
}

fn local_link(value: &str, up: &str, pages: &[Vec<String>], public: &Path) -> Option<String> {
    if !value.starts_with('/') || value.starts_with("//") {
        return None;
    }
    let (path, mark) = match value.find('#') {
        Some(i) => (&value[..i], &value[i..]),
        None => (value, ""),
    };
    let path = path.split('?').next().unwrap_or("");
    let parts: Vec<String> = path.split('/').filter(|p| !p.is_empty()).map(String::from).collect();
    if pages.contains(&parts) {
        return Some(format!("{up}{}{mark}", export_file(&parts)));
    }
    if !parts.is_empty() && !parts.iter().any(|p| p == "..") && public.join(parts.join("/")).is_file() {
        return Some(format!("{up}{}{mark}", parts.join("/")));
    }
    None
}

/// ` nonce="..."` taken out: a file on disk has no Content-Security-Policy to match, and a nonce
/// that changes on every export would make every export a change.
fn without_nonces(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(i) = rest.find(" nonce=\"") {
        out.push_str(&rest[..i]);
        let after = &rest[i + 8..];
        rest = match after.find('"') {
            Some(e) if after[..e].bytes().all(|b| b.is_ascii_alphanumeric()) => &after[e + 1..],
            _ => {
                out.push_str(" nonce=\"");
                after
            }
        };
    }
    out.push_str(rest);
    out
}

/// Copies `from` into `to`, folders and all; how many files.
fn copy_tree(from: &Path, to: &Path) -> Result<usize, String> {
    let Ok(rd) = std::fs::read_dir(from) else { return Ok(0) };
    std::fs::create_dir_all(to).map_err(|e| format!("phs export: {}: {e}", to.display()))?;
    let mut n = 0;
    for e in rd.flatten() {
        let (src, dst) = (e.path(), to.join(e.file_name()));
        if e.file_type().is_ok_and(|t| t.is_symlink()) {
            continue;
        }
        if src.is_dir() {
            n += copy_tree(&src, &dst)?;
        } else {
            std::fs::copy(&src, &dst).map_err(|e| format!("phs export: {}: {e}", src.display()))?;
            n += 1;
        }
    }
    Ok(n)
}

/// The source of PHS a new site builds on (its `crates/phs`), until phs is on crates.io. A `phs`
/// people download carries it (tools/installers.sh): `src/` beside `phs.exe` in the Windows zip,
/// `share/phs/src` beside the `bin/` that install.sh put `phs` in on Linux. Before those, `PHS_SRC`
/// names one; after them, the folder this program was built from (a clone of phai-phs). What if:
/// the program was built on another machine and none of these is here (the built-in path is
/// written anyway, and `phs build` says it is missing); a folder that lacks `crates/phs` (skipped).
fn src_root() -> PathBuf {
    let exe = std::env::current_exe().ok().and_then(|e| e.canonicalize().ok().or(Some(e)));
    let built = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    src_root_of(std::env::var_os("PHS_SRC").map(PathBuf::from), exe.as_deref().and_then(Path::parent), &built)
}

/// [`src_root`] from what it reads: `PHS_SRC`, the program's folder, the folder it was built from.
fn src_root_of(named: Option<PathBuf>, exe_dir: Option<&Path>, built: &Path) -> PathBuf {
    let has = |d: &Path| d.join("crates/phs/Cargo.toml").is_file();
    let candidates = named
        .into_iter()
        .chain(exe_dir.map(|d| d.join("src")))
        .chain(exe_dir.and_then(Path::parent).map(|d| d.join("share/phs/src")));
    for c in candidates {
        if has(&c) {
            return c.canonicalize().unwrap_or(c);
        }
    }
    built.canonicalize().unwrap_or_else(|_| built.to_path_buf())
}

/// A path for a site's Cargo.toml: forward slashes, no `\\?\` of Windows.
fn toml_path(p: &Path) -> String {
    let s = p.to_string_lossy().replace('\\', "/");
    s.strip_prefix("//?/").unwrap_or(&s).to_string()
}

/// Where this program's own `phs` crate is, for a new site's Cargo.toml ([`src_root`]).
fn phs_crate() -> String {
    toml_path(&src_root().join("crates/phs"))
}

/// phs-db beside phs, when Phai Studio's phai-data is there too (phs-db needs it): beside phai-phs in
/// the family's folder, in vendor/ in a downloaded package. A new site's database. None: a site without one.
fn phs_db_crate() -> Option<String> {
    let root = src_root();
    let here = root.join("crates/phs-db");
    let data = ["../phai-studio/crates/phai-data/Cargo.toml", "vendor/phai-studio/crates/phai-data/Cargo.toml"];
    if !here.join("Cargo.toml").is_file() || !data.iter().any(|d| root.join(d).is_file()) {
        return None;
    }
    Some(toml_path(&here.canonicalize().unwrap_or(here)))
}

/// phs-form beside phs (เว็บฟอร์มไผ่), when Phai Studio is beside phai-phs (it needs phai-surface).
fn phs_form_crate() -> Option<String> {
    phs_db_crate()?;
    let here = src_root().join("crates/phs-form");
    if !here.join("Cargo.toml").is_file() {
        return None;
    }
    Some(toml_path(&here.canonicalize().unwrap_or(here)))
}

/// The first form of a new web-form site (Studio's docs/phs_blueprint.md พ3): a name to type, a
/// button, and the visitors in a table bound to the site's database.
const FIRST_FORM: &str = r#"format = 1

[form]
name = "Index"
title = "หน้าแรก"
size = [640, 520]
platform = "phs"

[[control]]
kind = "label"
id = "heading"
text = "สวัสดี"
class = "heading"
bounds = [24, 16, 400, 40]

[[control]]
kind = "edit"
id = "name"
text = "ชื่อของคุณ"
bounds = [24, 70, 300, 32]

[[control]]
kind = "button"
id = "greet"
text = "ทักทาย"
class = "primary"
bounds = [340, 70, 120, 32]
on_click = "greet_click"

[[control]]
kind = "label"
id = "said"
bounds = [24, 116, 500, 28]

[[control]]
kind = "grid"
id = "visitors"
bounds = [24, 160, 590, 330]
columns = [["ลำดับ", 80], ["ชื่อ", 300]]
bind = { table = "visitors", columns = ["id", "name"], keys = ["id"] }
"#;

/// The first form's own code: what its button does.
const FIRST_FORM_RS: &str = r#"//! Index: what its buttons do. Phai Studio made this file once; it is yours.
//! The page is index.phs and the form's code index_ui.rs, both written by Phai Studio from index.phf.

use crate::phs_site::prelude::*;
use phs_form::{Control, Ui};

include!("index_ui.rs");

#[derive(Default)]
pub struct Index {}

impl IndexEvents for Index {
    /// Each time the page is made: the table the grid shows, made the first time.
    fn load(&mut self, _ui: &mut Ui, db: &Db) -> Result<()> {
        db.execute("CREATE TABLE IF NOT EXISTS visitors (id INTEGER PRIMARY KEY, name TEXT NOT NULL)", &[])?;
        Ok(())
    }

    fn greet_click(&mut self, ui: &mut Ui, db: &Db, _sender: &Control) -> Result<()> {
        let name = ui.text("name").trim().to_string();
        if name.is_empty() {
            ui.set_text("said", "พิมพ์ชื่อก่อนนะ");
            return Ok(());
        }
        db.execute("INSERT INTO visitors (name) VALUES (?)", &[&name])?;
        ui.set_text("said", format!("สวัสดี {name}"));
        ui.set_text("name", "");
        Ok(())
    }
}
"#;

/// A new web-form site (เว็บฟอร์มไผ่): a site with phs-db and phs-form whose first page is a form
/// Phai Studio designs (`pages/index.phf`). Studio writes the form's `index_ui.rs` and `index.phs`
/// (File > New Project > เว็บฟอร์มไผ่ does it all; or `phai-studio --gen DIR`).
fn new_form_site(dir: &Path, name: Option<&str>) -> Result<(), String> {
    let form = phs_form_crate().ok_or("phs new --form: ไม่พบ phs-form (ต้องมี phai-studio อยู่ข้าง phai-phs) / phs-form not found (it needs phai-studio beside phai-phs)")?;
    new_site(dir, name, true)?;
    let cargo = dir.join("Cargo.toml");
    let text = std::fs::read_to_string(&cargo).map_err(|e| e.to_string())?;
    let with = text.replacen("\n# a site is a workspace of its own", &format!("# the site's pages made from forms Phai Studio designs (เว็บฟอร์มไผ่)\nphs-form = {{ path = \"{form}\" }}\n\n# a site is a workspace of its own"), 1);
    std::fs::write(&cargo, with).map_err(|e| e.to_string())?;
    let pages = dir.join("pages");
    for f in ["index.phs", "index.rs"] {
        let _ = std::fs::remove_file(pages.join(f));
    }
    std::fs::write(pages.join("index.phf"), FIRST_FORM).map_err(|e| e.to_string())?;
    std::fs::write(pages.join("index.rs"), FIRST_FORM_RS).map_err(|e| e.to_string())?;
    let phj = std::fs::read_dir(dir).map_err(|e| e.to_string())?.filter_map(|e| e.ok()).map(|e| e.path()).find(|p| p.extension().is_some_and(|x| x == "phj"));
    if let Some(phj) = phj {
        let t = std::fs::read_to_string(&phj).map_err(|e| e.to_string())?;
        std::fs::write(&phj, t.replace("open = \"pages/index.phs\"", "open = \"pages/index.phf\"").replace("about = \"เว็บไซต์ไผ่\"", "about = \"เว็บฟอร์มไผ่\"")).map_err(|e| e.to_string())?;
    }
    eprintln!("phs: หน้าแรกเป็นฟอร์ม pages/index.phf: เปิดใน Phai Studio (หรือ phai-studio --gen) ให้เขียน index_ui.rs และ index.phs / the first page is a form: Phai Studio writes its code");
    Ok(())
}

/// A new site in `dir`: with a database (phs-db: Phai SQL's file `site.phdb` in its data
/// folder unless `PHS_DB` names another) when `db` and phs-db is there to use.
fn new_site(dir: &Path, name: Option<&str>, db: bool) -> Result<(), String> {
    let db_crate = if db { phs_db_crate() } else { None };
    if db && db_crate.is_none() {
        eprintln!("phs: phs ชุดนี้ยังไม่มีส่วนฐานข้อมูล (phs-db) จึงสร้างเว็บที่ไม่มีฐานข้อมูล / this phs has no database part (phs-db) yet: the site has none");
    }
    if dir.join("Cargo.toml").exists() || dir.join("pages").exists() {
        return Err(format!("phs: {} มีเว็บอยู่แล้ว / already holds a site", dir.display()));
    }
    let folder = dir.file_name().and_then(|n| n.to_str()).unwrap_or("site").to_string();
    let pkg: String = folder.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).collect::<String>().trim_matches('-').to_string();
    // a Thai folder name gives no ASCII: the package is then `phai-site`
    let pkg = if pkg.is_empty() { "phai-site".to_string() } else if pkg.starts_with(|c: char| c.is_ascii_digit()) { format!("site-{pkg}") } else { pkg };
    let title = name.unwrap_or(&folder);
    let phj = format!("{pkg}.phj");
    let files: Vec<(&str, String)> = vec![
        (
            "Cargo.toml",
            format!(
                "# A site of ภาษาไผ่ · PHS (docs/phs.md). `phs dev` runs it; `phs build --release` builds it to put on a server.\n[package]\nname = \"{pkg}\"\nversion = \"0.1.0\"\nedition = \"2021\"\npublish = false\n\n[package.metadata.phs]\ntitle = {}\n\n[dependencies]\nphs = {{ path = \"{}\" }}\n{}\n# a site is a workspace of its own\n[workspace]\n\n# phs dev builds again on every change: no debug info to link makes it faster (docs/blueprint.md 7)\n[profile.dev]\ndebug = 0\n\n# passwords take 100,000 rounds of SHA-512 by design: fast even in debug builds\n[profile.dev.package.phai-crypto]\nopt-level = 3\n",
                phs_compile::gen::literal(title),
                phs_crate(),
                db_crate.as_ref().map(|p| format!("# the site's database: Phai SQL's file data/site.phdb, or PHS_DB=mysql://... (phs-db)\nphs-db = {{ path = \"{p}\" }}\n")).unwrap_or_default()
            ),
        ),
        (
            &phj,
            format!("# Phai Studio project: a website of ภาษาไผ่ · PHS (docs/phaiproject.md in phai-studio).\nlanguage = \"phs\"\nname = {}\nabout = \"เว็บไซต์ไผ่\"\ncargo = \"Cargo.toml\"\nopen = \"pages/index.phs\"\n", phs_compile::gen::literal(title)),
        ),
        ("src/main.rs", "// A site of ภาษาไผ่ · PHS: its pages are in pages/, phs writes src/phs_site.rs from them.\n#![forbid(unsafe_code)]\nmod phs_site;\n\nfn main() {\n    phs::run(phs_site::SITE);\n}\n".into()),
        (
            "src/site.rs",
            format!(
                "//! What every page of this site sees: functions written here can be called from any .phs.\n\nuse phs::prelude::*;\n\n/// The site's name, in the layout's <title>.\npub fn site_name() -> &'static str {{\n    t(\"เว็บไซต์ไผ่\")\n}}\n{}",
                if db_crate.is_some() {
                    "\n/// The site's database, `db` in every page: one connection for each of the server's threads.\n/// `db.rows(\"SELECT ... WHERE id = ?\", &[&id])?`, `db.execute(...)`, `db.transaction(|| ...)`.\npub type Db = phs_db::Db;\n\n/// Phai SQL's file `site.phdb` in the data folder (made when missing), or what `PHS_DB` names.\npub fn open_db() -> Result<Db> {\n    phs_db::open()\n}\n"
                } else {
                    ""
                }
            ),
        ),
        (
            "layouts/main.phs",
            "<!DOCTYPE html>\n<html lang=\"th\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title><?= title ?> · <?= site_name() ?></title>\n<link rel=\"stylesheet\" href=\"/site.css\">\n</head>\n<body>\n<main>\n<?slot ?>\n</main>\n</body>\n</html>\n".into(),
        ),
        (
            "pages/index.phs",
            "<?phs layout \"main\" ?>\n<?phs let title = \"หน้าแรก\"; ?>\n<h1>สวัสดี <?= name ?></h1>\n<p>วันนี้ <?= thai_date_of(now) ?></p>\n<ul>\n<?phs for (i, item) in items.iter().enumerate() { ?>\n  <li><?= thai_digits(i + 1) ?>. <?= item ?></li>\n<?phs } ?>\n</ul>\n".into(),
        ),
        (
            "pages/index.rs",
            "use crate::phs_site::prelude::*;\n\npub struct Page {\n    pub name: String,\n    pub now: i64,\n    pub items: Vec<String>,\n}\n\npub fn load(req: &Request, _db: &Db) -> Result<Page> {\n    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;\n    Ok(Page {\n        name: req.query(\"name\").unwrap_or(\"ชาวไผ่\").to_string(),\n        now,\n        items: vec![\"หนึ่งไฟล์หนึ่งหน้า\".into(), \"แก้แล้วรีเฟรชก็เห็นผล\".into(), \"ค่าที่แสดง escape ให้เสมอ\".into()],\n    })\n}\n".into(),
        ),
        ("public/site.css", "body { font-family: system-ui, \"Noto Sans Thai\", sans-serif; max-width: 48rem; margin: 2rem auto; padding: 0 1rem; line-height: 1.7; }\n".into()),
        (".gitignore", "/target\n/data\n".into()),
    ];
    for (f, content) in &files {
        let p = dir.join(f);
        std::fs::create_dir_all(p.parent().unwrap()).map_err(|e| e.to_string())?;
        std::fs::write(&p, content).map_err(|e| format!("{}: {e}", p.display()))?;
    }
    std::fs::create_dir_all(dir.join("parts")).map_err(|e| e.to_string())?;
    eprintln!("phs: สร้าง {} แล้ว: cd {} แล้ว phs dev / created; run phs dev in it", dir.display(), dir.display());
    Ok(())
}

#[cfg(test)]
mod new_site_tests {
    use super::*;

    /// A new site says its language for Phai Studio, and has its database unless asked not to
    /// (when phs-db can be found: phai-studio beside phai-phs).
    #[test]
    fn a_downloaded_phs_finds_the_source_beside_it() {
        let root = std::env::temp_dir().join(format!("phs-src-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let mk = |d: &Path| {
            std::fs::create_dir_all(d.join("crates/phs")).unwrap();
            std::fs::write(d.join("crates/phs/Cargo.toml"), "").unwrap();
        };
        let built = root.join("built");
        mk(&built);
        let found = |named: Option<PathBuf>, exe: &Path| src_root_of(named, Some(exe), &built);
        let same = |a: PathBuf, b: PathBuf| assert_eq!(a.canonicalize().unwrap(), b.canonicalize().unwrap());
        // nothing beside it: the folder it was built from
        let bare = root.join("bare");
        std::fs::create_dir_all(&bare).unwrap();
        same(found(None, &bare), built.clone());
        // the Windows zip: src/ beside phs.exe
        let zip = root.join("phs-0.3.1-windows-x86_64");
        mk(&zip.join("src"));
        same(found(None, &zip), zip.join("src"));
        // install.sh: /usr/local/bin/phs and /usr/local/share/phs/src
        let usr = root.join("usr/local");
        std::fs::create_dir_all(usr.join("bin")).unwrap();
        mk(&usr.join("share/phs/src"));
        same(found(None, &usr.join("bin")), usr.join("share/phs/src"));
        // PHS_SRC first; one without crates/phs is passed over
        let mine = root.join("mine");
        mk(&mine);
        same(found(Some(mine.clone()), &zip), mine);
        same(found(Some(root.join("nothing")), &zip), zip.join("src"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_new_site_with_its_database_and_without() {
        let root = std::env::temp_dir().join(format!("phs-new-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let with = root.join("shop");
        new_site(&with, Some("ร้าน"), true).unwrap();
        let phj = std::fs::read_to_string(with.join("shop.phj")).unwrap();
        assert!(phj.lines().nth(1) == Some("language = \"phs\""), "{phj}");
        let cargo = std::fs::read_to_string(with.join("Cargo.toml")).unwrap();
        let site = std::fs::read_to_string(with.join("src/site.rs")).unwrap();
        if phs_db_crate().is_some() {
            assert!(cargo.contains("phs-db = { path = ") && site.contains("pub type Db = phs_db::Db;") && site.contains("pub fn open_db()"), "{cargo}\n{site}");
            // the database a page sees, as phs-compile reads site.rs
            assert!(phs_compile::site::rs_info(&site).unwrap().has_type("Db"));
        } else {
            assert!(!cargo.contains("phs-db") && !site.contains("Db"));
        }
        let without = root.join("plain");
        new_site(&without, None, false).unwrap();
        assert!(!std::fs::read_to_string(without.join("Cargo.toml")).unwrap().contains("phs-db"));
        assert!(!std::fs::read_to_string(without.join("src/site.rs")).unwrap().contains("Db"));
        assert!(new_site(&with, None, true).is_err(), "a site is never written over");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A web-form site: phs-form named, the first page a form for Studio, the .phj opening it.
    #[test]
    fn a_new_web_form_site() {
        let root = std::env::temp_dir().join(format!("phs-new-form-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let dir = root.join("ร้าน");
        match phs_form_crate() {
            None => assert!(new_form_site(&dir, None).is_err()),
            Some(_) => {
                new_form_site(&dir, Some("ร้านไผ่")).unwrap();
                let cargo = std::fs::read_to_string(dir.join("Cargo.toml")).unwrap();
                assert!(cargo.contains("phs-form = { path = ") && cargo.contains("phs-db = { path = "), "{cargo}");
                assert!(dir.join("pages/index.phf").is_file() && !dir.join("pages/index.phs").exists());
                assert!(std::fs::read_to_string(dir.join("pages/index.rs")).unwrap().contains("include!(\"index_ui.rs\");"));
                let phj = std::fs::read_to_string(dir.join("phai-site.phj")).unwrap();
                assert!(phj.contains("open = \"pages/index.phf\"") && phj.contains("เว็บฟอร์มไผ่"), "{phj}");
            }
        }
        let _ = std::fs::remove_dir_all(&root);
    }
}

#[cfg(test)]
mod export_tests {
    use super::*;

    #[test]
    fn links_become_relative_files() {
        let dir = std::env::temp_dir().join(format!("phs-export-test-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("img")).unwrap();
        std::fs::write(dir.join("help.css"), "").unwrap();
        std::fs::write(dir.join("img/a.png"), "").unwrap();
        let pages = vec![vec![], vec!["start".to_string()], vec!["guide".to_string(), "db".to_string()]];
        let html = r#"<a href="/">h</a><a href="/start#x">s</a><a href="/guide/db?y=1">d</a><link href="/help.css"><img src="/img/a.png"><a href="//evil/x">e</a><a href="https://x/">w</a><a href="/missing">m</a><a href="/../help.css">u</a>"#;
        assert_eq!(
            relative_links(html, "index.html", &pages, &dir),
            r#"<a href="index.html">h</a><a href="start.html#x">s</a><a href="guide/db.html">d</a><link href="help.css"><img src="img/a.png"><a href="//evil/x">e</a><a href="https://x/">w</a><a href="/missing">m</a><a href="/../help.css">u</a>"#
        );
        assert_eq!(relative_links(r#"<a href="/start">s</a><link href="/help.css">"#, "guide/db.html", &pages, &dir), r#"<a href="../start.html">s</a><link href="../help.css">"#);
        assert_eq!(relative_links("no links, an unclosed href=\"/start", "index.html", &pages, &dir), "no links, an unclosed href=\"start.html");
        assert_eq!(export_file(&[]), "index.html");
        assert_eq!(without_nonces(r#"<script nonce="ab12">x</script><p> nonce="not one</p>"#), r#"<script>x</script><p> nonce="not one</p>"#);
        let _ = std::fs::remove_dir_all(dir);
    }
}

#[cfg(test)]
mod bench_tests {
    /// A reader that never ends: the answer must be over at its own end, not at a hang-up.
    struct Endless<'a>(&'a [u8], usize);
    impl std::io::Read for Endless<'_> {
        fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
            assert!(self.1 < self.0.len(), "read past the answer's end");
            let n = b.len().min(3).min(self.0.len() - self.1);
            b[..n].copy_from_slice(&self.0[self.1..self.1 + n]);
            self.1 += n;
            Ok(n)
        }
    }

    #[test]
    fn an_answer_ends_where_its_head_says() {
        for a in [&b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\n\r\nhello"[..], b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n5\r\nhello\r\n0\r\n\r\n", b"HTTP/1.1 204 OK\r\nContent-Length: 0\r\n\r\n"] {
            let mut buf = Vec::new();
            super::read_answer(&mut Endless(a, 0), &mut buf).unwrap();
            assert_eq!(buf, a);
        }
    }
}

#[cfg(test)]
mod musl_linker_tests {
    use super::musl_linker;

    /// A site made anywhere packs for Linux from a machine that is not Linux.
    #[test]
    fn rust_lld_for_linux_off_linux() {
        let none = |_: &str| false;
        let x86 = "x86_64-unknown-linux-musl";
        assert_eq!(musl_linker(x86, &none, true), Some(("CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER".to_string(), "rust-lld")));
        assert_eq!(musl_linker("aarch64-unknown-linux-musl", &none, true).unwrap().0, "CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER");
        // on Linux, for other targets, or with the person's own variable: nothing
        assert_eq!(musl_linker(x86, &none, false), None);
        assert_eq!(musl_linker("x86_64-unknown-linux-gnu", &none, true), None);
        assert_eq!(musl_linker("x86_64-pc-windows-msvc", &none, true), None);
        assert_eq!(musl_linker(x86, &|v| v == "CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER", true), None);
    }
}

#[cfg(test)]
mod build_stamp_tests {
    #[test]
    fn the_time_of_a_build_kept_while_its_id_stays() {
        let text = "// Written by phs\npub const BUILD: phs::Build = phs::Build { id: \"a1b2c3d4e5f6\", at: 1797152700 };\n";
        assert_eq!(super::stamp_at(text, "a1b2c3d4e5f6"), Some(1_797_152_700));
        assert_eq!(super::stamp_at(text, "000000000000"), None);
        assert_eq!(super::stamp_at("pub mod prelude {}", "a1b2c3d4e5f6"), None);
    }
}

/// The time of day in Thailand (UTC+7), `HH:MM:SS`, for lines that say when something happened.
fn clock_now() -> String {
    let s = SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) + 7 * 3600;
    format!("{:02}:{:02}:{:02}", s / 3600 % 24, s / 60 % 60, s % 60)
}

/// `phs web-app`: the site becomes a web app people install (an icon on the home screen, its own
/// window); `--off` takes it back. The name is the site's title (Cargo.toml `[package.metadata.phs]`)
/// unless given. A manifest the site wrote itself is never written over.
fn web_app(dir: &Path, name: Option<String>, short: Option<String>, color: Option<String>, icon: Option<String>, off: bool) -> Result<(), String> {
    if !dir.join("Cargo.toml").is_file() || !dir.join("public").is_dir() {
        return Err(format!("{}: ไม่ใช่เว็บ phs (ไม่มี Cargo.toml และ public/) / not a phs site", dir.display()));
    }
    // written by phs web-app: its worker is beside it
    let ours = |_: &Path| dir.join("public/phs-sw.js").is_file();
    let manifest = dir.join(phs::web_app::MANIFEST);
    if off {
        if manifest.is_file() && !ours(&manifest) {
            return Err(format!("{}: เว็บเขียนเอง ไม่ลบให้ / the site's own, not removed", manifest.display()));
        }
        for f in ["public/manifest.webmanifest", "public/phs-sw.js", "public/phs-app.js", "public/phs-icon.svg"] {
            let _ = std::fs::remove_file(dir.join(f));
        }
        println!("phs: {} ไม่เป็นแอปแล้ว / no longer a web app (ผู้ที่ติดตั้งไว้ ลบไอคอนเองได้ / installed icons are removed by their people)", dir.display());
        return Ok(());
    }
    if manifest.is_file() && !ours(&manifest) {
        return Err(format!("{}: เว็บมี manifest ของตัวเองแล้ว / the site has its own manifest", manifest.display()));
    }
    let name = name.filter(|n| !n.trim().is_empty()).or_else(|| {
        let t = std::fs::read_to_string(dir.join("Cargo.toml")).ok()?;
        let line = t.lines().skip_while(|l| l.trim() != "[package.metadata.phs]").find(|l| l.trim_start().starts_with("title"))?;
        Some(line.split_once('=')?.1.trim().trim_matches('"').to_string())
    });
    let name = name.unwrap_or_else(|| dir.canonicalize().ok().and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned())).unwrap_or_else(|| "phs".into()));
    if let Some(i) = icon.as_deref() {
        if !dir.join("public").join(i.trim_start_matches('/')).is_file() {
            return Err(format!("{}: ไม่มีไฟล์ไอคอนนี้ใน public/ / no such icon in public/", i));
        }
    }
    for (path, text) in phs::web_app::files(&name, short.as_deref().unwrap_or(""), color.as_deref().unwrap_or(""), icon.as_deref()) {
        std::fs::write(dir.join(&path), text).map_err(|e| format!("{path}: {e}"))?;
    }
    println!("phs: {} เป็นแอปแล้ว: เปิดในเบราว์เซอร์แล้วกดติดตั้ง (ต้องเป็น HTTPS หรือ localhost) / now a web app: open it and install (HTTPS or localhost)", name);
    Ok(())
}
