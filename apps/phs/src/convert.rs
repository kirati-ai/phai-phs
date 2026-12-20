//! `phs convert SRC [--platform NAME] [--vendor]`: a site written in PHP read by phs-convert (Phai
//! Studio's docs/phs_blueprint.md พ4). Today (ก1) it reads every file and says what is there: the
//! platform it is written on, each file it could not read with the line, and what the converter will
//! not make by itself, by file and line. Nothing is written; the site's files are only read.

use std::path::Path;

use phs_convert::platform::Platform;

pub fn convert(src: &Path, platform: Option<&str>, with_vendor: bool, out: Option<&Path>) -> Result<(), String> {
    if !src.is_dir() {
        return Err(format!("{}: ไม่มีโฟลเดอร์นี้ / no such folder", src.display()));
    }
    let chosen = match platform {
        Some(name) => Some(Platform::from_name(name).ok_or_else(|| {
            let names: Vec<&str> = Platform::ALL.iter().map(|p| p.name()).collect();
            format!("--platform {name}: ไม่รู้จัก / not known ({})", names.join(", "))
        })?),
        None => None,
    };
    let started = std::time::Instant::now();
    let r = phs_convert::read_site(src, chosen, with_vendor);
    let shown = |p: &Path| p.strip_prefix(src).unwrap_or(p).display().to_string().replace('\\', "/");
    println!("phs convert: {}", src.display());
    match &r.why {
        Some(why) => println!("  แพลตฟอร์ม / platform: {} ({why})", r.platform.title()),
        None => println!("  แพลตฟอร์ม / platform: {} (ไม่เห็น framework / no framework seen)", r.platform.title()),
    }
    if !r.platform.ready() {
        println!("  {} ยังไม่มีชั้นของมันในตัวแปลง: ตอนนี้ทำได้ pure (--platform pure เพื่ออ่านแบบ PHP ล้วน)", r.platform.title());
        println!("  / no layer for it yet: only pure is done (--platform pure reads it as plain PHP)");
    }
    let tis = r.files.iter().filter(|f| f.tis620).count();
    println!(
        "  ไฟล์ / files: {} ({} บรรทัด / lines{}), อ่านได้ / read: {}, เป็นหน้า / templates: {}, class: {}, function: {}",
        r.files.len(),
        r.lines(),
        if tis > 0 { format!(", TIS-620: {tis}") } else { String::new() },
        r.read_ok(),
        r.files.iter().filter(|f| f.template).count(),
        r.files.iter().map(|f| f.classes).sum::<usize>(),
        r.files.iter().map(|f| f.functions).sum::<usize>(),
    );
    if !with_vendor && src.join("vendor").is_dir() {
        println!("  vendor/ ไม่ได้อ่าน (โค้ดของคนอื่นที่เว็บนำมา) --vendor เพื่ออ่านด้วย / not read (--vendor to read it)");
    }
    let bad: Vec<_> = r.files.iter().filter(|f| f.error.is_some()).collect();
    if !bad.is_empty() {
        println!("\nอ่านไม่ได้ / not read ({}):", bad.len());
        for f in &bad {
            if let Some(e) = &f.error {
                println!("  {}:{}: {}", shown(&f.path), e.line, e.msg);
            }
        }
    }
    let hard: usize = r.files.iter().map(|f| f.hard.len()).sum();
    if hard > 0 {
        println!("\nจุดนี้ต้องดู / to look at ({hard}):");
        for f in r.files.iter().filter(|f| !f.hard.is_empty()) {
            for h in &f.hard {
                println!("  {}:{}: {}", shown(&f.path), h.line, h.what);
                println!("      {}", h.code);
            }
        }
    }
    if !r.patterns_used.is_empty() {
        let used: Vec<String> = r.patterns_used.iter().map(|(id, n)| format!("{id} ({n})")).collect();
        println!("\nแปลงตาม pattern / converted by pattern: {}", used.join(", "));
    }
    if let Some(e) = &r.patterns_error {
        return Err(format!("{e}\n  แก้ {} ก่อน แล้วแปลงใหม่ / fix it, then convert again", phs_convert::patterns::SITE_FILE));
    }
    if let Some(out) = out {
        let zone = phai_sys::tz::local_offset(phs_convert::clock::now_unix());
        let so = phs_convert::out::write_site_on(src, out, &crate::phs_crate(), zone, Some(r.platform))?;
        let looks: usize = so.templates.iter().map(|t| t.written.look.len()).sum();
        println!(
            "\nเขียนที่ / written to {}: หน้าจอ {} จาก {} เป็น .phs (ยังไม่ได้ {}), จุดนี้ต้องดู {looks}, ชื่อของเว็บที่รอ ก4 {} / views written, places to look at, names waiting for ก4: {}",
            out.display(),
            so.written(),
            so.templates.len(),
            so.templates.len() - so.written(),
            so.app.len(),
            out.join("CONVERT.md").display()
        );
        println!("  {}", phs_convert::clock::done(started, zone));
    } else {
        println!("\n  ({:.1} วินาที / s; ยังไม่ได้เขียนอะไร: --out DIR เพื่อเขียน / nothing written: --out DIR writes it)", started.elapsed().as_secs_f64());
    }
    if bad.is_empty() {
        Ok(())
    } else {
        Err(format!("{} ไฟล์อ่านไม่ได้ / files not read", bad.len()))
    }
}

/// `phs convert-db`: runs `phs-convert-db` (crates/phs-convert-db), found beside this program or
/// on PATH. It is a program of its own: it reads MySQL through Phai Studio's phai-data and writes
/// through phai-sql, which phai-phs's own workspace builds without (as phs-db).
pub fn convert_db(args: &[String]) -> Result<(), String> {
    let name = format!("phs-convert-db{}", std::env::consts::EXE_SUFFIX);
    let beside = std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.join(&name))).filter(|p| p.is_file());
    let program = beside.unwrap_or_else(|| std::path::PathBuf::from(&name));
    let status = std::process::Command::new(&program).args(args).status().map_err(|e| {
        format!(
            "{name}: {e}\nphs convert-db ต้องมี phs-convert-db อยู่ข้าง phs หรือใน PATH / needs phs-convert-db beside phs or on PATH:\n  cargo build --release --manifest-path crates/phs-convert-db/Cargo.toml"
        )
    })?;
    match status.code() {
        Some(0) => Ok(()),
        Some(1) => Err("phs convert-db: ไม่ครบ ดูด้านบน / not whole: see above".into()),
        _ => Err(format!("phs convert-db: {status}")),
    }
}
