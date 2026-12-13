// Written by phs from pages/db.phs and layouts/main.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::page_3_db::*;
use crate::phs_site::prelude::*;

pub fn render(page: &Page, req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
    let Page { .. } = page;
     let title = "เลือกฐานข้อมูล"; 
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
    out.text("<h1>เลือกฐานข้อมูล</h1>\r\n<p class=\"lead\">เว็บภาษาไผ่ต่อฐานข้อมูลได้หลายแบบด้วยโค้ดชุดเดียวกัน เปลี่ยนฐานด้วยที่อยู่ใน <code>PHS_DB</code> อย่างเดียว คลิกฐานที่คุณใช้</p>\r\n\r\n<div class=\"cards\">\r\n")?;
     for d in DBS { 
    out.text("  <a class=\"card\" href=\"")?;
    out.url(&( d.href ))?;
    out.text("\"><b>")?;
    out.value(&( d.name ))?;
    out.text("</b><span>")?;
    out.value(&( d.fit ))?;
    out.text("</span><code>")?;
    out.value(&( d.url ))?;
    out.text("</code></a>\r\n")?;
     } 
    out.text("</div>\r\n<p>ยังไม่แน่ใจ: เริ่มที่ <a href=\"/database\">ฐานข้อมูลไผ่ในตัวเว็บ</a> ไม่ต้องตั้งอะไรเลย วันหลังย้ายไปฐานอื่นก็แค่เปลี่ยน <code>PHS_DB</code> (และย้ายข้อมูล)</p>\r\n\r\n<h2>ทุกฐานใช้แบบเดียวกัน</h2>\r\n<p>ภาษาไผ่ต่อฐานข้อมูลผ่าน <b>phs-db</b> ซึ่งใช้ตัวต่อเดียวกับ สตูดิโอฐานข้อมูลไผ่ · Phai DB Studio ฐานไหนที่สตูดิโอต่อได้ เว็บก็ต่อได้\r\nและแต่ละ thread ของเว็บถือการเชื่อมต่อของตัวเองไว้ใช้ทุกคำขอ ไม่เปิดปิดใหม่ทุกครั้ง</p>\r\n\r\n<h3>1. เพิ่ม phs-db ใน <code>Cargo.toml</code></h3>\r\n<pre><code>")?;
    out.value(&( CARGO ))?;
    out.text("</code></pre>\r\n\r\n<h3>2. <code>Db</code> และ <code>open_db</code> ใน <code>src/site.rs</code></h3>\r\n<p>ร้านจาก <a href=\"/tutorial\">ร้านแรก ทีละขั้น</a> ที่ต่อฐานไหนก็ได้ ทั้งไฟล์นี้คือส่วนที่เกี่ยวกับฐานข้อมูลทั้งหมดของร้าน:</p>\r\n<pre><code>")?;
    out.value(&( SITE ))?;
    out.text("</code></pre>\r\n<ul>\r\n  <li><b><code>phs_db::open()</code></b> อ่านที่อยู่จาก <code>PHS_DB</code> ถ้าไม่ได้ตั้ง ใช้ไฟล์ <code>site.phdb</code> ในโฟลเดอร์ข้อมูลของเว็บ</li>\r\n  <li><b><code>make_tables</code></b> คือที่เดียวที่ต่างกันตามฐาน: แต่ละฐานเขียน \"id ที่เพิ่มเอง\" ไม่เหมือนกัน</li>\r\n  <li><b><code>order</code></b> ถามเลขของแถวที่เพิ่งเพิ่ม: PostgreSQL และ Firebird ใช้ <code>RETURNING id</code>, SQL Server ใช้ <code>OUTPUT INSERTED.id</code> (ถูกแม้มี trigger), ฐานอื่นใช้ <code>last_insert_id()</code></li>\r\n  <li>SQL ที่เหลือเหมือนกันทุกฐาน: เขียน <code>?</code> เป็นที่ของค่าเสมอ phs-db แปลงให้เป็น <code>$1</code> ของ PostgreSQL หรือ <code>@P1</code> ของ SQL Server เอง</li>\r\n</ul>\r\n\r\n<h3>3. คำสั่งที่ใช้บ่อย</h3>\r\n<pre><code>")?;
    out.value(&( USE ))?;
    out.text("</code></pre>\r\n\r\n<h3>4. ที่อยู่และรหัสผ่านไม่อยู่ในโค้ด</h3>\r\n<p>ที่อยู่ของฐานเขียนแบบ URL: <code>mysql://ผู้ใช้:รหัส@เครื่อง:พอร์ต/ฐาน</code> รหัสที่มีอักษรพิเศษเขียนแบบ % (<code>p%40ss</code> คือ <code>p@ss</code>)\r\nต่อท้ายด้วย <code>?ssl=1</code> เพื่อใช้ TLS และ <code>&amp;trust_cert=1</code> เมื่อเซิร์ฟเวอร์ใช้ใบรับรองที่ทำเอง</p>\r\n<ul>\r\n  <li>ตอนเขียน: ตั้ง <code>PHS_DB</code> ในหน้าต่างที่รัน <code>phs dev</code></li>\r\n  <li>บนเซิร์ฟเวอร์: ตั้ง <code>PHS_DB</code> ใน environment ของบริการเว็บ ให้อ่านได้เฉพาะผู้ใช้ของเว็บ (ให้ <code>phs serve</code> อ่านจาก <code>db</code> ใน <code>/etc/phs/sites/ชื่อ.toml</code> เอง: กำลังทำ)</li>\r\n  <li>ผู้ใช้ของฐานข้อมูลที่เว็บใช้ ให้สิทธิ์แค่ฐานของเว็บนั้น หน้าของแต่ละฐานมีคำสั่งสร้างผู้ใช้แบบนี้</li>\r\n</ul>\r\n\r\n<h3>5. เมื่อการเชื่อมต่อหลุด</h3>\r\n<p>เซิร์ฟเวอร์ฐานข้อมูลปิดการเชื่อมต่อที่ไม่ได้ใช้นาน (MySQL ปิดหลัง 8 ชั่วโมง) หรือรีสตาร์ต phs-db จัดการให้:</p>\r\n<ul>\r\n  <li>การเชื่อมต่อที่ว่างเกิน 30 วินาที ถูกลองด้วย <code>SELECT 1</code> ก่อนใช้ ถ้าหลุดแล้วต่อใหม่เอง</li>\r\n  <li>คำสั่งที่เจอการหลุดพอดีได้ error กลับไป (ไม่ส่งซ้ำเอง เพราะการเขียนอาจลงไปแล้ว) คำสั่งถัดไปต่อใหม่เอง</li>\r\n  <li>หลุดกลาง <code>transaction</code>: ทั้งก้อนถูกย้อน และได้ error</li>\r\n</ul>\r\n\r\n<h2>ทดสอบกับฐานข้อมูลจริงแล้ว</h2>\r\n<p>ร้านตัวอย่าง <code>manual/examples/shop-any</code> มีเทสต์ชุดเดียวกันที่รันกับทุกฐาน: สร้างตารางและสินค้าภาษาไทย, เลขใบสั่ง, สั่งสามชิ้นพร้อมกัน, สั่งที่ล้มกลางทางแล้วย้อนทั้งหมด,\r\nค่าที่พยายามเป็น SQL, 4 thread สั่งพร้อมกัน 100 ใบ และเวลาอ่านหน้าแรก 200 ครั้งบนการเชื่อมต่อที่ถือไว้ (รันบนเครื่องเดียวกับฐาน 13 ธ.ค. 2026)</p>\r\n<table>\r\n  <tr><th>ฐานข้อมูล</th><th>ผล</th><th>อ่านหน้าแรก</th></tr>\r\n  <tr><td>ฐานข้อมูลไผ่ในตัวเว็บ</td><td>ผ่าน</td><td>0.1 ms</td></tr>\r\n  <tr><td>ฐานข้อมูลไผ่แบบเซิร์ฟเวอร์</td><td>ผ่าน</td><td>1.8 ms</td></tr>\r\n  <tr><td>MySQL 8.0</td><td>ผ่าน รวมทั้งการเชื่อมต่อที่เซิร์ฟเวอร์ตัด (KILL) แล้วต่อใหม่เอง</td><td>1.8 ms</td></tr>\r\n  <tr><td>SQL Server 2025 Express</td><td>ผ่าน</td><td>1.3 ms</td></tr>\r\n  <tr><td>PostgreSQL 18</td><td>ยังไม่ได้รันกับเว็บ</td><td></td></tr>\r\n  <tr><td>Firebird</td><td>ยังไม่ได้รันกับเว็บ (ไม่มีในเครื่องที่ทดสอบ)</td><td></td></tr>\r\n</table>\r\n<p>รันเองได้: <code>cd manual/examples/shop-any</code> แล้ว <code>cargo test -- --nocapture</code> ฐานในเครื่องของคุณใส่ที่อยู่ใน <code>PHS_TEST_MYSQL</code>, <code>PHS_TEST_PG</code>, <code>PHS_TEST_MSSQL</code>, <code>PHS_TEST_FIREBIRD</code> (ที่ไม่ได้ตั้งจะข้าม)</p>\r\n")?;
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
