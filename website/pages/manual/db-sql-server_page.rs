// Written by phs from pages/manual/db-sql-server.phs and layouts/manual.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::prelude::*;

pub fn render(req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
     let title = "SQL Server"; 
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
    out.text("\n<h1>SQL Server</h1>\n")?;
    if req.lang() == "th" {
    out.text("<p class=\"lead\">ระบบเดิมของสำนักงานที่อยู่บน SQL Server ต่อจากเว็บภาษาไผ่บน Linux ได้ตรง ๆ ไม่ต้องมีไดรเวอร์ของ Windows</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p class=\"lead\">An office's existing system on SQL Server connects straight from a PHS site on Linux, with no Windows driver needed.</p>\n")?;
    }
    out.text("\n<h2>")?;
    phs_put!(out, (req.tr("ที่อยู่", "The address")))?;
    out.text("</h2>\n<pre><code>PHS_DB=sqlserver://shop:")?;
    phs_put!(out, (req.tr("รหัสผ่าน", "password")))?;
    out.text("@127.0.0.1:1433/shop?trust_cert=1</code></pre>\n")?;
    if req.lang() == "th" {
    out.text("<ul>\n  <li>เขียน <code>mssql://</code> ก็ได้ พอร์ตไม่ได้เขียน = 1433</li>\n  <li><b><code>trust_cert=1</code></b> SQL Server เข้ารหัสการเชื่อมต่อด้วยใบรับรองที่มันทำเอง (ไม่มีใครรับรอง) แบบเดียวกับ \"Trust server certificate\" ของ SSMS\n      ถ้าเซิร์ฟเวอร์มีใบรับรองจริง ไม่ต้องใส่</li>\n  <li><b>ต้องเป็นพอร์ต</b> ไม่ใช่ชื่อ instance (<code>.\\SQLEXPRESS</code>) SQL Server Express ตั้งมาให้ใช้พอร์ตที่สุ่มทุกครั้งที่เริ่ม\n      ให้ตั้งพอร์ตตายตัวใน SQL Server Configuration Manager: Protocols for SQLEXPRESS &gt; TCP/IP &gt; IP Addresses &gt; IPAll: ลบ TCP Dynamic Ports ใส่ TCP Port 1433 แล้วรีสตาร์ตบริการ</li>\n</ul>\n")?;
    } else if req.lang() == "en" {
    out.text("<ul>\n  <li><code>mssql://</code> works too. No port written = 1433</li>\n  <li><b><code>trust_cert=1</code></b> SQL Server encrypts the connection with a certificate it made itself (nobody vouches for it), the same as SSMS's \"Trust server certificate\".\n      If the server has a real certificate, leave it out</li>\n  <li><b>It must be a port</b>, not an instance name (<code>.\\SQLEXPRESS</code>). SQL Server Express comes set to a random port each time it starts.\n      Give it a fixed port in SQL Server Configuration Manager: Protocols for SQLEXPRESS &gt; TCP/IP &gt; IP Addresses &gt; IPAll: clear TCP Dynamic Ports, put 1433 in TCP Port, then restart the service</li>\n</ul>\n")?;
    }
    out.text("\n<h2>")?;
    phs_put!(out, (req.tr("เตรียมฐานข้อมูลให้เว็บ", "Prepare a database for the site")))?;
    out.text("</h2>\n")?;
    if req.lang() == "th" {
    out.text("<p>เว็บล็อกอินด้วยผู้ใช้ของ SQL Server (SQL login) เซิร์ฟเวอร์ต้องเปิด \"SQL Server and Windows Authentication mode\" ไว้ แล้วรันด้วยผู้ดูแล (<code>sqlcmd -S .\\SQLEXPRESS -E -C</code>):</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>The site logs in as an SQL Server user (an SQL login), so the server must have \"SQL Server and Windows Authentication mode\" on. Then run as the administrator (<code>sqlcmd -S .\\SQLEXPRESS -E -C</code>):</p>\n")?;
    }
    out.text("<pre><code>CREATE DATABASE shop COLLATE Thai_100_CI_AS;\nCREATE LOGIN shop WITH PASSWORD = N'")?;
    phs_put!(out, (req.tr("รหัสผ่านยาวๆ", "a-long-password")))?;
    out.text("', DEFAULT_DATABASE = shop;\nGO\nUSE shop;\nCREATE USER shop FOR LOGIN shop;\nALTER ROLE db_owner ADD MEMBER shop;\nGO</code></pre>\n<p>")?;
    phs_put!(out, (req.tr("เมื่อสร้างตารางแล้ว ลดสิทธิ์เหลือ", "Once the tables are made, cut the rights down to")))?;
    out.text(" <code>db_datareader</code> ")?;
    phs_put!(out, (req.tr("และ", "and")))?;
    out.text(" <code>db_datawriter</code> ")?;
    phs_put!(out, (req.tr("แทน", "in place of")))?;
    out.text(" <code>db_owner</code></p>\n\n<h2>")?;
    phs_put!(out, (req.tr("ต่างจากฐานอื่นตรงไหน", "How it differs from the others")))?;
    out.text("</h2>\n<table>\n  <tr><th>")?;
    phs_put!(out, (req.tr("เรื่อง", "What")))?;
    out.text("</th><th>SQL Server</th></tr>\n  <tr><td>")?;
    phs_put!(out, (req.tr("id ที่เพิ่มเอง", "An id that counts itself")))?;
    out.text("</td><td><code>id BIGINT IDENTITY(1,1) PRIMARY KEY</code></td></tr>\n")?;
    if req.lang() == "th" {
    out.text("  <tr><td>เลขของแถวที่เพิ่งเพิ่ม</td><td><code>INSERT INTO orders (product, qty) OUTPUT INSERTED.id VALUES (?, ?)</code> แล้วอ่านด้วย <code>db.0.value(...)</code>\n      (<code>last_insert_id()</code> ก็ได้ แต่มันอ่าน <code>@@IDENTITY</code> ซึ่งผิดเมื่อมี trigger ไปเพิ่มแถวในตารางอื่น <code>OUTPUT</code> ถูกเสมอ)</td></tr>\n")?;
    } else if req.lang() == "en" {
    out.text("  <tr><td>The id of the row just added</td><td><code>INSERT INTO orders (product, qty) OUTPUT INSERTED.id VALUES (?, ?)</code>, then read it with <code>db.0.value(...)</code>\n      (<code>last_insert_id()</code> works too, but it reads <code>@@IDENTITY</code>, which is wrong when a trigger adds a row to another table; <code>OUTPUT</code> is always right)</td></tr>\n")?;
    }
    out.text("  <tr><td>")?;
    phs_put!(out, (req.tr("ข้อความภาษาไทย", "Thai text")))?;
    out.text("</td><td><code>NVARCHAR(200)</code> ")?;
    phs_put!(out, (req.tr("(ตัว N คือ Unicode) หรือฐานที่ใช้ collation", "(the N is for Unicode), or a database with the collation")))?;
    out.text(" <code>Thai_100_CI_AS</code></td></tr>\n  <tr><td>")?;
    phs_put!(out, (req.tr("ที่ของค่า", "Placeholders")))?;
    out.text("</td><td>")?;
    phs_put!(out, (req.tr("เขียน", "Write")))?;
    out.text(" <code>?</code> ")?;
    phs_put!(out, (req.tr("phs-db แปลงเป็น", "and phs-db turns it into")))?;
    out.text(" <code>@P1</code>, <code>@P2</code> ")?;
    phs_put!(out, (req.tr("ให้เอง", "for you")))?;
    out.text("</td></tr>\n  <tr><td>")?;
    phs_put!(out, (req.tr("จำกัดจำนวนแถว", "At most so many rows")))?;
    out.text("</td><td><code>SELECT TOP 50 ...</code> ")?;
    phs_put!(out, (req.tr("หรือ", "or")))?;
    out.text(" <code>ORDER BY ... OFFSET 0 ROWS FETCH NEXT 50 ROWS ONLY</code> (")?;
    phs_put!(out, (req.tr("ไม่มี", "there is no")))?;
    out.text(" <code>LIMIT</code>)</td></tr>\n</table>\n\n<h2>")?;
    phs_put!(out, (req.tr("ทดสอบแล้ว", "Tested")))?;
    out.text("</h2>\n")?;
    if req.lang() == "th" {
    out.text("<p>SQL Server 2025 Express (17.0) บนเครื่องเดียวกับเว็บ ร้านตัวอย่าง <code>shop-any</code> ผ่านทุกข้อ: ตารางและสินค้าภาษาไทย, เลขใบสั่งด้วย <code>OUTPUT</code>,\nสั่งพร้อมกันสามชิ้น, ล้มกลางทางแล้วย้อนทั้งหมด, ค่าที่พยายามเป็น SQL และ 4 thread สั่งพร้อมกัน 100 ใบ อ่านหน้าแรกบนการเชื่อมต่อที่ถือไว้ 1.3 ms</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>SQL Server 2025 Express (17.0) on the same machine as the site. The sample shop <code>shop-any</code> passes every test: tables and products in Thai, order numbers with <code>OUTPUT</code>,\nthree items ordered at once, a failure halfway that rolls everything back, a value that tries to be SQL, and 4 threads placing 100 orders at once. Reading the front page on a held connection: 1.3 ms.</p>\n")?;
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
