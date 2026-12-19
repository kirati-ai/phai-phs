// Written by phs from pages/manual/db-mysql.phs and layouts/manual.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::prelude::*;

pub fn render(req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
     let title = req.tr("MySQL และ MariaDB", "MySQL and MariaDB"); 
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
    phs_put!(out, (req.tr("MySQL และ MariaDB", "MySQL and MariaDB")))?;
    out.text("</h1>\n")?;
    if req.lang() == "th" {
    out.text("<p class=\"lead\">ฐานข้อมูลที่โฮสต์ส่วนใหญ่มีให้ ใช้ได้ทั้ง MySQL, MariaDB, Percona Server และ TiDB ด้วยที่อยู่แบบเดียวกัน</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p class=\"lead\">The database most hosts offer. MySQL, MariaDB, Percona Server and TiDB all work with the same kind of address.</p>\n")?;
    }
    out.text("\n<h2>")?;
    phs_put!(out, (req.tr("ที่อยู่", "The address")))?;
    out.text("</h2>\n<pre><code>PHS_DB=mysql://shop:")?;
    phs_put!(out, (req.tr("รหัสผ่าน", "password")))?;
    out.text("@127.0.0.1:3306/shop</code></pre>\n")?;
    if req.lang() == "th" {
    out.text("<ul>\n  <li>พอร์ตไม่ได้เขียน = 3306 (TiDB ใช้ 4000) เขียน <code>mariadb://</code> แทน <code>mysql://</code> ก็ได้</li>\n  <li>เซิร์ฟเวอร์อยู่เครื่องอื่น: ต่อท้าย <code>?ssl=1</code> ให้คุยกันผ่าน TLS</li>\n  <li>รหัสผ่านที่มี <code>@</code> <code>:</code> <code>/</code> เขียนแบบ % (<code>@</code> คือ <code>%40</code>)</li>\n</ul>\n")?;
    } else if req.lang() == "en" {
    out.text("<ul>\n  <li>No port written = 3306 (TiDB uses 4000). <code>mariadb://</code> works in place of <code>mysql://</code></li>\n  <li>The server is on another machine: add <code>?ssl=1</code> at the end to talk over TLS</li>\n  <li>A password with <code>@</code> <code>:</code> <code>/</code> is written with % (<code>@</code> is <code>%40</code>)</li>\n</ul>\n")?;
    }
    out.text("\n<h2>")?;
    phs_put!(out, (req.tr("เตรียมฐานข้อมูลให้เว็บ", "Prepare a database for the site")))?;
    out.text("</h2>\n")?;
    if req.lang() == "th" {
    out.text("<p>รันครั้งเดียวด้วยผู้ดูแลของ MySQL (<code>mysql -u root -p</code>): ฐานของเว็บ และผู้ใช้ที่มีสิทธิ์แค่ในฐานนั้น</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>Run once as MySQL's administrator (<code>mysql -u root -p</code>): the site's database, and a user with rights in that database only.</p>\n")?;
    }
    out.text("<pre><code>CREATE DATABASE shop CHARACTER SET utf8mb4 COLLATE utf8mb4_0900_ai_ci;\nCREATE USER 'shop'@'127.0.0.1' IDENTIFIED BY '")?;
    phs_put!(out, (req.tr("รหัสผ่านยาวๆ", "a-long-password")))?;
    out.text("';\nCREATE USER 'shop'@'localhost' IDENTIFIED BY '")?;
    phs_put!(out, (req.tr("รหัสผ่านยาวๆ", "a-long-password")))?;
    out.text("';\nGRANT ALL ON shop.* TO 'shop'@'127.0.0.1';\nGRANT ALL ON shop.* TO 'shop'@'localhost';</code></pre>\n")?;
    if req.lang() == "th" {
    out.text("<ul>\n  <li><b><code>utf8mb4</code></b> เก็บภาษาไทยและ emoji ได้ครบ (<code>utf8</code> แบบเก่าของ MySQL เก็บได้แค่ 3 ไบต์ต่อตัวอักษร)</li>\n  <li><b>ผู้ใช้สองแถว</b> MySQL แยก <code>127.0.0.1</code> (ต่อผ่าน TCP) กับ <code>localhost</code> ออกจากกัน</li>\n  <li>เมื่อสร้างตารางแล้ว ลดสิทธิ์เหลือแค่ที่เว็บใช้ได้: <code>REVOKE ALL ON shop.* FROM ...; GRANT SELECT, INSERT, UPDATE, DELETE ON shop.* TO ...;</code></li>\n</ul>\n")?;
    } else if req.lang() == "en" {
    out.text("<ul>\n  <li><b><code>utf8mb4</code></b> keeps Thai and emoji whole (MySQL's old <code>utf8</code> holds only 3 bytes per character)</li>\n  <li><b>Two user lines</b>: MySQL treats <code>127.0.0.1</code> (over TCP) and <code>localhost</code> as different</li>\n  <li>Once the tables are made, cut the rights down to what the site uses: <code>REVOKE ALL ON shop.* FROM ...; GRANT SELECT, INSERT, UPDATE, DELETE ON shop.* TO ...;</code></li>\n</ul>\n")?;
    }
    out.text("\n<h2>")?;
    phs_put!(out, (req.tr("ต่างจากฐานอื่นตรงไหน", "How it differs from the others")))?;
    out.text("</h2>\n<table>\n  <tr><th>")?;
    phs_put!(out, (req.tr("เรื่อง", "What")))?;
    out.text("</th><th>MySQL</th></tr>\n  <tr><td>")?;
    phs_put!(out, (req.tr("id ที่เพิ่มเอง", "An id that counts itself")))?;
    out.text("</td><td><code>id BIGINT AUTO_INCREMENT PRIMARY KEY</code></td></tr>\n  <tr><td>")?;
    phs_put!(out, (req.tr("เลขของแถวที่เพิ่งเพิ่ม", "The id of the row just added")))?;
    out.text("</td><td><code>db.0.last_insert_id()?</code> ")?;
    phs_put!(out, (req.tr("หลัง", "after")))?;
    out.text(" <code>INSERT</code> ")?;
    phs_put!(out, (req.tr("บนการเชื่อมต่อเดียวกัน", "on the same connection")))?;
    out.text("</td></tr>\n  <tr><td>")?;
    phs_put!(out, (req.tr("ข้อความยาว", "Long text")))?;
    out.text("</td><td><code>VARCHAR(200)</code>, ")?;
    phs_put!(out, (req.tr("ยาวมาก", "very long:")))?;
    out.text(" <code>TEXT</code></td></tr>\n  <tr><td>")?;
    phs_put!(out, (req.tr("ที่ของค่า", "Placeholders")))?;
    out.text("</td><td><code>?</code> ")?;
    phs_put!(out, (req.tr("เหมือนที่เขียน", "as written")))?;
    out.text("</td></tr>\n</table>\n\n<h2>")?;
    phs_put!(out, (req.tr("การเชื่อมต่อที่หลุด", "Dropped connections")))?;
    out.text("</h2>\n")?;
    if req.lang() == "th" {
    out.text("<p>MySQL ปิดการเชื่อมต่อที่ว่างนานกว่า <code>wait_timeout</code> (8 ชั่วโมง) และทุกการเชื่อมต่อเมื่อรีสตาร์ต phs-db ต่อใหม่ให้เอง\nในการทดสอบ ผู้ดูแลสั่ง <code>KILL</code> การเชื่อมต่อของเว็บ: คำสั่งถัดไปของเว็บได้ error หนึ่งครั้ง คำสั่งหลังจากนั้นต่อใหม่และได้ข้อมูลครบ</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>MySQL closes a connection left idle longer than <code>wait_timeout</code> (8 hours), and every connection when it restarts. phs-db connects again by itself.\nIn the test, the administrator ran <code>KILL</code> on the site's connection: the site's next statement got one error, and the statements after it reconnected and got all their data.</p>\n")?;
    }
    out.text("\n<h2>")?;
    phs_put!(out, (req.tr("ทดสอบแล้ว", "Tested")))?;
    out.text("</h2>\n")?;
    if req.lang() == "th" {
    out.text("<p>MySQL 8.0.27 บนเครื่องเดียวกับเว็บ ร้านตัวอย่าง <code>shop-any</code> ผ่านทุกข้อ: ตารางและสินค้าภาษาไทย, เลขใบสั่ง, สั่งพร้อมกันสามชิ้น, ล้มกลางทางแล้วย้อนทั้งหมด,\nค่าที่พยายามเป็น SQL, 4 thread สั่งพร้อมกัน 100 ใบ, และการเชื่อมต่อที่ถูกตัด อ่านหน้าแรกบนการเชื่อมต่อที่ถือไว้ 1.8 ms\nMariaDB, Percona และ TiDB พูดโปรโตคอลเดียวกัน แต่ยังไม่ได้รันกับเว็บ</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>MySQL 8.0.27 on the same machine as the site. The sample shop <code>shop-any</code> passes every test: tables and products in Thai, order numbers, three items ordered at once, a failure halfway that rolls everything back,\na value that tries to be SQL, 4 threads placing 100 orders at once, and a connection that was cut. Reading the front page on a held connection: 1.8 ms.\nMariaDB, Percona and TiDB speak the same protocol, but have not yet been run with a site.</p>\n")?;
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
