// Written by phs from pages/manual/db-postgresql.phs and layouts/manual.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::prelude::*;

pub fn render(req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
     let title = "PostgreSQL"; 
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
    { let part: &crate::phs_site::part_3_top::Part = &( "manual" ); crate::phs_site::part_3_top_part::render(part, req, out)?; }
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
    out.text("\n<h1>PostgreSQL</h1>\n")?;
    if req.lang() == "th" {
    out.text("<p class=\"lead\">ฐานข้อมูลขององค์กรจำนวนมาก ใช้ได้ทั้ง PostgreSQL, CockroachDB, YugabyteDB และ TimescaleDB ด้วยที่อยู่แบบเดียวกัน</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p class=\"lead\">The database of many organisations. PostgreSQL, CockroachDB, YugabyteDB and TimescaleDB all work with the same kind of address.</p>\n")?;
    }
    out.text("\n<h2>")?;
    phs_put!(out, (req.tr("ที่อยู่", "The address")))?;
    out.text("</h2>\n<pre><code>PHS_DB=postgres://shop:")?;
    phs_put!(out, (req.tr("รหัสผ่าน", "password")))?;
    out.text("@127.0.0.1:5432/shop</code></pre>\n")?;
    if req.lang() == "th" {
    out.text("<ul>\n  <li>เขียน <code>postgresql://</code> ก็ได้ พอร์ตไม่ได้เขียน = 5432 (CockroachDB 26257, YugabyteDB 5433)</li>\n  <li>เซิร์ฟเวอร์อยู่เครื่องอื่น: ต่อท้าย <code>?ssl=1</code></li>\n  <li>login ด้วย SCRAM-SHA-256 (ค่าตั้งต้นของ PostgreSQL ตั้งแต่รุ่น 14) หรือ MD5</li>\n</ul>\n")?;
    } else if req.lang() == "en" {
    out.text("<ul>\n  <li><code>postgresql://</code> works too. No port written = 5432 (CockroachDB 26257, YugabyteDB 5433)</li>\n  <li>The server is on another machine: add <code>?ssl=1</code> at the end</li>\n  <li>Logs in with SCRAM-SHA-256 (PostgreSQL's default since version 14) or MD5</li>\n</ul>\n")?;
    }
    out.text("\n<h2>")?;
    phs_put!(out, (req.tr("เตรียมฐานข้อมูลให้เว็บ", "Prepare a database for the site")))?;
    out.text("</h2>\n")?;
    if req.lang() == "th" {
    out.text("<p>รันครั้งเดียวด้วยผู้ดูแล (<code>psql -h 127.0.0.1 -U postgres</code>) ทีละคำสั่ง:</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>Run once as the administrator (<code>psql -h 127.0.0.1 -U postgres</code>), one statement at a time:</p>\n")?;
    }
    out.text("<pre><code>CREATE ROLE shop LOGIN PASSWORD '")?;
    phs_put!(out, (req.tr("รหัสผ่านยาวๆ", "a-long-password")))?;
    out.text("';\nCREATE DATABASE shop OWNER shop ENCODING 'UTF8' TEMPLATE template0;</code></pre>\n")?;
    if req.lang() == "th" {
    out.text("<p>ผู้ใช้ <code>shop</code> เป็นเจ้าของฐานของตัวเอง ไม่มีสิทธิ์ในฐานอื่น <code>ENCODING 'UTF8'</code> เก็บภาษาไทยได้ครบ</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>The user <code>shop</code> owns its own database and has no rights in any other. <code>ENCODING 'UTF8'</code> keeps Thai whole.</p>\n")?;
    }
    out.text("\n<h2>")?;
    phs_put!(out, (req.tr("ต่างจากฐานอื่นตรงไหน", "How it differs from the others")))?;
    out.text("</h2>\n<table>\n  <tr><th>")?;
    phs_put!(out, (req.tr("เรื่อง", "What")))?;
    out.text("</th><th>PostgreSQL</th></tr>\n  <tr><td>")?;
    phs_put!(out, (req.tr("id ที่เพิ่มเอง", "An id that counts itself")))?;
    out.text("</td><td><code>id BIGINT GENERATED BY DEFAULT AS IDENTITY PRIMARY KEY</code></td></tr>\n  <tr><td>")?;
    phs_put!(out, (req.tr("เลขของแถวที่เพิ่งเพิ่ม", "The id of the row just added")))?;
    out.text("</td><td><code>INSERT ... RETURNING id</code> ")?;
    phs_put!(out, (req.tr("แล้วอ่านด้วย", "then read it with")))?;
    out.text(" <code>db.0.value(...)</code> (")?;
    phs_put!(out, (req.tr("ไม่มี", "there is no")))?;
    out.text(" <code>last_insert_id()</code>)</td></tr>\n  <tr><td>")?;
    phs_put!(out, (req.tr("ที่ของค่า", "Placeholders")))?;
    out.text("</td><td>")?;
    phs_put!(out, (req.tr("เขียน", "Write")))?;
    out.text(" <code>?</code> ")?;
    phs_put!(out, (req.tr("phs-db แปลงเป็น", "and phs-db turns it into")))?;
    out.text(" <code>$1</code>, <code>$2</code> ")?;
    phs_put!(out, (req.tr("ให้เอง (ไม่แตะ", "(it leaves alone a")))?;
    out.text(" <code>?</code> ")?;
    phs_put!(out, (req.tr("ในข้อความในเครื่องหมายคำพูดหรือในหมายเหตุ)", "inside quoted text or a comment)")))?;
    out.text("</td></tr>\n  <tr><td>")?;
    phs_put!(out, (req.tr("ชื่อตารางและคอลัมน์", "Table and column names")))?;
    out.text("</td><td>")?;
    phs_put!(out, (req.tr("ตัวเล็กเสมอ ถ้าไม่ใส่", "Always lower case, unless in")))?;
    out.text(" <code>\"...\"</code></td></tr>\n</table>\n\n<h2>")?;
    phs_put!(out, (req.tr("ทดสอบแล้ว", "Tested")))?;
    out.text("</h2>\n")?;
    if req.lang() == "th" {
    out.text("<p>PostgreSQL 18.3 บนเครื่องเดียวกับเว็บ ผู้ใช้และฐานสร้างตามคำสั่งข้างบน ร้านตัวอย่าง <code>shop-any</code> ผ่านทุกข้อ: ตารางและสินค้าภาษาไทย,\nเลขใบสั่งด้วย <code>RETURNING id</code>, สั่งพร้อมกันสามชิ้น, ล้มกลางทางแล้วย้อนทั้งหมด, ค่าที่พยายามเป็น SQL และ 4 thread สั่งพร้อมกัน 100 ใบ\nอ่านหน้าแรกบนการเชื่อมต่อที่ถือไว้ 1.0 ms</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>PostgreSQL 18.3 on the same machine as the site, the user and database made with the statements above. The sample shop <code>shop-any</code> passes every test: tables and products in Thai,\norder numbers with <code>RETURNING id</code>, three items ordered at once, a failure halfway that rolls everything back, a value that tries to be SQL, and 4 threads placing 100 orders at once.\nReading the front page on a held connection: 1.0 ms.</p>\n")?;
    }
    out.text("<p>")?;
    phs_put!(out, (req.tr("รันเอง:", "Run it yourself:")))?;
    out.text(" <code>PHS_TEST_PG=postgres://")?;
    phs_put!(out, (req.tr("ผู้ใช้:รหัส", "user:password")))?;
    out.text("@127.0.0.1:5432/")?;
    phs_put!(out, (req.tr("ฐาน", "db")))?;
    out.text(" cargo test -- --nocapture</code> ")?;
    phs_put!(out, (req.tr("ใน", "in")))?;
    out.text(" <code>manual/examples/shop-any</code></p>\n")?;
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
