// Written by phs from pages/db-sql-server.phs and layouts/main.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::prelude::*;

pub fn render(req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
     let title = "SQL Server"; 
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
    out.text("\r\n<h1>SQL Server</h1>\r\n<p class=\"lead\">ระบบเดิมของสำนักงานที่อยู่บน SQL Server ต่อจากเว็บภาษาไผ่บน Linux ได้ตรง ๆ ไม่ต้องมีไดรเวอร์ของ Windows</p>\r\n\r\n<h2>ที่อยู่</h2>\r\n<pre><code>PHS_DB=sqlserver://shop:รหัสผ่าน@127.0.0.1:1433/shop?trust_cert=1</code></pre>\r\n<ul>\r\n  <li>เขียน <code>mssql://</code> ก็ได้ พอร์ตไม่ได้เขียน = 1433</li>\r\n  <li><b><code>trust_cert=1</code></b> SQL Server เข้ารหัสการเชื่อมต่อด้วยใบรับรองที่มันทำเอง (ไม่มีใครรับรอง) แบบเดียวกับ \"Trust server certificate\" ของ SSMS\r\n      ถ้าเซิร์ฟเวอร์มีใบรับรองจริง ไม่ต้องใส่</li>\r\n  <li><b>ต้องเป็นพอร์ต</b> ไม่ใช่ชื่อ instance (<code>.\\SQLEXPRESS</code>) SQL Server Express ตั้งมาให้ใช้พอร์ตที่สุ่มทุกครั้งที่เริ่ม\r\n      ให้ตั้งพอร์ตตายตัวใน SQL Server Configuration Manager: Protocols for SQLEXPRESS &gt; TCP/IP &gt; IP Addresses &gt; IPAll: ลบ TCP Dynamic Ports ใส่ TCP Port 1433 แล้วรีสตาร์ตบริการ</li>\r\n</ul>\r\n\r\n<h2>เตรียมฐานข้อมูลให้เว็บ</h2>\r\n<p>เว็บล็อกอินด้วยผู้ใช้ของ SQL Server (SQL login) เซิร์ฟเวอร์ต้องเปิด \"SQL Server and Windows Authentication mode\" ไว้ แล้วรันด้วยผู้ดูแล (<code>sqlcmd -S .\\SQLEXPRESS -E -C</code>):</p>\r\n<pre><code>CREATE DATABASE shop COLLATE Thai_100_CI_AS;\r\nCREATE LOGIN shop WITH PASSWORD = N'รหัสผ่านยาวๆ', DEFAULT_DATABASE = shop;\r\nGO\r\nUSE shop;\r\nCREATE USER shop FOR LOGIN shop;\r\nALTER ROLE db_owner ADD MEMBER shop;\r\nGO</code></pre>\r\n<p>เมื่อสร้างตารางแล้ว ลดสิทธิ์เหลือ <code>db_datareader</code> และ <code>db_datawriter</code> แทน <code>db_owner</code></p>\r\n\r\n<h2>ต่างจากฐานอื่นตรงไหน</h2>\r\n<table>\r\n  <tr><th>เรื่อง</th><th>SQL Server</th></tr>\r\n  <tr><td>id ที่เพิ่มเอง</td><td><code>id BIGINT IDENTITY(1,1) PRIMARY KEY</code></td></tr>\r\n  <tr><td>เลขของแถวที่เพิ่งเพิ่ม</td><td><code>INSERT INTO orders (product, qty) OUTPUT INSERTED.id VALUES (?, ?)</code> แล้วอ่านด้วย <code>db.0.value(...)</code>\r\n      (<code>last_insert_id()</code> ก็ได้ แต่มันอ่าน <code>@@IDENTITY</code> ซึ่งผิดเมื่อมี trigger ไปเพิ่มแถวในตารางอื่น <code>OUTPUT</code> ถูกเสมอ)</td></tr>\r\n  <tr><td>ข้อความภาษาไทย</td><td><code>NVARCHAR(200)</code> (ตัว N คือ Unicode) หรือฐานที่ใช้ collation <code>Thai_100_CI_AS</code></td></tr>\r\n  <tr><td>ที่ของค่า</td><td>เขียน <code>?</code> phs-db แปลงเป็น <code>@P1</code>, <code>@P2</code> ให้เอง</td></tr>\r\n  <tr><td>จำกัดจำนวนแถว</td><td><code>SELECT TOP 50 ...</code> หรือ <code>ORDER BY ... OFFSET 0 ROWS FETCH NEXT 50 ROWS ONLY</code> (ไม่มี <code>LIMIT</code>)</td></tr>\r\n</table>\r\n\r\n<h2>ทดสอบแล้ว</h2>\r\n<p>SQL Server 2025 Express (17.0) บนเครื่องเดียวกับเว็บ ร้านตัวอย่าง <code>shop-any</code> ผ่านทุกข้อ: ตารางและสินค้าภาษาไทย, เลขใบสั่งด้วย <code>OUTPUT</code>,\r\nสั่งพร้อมกันสามชิ้น, ล้มกลางทางแล้วย้อนทั้งหมด, ค่าที่พยายามเป็น SQL และ 4 thread สั่งพร้อมกัน 100 ใบ อ่านหน้าแรกบนการเชื่อมต่อที่ถือไว้ 1.3 ms</p>\r\n")?;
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
