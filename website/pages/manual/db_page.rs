// Written by phs from pages/manual/db.phs and layouts/manual.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::page_5_db::*;
use crate::phs_site::prelude::*;

pub fn render(page: &Page, req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
    let Page { .. } = page;
     let title = "เลือกฐานข้อมูล"; 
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
    out.text("<h1>เลือกฐานข้อมูล</h1>\n<p class=\"lead\">เว็บภาษาไผ่ต่อฐานข้อมูลได้หลายแบบด้วยโค้ดชุดเดียวกัน เปลี่ยนฐานด้วยที่อยู่ใน <code>PHS_DB</code> อย่างเดียว คลิกฐานที่คุณใช้</p>\n\n<div class=\"cards\">\n")?;
     for d in DBS { 
    out.text("  <a class=\"card\" href=\"")?;
    out.url(&( d.href ))?;
    out.text("\"><b>")?;
    out.value(&( d.name ))?;
    out.text("</b><span>")?;
    out.value(&( d.fit ))?;
    out.text("</span><code>")?;
    out.value(&( d.url ))?;
    out.text("</code></a>\n")?;
     } 
    out.text("</div>\n<p>ยังไม่แน่ใจ: เริ่มที่ <a href=\"/manual/database\">ฐานข้อมูลไผ่ในตัวเว็บ</a> ไม่ต้องตั้งอะไรเลย วันหลังย้ายไปฐานอื่นก็แค่เปลี่ยน <code>PHS_DB</code> (และย้ายข้อมูล)</p>\n\n<h2>ทุกฐานใช้แบบเดียวกัน</h2>\n<p>ภาษาไผ่ต่อฐานข้อมูลผ่าน <b>phs-db</b> ซึ่งใช้ตัวต่อเดียวกับ สตูดิโอฐานข้อมูลไผ่ · Phai DB Studio ฐานไหนที่สตูดิโอต่อได้ เว็บก็ต่อได้\nและแต่ละ thread ของเว็บถือการเชื่อมต่อของตัวเองไว้ใช้ทุกคำขอ ไม่เปิดปิดใหม่ทุกครั้ง</p>\n\n<h3>1. เพิ่ม phs-db ใน <code>Cargo.toml</code></h3>\n<pre><code>")?;
    out.value(&( CARGO ))?;
    out.text("</code></pre>\n\n<h3>2. <code>Db</code> และ <code>open_db</code> ใน <code>src/site.rs</code></h3>\n<p>ร้านจาก <a href=\"/manual/tutorial\">ร้านแรก ทีละขั้น</a> ที่ต่อฐานไหนก็ได้ ทั้งไฟล์นี้คือส่วนที่เกี่ยวกับฐานข้อมูลทั้งหมดของร้าน:</p>\n<pre><code>")?;
    out.value(&( SITE ))?;
    out.text("</code></pre>\n<ul>\n  <li><b><code>phs_db::open()</code></b> อ่านที่อยู่จาก <code>PHS_DB</code> ถ้าไม่ได้ตั้ง ใช้ไฟล์ <code>site.phdb</code> ในโฟลเดอร์ข้อมูลของเว็บ</li>\n  <li><b><code>make_tables</code></b> คือที่เดียวที่ต่างกันตามฐาน: แต่ละฐานเขียน \"id ที่เพิ่มเอง\" ไม่เหมือนกัน</li>\n  <li><b><code>order</code></b> ถามเลขของแถวที่เพิ่งเพิ่ม: PostgreSQL และ Firebird ใช้ <code>RETURNING id</code>, SQL Server ใช้ <code>OUTPUT INSERTED.id</code> (ถูกแม้มี trigger), ฐานอื่นใช้ <code>last_insert_id()</code></li>\n  <li>SQL ที่เหลือเหมือนกันทุกฐาน: เขียน <code>?</code> เป็นที่ของค่าเสมอ phs-db แปลงให้เป็น <code>$1</code> ของ PostgreSQL หรือ <code>@P1</code> ของ SQL Server เอง</li>\n</ul>\n\n<h3>3. คำสั่งที่ใช้บ่อย</h3>\n<pre><code>")?;
    out.value(&( USE ))?;
    out.text("</code></pre>\n\n<h3>4. ที่อยู่และรหัสผ่านไม่อยู่ในโค้ด</h3>\n<p>ที่อยู่ของฐานเขียนแบบ URL: <code>mysql://ผู้ใช้:รหัส@เครื่อง:พอร์ต/ฐาน</code> รหัสที่มีอักษรพิเศษเขียนแบบ % (<code>p%40ss</code> คือ <code>p@ss</code>)\nต่อท้ายด้วย <code>?ssl=1</code> เพื่อใช้ TLS และ <code>&amp;trust_cert=1</code> เมื่อเซิร์ฟเวอร์ใช้ใบรับรองที่ทำเอง</p>\n<ul>\n  <li>ตอนเขียน: ตั้ง <code>PHS_DB</code> ในหน้าต่างที่รัน <code>phs dev</code></li>\n  <li>บนเซิร์ฟเวอร์: ตั้ง <code>PHS_DB</code> ใน environment ของบริการเว็บ ให้อ่านได้เฉพาะผู้ใช้ของเว็บ (ให้ <code>phs serve</code> อ่านจาก <code>db</code> ใน <code>/etc/phs/sites/ชื่อ.toml</code> เอง: กำลังทำ)</li>\n  <li>ผู้ใช้ของฐานข้อมูลที่เว็บใช้ ให้สิทธิ์แค่ฐานของเว็บนั้น หน้าของแต่ละฐานมีคำสั่งสร้างผู้ใช้แบบนี้</li>\n</ul>\n\n<h3>5. เมื่อการเชื่อมต่อหลุด</h3>\n<p>เซิร์ฟเวอร์ฐานข้อมูลปิดการเชื่อมต่อที่ไม่ได้ใช้นาน (MySQL ปิดหลัง 8 ชั่วโมง) หรือรีสตาร์ต phs-db จัดการให้:</p>\n<ul>\n  <li>การเชื่อมต่อที่ว่างเกิน 30 วินาที ถูกลองด้วย <code>SELECT 1</code> ก่อนใช้ ถ้าหลุดแล้วต่อใหม่เอง</li>\n  <li>คำสั่งที่เจอการหลุดพอดีได้ error กลับไป (ไม่ส่งซ้ำเอง เพราะการเขียนอาจลงไปแล้ว) คำสั่งถัดไปต่อใหม่เอง</li>\n  <li>หลุดกลาง <code>transaction</code>: ทั้งก้อนถูกย้อน และได้ error</li>\n</ul>\n\n<h2>ทดสอบกับฐานข้อมูลจริงแล้ว</h2>\n<p>ร้านตัวอย่าง <code>manual/examples/shop-any</code> มีเทสต์ชุดเดียวกันที่รันกับทุกฐาน: สร้างตารางและสินค้าภาษาไทย, เลขใบสั่ง, สั่งสามชิ้นพร้อมกัน, สั่งที่ล้มกลางทางแล้วย้อนทั้งหมด,\nค่าที่พยายามเป็น SQL, 4 thread สั่งพร้อมกัน 100 ใบ และเวลาอ่านหน้าแรก 200 ครั้งบนการเชื่อมต่อที่ถือไว้ (รันบนเครื่องเดียวกับฐาน 13 ธ.ค. 2026)</p>\n<table>\n  <tr><th>ฐานข้อมูล</th><th>ผล</th><th>อ่านหน้าแรก</th></tr>\n  <tr><td>ฐานข้อมูลไผ่ในตัวเว็บ</td><td>ผ่าน</td><td>0.1 ms</td></tr>\n  <tr><td>ฐานข้อมูลไผ่แบบเซิร์ฟเวอร์</td><td>ผ่าน</td><td>1.8 ms</td></tr>\n  <tr><td>MySQL 8.0</td><td>ผ่าน รวมทั้งการเชื่อมต่อที่เซิร์ฟเวอร์ตัด (KILL) แล้วต่อใหม่เอง</td><td>1.8 ms</td></tr>\n  <tr><td>SQL Server 2025 Express</td><td>ผ่าน</td><td>1.3 ms</td></tr>\n  <tr><td>PostgreSQL 18</td><td>ผ่าน</td><td>1.0 ms</td></tr>\n  <tr><td>MariaDB 11.8 ผ่าน SSH</td><td>ผ่าน ทุกคำสั่งไปกลับผ่านเครือข่าย (<a href=\"/manual/db-ssh\">ดูหน้า SSH</a>)</td><td>9-11 ms ต่อคำสั่ง</td></tr>\n  <tr><td>Firebird</td><td>ยังไม่ได้รันกับเว็บ (ไม่มีในเครื่องที่ทดสอบ)</td><td></td></tr>\n</table>\n<p>รันเองได้: <code>cd manual/examples/shop-any</code> แล้ว <code>cargo test -- --nocapture</code> ฐานในเครื่องของคุณใส่ที่อยู่ใน <code>PHS_TEST_MYSQL</code>, <code>PHS_TEST_PG</code>, <code>PHS_TEST_MSSQL</code>, <code>PHS_TEST_FIREBIRD</code> (ที่ไม่ได้ตั้งจะข้าม)</p>\n")?;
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
