// Written by phs from pages/database.phs and layouts/main.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::page_2_database::*;
use crate::phs_site::prelude::*;

pub fn render(page: &Page, req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
    let Page { .. } = page;
     let title = "ฐานข้อมูลไผ่ในตัวเว็บ"; 
    out.text("<!doctype html>\n<html lang=\"th\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>")?;
    out.value(&( title ))?;
    out.text(" - ")?;
    out.value(&( site_name() ))?;
    out.text("</title>\n<link rel=\"stylesheet\" href=\"/help.css\">\n<link rel=\"icon\" href=\"/logo.svg\">\n<script")?;
    out.text(&req.nonce_attr())?;
    out.text(">try{if(JSON.parse(localStorage.getItem('phai-help-hidden'))&&innerWidth>860)document.documentElement.classList.add('nav-hidden')}catch(e){}</script>\n<script src=\"/help.js\" defer")?;
    out.text(&req.nonce_attr())?;
    out.text("></script>\n</head>\n<body>\n<div class=\"layout\">\n<nav id=\"nav\">\n<div class=\"nav-head\"><a class=\"brand\" href=\"/\"><img src=\"/logo.svg\" alt=\"\" width=\"26\" height=\"26\">")?;
    out.value(&( site_name() ))?;
    out.text("</a><button class=\"nav-close\" type=\"button\" title=\"ปิดเมนู\" aria-label=\"ปิดเมนู\"><svg class=\"ni\" viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"M15 6l-6 6 6 6M20 6l-6 6 6 6\"/></svg></button><input class=\"nav-search\" type=\"search\" placeholder=\"ค้นหาในเมนู…\" aria-label=\"ค้นหาในเมนู\"></div>\n<div class=\"nav-body\">\n<a href=\"/\"")?;
     if req.path() == "/" { 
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
    out.text("\r\n<h1>ฐานข้อมูลไผ่ในตัวเว็บ</h1>\r\n<p class=\"lead\">เริ่มที่ฐานข้อมูลไผ่ · Phai SQL: อยู่ในโปรแกรมเดียวกับเว็บ ไม่ต้องตั้งเซิร์ฟเวอร์ฐานข้อมูล ไม่ต้องมีรหัสผ่านให้หลุด</p>\r\n\r\n<h2>ทำไมเริ่มที่ฐานข้อมูลไผ่</h2>\r\n<table>\r\n  <tr><th></th><th>ฐานข้อมูลไผ่ · Phai SQL</th></tr>\r\n  <tr><td>ติดตั้ง</td><td>ไม่ต้อง: เป็นไลบรารีที่ build รวมเข้าไปในโปรแกรมของเว็บ</td></tr>\r\n  <tr><td>ข้อมูลอยู่ที่ไหน</td><td>ไฟล์เดียว เช่น <code>shop.phdb</code> ในโฟลเดอร์ข้อมูลของเว็บ สำรองก็คัดลอกไฟล์ (หรือ <code>backup_to</code> ขณะเว็บรันอยู่)</td></tr>\r\n  <tr><td>เร็ว</td><td>ไม่มี socket คั่น ไม่ต้อง login ทุกคำขอ ร้านตัวอย่างอ่าน 100 แถวทุกคำขอ ตอบได้ราว 2,000 หน้าต่อวินาที</td></tr>\r\n  <tr><td>เปิดดูด้วยอะไร</td><td>รูปแบบไฟล์เดียวกับ SQLite: ออกแบบตาราง ดูข้อมูล รัน SQL ได้ใน สตูดิโอฐานข้อมูลไผ่ · Phai DB Studio</td></tr>\r\n  <tr><td>ปลอดภัย</td><td>เข้ารหัสทั้งไฟล์ได้ (รูปแบบเดียวกับ SQLCipher 4) และบน Linux กำแพงของเว็บให้เว็บเขียนได้แค่โฟลเดอร์ข้อมูลของตัวเอง</td></tr>\r\n</table>\r\n<p>เว็บส่วนใหญ่ (ร้านค้า ระบบในสำนักงาน ระบบจองคิว) ใช้ฐานข้อมูลไผ่ได้ตั้งแต่วันแรกจนโตมาก ถ้าต้องต่อฐานข้อมูลที่มีอยู่แล้ว (MySQL, PostgreSQL, SQL Server, Firebird) <a href=\"/db\">เลือกฐานข้อมูล</a> ได้</p>\r\n\r\n<h2>1. เพิ่ม phai-sql ใน <code>Cargo.toml</code></h2>\r\n<pre><code>")?;
    out.value(&( CARGO ))?;
    out.text("</code></pre>\r\n<p>(ที่อยู่ <code>path</code> คือที่ที่คุณวางต้นฉบับ phai-sql ไว้ ตามหน้า <a href=\"/install\">ติดตั้ง</a> ข้อ 2)</p>\r\n\r\n<h2>2. <code>Db</code> และ <code>open_db</code> ใน <code>src/site.rs</code></h2>\r\n<p>ถ้า <code>src/site.rs</code> มี <code>pub struct Db</code> และ <code>pub fn open_db()</code> ภาษาไผ่จะเปิดฐานข้อมูลให้หนึ่งตัวต่อ thread ตอนเริ่ม แล้วส่ง <code>db</code> ให้ <code>load</code> และ <code>post_...</code> ของทุกหน้า</p>\r\n<p>นี่คือ <code>src/site.rs</code> ของร้านจาก <a href=\"/tutorial\">ร้านแรก ทีละขั้น</a> ที่ย้ายสินค้ามาไว้ในฐานข้อมูลแล้ว:</p>\r\n<pre><code>")?;
    out.value(&( SITE ))?;
    out.text("</code></pre>\r\n<ul>\r\n  <li><b><code>data_dir()</code></b> ตอนเขียนใช้ <code>data/</code> บนเซิร์ฟเวอร์ <code>phs serve</code> บอกโฟลเดอร์ของเว็บผ่าน <code>PHS_DATA</code> (อยู่นอก <code>public/</code> เสมอ ไม่มีทางถูกดาวน์โหลด)</li>\r\n  <li><b><code>MAKING</code></b> ทุก thread เรียก <code>open_db</code> พร้อมกันตอนเริ่ม ตัวล็อกนี้ให้ thread แรกสร้างไฟล์คนเดียว ที่เหลือรอแล้วเปิดไฟล์ที่สร้างเสร็จแล้ว</li>\r\n  <li><b><code>product_of</code></b> แปลงแถวของ SQL (<code>Value</code>) เป็น <code>Product</code> ของร้าน หน้า <code>.phs</code> จึงเห็นแต่ชนิดของร้าน ไม่เห็น SQL</li>\r\n  <li>เมธอดของร้าน (<code>products</code>, <code>product</code>, <code>order</code>) อยู่บน <code>Db</code> หน้าเรียก <code>db.products()?</code> ได้เลย</li>\r\n</ul>\r\n\r\n<h2>3. ใช้ในหน้า</h2>\r\n<pre><code>")?;
    out.value(&( PRODUCT_RS ))?;
    out.text("</code></pre>\r\n<p><code>db.order(...)</code> คืนเลขใบสั่งที่ฐานข้อมูลเพิ่งสร้าง (<code>last_insert_rowid</code>) หน้า <code>.phs</code> ไม่ต้องเปลี่ยนเลย</p>\r\n<div class=\"note\">หน้า <code>.phs</code> มองไม่เห็น <code>db</code> ตั้งใจให้เป็นแบบนี้: ทุกการอ่านเขียนฐานข้อมูลอยู่ใน <code>.rs</code> จึงไม่มีทางเผลอยิง SQL ทีละแถวในลูปของหน้า</div>\r\n\r\n<h2>4. คำสั่งที่ใช้บ่อย</h2>\r\n<table>\r\n  <tr><th>เมธอด</th><th>ทำอะไร</th></tr>\r\n  <tr><td><code>query(sql, &amp;[ค่า])</code></td><td>SELECT ได้ <code>.columns</code> และ <code>.rows</code> (แถวละ <code>Vec&lt;Value&gt;</code>)</td></tr>\r\n  <tr><td><code>query_each(sql, &amp;[ค่า], &amp;mut |แถว| ...)</code></td><td>SELECT ทีละแถวโดยไม่เก็บทั้งหมดไว้ในหน่วยความจำ (ตารางใหญ่ ส่งออก CSV) closure คืน <code>false</code> เมื่อพอแล้ว</td></tr>\r\n  <tr><td><code>execute(sql, &amp;[ค่า])</code></td><td>CREATE, INSERT, UPDATE, DELETE, BEGIN, COMMIT คั่นหลายคำสั่งด้วย <code>;</code> ได้ คืนจำนวนแถวที่เปลี่ยน</td></tr>\r\n  <tr><td><code>last_insert_rowid()</code></td><td>id ของแถวที่ INSERT ล่าสุดของการเชื่อมต่อนี้</td></tr>\r\n  <tr><td><code>backup_to(ไฟล์ใหม่)</code></td><td>สำรองทั้งฐานข้อมูลขณะเว็บรันอยู่</td></tr>\r\n</table>\r\n<p><code>Value</code> มี <code>Null</code>, <code>Integer</code>, <code>Real</code>, <code>Text</code>, <code>Blob</code> และแปลงจากค่าของ Rust ได้ด้วย <code>.into()</code> (<code>i64</code>, <code>i32</code>, <code>f64</code>, <code>&amp;str</code>, <code>String</code>, <code>Vec&lt;u8&gt;</code>)</p>\r\n\r\n<h3>ส่งค่าเป็น parameter เสมอ</h3>\r\n<pre><code>")?;
    out.value(&( PARAMS ))?;
    out.text("</code></pre>\r\n<div class=\"warn\"><code>phs audit</code> เตือนทุกที่ที่สร้าง SQL ด้วย <code>format!</code> ถ้าจำเป็นจริง (เช่นชื่อคอลัมน์ที่ให้คนเลือกเรียง) ให้ตรวจค่ากับรายการที่ยอมรับก่อนเสมอ</div>\r\n\r\n<h3>หลายคำสั่งที่ต้องสำเร็จพร้อมกัน</h3>\r\n<pre><code>")?;
    out.value(&( TX ))?;
    out.text("</code></pre>\r\n<p>ถ้าคำสั่งไหนผิด <code>?</code> พาออกจากฟังก์ชันก่อนถึง <code>COMMIT</code> และไม่มีอะไรลงฐานข้อมูล</p>\r\n\r\n<h2>5. ดูข้อมูลด้วยสตูดิโอฐานข้อมูลไผ่</h2>\r\n<p>เปิดไฟล์ <code>data/shop.phdb</code> ใน สตูดิโอฐานข้อมูลไผ่ · Phai DB Studio ได้เลย: ดูตาราง แก้ข้อมูล รัน SQL ออกแบบตารางใหม่ แล้วให้เว็บใช้</p>\r\n\r\n<h2>ทดสอบแล้ว</h2>\r\n<p>ร้านตัวอย่าง <code>manual/examples/shop-db</code> มีเทสต์ 12 ข้อ ของการใช้ฐานข้อมูลไผ่แบบที่เว็บใช้จริง ผ่านทั้งหมด:</p>\r\n<ul>\r\n  <li>8 thread สั่งพร้อมกัน 400 ใบ ไม่หาย ไม่ซ้ำ</li>\r\n  <li>transaction ที่ล้มกลางทาง ไม่เหลืออะไรในฐาน</li>\r\n  <li>ไฟล์ที่เข้ารหัส เปิดด้วยรหัสผิดไม่ได้ และไม่มีข้อความเปล่าในไฟล์</li>\r\n  <li>สำรอง (<code>backup_to</code>) ขณะคนกำลังสั่ง: ทุกไฟล์สำรองเปิดได้และครบ</li>\r\n  <li>อ่านตาราง 200,000 แถวทีละแถวด้วย <code>query_each</code> ไม่โหลดทั้งหมดเข้าหน่วยความจำ</li>\r\n  <li>ภาษาไทย, NULL และ BLOB 1 MB กลับมาเหมือนเดิม</li>\r\n  <li>ไฟล์เสีย 5 แบบ ได้ error ไม่ทำให้เว็บล้ม</li>\r\n  <li>ดิสก์เต็ม: การเขียนถูกปฏิเสธ ข้อมูลเดิมครบ และเขียนต่อได้เมื่อมีที่ (เจอและแก้ใน phai-sql แล้ว)</li>\r\n  <li>การเขียนล้มกลาง commit: การเชื่อมต่อเดิมเห็นไฟล์เหมือนก่อนเขียน และเขียนต่อได้</li>\r\n  <li>ค่าที่พยายามเป็น SQL ถูกเก็บเป็นข้อความ</li>\r\n  <li>สองหน้าเขียนพร้อมกัน: หน้าที่สองรอ แล้วได้ <code>Busy</code> เมื่อรอนานเกิน ไม่ค้าง</li>\r\n</ul>\r\n\r\n<div class=\"try\">เพิ่มคอลัมน์ <code>stock</code> ให้ตาราง <code>product</code> แสดงในหน้าสินค้า และใช้ BEGIN ... COMMIT ตามข้อ 4 ลดจำนวนตอนสั่งซื้อ (ลบ <code>data/shop.phdb</code> ก่อน เพื่อให้ <code>open_db</code> สร้างตารางใหม่)</div>\r\n")?;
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
    out.text("</div>\n<p class=\"muted\">ภาษาไผ่ พัฒนาด้วยภาษา Rust · คู่มือนี้เองก็เป็นเว็บภาษาไผ่</p>\n</main>\n</div>\n</body>\n</html>\n")?;
    Ok(())
}
