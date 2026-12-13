// Written by phs from pages/manual/rust-01.phs and layouts/manual.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::prelude::*;

pub fn render(req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
     let title = "1. เริ่มต้นกับ Rust"; 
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
    out.text("<h1>1. เริ่มต้นกับ Rust</h1>\n<p class=\"lead\">Rust คืออะไร ทำไมถึงน่าเรียน และโปรแกรมแรกของคุณ</p>\n\n<h2>Rust คืออะไร</h2>\n<p>Rust เป็นภาษาโปรแกรมที่ได้โปรแกรมเร็วเท่า C และ C++ แต่ปลอดภัยกว่ามาก คอมไพเลอร์ของ Rust ตรวจโค้ดอย่างละเอียดก่อนจะยอมสร้างโปรแกรมให้ จึงจับบั๊กประเภทที่ภาษาอื่นปล่อยหลุดไปถึงผู้ใช้ได้ตั้งแต่ตอนเขียน เช่น ใช้หน่วยความจำที่คืนไปแล้ว ลืมจัดการกรณีที่ไม่มีค่า หรือสองเธรดแก้ข้อมูลเดียวกันพร้อมกัน</p>\n<p>Rust ใช้สร้างได้ทั้งโปรแกรมบน Windows, เว็บเซิร์ฟเวอร์, เครื่องมือบรรทัดคำสั่ง, เกม ไปจนถึงระบบปฏิบัติการ</p>\n\n<h2>ภาษาคอมไพล์ หมายความว่าอะไร</h2>\n<p>โค้ด Rust ที่คุณเขียน (ไฟล์ <code>.rs</code>) คอมพิวเตอร์ยังรันไม่ได้ทันที ต้องผ่าน<b>คอมไพเลอร์</b> (<code>rustc</code>) ก่อน มันจะแปลงโค้ดเป็นไฟล์ <code>.exe</code> ที่รันได้เลย ขั้นตอนนี้เรียกว่า <b>build</b> ถ้าโค้ดผิด คอมไพเลอร์จะไม่ยอมสร้าง <code>.exe</code> และบอกว่าผิดตรงไหน</p>\n\n<h2>Cargo: ผู้ช่วยจัดการโปรเจกต์</h2>\n<p>ใน Rust แทบไม่มีใครเรียก <code>rustc</code> เอง เราใช้ <b>Cargo</b> ซึ่งมากับ Rust อยู่แล้ว Cargo ทำหน้าที่สร้างโปรเจกต์ build รันเทสต์ และดาวน์โหลดไลบรารี (ใน Rust เรียกไลบรารีว่า <b>crate</b>) จาก <a href=\"https://crates.io\">crates.io</a></p>\n<table>\n  <tr><th>คำสั่ง</th><th>ทำอะไร</th><th>ใน Phai Studio</th></tr>\n  <tr><td><code>cargo new ชื่อ</code></td><td>สร้างโปรเจกต์ใหม่</td><td>File &gt; New project</td></tr>\n  <tr><td><code>cargo build</code></td><td>build</td><td><kbd>Ctrl+B</kbd></td></tr>\n  <tr><td><code>cargo run</code></td><td>build แล้วรัน</td><td><kbd>Ctrl+F5</kbd></td></tr>\n  <tr><td><code>cargo test</code></td><td>รันเทสต์</td><td><kbd>Ctrl+R, T</kbd></td></tr>\n  <tr><td><code>cargo add ชื่อ</code></td><td>เพิ่ม crate</td><td>Project &gt; Manage Crates</td></tr>\n</table>\n\n<h2>โครงสร้างโปรเจกต์</h2>\n<pre><code>hello/\n├── Cargo.toml      ← ชื่อโปรเจกต์ เวอร์ชัน และ crate ที่ใช้\n└── src/\n    └── main.rs     ← โปรแกรมเริ่มทำงานที่นี่</code></pre>\n\n<h2>โปรแกรมแรก</h2>\n<pre><code>fn main() {\n    println!(\"สวัสดี Rust!\");\n}</code></pre>\n<ul>\n  <li><code>fn</code> คือการประกาศฟังก์ชัน <code>main</code> เป็นฟังก์ชันพิเศษ โปรแกรมเริ่มที่นี่เสมอ</li>\n  <li><code>{ }</code> ครอบสิ่งที่อยู่ในฟังก์ชัน</li>\n  <li><code>println!</code> พิมพ์ข้อความแล้วขึ้นบรรทัดใหม่ เครื่องหมาย <code>!</code> บอกว่ามันเป็น <b>macro</b> (ตอนนี้คิดว่าเป็นฟังก์ชันชนิดพิเศษไปก่อน)</li>\n  <li>ทุกคำสั่งจบด้วย <code>;</code></li>\n</ul>\n\n<h3>ใส่ค่าลงในข้อความ</h3>\n<pre><code>fn main() {\n    let name = \"ไผ่\";\n    let age = 7;\n    println!(\"ชื่อ {name} อายุ {age} ปี\");\n    println!(\"ปีหน้าอายุ {} ปี\", age + 1);\n}</code></pre>\n<p>เขียนชื่อตัวแปรใน <code>{ }</code> ได้เลย หรือใช้ <code>{}</code> เปล่า ๆ แล้วใส่ค่าตามหลัง</p>\n\n<h3>Comment</h3>\n<pre><code>// บรรทัดนี้คอมไพเลอร์ไม่อ่าน ใช้อธิบายโค้ด\n/* หรือแบบ\n   หลายบรรทัด */\n/// comment สามขีด ใช้อธิบายฟังก์ชันที่อยู่ข้างล่าง แสดงตอนเอาเมาส์ชี้</code></pre>\n\n<div class=\"try\">สร้างโปรเจกต์ใหม่แบบ console ใน Phai Studio หรือ <code>cargo new hello</code> แก้ <code>main.rs</code> ให้พิมพ์ชื่อของคุณสามบรรทัด กด <kbd>Ctrl+F5</kbd> แล้วลองลบ <code>;</code> ออกหนึ่งตัวเพื่อดูว่าคอมไพเลอร์บอกอะไร</div>\n<p class=\"muted\">บทนี้มาจากบทเรียน Rust ในคู่มือของสตูดิโอไผ่ · Phai Studio</p>\n")?;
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
