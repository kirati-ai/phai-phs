// Written by phs from pages/manual/database.phs and layouts/manual.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::page_5_database::*;
use crate::phs_site::prelude::*;

pub fn render(page: &Page, req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
    let Page { .. } = page;
     let title = req.tr("ฐานข้อมูลไผ่ในตัวเว็บ", "Phai SQL inside the site"); 
    out.text("<!doctype html>\n<html lang=\"")?;
    phs_put!(out, ( req.lang() ))?;
    out.text("\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>")?;
    phs_put!(out, ( title ))?;
    out.text(" - ")?;
    phs_put!(out, ( manual_name_in(req.lang()) ))?;
    out.text("</title>\n<link rel=\"stylesheet\" href=\"")?;
    phs_put_url!(out, ( BUILD.asset("/site.css") ))?;
    out.text("\">\n<link rel=\"stylesheet\" href=\"")?;
    phs_put_url!(out, ( BUILD.asset("/help.css") ))?;
    out.text("\">\n<link rel=\"icon\" href=\"")?;
    phs_put_url!(out, ( BUILD.asset("/logo.svg") ))?;
    out.text("\">\n<script")?;
    out.text(&req.nonce_attr())?;
    out.text(">try{if(JSON.parse(localStorage.getItem('phai-help-hidden'))&&innerWidth>860)document.documentElement.classList.add('nav-hidden')}catch(e){}</script>\n<script src=\"")?;
    out.local_url(&( BUILD.asset("/help.js") ))?;
    out.text("\" defer")?;
    out.text(&req.nonce_attr())?;
    out.text("></script>\n<script src=\"")?;
    out.local_url(&( BUILD.asset("/speed.js") ))?;
    out.text("\" defer")?;
    out.text(&req.nonce_attr())?;
    out.text("></script>\n</head>\n<body>\n<div id=\"grid-bg\" aria-hidden=\"true\"></div>\n")?;
    { let part: &crate::phs_site::part_4_top::Part = &( "manual" ); crate::phs_site::part_4_top_part::render(part, req, out)?; }
    out.text("\n<div class=\"doc\">\n<nav id=\"nav\">\n<div class=\"nav-head\"><a class=\"brand\" href=\"/manual\">")?;
    phs_put!(out, ( manual_name_in(req.lang()) ))?;
    out.text("</a><button class=\"nav-close\" type=\"button\" title=\"")?;
    phs_put!(out, (req.tr("ปิดเมนู", "Close the menu")))?;
    out.text("\" aria-label=\"")?;
    phs_put!(out, (req.tr("ปิดเมนู", "Close the menu")))?;
    out.text("\"><svg class=\"ni\" viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"M15 6l-6 6 6 6M20 6l-6 6 6 6\"/></svg></button><input class=\"nav-search\" type=\"search\" placeholder=\"")?;
    phs_put!(out, (req.tr("ค้นหาในเมนู…", "Search the menu…")))?;
    out.text("\" aria-label=\"")?;
    phs_put!(out, (req.tr("ค้นหาในเมนู", "Search the menu")))?;
    out.text("\"></div>\n<div class=\"nav-body\">\n<a href=\"/manual\"")?;
     if req.path() == "/manual" { 
    out.text(" class=\"here\" aria-current=\"page\"")?;
     } 
    out.text("><svg class=\"ni\" viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"")?;
    phs_put!(out, ( HOME.icon ))?;
    out.text("\"/></svg><span>")?;
    phs_put!(out, ( title_in(&HOME, req.lang()) ))?;
    out.text("</span></a>\n")?;
     for g in MENU { 
    out.text("<details class=\"grp\" data-key=\"")?;
    phs_put!(out, ( g.name ))?;
    out.text("\" open><summary><svg class=\"ni\" viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"M9 6l6 6-6 6\"/></svg><span>")?;
    phs_put!(out, ( group_in(g.name, req.lang()) ))?;
    out.text("</span></summary><div class=\"grp-body\">\n")?;
     for it in g.items { 
    out.text("<a href=\"")?;
    phs_put_url!(out, ( it.href ))?;
    out.text("\"")?;
     if req.path() == it.href { 
    out.text(" class=\"here\" aria-current=\"page\"")?;
     } 
    out.text(">")?;
     if it.num.is_empty() { 
    out.text("<svg class=\"ni\" viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"")?;
    phs_put!(out, ( it.icon ))?;
    out.text("\"/></svg>")?;
     } else { 
    out.text("<span class=\"num\">")?;
    phs_put!(out, ( it.num ))?;
    out.text("</span>")?;
     } 
    out.text("<span>")?;
    phs_put!(out, ( title_in(it, req.lang()) ))?;
    out.text("</span></a>\n")?;
     } 
    out.text("</div></details>\n")?;
     } 
    out.text("<p class=\"nav-none\" hidden>")?;
    phs_put!(out, (req.tr("ไม่พบหน้าที่ตรงกัน", "No page matches")))?;
    out.text("</p></div>\n</nav>\n<div class=\"nav-shade\"></div>\n<main>\n<button class=\"nav-open\" type=\"button\" title=\"")?;
    phs_put!(out, (req.tr("เปิดเมนู", "Open the menu")))?;
    out.text("\" aria-label=\"")?;
    phs_put!(out, (req.tr("เปิดเมนู", "Open the menu")))?;
    out.text("\"><svg class=\"ni\" viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"M4 6h16M4 12h16M4 18h16\"/></svg></button>\n")?;
     if req.lang() == "en" && req.path().starts_with("/manual/rust-") { 
    out.text("<div class=\"note\">These Rust lessons come from Phai Studio and are in Thai for now; the English ones will follow.</div>\n")?;
     } 
    { let part: &crate::phs_site::part_1_dbpick::Part = &( req.path() ); crate::phs_site::part_1_dbpick_part::render(part, req, out)?; }
    out.text("\n<h1>")?;
    phs_put!(out, (req.tr("ฐานข้อมูลไผ่ในตัวเว็บ", "Phai SQL inside the site")))?;
    out.text("</h1>\n")?;
    if req.lang() == "th" {
    out.text("<p class=\"lead\">เริ่มที่ฐานข้อมูลไผ่ · Phai SQL: อยู่ในโปรแกรมเดียวกับเว็บ ไม่ต้องตั้งเซิร์ฟเวอร์ฐานข้อมูล ไม่ต้องมีรหัสผ่านให้หลุด</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p class=\"lead\">Start with Phai SQL: it lives in the same program as the site. No database server to set up, no password to leak.</p>\n")?;
    }
    out.text("\n<h2>")?;
    phs_put!(out, (req.tr("ทำไมเริ่มที่ฐานข้อมูลไผ่", "Why start with Phai SQL")))?;
    out.text("</h2>\n<table>\n  <tr><th></th><th>")?;
    phs_put!(out, (req.tr("ฐานข้อมูลไผ่ · Phai SQL", "Phai SQL")))?;
    out.text("</th></tr>\n  <tr><td>")?;
    phs_put!(out, (req.tr("ติดตั้ง", "Install")))?;
    out.text("</td><td>")?;
    phs_put!(out, (req.tr("ไม่ต้อง: เป็นไลบรารีที่ build รวมเข้าไปในโปรแกรมของเว็บ", "Nothing to install: it is a library built into the site's program")))?;
    out.text("</td></tr>\n")?;
    if req.lang() == "th" {
    out.text("  <tr><td>ข้อมูลอยู่ที่ไหน</td><td>ไฟล์เดียว เช่น <code>shop.phdb</code> ในโฟลเดอร์ข้อมูลของเว็บ สำรองก็คัดลอกไฟล์ (หรือ <code>backup_to</code> ขณะเว็บรันอยู่)</td></tr>\n")?;
    } else if req.lang() == "en" {
    out.text("  <tr><td>Where the data is</td><td>One file, such as <code>shop.phdb</code> in the site's data folder. To back up, copy the file (or <code>backup_to</code> while the site runs)</td></tr>\n")?;
    }
    out.text("  <tr><td>")?;
    phs_put!(out, (req.tr("เร็ว", "Fast")))?;
    out.text("</td><td>")?;
    phs_put!(out, (req.tr("ไม่มี socket คั่น ไม่ต้อง login ทุกคำขอ หน้าที่อ่านฐานข้อมูลทุกคำขอตอบได้ราว 37,000 หน้าต่อวินาทีบนเซิร์ฟเวอร์ 4 core", "No socket in between, no login on each request. A page that reads the database on every request answers about 37,000 times a second on a 4-core server")))?;
    out.text("</td></tr>\n  <tr><td>")?;
    phs_put!(out, (req.tr("เปิดดูด้วยอะไร", "What opens it")))?;
    out.text("</td><td>")?;
    phs_put!(out, (req.tr("รูปแบบไฟล์เดียวกับ SQLite: ออกแบบตาราง ดูข้อมูล รัน SQL ได้ใน สตูดิโอฐานข้อมูลไผ่ · Phai DB Studio", "The same file format as SQLite: design tables, look at the data and run SQL in Phai DB Studio")))?;
    out.text("</td></tr>\n  <tr><td>")?;
    phs_put!(out, (req.tr("ปลอดภัย", "Safe")))?;
    out.text("</td><td>")?;
    phs_put!(out, (req.tr("เข้ารหัสทั้งไฟล์ได้ (รูปแบบเดียวกับ SQLCipher 4) และบน Linux กำแพงของเว็บให้เว็บเขียนได้แค่โฟลเดอร์ข้อมูลของตัวเอง", "The whole file can be encrypted (the same format as SQLCipher 4), and on Linux the site's wall lets the site write only to its own data folder")))?;
    out.text("</td></tr>\n</table>\n")?;
    if req.lang() == "th" {
    out.text("<p>เว็บส่วนใหญ่ (ร้านค้า ระบบในสำนักงาน ระบบจองคิว) ใช้ฐานข้อมูลไผ่ได้ตั้งแต่วันแรกจนโตมาก ถ้าต้องต่อฐานข้อมูลที่มีอยู่แล้ว (MySQL, PostgreSQL, SQL Server, Firebird) <a href=\"/manual/db\">เลือกฐานข้อมูล</a> ได้</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>Most sites (shops, office systems, booking queues) can use Phai SQL from the first day until they grow very large. To connect to a database you already have (MySQL, PostgreSQL, SQL Server, Firebird), <a href=\"/manual/db\">choose a database</a>.</p>\n")?;
    }
    out.text("\n<h2>")?;
    phs_put!(out, (req.tr("1. เพิ่ม phai-sql ใน", "1. Add phai-sql to")))?;
    out.text(" <code>Cargo.toml</code></h2>\n<pre><code>")?;
    phs_put!(out, ( CARGO ))?;
    out.text("</code></pre>\n")?;
    if req.lang() == "th" {
    out.text("<p>เว็บที่ <code>phs new</code> สร้างต่อฐานข้อมูลไว้ให้แล้ว (ผ่าน <code>phs-db</code>) หน้านี้สอนการใช้ phai-sql ตรง ๆ\nที่อยู่ <code>path</code> ให้ชี้ไปที่ต้นฉบับในชุดที่ดาวน์โหลด: <code>src/crates/phs</code> และ <code>src/vendor/phai-sql</code></p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>A site made by <code>phs new</code> already has its database (through <code>phs-db</code>); this page shows how to use phai-sql directly.\nPoint each <code>path</code> at the source in the package you downloaded: <code>src/crates/phs</code> and <code>src/vendor/phai-sql</code>.</p>\n")?;
    }
    out.text("\n<h2>2. <code>Db</code> ")?;
    phs_put!(out, (req.tr("และ", "and")))?;
    out.text(" <code>open_db</code> ")?;
    phs_put!(out, (req.tr("ใน", "in")))?;
    out.text(" <code>src/site.rs</code></h2>\n")?;
    if req.lang() == "th" {
    out.text("<p>ถ้า <code>src/site.rs</code> มี <code>pub struct Db</code> และ <code>pub fn open_db()</code> ภาษาไผ่จะเปิดฐานข้อมูลให้หนึ่งตัวต่อ thread ตอนเริ่ม แล้วส่ง <code>db</code> ให้ <code>load</code> และ <code>post_...</code> ของทุกหน้า</p>\n<p>นี่คือ <code>src/site.rs</code> ของร้านจาก <a href=\"/manual/tutorial\">ร้านแรก ทีละขั้น</a> ที่ย้ายสินค้ามาไว้ในฐานข้อมูลแล้ว:</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>If <code>src/site.rs</code> has <code>pub struct Db</code> and <code>pub fn open_db()</code>, PHS opens one database per thread at start, then hands <code>db</code> to every page's <code>load</code> and <code>post_...</code>.</p>\n<p>This is the shop's <code>src/site.rs</code> from <a href=\"/manual/tutorial\">A first shop, step by step</a>, with its products moved into the database:</p>\n")?;
    }
    out.text("<pre><code>")?;
    phs_put!(out, ( SITE ))?;
    out.text("</code></pre>\n")?;
    if req.lang() == "th" {
    out.text("<ul>\n  <li><b><code>data_dir()</code></b> ตอนเขียนใช้ <code>data/</code> บนเซิร์ฟเวอร์ <code>phs serve</code> บอกโฟลเดอร์ของเว็บผ่าน <code>PHS_DATA</code> (อยู่นอก <code>public/</code> เสมอ ไม่มีทางถูกดาวน์โหลด)</li>\n  <li><b><code>MAKING</code></b> ทุก thread เรียก <code>open_db</code> พร้อมกันตอนเริ่ม ตัวล็อกนี้ให้ thread แรกสร้างไฟล์คนเดียว ที่เหลือรอแล้วเปิดไฟล์ที่สร้างเสร็จแล้ว</li>\n  <li><b><code>product_of</code></b> แปลงแถวของ SQL (<code>Value</code>) เป็น <code>Product</code> ของร้าน หน้า <code>.phs</code> จึงเห็นแต่ชนิดของร้าน ไม่เห็น SQL</li>\n  <li>เมธอดของร้าน (<code>products</code>, <code>product</code>, <code>order</code>) อยู่บน <code>Db</code> หน้าเรียก <code>db.products()?</code> ได้เลย</li>\n</ul>\n")?;
    } else if req.lang() == "en" {
    out.text("<ul>\n  <li><b><code>data_dir()</code></b> uses <code>data/</code> while you write; on the server, <code>phs serve</code> gives the site's folder in <code>PHS_DATA</code> (always outside <code>public/</code>, so it can never be downloaded)</li>\n  <li><b><code>MAKING</code></b> every thread calls <code>open_db</code> at once at start; this lock lets the first thread alone make the file, and the rest wait, then open the finished file</li>\n  <li><b><code>product_of</code></b> turns an SQL row (<code>Value</code>) into the shop's <code>Product</code>, so the <code>.phs</code> page sees only the shop's types, never SQL</li>\n  <li>The shop's methods (<code>products</code>, <code>product</code>, <code>order</code>) are on <code>Db</code>; a page just calls <code>db.products()?</code></li>\n</ul>\n")?;
    }
    out.text("\n<h2>")?;
    phs_put!(out, (req.tr("3. ใช้ในหน้า", "3. Use it in a page")))?;
    out.text("</h2>\n<pre><code>")?;
    phs_put!(out, ( PRODUCT_RS ))?;
    out.text("</code></pre>\n")?;
    if req.lang() == "th" {
    out.text("<p><code>db.order(...)</code> คืนเลขใบสั่งที่ฐานข้อมูลเพิ่งสร้าง (<code>last_insert_rowid</code>) หน้า <code>.phs</code> ไม่ต้องเปลี่ยนเลย</p>\n<div class=\"note\">หน้า <code>.phs</code> มองไม่เห็น <code>db</code> ตั้งใจให้เป็นแบบนี้: ทุกการอ่านเขียนฐานข้อมูลอยู่ใน <code>.rs</code> จึงไม่มีทางเผลอยิง SQL ทีละแถวในลูปของหน้า</div>\n")?;
    } else if req.lang() == "en" {
    out.text("<p><code>db.order(...)</code> returns the order number the database just made (<code>last_insert_rowid</code>). The <code>.phs</code> page does not change at all.</p>\n<div class=\"note\">A <code>.phs</code> page cannot see <code>db</code>, on purpose: every database read and write is in the <code>.rs</code>, so a page can never slip into running SQL row by row in its loop.</div>\n")?;
    }
    out.text("\n<h2>")?;
    phs_put!(out, (req.tr("4. คำสั่งที่ใช้บ่อย", "4. Common calls")))?;
    out.text("</h2>\n<table>\n  <tr><th>")?;
    phs_put!(out, (req.tr("เมธอด", "Method")))?;
    out.text("</th><th>")?;
    phs_put!(out, (req.tr("ทำอะไร", "What it does")))?;
    out.text("</th></tr>\n")?;
    if req.lang() == "th" {
    out.text("  <tr><td><code>query(sql, &amp;[ค่า])</code></td><td>SELECT ได้ <code>.columns</code> และ <code>.rows</code> (แถวละ <code>Vec&lt;Value&gt;</code>)</td></tr>\n  <tr><td><code>query_each(sql, &amp;[ค่า], &amp;mut |แถว| ...)</code></td><td>SELECT ทีละแถวโดยไม่เก็บทั้งหมดไว้ในหน่วยความจำ (ตารางใหญ่ ส่งออก CSV) closure คืน <code>false</code> เมื่อพอแล้ว</td></tr>\n  <tr><td><code>execute(sql, &amp;[ค่า])</code></td><td>CREATE, INSERT, UPDATE, DELETE, BEGIN, COMMIT คั่นหลายคำสั่งด้วย <code>;</code> ได้ คืนจำนวนแถวที่เปลี่ยน</td></tr>\n  <tr><td><code>last_insert_rowid()</code></td><td>id ของแถวที่ INSERT ล่าสุดของการเชื่อมต่อนี้</td></tr>\n  <tr><td><code>backup_to(ไฟล์ใหม่)</code></td><td>สำรองทั้งฐานข้อมูลขณะเว็บรันอยู่</td></tr>\n")?;
    } else if req.lang() == "en" {
    out.text("  <tr><td><code>query(sql, &amp;[values])</code></td><td>SELECT; gives <code>.columns</code> and <code>.rows</code> (each row a <code>Vec&lt;Value&gt;</code>)</td></tr>\n  <tr><td><code>query_each(sql, &amp;[values], &amp;mut |row| ...)</code></td><td>SELECT one row at a time without keeping them all in memory (big tables, CSV export); the closure returns <code>false</code> when it has enough</td></tr>\n  <tr><td><code>execute(sql, &amp;[values])</code></td><td>CREATE, INSERT, UPDATE, DELETE, BEGIN, COMMIT; several statements may be split by <code>;</code>. Returns the number of rows changed</td></tr>\n  <tr><td><code>last_insert_rowid()</code></td><td>The id of the row this connection last INSERTed</td></tr>\n  <tr><td><code>backup_to(new_file)</code></td><td>Backs up the whole database while the site runs</td></tr>\n")?;
    }
    out.text("</table>\n")?;
    if req.lang() == "th" {
    out.text("<p><code>Value</code> มี <code>Null</code>, <code>Integer</code>, <code>Real</code>, <code>Text</code>, <code>Blob</code> และแปลงจากค่าของ Rust ได้ด้วย <code>.into()</code> (<code>i64</code>, <code>i32</code>, <code>f64</code>, <code>&amp;str</code>, <code>String</code>, <code>Vec&lt;u8&gt;</code>)</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p><code>Value</code> has <code>Null</code>, <code>Integer</code>, <code>Real</code>, <code>Text</code>, <code>Blob</code>, and Rust values turn into it with <code>.into()</code> (<code>i64</code>, <code>i32</code>, <code>f64</code>, <code>&amp;str</code>, <code>String</code>, <code>Vec&lt;u8&gt;</code>)</p>\n")?;
    }
    out.text("\n<h3>")?;
    phs_put!(out, (req.tr("ส่งค่าเป็น parameter เสมอ", "Always pass values as parameters")))?;
    out.text("</h3>\n<pre><code>")?;
    phs_put!(out, ( PARAMS ))?;
    out.text("</code></pre>\n")?;
    if req.lang() == "th" {
    out.text("<div class=\"warn\"><code>phs audit</code> เตือนทุกที่ที่สร้าง SQL ด้วย <code>format!</code> ถ้าจำเป็นจริง (เช่นชื่อคอลัมน์ที่ให้คนเลือกเรียง) ให้ตรวจค่ากับรายการที่ยอมรับก่อนเสมอ</div>\n")?;
    } else if req.lang() == "en" {
    out.text("<div class=\"warn\"><code>phs audit</code> warns at every place SQL is built with <code>format!</code>. If you truly need it (such as a column people pick to sort by), always check the value against a list of allowed ones first.</div>\n")?;
    }
    out.text("\n<h3>")?;
    phs_put!(out, (req.tr("หลายคำสั่งที่ต้องสำเร็จพร้อมกัน", "Several statements that must all succeed")))?;
    out.text("</h3>\n<pre><code>")?;
    phs_put!(out, ( TX ))?;
    out.text("</code></pre>\n")?;
    if req.lang() == "th" {
    out.text("<p>ถ้าคำสั่งไหนผิด <code>?</code> พาออกจากฟังก์ชันก่อนถึง <code>COMMIT</code> และไม่มีอะไรลงฐานข้อมูล</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>If any statement fails, <code>?</code> leaves the function before <code>COMMIT</code>, and nothing reaches the database.</p>\n")?;
    }
    out.text("\n<h2>")?;
    phs_put!(out, (req.tr("5. ดูข้อมูลด้วยสตูดิโอฐานข้อมูลไผ่", "5. Look at the data in Phai DB Studio")))?;
    out.text("</h2>\n")?;
    if req.lang() == "th" {
    out.text("<p>เปิดไฟล์ <code>data/shop.phdb</code> ใน สตูดิโอฐานข้อมูลไผ่ · Phai DB Studio ได้เลย: ดูตาราง แก้ข้อมูล รัน SQL ออกแบบตารางใหม่ แล้วให้เว็บใช้</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>Open <code>data/shop.phdb</code> in Phai DB Studio as it is: look at tables, edit data, run SQL, design new tables, then let the site use them.</p>\n")?;
    }
    out.text("\n<h2>")?;
    phs_put!(out, (req.tr("ทดสอบแล้ว", "Tested")))?;
    out.text("</h2>\n")?;
    if req.lang() == "th" {
    out.text("<p>ร้านตัวอย่าง <code>manual/examples/shop-db</code> มีเทสต์ 12 ข้อ ของการใช้ฐานข้อมูลไผ่แบบที่เว็บใช้จริง ผ่านทั้งหมด:</p>\n<ul>\n  <li>8 thread สั่งพร้อมกัน 400 ใบ ไม่หาย ไม่ซ้ำ</li>\n  <li>transaction ที่ล้มกลางทาง ไม่เหลืออะไรในฐาน</li>\n  <li>ไฟล์ที่เข้ารหัส เปิดด้วยรหัสผิดไม่ได้ และไม่มีข้อความเปล่าในไฟล์</li>\n  <li>สำรอง (<code>backup_to</code>) ขณะคนกำลังสั่ง: ทุกไฟล์สำรองเปิดได้และครบ</li>\n  <li>อ่านตาราง 200,000 แถวทีละแถวด้วย <code>query_each</code> ไม่โหลดทั้งหมดเข้าหน่วยความจำ</li>\n  <li>ภาษาไทย, NULL และ BLOB 1 MB กลับมาเหมือนเดิม</li>\n  <li>ไฟล์เสีย 5 แบบ ได้ error ไม่ทำให้เว็บล้ม</li>\n  <li>ดิสก์เต็ม: การเขียนถูกปฏิเสธ ข้อมูลเดิมครบ และเขียนต่อได้เมื่อมีที่ (เจอและแก้ใน phai-sql แล้ว)</li>\n  <li>การเขียนล้มกลาง commit: การเชื่อมต่อเดิมเห็นไฟล์เหมือนก่อนเขียน และเขียนต่อได้</li>\n  <li>ค่าที่พยายามเป็น SQL ถูกเก็บเป็นข้อความ</li>\n  <li>สองหน้าเขียนพร้อมกัน: หน้าที่สองรอ แล้วได้ <code>Busy</code> เมื่อรอนานเกิน ไม่ค้าง</li>\n</ul>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>The sample shop <code>manual/examples/shop-db</code> has 12 tests of Phai SQL used the way a real site uses it. All pass:</p>\n<ul>\n  <li>8 threads place 400 orders at once: none lost, none doubled</li>\n  <li>A transaction that fails halfway leaves nothing in the database</li>\n  <li>An encrypted file does not open with the wrong key, and holds no plain text</li>\n  <li>Backup (<code>backup_to</code>) while people are ordering: every backup file opens and is complete</li>\n  <li>A 200,000-row table read one row at a time with <code>query_each</code>, never all loaded into memory</li>\n  <li>Thai, NULL and a 1 MB BLOB come back as they went in</li>\n  <li>5 kinds of damaged file give an error and do not bring the site down</li>\n  <li>Disk full: the write is refused, the old data is whole, and writing goes on when there is room (found and fixed in phai-sql)</li>\n  <li>A write that fails in the middle of a commit: the same connection sees the file as before the write, and can write again</li>\n  <li>A value that tries to be SQL is stored as text</li>\n  <li>Two pages write at once: the second waits, then gets <code>Busy</code> if it waits too long; nothing hangs</li>\n</ul>\n")?;
    }
    out.text("\n")?;
    if req.lang() == "th" {
    out.text("<div class=\"try\">เพิ่มคอลัมน์ <code>stock</code> ให้ตาราง <code>product</code> แสดงในหน้าสินค้า และใช้ BEGIN ... COMMIT ตามข้อ 4 ลดจำนวนตอนสั่งซื้อ (ลบ <code>data/shop.phdb</code> ก่อน เพื่อให้ <code>open_db</code> สร้างตารางใหม่)</div>\n")?;
    } else if req.lang() == "en" {
    out.text("<div class=\"try\">Add a <code>stock</code> column to the <code>product</code> table, show it on the product page, and use BEGIN ... COMMIT as in step 4 to lower it when someone orders (delete <code>data/shop.phdb</code> first, so <code>open_db</code> makes the tables again)</div>\n")?;
    }
    out.text("<div class=\"pager\">")?;
     if let Some(p) = prev_of(req.path()) { 
    out.text("<a href=\"")?;
    phs_put_url!(out, ( p.href ))?;
    out.text("\">← ")?;
    phs_put!(out, ( title_in(p, req.lang()) ))?;
    out.text("</a>")?;
     } else { 
    out.text("<span></span>")?;
     } 
     if let Some(n) = next_of(req.path()) { 
    out.text("<a href=\"")?;
    phs_put_url!(out, ( n.href ))?;
    out.text("\">")?;
    phs_put!(out, ( title_in(n, req.lang()) ))?;
    out.text(" →</a>")?;
     } 
    out.text("</div>\n</main>\n</div>\n")?;
    crate::phs_site::part_2_foot_part::render(req, out)?;
    out.text("\n")?;
    out.sign()?;
    out.text("</body>\n</html>\n")?;
    Ok(())
}
