// Written by phs from pages/manual/database.phs and layouts/manual.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::page_4_database::*;
use crate::phs_site::prelude::*;

pub fn render(page: &Page, req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
    let Page { .. } = page;
     let title = "ฐานข้อมูลไผ่ในตัวเว็บ"; 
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
    { let part: &crate::phs_site::part_1_dbpick::Part = &( req.path() ); crate::phs_site::part_1_dbpick_part::render(part, req, out)?; }
    out.text("\n<h1>ฐานข้อมูลไผ่ในตัวเว็บ</h1>\n<p class=\"lead\">เริ่มที่ฐานข้อมูลไผ่ · Phai SQL: อยู่ในโปรแกรมเดียวกับเว็บ ไม่ต้องตั้งเซิร์ฟเวอร์ฐานข้อมูล ไม่ต้องมีรหัสผ่านให้หลุด</p>\n\n<h2>ทำไมเริ่มที่ฐานข้อมูลไผ่</h2>\n<table>\n  <tr><th></th><th>ฐานข้อมูลไผ่ · Phai SQL</th></tr>\n  <tr><td>ติดตั้ง</td><td>ไม่ต้อง: เป็นไลบรารีที่ build รวมเข้าไปในโปรแกรมของเว็บ</td></tr>\n  <tr><td>ข้อมูลอยู่ที่ไหน</td><td>ไฟล์เดียว เช่น <code>shop.phdb</code> ในโฟลเดอร์ข้อมูลของเว็บ สำรองก็คัดลอกไฟล์ (หรือ <code>backup_to</code> ขณะเว็บรันอยู่)</td></tr>\n  <tr><td>เร็ว</td><td>ไม่มี socket คั่น ไม่ต้อง login ทุกคำขอ ร้านตัวอย่างอ่าน 100 แถวทุกคำขอ ตอบได้ราว 2,000 หน้าต่อวินาที</td></tr>\n  <tr><td>เปิดดูด้วยอะไร</td><td>รูปแบบไฟล์เดียวกับ SQLite: ออกแบบตาราง ดูข้อมูล รัน SQL ได้ใน สตูดิโอฐานข้อมูลไผ่ · Phai DB Studio</td></tr>\n  <tr><td>ปลอดภัย</td><td>เข้ารหัสทั้งไฟล์ได้ (รูปแบบเดียวกับ SQLCipher 4) และบน Linux กำแพงของเว็บให้เว็บเขียนได้แค่โฟลเดอร์ข้อมูลของตัวเอง</td></tr>\n</table>\n<p>เว็บส่วนใหญ่ (ร้านค้า ระบบในสำนักงาน ระบบจองคิว) ใช้ฐานข้อมูลไผ่ได้ตั้งแต่วันแรกจนโตมาก ถ้าต้องต่อฐานข้อมูลที่มีอยู่แล้ว (MySQL, PostgreSQL, SQL Server, Firebird) <a href=\"/manual/db\">เลือกฐานข้อมูล</a> ได้</p>\n\n<h2>1. เพิ่ม phai-sql ใน <code>Cargo.toml</code></h2>\n<pre><code>")?;
    out.value(&( CARGO ))?;
    out.text("</code></pre>\n<p>(ที่อยู่ <code>path</code> คือที่ที่คุณวางต้นฉบับ phai-sql ไว้ ตามหน้า <a href=\"/manual/install\">ติดตั้ง</a> ข้อ 2)</p>\n\n<h2>2. <code>Db</code> และ <code>open_db</code> ใน <code>src/site.rs</code></h2>\n<p>ถ้า <code>src/site.rs</code> มี <code>pub struct Db</code> และ <code>pub fn open_db()</code> ภาษาไผ่จะเปิดฐานข้อมูลให้หนึ่งตัวต่อ thread ตอนเริ่ม แล้วส่ง <code>db</code> ให้ <code>load</code> และ <code>post_...</code> ของทุกหน้า</p>\n<p>นี่คือ <code>src/site.rs</code> ของร้านจาก <a href=\"/manual/tutorial\">ร้านแรก ทีละขั้น</a> ที่ย้ายสินค้ามาไว้ในฐานข้อมูลแล้ว:</p>\n<pre><code>")?;
    out.value(&( SITE ))?;
    out.text("</code></pre>\n<ul>\n  <li><b><code>data_dir()</code></b> ตอนเขียนใช้ <code>data/</code> บนเซิร์ฟเวอร์ <code>phs serve</code> บอกโฟลเดอร์ของเว็บผ่าน <code>PHS_DATA</code> (อยู่นอก <code>public/</code> เสมอ ไม่มีทางถูกดาวน์โหลด)</li>\n  <li><b><code>MAKING</code></b> ทุก thread เรียก <code>open_db</code> พร้อมกันตอนเริ่ม ตัวล็อกนี้ให้ thread แรกสร้างไฟล์คนเดียว ที่เหลือรอแล้วเปิดไฟล์ที่สร้างเสร็จแล้ว</li>\n  <li><b><code>product_of</code></b> แปลงแถวของ SQL (<code>Value</code>) เป็น <code>Product</code> ของร้าน หน้า <code>.phs</code> จึงเห็นแต่ชนิดของร้าน ไม่เห็น SQL</li>\n  <li>เมธอดของร้าน (<code>products</code>, <code>product</code>, <code>order</code>) อยู่บน <code>Db</code> หน้าเรียก <code>db.products()?</code> ได้เลย</li>\n</ul>\n\n<h2>3. ใช้ในหน้า</h2>\n<pre><code>")?;
    out.value(&( PRODUCT_RS ))?;
    out.text("</code></pre>\n<p><code>db.order(...)</code> คืนเลขใบสั่งที่ฐานข้อมูลเพิ่งสร้าง (<code>last_insert_rowid</code>) หน้า <code>.phs</code> ไม่ต้องเปลี่ยนเลย</p>\n<div class=\"note\">หน้า <code>.phs</code> มองไม่เห็น <code>db</code> ตั้งใจให้เป็นแบบนี้: ทุกการอ่านเขียนฐานข้อมูลอยู่ใน <code>.rs</code> จึงไม่มีทางเผลอยิง SQL ทีละแถวในลูปของหน้า</div>\n\n<h2>4. คำสั่งที่ใช้บ่อย</h2>\n<table>\n  <tr><th>เมธอด</th><th>ทำอะไร</th></tr>\n  <tr><td><code>query(sql, &amp;[ค่า])</code></td><td>SELECT ได้ <code>.columns</code> และ <code>.rows</code> (แถวละ <code>Vec&lt;Value&gt;</code>)</td></tr>\n  <tr><td><code>query_each(sql, &amp;[ค่า], &amp;mut |แถว| ...)</code></td><td>SELECT ทีละแถวโดยไม่เก็บทั้งหมดไว้ในหน่วยความจำ (ตารางใหญ่ ส่งออก CSV) closure คืน <code>false</code> เมื่อพอแล้ว</td></tr>\n  <tr><td><code>execute(sql, &amp;[ค่า])</code></td><td>CREATE, INSERT, UPDATE, DELETE, BEGIN, COMMIT คั่นหลายคำสั่งด้วย <code>;</code> ได้ คืนจำนวนแถวที่เปลี่ยน</td></tr>\n  <tr><td><code>last_insert_rowid()</code></td><td>id ของแถวที่ INSERT ล่าสุดของการเชื่อมต่อนี้</td></tr>\n  <tr><td><code>backup_to(ไฟล์ใหม่)</code></td><td>สำรองทั้งฐานข้อมูลขณะเว็บรันอยู่</td></tr>\n</table>\n<p><code>Value</code> มี <code>Null</code>, <code>Integer</code>, <code>Real</code>, <code>Text</code>, <code>Blob</code> และแปลงจากค่าของ Rust ได้ด้วย <code>.into()</code> (<code>i64</code>, <code>i32</code>, <code>f64</code>, <code>&amp;str</code>, <code>String</code>, <code>Vec&lt;u8&gt;</code>)</p>\n\n<h3>ส่งค่าเป็น parameter เสมอ</h3>\n<pre><code>")?;
    out.value(&( PARAMS ))?;
    out.text("</code></pre>\n<div class=\"warn\"><code>phs audit</code> เตือนทุกที่ที่สร้าง SQL ด้วย <code>format!</code> ถ้าจำเป็นจริง (เช่นชื่อคอลัมน์ที่ให้คนเลือกเรียง) ให้ตรวจค่ากับรายการที่ยอมรับก่อนเสมอ</div>\n\n<h3>หลายคำสั่งที่ต้องสำเร็จพร้อมกัน</h3>\n<pre><code>")?;
    out.value(&( TX ))?;
    out.text("</code></pre>\n<p>ถ้าคำสั่งไหนผิด <code>?</code> พาออกจากฟังก์ชันก่อนถึง <code>COMMIT</code> และไม่มีอะไรลงฐานข้อมูล</p>\n\n<h2>5. ดูข้อมูลด้วยสตูดิโอฐานข้อมูลไผ่</h2>\n<p>เปิดไฟล์ <code>data/shop.phdb</code> ใน สตูดิโอฐานข้อมูลไผ่ · Phai DB Studio ได้เลย: ดูตาราง แก้ข้อมูล รัน SQL ออกแบบตารางใหม่ แล้วให้เว็บใช้</p>\n\n<h2>ทดสอบแล้ว</h2>\n<p>ร้านตัวอย่าง <code>manual/examples/shop-db</code> มีเทสต์ 12 ข้อ ของการใช้ฐานข้อมูลไผ่แบบที่เว็บใช้จริง ผ่านทั้งหมด:</p>\n<ul>\n  <li>8 thread สั่งพร้อมกัน 400 ใบ ไม่หาย ไม่ซ้ำ</li>\n  <li>transaction ที่ล้มกลางทาง ไม่เหลืออะไรในฐาน</li>\n  <li>ไฟล์ที่เข้ารหัส เปิดด้วยรหัสผิดไม่ได้ และไม่มีข้อความเปล่าในไฟล์</li>\n  <li>สำรอง (<code>backup_to</code>) ขณะคนกำลังสั่ง: ทุกไฟล์สำรองเปิดได้และครบ</li>\n  <li>อ่านตาราง 200,000 แถวทีละแถวด้วย <code>query_each</code> ไม่โหลดทั้งหมดเข้าหน่วยความจำ</li>\n  <li>ภาษาไทย, NULL และ BLOB 1 MB กลับมาเหมือนเดิม</li>\n  <li>ไฟล์เสีย 5 แบบ ได้ error ไม่ทำให้เว็บล้ม</li>\n  <li>ดิสก์เต็ม: การเขียนถูกปฏิเสธ ข้อมูลเดิมครบ และเขียนต่อได้เมื่อมีที่ (เจอและแก้ใน phai-sql แล้ว)</li>\n  <li>การเขียนล้มกลาง commit: การเชื่อมต่อเดิมเห็นไฟล์เหมือนก่อนเขียน และเขียนต่อได้</li>\n  <li>ค่าที่พยายามเป็น SQL ถูกเก็บเป็นข้อความ</li>\n  <li>สองหน้าเขียนพร้อมกัน: หน้าที่สองรอ แล้วได้ <code>Busy</code> เมื่อรอนานเกิน ไม่ค้าง</li>\n</ul>\n\n<div class=\"try\">เพิ่มคอลัมน์ <code>stock</code> ให้ตาราง <code>product</code> แสดงในหน้าสินค้า และใช้ BEGIN ... COMMIT ตามข้อ 4 ลดจำนวนตอนสั่งซื้อ (ลบ <code>data/shop.phdb</code> ก่อน เพื่อให้ <code>open_db</code> สร้างตารางใหม่)</div>\n")?;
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
