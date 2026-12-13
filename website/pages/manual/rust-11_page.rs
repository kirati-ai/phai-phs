// Written by phs from pages/manual/rust-11.phs and layouts/manual.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::prelude::*;

pub fn render(req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
     let title = "11. เธรด และก้าวต่อไป"; 
    out.text("<!doctype html>\n<html lang=\"th\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>")?;
    out.value(&( title ))?;
    out.text(" - ")?;
    out.value(&( manual_name() ))?;
    out.text("</title>\n<link rel=\"stylesheet\" href=\"/site.css\">\n<link rel=\"stylesheet\" href=\"/help.css\">\n<link rel=\"icon\" href=\"/logo.svg\">\n<script")?;
    out.text(&req.nonce_attr())?;
    out.text(">try{if(JSON.parse(localStorage.getItem('phai-help-hidden'))&&innerWidth>860)document.documentElement.classList.add('nav-hidden')}catch(e){}</script>\n<script src=\"/help.js\" defer")?;
    out.text(&req.nonce_attr())?;
    out.text("></script>\n</head>\n<body>\n<div id=\"grid-bg\" aria-hidden=\"true\"></div>\n<header class=\"top\">\n  <div class=\"wrap top-row\">\n    <a class=\"brand\" href=\"/\"><img src=\"/logo-3d.svg\" alt=\"\" width=\"86\" height=\"46\"><span><small>PHAI HYPERTEXT SERVER</small><b>ภาษาไผ่ · PHS</b></span></a>\n    <span class=\"badge\" title=\"ยังไม่ออกรุ่นจริง ลองใช้และแจ้งปัญหาได้\">รุ่นทดสอบ ")?;
    out.value(&( version().0 ))?;
    out.text("</span>\n    <nav class=\"nav\" aria-label=\"เมนูหลัก\">\n      <a href=\"/#install\"><svg class=\"ni\" viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"M12 3v12M7 10l5 5 5-5M4 20h16\"/></svg>ติดตั้ง</a>\n      <a href=\"/#what\"><svg class=\"ni\" viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM12 11v5M12 7.5v.5\"/></svg>คืออะไร</a>\n      <a href=\"/#db\"><svg class=\"ni\" viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"M4 6c0-1.7 3.6-3 8-3s8 1.3 8 3-3.6 3-8 3-8-1.3-8-3zM4 6v12c0 1.7 3.6 3 8 3s8-1.3 8-3V6M4 12c0 1.7 3.6 3 8 3s8-1.3 8-3\"/></svg>ฐานข้อมูล</a>\n      <a href=\"/changes\"")?;
     if req.path() == "/changes" { 
    out.text(" aria-current=\"page\"")?;
     } 
    out.text("><svg class=\"ni\" viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"M3 12a9 9 0 1 0 3-6.7M3 4v4.5h4.5M12 7.5V12l3 2\"/></svg>ความเปลี่ยนแปลง</a>\n      <a class=\"btn sm\" href=\"/manual\" aria-current=\"page\"><svg class=\"ni\" viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"M4 5.5A2.5 2.5 0 0 1 6.5 3H20v15H6.5A2.5 2.5 0 0 0 4 20.5zM4 20.5A2.5 2.5 0 0 0 6.5 23H20v-5\"/></svg>คู่มือ</a>\n    </nav>\n  </div>\n</header>\n<div class=\"doc\">\n<nav id=\"nav\">\n<div class=\"nav-head\"><a class=\"brand\" href=\"/manual\">")?;
    out.value(&( manual_name() ))?;
    out.text("</a><button class=\"nav-close\" type=\"button\" title=\"ปิดเมนู\" aria-label=\"ปิดเมนู\"><svg class=\"ni\" viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"M15 6l-6 6 6 6M20 6l-6 6 6 6\"/></svg></button><input class=\"nav-search\" type=\"search\" placeholder=\"ค้นหาในเมนู…\" aria-label=\"ค้นหาในเมนู\"></div>\n<div class=\"nav-body\">\n<a href=\"/manual\"")?;
     if req.path() == "/manual" { 
    out.text(" class=\"here\" aria-current=\"page\"")?;
     } 
    out.text("><svg class=\"ni\" viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"")?;
    out.value(&( HOME.icon ))?;
    out.text("\"/></svg><span>")?;
    out.value(&( HOME.title ))?;
    out.text("</span></a>\n")?;
     for g in MENU { 
    out.text("<details class=\"grp\" data-key=\"")?;
    out.value(&( g.name ))?;
    out.text("\" open><summary><svg class=\"ni\" viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"M9 6l6 6-6 6\"/></svg><span>")?;
    out.value(&( g.name ))?;
    out.text("</span></summary><div class=\"grp-body\">\n")?;
     for it in g.items { 
    out.text("<a href=\"")?;
    out.url(&( it.href ))?;
    out.text("\"")?;
     if req.path() == it.href { 
    out.text(" class=\"here\" aria-current=\"page\"")?;
     } 
    out.text(">")?;
     if it.num.is_empty() { 
    out.text("<svg class=\"ni\" viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"")?;
    out.value(&( it.icon ))?;
    out.text("\"/></svg>")?;
     } else { 
    out.text("<span class=\"num\">")?;
    out.value(&( it.num ))?;
    out.text("</span>")?;
     } 
    out.text("<span>")?;
    out.value(&( it.title ))?;
    out.text("</span></a>\n")?;
     } 
    out.text("</div></details>\n")?;
     } 
    out.text("<p class=\"nav-none\" hidden>ไม่พบหน้าที่ตรงกัน</p></div>\n</nav>\n<div class=\"nav-shade\"></div>\n<main>\n<button class=\"nav-open\" type=\"button\" title=\"เปิดเมนู\" aria-label=\"เปิดเมนู\"><svg class=\"ni\" viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"M4 6h16M4 12h16M4 18h16\"/></svg></button>\n")?;
    out.text("<h1>11. เธรด และก้าวต่อไป</h1>\n<p class=\"lead\">ทำหลายอย่างพร้อมกันอย่างปลอดภัย แล้วจะเรียนอะไรต่อ</p>\n\n<h2>เธรด: ทำงานพร้อมกัน</h2>\n<pre><code>use std::thread;\nuse std::time::Duration;\n\nfn main() {\n    let worker = thread::spawn(|| {\n        for i in 1..=3 {\n            println!(\"งานเบื้องหลัง {i}\");\n            thread::sleep(Duration::from_millis(100));\n        }\n        42   // ค่าที่เธรดคืน\n    });\n\n    println!(\"main ทำอย่างอื่นไปพลาง ๆ\");\n    let answer = worker.join().unwrap();   // รอให้เธรดเสร็จ\n    println!(\"ได้ {answer}\");\n}</code></pre>\n<div class=\"note\">ในโปรแกรมฟอร์ม งานที่ใช้เวลานาน (ดาวน์โหลด คำนวณหนัก อ่านไฟล์ใหญ่) ควรทำในเธรดแยก ไม่อย่างนั้นหน้าต่างจะค้างจนกว่างานจะเสร็จ</div>\n\n<h2>ส่งข้อมูลระหว่างเธรดด้วย channel</h2>\n<pre><code>use std::sync::mpsc;\nuse std::thread;\n\nfn main() {\n    let (tx, rx) = mpsc::channel();\n    for id in 1..=3 {\n        let tx = tx.clone();\n        thread::spawn(move || {          // move = ย้ายตัวแปรที่ใช้เข้าไปในเธรด\n            tx.send(format!(\"งาน {id} เสร็จ\")).unwrap();\n        });\n    }\n    drop(tx);                            // ปิดฝั่งส่งของ main\n    for msg in rx {                      // รับจนกว่าทุกฝั่งส่งจะปิด\n        println!(\"{msg}\");\n    }\n}</code></pre>\n\n<h2>ใช้ข้อมูลร่วมกันด้วย Arc และ Mutex</h2>\n<pre><code>use std::sync::{Arc, Mutex};\nuse std::thread;\n\nfn main() {\n    let counter = Arc::new(Mutex::new(0));   // Arc = แชร์ได้หลายเธรด, Mutex = แก้ได้ทีละคน\n    let mut handles = vec![];\n    for _ in 0..10 {\n        let c = Arc::clone(&amp;counter);\n        handles.push(thread::spawn(move || {\n            *c.lock().unwrap() += 1;\n        }));\n    }\n    for h in handles {\n        h.join().unwrap();\n    }\n    println!(\"รวม {}\", *counter.lock().unwrap());   // 10 เสมอ\n}</code></pre>\n<p>ถ้าลืมใส่ <code>Mutex</code> แล้วพยายามแก้ค่าจากหลายเธรด Rust จะไม่ยอม build นี่คือสิ่งที่ภาษาอื่นทำไม่ได้: บั๊กแบบ data race ถูกจับตั้งแต่ตอนคอมไพล์ ใน Phai Studio หน้าต่าง Threads (<kbd>Ctrl+Alt+H</kbd>) ช่วยดูว่าแต่ละเธรดกำลังทำอะไรตอนดีบัก</p>\n\n<h2>ก้าวต่อไป</h2>\n<h3>ฝึกด้วยโปรเจกต์จริง</h3>\n<ul>\n  <li><b>โปรแกรมจดรายรับรายจ่าย</b> ฟอร์มกรอกข้อมูล + ตาราง (Grid) + บันทึกลงไฟล์หรือ SQLite</li>\n  <li><b>โปรแกรมจับเวลา</b> ใช้ Timer บนฟอร์ม</li>\n  <li><b>ตัวเปลี่ยนชื่อไฟล์ทีละมาก</b> อ่านโฟลเดอร์ด้วย <code>std::fs::read_dir</code></li>\n  <li><b>เกมทายตัวเลข</b> ใช้ crate <code>rand</code></li>\n</ul>\n<h3>หัวข้อที่ควรเรียนต่อ</h3>\n<ul>\n  <li><code>serde</code> และ <code>serde_json</code> อ่านเขียน JSON</li>\n  <li>smart pointer: <code>Box</code>, <code>Rc</code>, <code>RefCell</code></li>\n  <li>iterator ขั้นสูง และการเขียน iterator เอง</li>\n  <li><code>async</code> / <code>await</code> สำหรับงานเครือข่าย</li>\n</ul>\n<h3>แหล่งเรียนรู้</h3>\n<ul>\n  <li><a href=\"https://doc.rust-lang.org/book/\">The Rust Programming Language</a> หนังสือทางการ อ่านต่อจากคู่มือนี้ได้เลย</li>\n  <li><a href=\"https://doc.rust-lang.org/rust-by-example/\">Rust by Example</a></li>\n  <li><a href=\"https://github.com/rust-lang/rustlings\">Rustlings</a> แบบฝึกหัดเล็ก ๆ ที่ให้แก้โค้ดให้คอมไพล์ผ่าน</li>\n  <li><a href=\"https://doc.rust-lang.org/std/\">เอกสารไลบรารีมาตรฐาน</a></li>\n</ul>\n<p>ขอให้สนุกกับการเขียน Rust ครับ</p>\n<p class=\"muted\">บทนี้มาจากบทเรียน Rust ในคู่มือของสตูดิโอไผ่ · Phai Studio</p>\n")?;
    out.text("<div class=\"pager\">")?;
     if let Some(p) = prev_of(req.path()) { 
    out.text("<a href=\"")?;
    out.url(&( p.href ))?;
    out.text("\">← ")?;
    out.value(&( p.title ))?;
    out.text("</a>")?;
     } else { 
    out.text("<span></span>")?;
     } 
     if let Some(n) = next_of(req.path()) { 
    out.text("<a href=\"")?;
    out.url(&( n.href ))?;
    out.text("\">")?;
    out.value(&( n.title ))?;
    out.text(" →</a>")?;
     } 
    out.text("</div>\n</main>\n</div>\n<footer class=\"foot\">\n  <div class=\"wrap\">\n    <div class=\"foot-head\">\n      <img src=\"/logo-3d.svg\" alt=\"ภาษาไผ่ · PHS\" width=\"180\" height=\"97\">\n      <div>\n        <p class=\"foot-lead\">ภาษาไผ่ · PHS เป็นวิทยาทาน: ใช้ฟรีทุกงาน เรียนได้ ต่อยอดได้ (MIT) พัฒนาโดยครอบครัวไผ่ของ <a href=\"https://www.monrak.net/\">Monrak Net</a>\n        เราได้เรียนรู้มากมายจากซอฟต์แวร์ของคนอื่น จึงให้ซอฟต์แวร์ตระกูลไผ่คืนกลับไป</p>\n        <p class=\"foot-note\">ตอนนี้เป็น<b>รุ่นทดสอบ ")?;
    out.value(&( version().0 ))?;
    out.text("</b> ยังไม่ออกรุ่นจริง ทุกการเปลี่ยนแปลงและการแก้บั๊กบันทึกพร้อมวันที่ใน <a href=\"/changes\">ความเปลี่ยนแปลง</a></p>\n      </div>\n    </div>\n    <div class=\"foot-cols\">\n      <div>\n        <h4>ภาษาไผ่</h4>\n        <a href=\"/#install\">ติดตั้ง</a>\n        <a href=\"/#what\">คืออะไร</a>\n        <a href=\"/#safe\">ความปลอดภัย</a>\n        <a href=\"/#db\">ฐานข้อมูล</a>\n        <a href=\"/changes\">ความเปลี่ยนแปลง</a>\n      </div>\n      <div>\n        <h4>เรียน</h4>\n        <a href=\"/manual/start\">ภาษาไผ่คืออะไร</a>\n        <a href=\"/manual/install\">ติดตั้ง</a>\n        <a href=\"/manual/tutorial\">ร้านแรก ทีละขั้น</a>\n        <a href=\"/manual/rust-01\">เรียน Rust 11 บท</a>\n      </div>\n      <div>\n        <h4>ตระกูลไผ่</h4>\n")?;
     for k in FAMILY { 
    out.text("        <a href=\"")?;
    out.url(&( k.href ))?;
    out.text("\">")?;
    out.value(&( k.name ))?;
    out.text("</a>\n")?;
     } 
    out.text("      </div>\n      <div>\n        <h4>สิทธิ์</h4>\n        <span>MIT License</span>\n        <span>ชื่อและโลโก้ภาษาไผ่ เป็นของ Monrak Net</span>\n      </div>\n    </div>\n    <p class=\"copy\">Copyright © 2026 Phai Family by Monrak Net (กีรติ กิจติคุณ) · ภาษาไผ่ พัฒนาด้วยภาษา Rust · เว็บนี้เขียนด้วยภาษาไผ่</p>\n    <p class=\"copy build\" title=\"รหัสรุ่นคำนวณจากทุกไฟล์ของเว็บ เปลี่ยนเมื่อเว็บเปลี่ยน / the build id changes whenever the site does\">รุ่นเว็บ <code>")?;
    out.value(&( BUILD.id ))?;
    out.text("</code> · build เมื่อ ")?;
    out.value(&( BUILD.thai() ))?;
    out.text("</p>\n  </div>\n</footer>\n</body>\n</html>\n")?;
    Ok(())
}
