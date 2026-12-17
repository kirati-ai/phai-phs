// Written by phs from pages/manual/db.phs and layouts/manual.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::page_5_db::*;
use crate::phs_site::prelude::*;

pub fn render(page: &Page, req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
    let Page { .. } = page;
     let title = req.tr("เลือกฐานข้อมูล", "Choose a database"); 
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
    out.text("<h1>")?;
    phs_put!(out, (req.tr("เลือกฐานข้อมูล", "Choose a database")))?;
    out.text("</h1>\n")?;
    if req.lang() == "th" {
    out.text("<p class=\"lead\">เว็บภาษาไผ่ต่อฐานข้อมูลได้หลายแบบด้วยโค้ดชุดเดียวกัน เปลี่ยนฐานด้วยที่อยู่ใน <code>PHS_DB</code> อย่างเดียว คลิกฐานที่คุณใช้</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p class=\"lead\">A PHS site connects to many kinds of database with the same code. You change the database with the address in <code>PHS_DB</code> alone. Click the one you use.</p>\n")?;
    }
    out.text("\n<div class=\"cards\">\n")?;
     for d in DBS { 
    out.text("  <a class=\"card\" href=\"")?;
    phs_put_url!(out, ( d.href ))?;
    out.text("\"><b>")?;
    phs_put!(out, ( db_name_in(d, req.lang()) ))?;
    out.text("</b><span>")?;
    phs_put!(out, ( db_fit_in(d, req.lang()) ))?;
    out.text("</span><code>")?;
    phs_put!(out, ( db_url_in(d, req.lang()) ))?;
    out.text("</code></a>\n")?;
     } 
    out.text("</div>\n")?;
    if req.lang() == "th" {
    out.text("<p>ยังไม่แน่ใจ: เริ่มที่ <a href=\"/manual/database\">ฐานข้อมูลไผ่ในตัวเว็บ</a> ไม่ต้องตั้งอะไรเลย วันหลังย้ายไปฐานอื่นก็แค่เปลี่ยน <code>PHS_DB</code> (และย้ายข้อมูล)</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>Not sure? Start with <a href=\"/manual/database\">Phai SQL inside the site</a>: nothing to set up. To move to another database later, just change <code>PHS_DB</code> (and move the data).</p>\n")?;
    }
    out.text("\n<h2>")?;
    phs_put!(out, (req.tr("ทุกฐานใช้แบบเดียวกัน", "Every database is used the same way")))?;
    out.text("</h2>\n")?;
    if req.lang() == "th" {
    out.text("<p>ภาษาไผ่ต่อฐานข้อมูลผ่าน <b>phs-db</b> ซึ่งใช้ตัวต่อเดียวกับ สตูดิโอฐานข้อมูลไผ่ · Phai DB Studio ฐานไหนที่สตูดิโอต่อได้ เว็บก็ต่อได้\nและแต่ละ thread ของเว็บถือการเชื่อมต่อของตัวเองไว้ใช้ทุกคำขอ ไม่เปิดปิดใหม่ทุกครั้ง</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>PHS connects to databases through <b>phs-db</b>, which uses the same drivers as Phai DB Studio: any database the Studio can reach, a site can reach too.\nEach thread of the site holds its own connection for every request, instead of opening and closing one each time.</p>\n")?;
    }
    out.text("\n<h3>")?;
    phs_put!(out, (req.tr("1. เพิ่ม phs-db ใน", "1. Add phs-db to")))?;
    out.text(" <code>Cargo.toml</code></h3>\n<pre><code>")?;
    phs_put!(out, ( CARGO ))?;
    out.text("</code></pre>\n\n<h3>2. <code>Db</code> ")?;
    phs_put!(out, (req.tr("และ", "and")))?;
    out.text(" <code>open_db</code> ")?;
    phs_put!(out, (req.tr("ใน", "in")))?;
    out.text(" <code>src/site.rs</code></h3>\n")?;
    if req.lang() == "th" {
    out.text("<p>ร้านจาก <a href=\"/manual/tutorial\">ร้านแรก ทีละขั้น</a> ที่ต่อฐานไหนก็ได้ ทั้งไฟล์นี้คือส่วนที่เกี่ยวกับฐานข้อมูลทั้งหมดของร้าน:</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>The shop from <a href=\"/manual/tutorial\">A first shop, step by step</a>, able to use any database. This whole file is everything in the shop that has to do with the database:</p>\n")?;
    }
    out.text("<pre><code>")?;
    phs_put!(out, ( SITE ))?;
    out.text("</code></pre>\n")?;
    if req.lang() == "th" {
    out.text("<ul>\n  <li><b><code>phs_db::open()</code></b> อ่านที่อยู่จาก <code>PHS_DB</code> ถ้าไม่ได้ตั้ง ใช้ไฟล์ <code>site.phdb</code> ในโฟลเดอร์ข้อมูลของเว็บ</li>\n  <li><b><code>make_tables</code></b> คือที่เดียวที่ต่างกันตามฐาน: แต่ละฐานเขียน \"id ที่เพิ่มเอง\" ไม่เหมือนกัน</li>\n  <li><b><code>order</code></b> ถามเลขของแถวที่เพิ่งเพิ่ม: PostgreSQL และ Firebird ใช้ <code>RETURNING id</code>, SQL Server ใช้ <code>OUTPUT INSERTED.id</code> (ถูกแม้มี trigger), ฐานอื่นใช้ <code>last_insert_id()</code></li>\n  <li>SQL ที่เหลือเหมือนกันทุกฐาน: เขียน <code>?</code> เป็นที่ของค่าเสมอ phs-db แปลงให้เป็น <code>$1</code> ของ PostgreSQL หรือ <code>@P1</code> ของ SQL Server เอง</li>\n</ul>\n")?;
    } else if req.lang() == "en" {
    out.text("<ul>\n  <li><b><code>phs_db::open()</code></b> reads the address from <code>PHS_DB</code>; if it is not set, it uses the file <code>site.phdb</code> in the site's data folder</li>\n  <li><b><code>make_tables</code></b> is the one place that differs by database: each writes \"an id that counts itself\" in its own way</li>\n  <li><b><code>order</code></b> asks for the id of the row just added: PostgreSQL and Firebird use <code>RETURNING id</code>, SQL Server uses <code>OUTPUT INSERTED.id</code> (right even with a trigger), the others use <code>last_insert_id()</code></li>\n  <li>The rest of the SQL is the same for every database: always write <code>?</code> where a value goes, and phs-db turns it into PostgreSQL's <code>$1</code> or SQL Server's <code>@P1</code> for you</li>\n</ul>\n")?;
    }
    out.text("\n<h3>")?;
    phs_put!(out, (req.tr("3. คำสั่งที่ใช้บ่อย", "3. Common calls")))?;
    out.text("</h3>\n<pre><code>")?;
    phs_put!(out, ( USE ))?;
    out.text("</code></pre>\n\n<h3>")?;
    phs_put!(out, (req.tr("4. ที่อยู่และรหัสผ่านไม่อยู่ในโค้ด", "4. Addresses and passwords stay out of the code")))?;
    out.text("</h3>\n")?;
    if req.lang() == "th" {
    out.text("<p>ที่อยู่ของฐานเขียนแบบ URL: <code>mysql://ผู้ใช้:รหัส@เครื่อง:พอร์ต/ฐาน</code> รหัสที่มีอักษรพิเศษเขียนแบบ % (<code>p%40ss</code> คือ <code>p@ss</code>)\nต่อท้ายด้วย <code>?ssl=1</code> เพื่อใช้ TLS และ <code>&amp;trust_cert=1</code> เมื่อเซิร์ฟเวอร์ใช้ใบรับรองที่ทำเอง</p>\n<ul>\n  <li>ตอนเขียน: ตั้ง <code>PHS_DB</code> ในหน้าต่างที่รัน <code>phs dev</code></li>\n  <li>บนเซิร์ฟเวอร์: ตั้ง <code>PHS_DB</code> ใน environment ของบริการเว็บ ให้อ่านได้เฉพาะผู้ใช้ของเว็บ (ให้ <code>phs serve</code> อ่านจาก <code>db</code> ใน <code>/etc/phs/sites/ชื่อ.toml</code> เอง: กำลังทำ)</li>\n  <li>ผู้ใช้ของฐานข้อมูลที่เว็บใช้ ให้สิทธิ์แค่ฐานของเว็บนั้น หน้าของแต่ละฐานมีคำสั่งสร้างผู้ใช้แบบนี้</li>\n</ul>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>A database's address is written as a URL: <code>mysql://user:password@host:port/db</code>. A password with special characters is written with % (<code>p%40ss</code> is <code>p@ss</code>).\nAdd <code>?ssl=1</code> to use TLS, and <code>&amp;trust_cert=1</code> when the server uses a certificate it made itself.</p>\n<ul>\n  <li>While writing: set <code>PHS_DB</code> in the window that runs <code>phs dev</code></li>\n  <li>On the server: set <code>PHS_DB</code> in the site service's environment, readable only by the site's user (having <code>phs serve</code> read it from <code>db</code> in <code>/etc/phs/sites/name.toml</code> itself: in progress)</li>\n  <li>Give the database user the site uses rights to that site's database only; each database's page has the commands to make such a user</li>\n</ul>\n")?;
    }
    out.text("\n<h3>")?;
    phs_put!(out, (req.tr("5. เมื่อการเชื่อมต่อหลุด", "5. When a connection drops")))?;
    out.text("</h3>\n")?;
    if req.lang() == "th" {
    out.text("<p>เซิร์ฟเวอร์ฐานข้อมูลปิดการเชื่อมต่อที่ไม่ได้ใช้นาน (MySQL ปิดหลัง 8 ชั่วโมง) หรือรีสตาร์ต phs-db จัดการให้:</p>\n<ul>\n  <li>การเชื่อมต่อที่ว่างเกิน 30 วินาที ถูกลองด้วย <code>SELECT 1</code> ก่อนใช้ ถ้าหลุดแล้วต่อใหม่เอง</li>\n  <li>คำสั่งที่เจอการหลุดพอดีได้ error กลับไป (ไม่ส่งซ้ำเอง เพราะการเขียนอาจลงไปแล้ว) คำสั่งถัดไปต่อใหม่เอง</li>\n  <li>หลุดกลาง <code>transaction</code>: ทั้งก้อนถูกย้อน และได้ error</li>\n</ul>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>A database server closes connections left unused for long (MySQL after 8 hours), or restarts. phs-db takes care of it:</p>\n<ul>\n  <li>A connection idle for more than 30 seconds is tried with <code>SELECT 1</code> before use; if it has dropped, it connects again by itself</li>\n  <li>A call that meets the drop gets an error back (it is not sent again by itself, since the write may already have gone in); the next call connects again by itself</li>\n  <li>A drop in the middle of a <code>transaction</code>: the whole of it is rolled back, and you get an error</li>\n</ul>\n")?;
    }
    out.text("\n<h2>")?;
    phs_put!(out, (req.tr("ทดสอบกับฐานข้อมูลจริงแล้ว", "Tested with real databases")))?;
    out.text("</h2>\n")?;
    if req.lang() == "th" {
    out.text("<p>ร้านตัวอย่าง <code>manual/examples/shop-any</code> มีเทสต์ชุดเดียวกันที่รันกับทุกฐาน: สร้างตารางและสินค้าภาษาไทย, เลขใบสั่ง, สั่งสามชิ้นพร้อมกัน, สั่งที่ล้มกลางทางแล้วย้อนทั้งหมด,\nค่าที่พยายามเป็น SQL, 4 thread สั่งพร้อมกัน 100 ใบ และเวลาอ่านหน้าแรก 200 ครั้งบนการเชื่อมต่อที่ถือไว้ (รันบนเครื่องเดียวกับฐาน 13 ธ.ค. 2026)</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>The sample shop <code>manual/examples/shop-any</code> has one set of tests run against every database: making the tables and Thai products, order numbers, three items ordered at once, an order that fails halfway and is wholly rolled back,\nvalues that try to be SQL, 4 threads placing 100 orders at once, and the time to read the first page 200 times on a held connection (run on the same machine as the database, 13 Dec 2026).</p>\n")?;
    }
    out.text("<table>\n  <tr><th>")?;
    phs_put!(out, (req.tr("ฐานข้อมูล", "Database")))?;
    out.text("</th><th>")?;
    phs_put!(out, (req.tr("ผล", "Result")))?;
    out.text("</th><th>")?;
    phs_put!(out, (req.tr("อ่านหน้าแรก", "First page read")))?;
    out.text("</th></tr>\n  <tr><td>")?;
    phs_put!(out, (req.tr("ฐานข้อมูลไผ่ในตัวเว็บ", "Phai SQL inside the site")))?;
    out.text("</td><td>")?;
    phs_put!(out, (req.tr("ผ่าน", "Passed")))?;
    out.text("</td><td>0.1 ms</td></tr>\n  <tr><td>")?;
    phs_put!(out, (req.tr("ฐานข้อมูลไผ่แบบเซิร์ฟเวอร์", "Phai SQL as a server")))?;
    out.text("</td><td>")?;
    phs_put!(out, (req.tr("ผ่าน", "Passed")))?;
    out.text("</td><td>1.8 ms</td></tr>\n  <tr><td>MySQL 8.0</td><td>")?;
    phs_put!(out, (req.tr("ผ่าน รวมทั้งการเชื่อมต่อที่เซิร์ฟเวอร์ตัด (KILL) แล้วต่อใหม่เอง", "Passed, including a connection the server cut (KILL), then reconnected by itself")))?;
    out.text("</td><td>1.8 ms</td></tr>\n  <tr><td>SQL Server 2025 Express</td><td>")?;
    phs_put!(out, (req.tr("ผ่าน", "Passed")))?;
    out.text("</td><td>1.3 ms</td></tr>\n  <tr><td>PostgreSQL 18</td><td>")?;
    phs_put!(out, (req.tr("ผ่าน", "Passed")))?;
    out.text("</td><td>1.0 ms</td></tr>\n  <tr><td>")?;
    phs_put!(out, (req.tr("MariaDB 11.8 ผ่าน SSH", "MariaDB 11.8 over SSH")))?;
    out.text("</td><td>")?;
    phs_put!(out, (req.tr("ผ่าน ทุกคำสั่งไปกลับผ่านเครือข่าย", "Passed; every call goes over the network and back")))?;
    out.text(" (<a href=\"/manual/db-ssh\">")?;
    phs_put!(out, (req.tr("ดูหน้า SSH", "see the SSH page")))?;
    out.text("</a>)</td><td>")?;
    phs_put!(out, (req.tr("9-11 ms ต่อคำสั่ง", "9-11 ms per call")))?;
    out.text("</td></tr>\n  <tr><td>Firebird</td><td>")?;
    phs_put!(out, (req.tr("ยังไม่ได้รันกับเว็บ (ไม่มีในเครื่องที่ทดสอบ)", "Not yet run with a site (not on the test machine)")))?;
    out.text("</td><td></td></tr>\n</table>\n")?;
    if req.lang() == "th" {
    out.text("<p>รันเองได้: <code>cd manual/examples/shop-any</code> แล้ว <code>cargo test -- --nocapture</code> ฐานในเครื่องของคุณใส่ที่อยู่ใน <code>PHS_TEST_MYSQL</code>, <code>PHS_TEST_PG</code>, <code>PHS_TEST_MSSQL</code>, <code>PHS_TEST_FIREBIRD</code> (ที่ไม่ได้ตั้งจะข้าม)</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>Run it yourself: <code>cd manual/examples/shop-any</code>, then <code>cargo test -- --nocapture</code>. Put the addresses of the databases on your machine in <code>PHS_TEST_MYSQL</code>, <code>PHS_TEST_PG</code>, <code>PHS_TEST_MSSQL</code>, <code>PHS_TEST_FIREBIRD</code> (those not set are skipped).</p>\n")?;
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
