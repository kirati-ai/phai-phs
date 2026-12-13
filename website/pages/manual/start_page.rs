// Written by phs from pages/manual/start.phs and layouts/manual.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::prelude::*;

pub fn render(req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
     let title = "ภาษาไผ่คืออะไร"; 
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
    out.text("<h1>ภาษาไผ่คืออะไร</h1>\n<p class=\"lead\">ภาษาสำหรับทำเว็บฝั่งเซิร์ฟเวอร์ เขียนง่ายแบบหน้าเว็บ แต่ทำงานเป็นโปรแกรม Rust</p>\n\n<h2>หนึ่งไฟล์คือหนึ่งหน้า</h2>\n<p>เขียนแบบที่คนทำเว็บคุ้นเคย: ไฟล์ <code>pages/shop.phs</code> คือหน้า <code>/shop</code> ข้างในเป็น HTML ธรรมดา\nตรงไหนอยากแสดงค่าก็ใส่ <code>&lt;?= ค่า ?&gt;</code> แก้ไฟล์แล้วบันทึก เบราว์เซอร์รีเฟรชให้เอง</p>\n<p>ก่อนขึ้นเว็บ ทุกหน้าถูกแปลงเป็นโค้ด Rust แล้ว <b>compile</b> เป็นโปรแกรมเดียว จึงได้สามอย่าง:</p>\n<table>\n  <tr><th>ได้อะไร</th><th>เพราะอะไร</th></tr>\n  <tr><td><b>ผิดตรงไหน รู้ตั้งแต่ build</b></td><td>พิมพ์ชื่อตัวแปรผิด ลืมกรณีไม่มีข้อมูล ส่งชนิดผิด compiler ไม่ยอมสร้างโปรแกรม และบอกไฟล์กับบรรทัดใน <code>.phs</code> ที่คุณเขียน คนใช้เว็บจึงไม่เจอหน้าขาวกลางคัน</td></tr>\n  <tr><td><b>เร็ว</b></td><td>ไม่มีการแปลภาษาตอนมีคนเปิดหน้า ร้านตัวอย่างอ่านสินค้า 100 แถวจากฐานข้อมูลทุกคำขอ แล้วยังตอบได้ราว 2,000 หน้าต่อวินาที (1.5 ถึง 2.2 เท่าของหน้าเดียวกันบน Apache + PHP 8.4) ใช้หน่วยความจำ 18 MB</td></tr>\n  <tr><td><b>ปลอดภัยโดยไม่ต้องจำ</b></td><td>ทุกค่าถูก escape ตามที่ที่มันอยู่ ทุกฟอร์มมีตัวกัน CSRF และบน Linux แต่ละเว็บอยู่ในกำแพงของตัวเอง</td></tr>\n</table>\n\n<h2>ไฟล์ของเว็บหนึ่งเว็บ</h2>\n<pre><code>ร้านของฉัน/\n├── Cargo.toml            ← ชื่อเว็บ และไลบรารีที่ใช้\n├── pages/                ← ที่อยู่ของไฟล์ คือที่อยู่ของหน้า\n│   ├── index.phs         ← /\n│   ├── index.rs          ← งานคิดของหน้า / (ดึงข้อมูล รับฟอร์ม)\n│   └── product/\n│       ├── [id].phs      ← /product/42  (req.param(\"id\") ได้ \"42\")\n│       └── [id].rs\n├── layouts/main.phs      ← โครงที่ทุกหน้าใช้ร่วมกัน\n├── parts/                ← ชิ้นส่วนที่ใช้ซ้ำ (การ์ดสินค้า ฯลฯ)\n├── public/               ← css รูป ไฟล์ที่ส่งตรง\n└── src/site.rs           ← ฟังก์ชันและข้อมูลที่ทุกหน้าเห็น</code></pre>\n<p>ไฟล์ที่ลงท้าย <code>_page.rs</code> และ <code>src/phs_site.rs</code> phs เขียนให้ตอน build อย่าแก้เอง (เหมือน <code>_ui.rs</code> ของฟอร์มในสตูดิโอไผ่)</p>\n\n<h2>แท็กทั้งหมด</h2>\n<table>\n  <tr><th>แท็ก</th><th>ทำอะไร</th></tr>\n  <tr><td><code>&lt;?= ค่า ?&gt;</code></td><td>แสดงค่า escape ให้เสมอตามที่ที่มันอยู่ (ข้อความ, attribute, URL, ใน <code>&lt;script&gt;</code>)</td></tr>\n  <tr><td><code>&lt;?phs ... ?&gt;</code></td><td><code>if</code>, <code>for</code>, <code>match</code>, <code>let</code> เขียนแบบ Rust มีปีกกาเปิดปิด</td></tr>\n  <tr><td><code>&lt;?part \"card\" p ?&gt;</code></td><td>ใส่ชิ้นส่วน <code>parts/card.phs</code></td></tr>\n  <tr><td><code>&lt;?raw html ?&gt;</code></td><td>HTML ที่เชื่อได้ (ค่าชนิด <code>Html</code> เท่านั้น)</td></tr>\n  <tr><td><code>&lt;?# ... ?&gt;</code></td><td>หมายเหตุ ไม่ส่งไปถึงเบราว์เซอร์</td></tr>\n  <tr><td><code>&lt;?debug ค่า ?&gt;</code></td><td>แสดงค่าเฉพาะตอน <code>phs dev</code></td></tr>\n  <tr><td><code>&lt;?slot ?&gt;</code></td><td>ใน layout เท่านั้น: ที่ที่เนื้อหาของหน้าลง</td></tr>\n</table>\n<div class=\"note\">ในหน้า <code>.phs</code> เขียน <code>fn</code>, <code>mut</code>, <code>loop</code> หรือเรียกฐานข้อมูลไม่ได้ ตั้งใจให้เป็นแบบนี้: หน้าแค่แสดงค่า งานคิดอยู่ใน <code>.rs</code>\nหน้าจึงอ่านง่าย และไม่มีทางเผลอยิง SQL ทีละแถวในลูป</div>\n\n<h2>เครื่องมือ <code>phs</code></h2>\n<table>\n  <tr><th>คำสั่ง</th><th>ทำอะไร</th></tr>\n  <tr><td><code>phs new ชื่อ</code></td><td>สร้างเว็บใหม่</td></tr>\n  <tr><td><code>phs dev</code></td><td>รันที่ http://127.0.0.1:8080 แก้ไฟล์แล้ว build และรีเฟรชให้เอง</td></tr>\n  <tr><td><code>phs check</code></td><td>ตรวจหน้าอย่างเดียว ไม่ build</td></tr>\n  <tr><td><code>phs audit</code></td><td>ตรวจโค้ดของเว็บหาสิ่งที่ไม่ปลอดภัย (เช่น SQL ที่ต่อสตริงเอง)</td></tr>\n  <tr><td><code>phs build --release</code></td><td>build เป็นโปรแกรมสำหรับขึ้นเซิร์ฟเวอร์</td></tr>\n  <tr><td><code>phs pack --sign กุญแจ.key</code></td><td>ห่อทั้งเว็บเป็นไฟล์ <code>.phsa</code> ไฟล์เดียว พร้อมลายเซ็น</td></tr>\n  <tr><td><code>phs serve</code></td><td>บนเซิร์ฟเวอร์: รันทุกเว็บของเครื่อง สลับรุ่นใหม่โดยคนใช้ไม่หลุด</td></tr>\n  <tr><td><code>phs bench URL</code></td><td>วัดความเร็วด้วยตัวเอง</td></tr>\n</table>\n\n<div class=\"try\">อ่านหน้า <a href=\"/manual/install\">ติดตั้ง</a> แล้วพิมพ์ <code>phs new ลองดู</code>, <code>cd ลองดู</code>, <code>phs dev</code> เปิด http://127.0.0.1:8080 แก้ข้อความใน <code>pages/index.phs</code> แล้วดูเบราว์เซอร์เปลี่ยนเอง</div>\n")?;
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
