// Written by phs from pages/manual/db-firebird.phs and layouts/manual.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::prelude::*;

pub fn render(req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
     let title = "Firebird"; 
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
    out.text("\n<h1>Firebird</h1>\n")?;
    if req.lang() == "th" {
    out.text("<p class=\"lead\">โปรแกรมบัญชีและระบบเก่าหลายตัวเก็บข้อมูลใน Firebird เว็บภาษาไผ่อ่านเขียนข้อมูลชุดเดิมได้ โดยไม่ต้องย้ายฐาน</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p class=\"lead\">Many accounting programs and older systems keep their data in Firebird. A PHS site reads and writes that same data, with no move to another database.</p>\n")?;
    }
    out.text("\n<h2>")?;
    phs_put!(out, (req.tr("ที่อยู่", "The address")))?;
    out.text("</h2>\n<pre><code>PHS_DB=firebird://shop:")?;
    phs_put!(out, (req.tr("รหัสผ่าน", "password")))?;
    out.text("@127.0.0.1:3050/shop</code></pre>\n")?;
    if req.lang() == "th" {
    out.text("<p>ส่วนท้ายคือชื่อฐานบนเซิร์ฟเวอร์: alias ที่ตั้งไว้ใน <code>databases.conf</code> หรือที่อยู่ไฟล์บนเครื่องเซิร์ฟเวอร์ ใช้ alias ดีกว่า เพราะไม่บอกโครงสร้างโฟลเดอร์ของเซิร์ฟเวอร์</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>The last part is the database's name on the server: an alias set in <code>databases.conf</code>, or the file's path on the server. An alias is better: it does not tell anyone how the server's folders are laid out.</p>\n")?;
    }
    out.text("\n<h2>")?;
    phs_put!(out, (req.tr("ต่างจากฐานอื่นตรงไหน", "How it differs from the others")))?;
    out.text("</h2>\n<table>\n  <tr><th>")?;
    phs_put!(out, (req.tr("เรื่อง", "What")))?;
    out.text("</th><th>Firebird</th></tr>\n  <tr><td>")?;
    phs_put!(out, (req.tr("id ที่เพิ่มเอง", "An id that counts itself")))?;
    out.text("</td><td><code>id BIGINT GENERATED BY DEFAULT AS IDENTITY PRIMARY KEY</code> ")?;
    phs_put!(out, (req.tr("(Firebird 3 ขึ้นไป รุ่นเก่าใช้ generator กับ trigger)", "(Firebird 3 and later; older ones use a generator and a trigger)")))?;
    out.text("</td></tr>\n  <tr><td>")?;
    phs_put!(out, (req.tr("เลขของแถวที่เพิ่งเพิ่ม", "The id of the row just added")))?;
    out.text("</td><td><code>INSERT ... RETURNING id</code></td></tr>\n  <tr><td>")?;
    phs_put!(out, (req.tr("ข้อความภาษาไทย", "Thai text")))?;
    out.text("</td><td><code>VARCHAR(200) CHARACTER SET UTF8</code> ")?;
    phs_put!(out, (req.tr("ฐานเก่าที่ใช้ชุดอักษร TIS620 หรือ WIN874 ต้องแปลงก่อน", "an older database in TIS620 or WIN874 must be converted first")))?;
    out.text("</td></tr>\n  <tr><td>")?;
    phs_put!(out, (req.tr("จำกัดจำนวนแถว", "At most so many rows")))?;
    out.text("</td><td><code>FETCH FIRST 50 ROWS ONLY</code> ")?;
    phs_put!(out, (req.tr("หรือ", "or")))?;
    out.text(" <code>SELECT FIRST 50 ...</code></td></tr>\n</table>\n\n<h2>")?;
    phs_put!(out, (req.tr("ทดสอบแล้ว", "Tested")))?;
    out.text("</h2>\n<div class=\"warn\">")?;
    phs_put!(out, (req.tr("ยังไม่ได้รันกับเว็บ: เครื่องทดสอบไม่มี Firebird ร้านตัวอย่างมีเทสต์รออยู่แล้ว", "Not yet run with a site: the test machine has no Firebird. The sample shop's test is ready for it.")))?;
    out.text("</div>\n<p>")?;
    phs_put!(out, (req.tr("รันเอง:", "Run it yourself:")))?;
    out.text(" <code>PHS_TEST_FIREBIRD=firebird://")?;
    phs_put!(out, (req.tr("ผู้ใช้:รหัส", "user:password")))?;
    out.text("@127.0.0.1:3050/")?;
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
