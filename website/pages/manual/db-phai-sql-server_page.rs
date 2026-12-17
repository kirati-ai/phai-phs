// Written by phs from pages/manual/db-phai-sql-server.phs and layouts/manual.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::prelude::*;

pub fn render(req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
     let title = req.tr("ฐานข้อมูลไผ่แบบเซิร์ฟเวอร์", "Phai SQL as a server"); 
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
    out.text("\n<h1>")?;
    phs_put!(out, (req.tr("ฐานข้อมูลไผ่แบบเซิร์ฟเวอร์", "Phai SQL as a server")))?;
    out.text("</h1>\n")?;
    if req.lang() == "th" {
    out.text("<p class=\"lead\">phai-sql-server เปิดไฟล์ฐานข้อมูลไผ่ให้หลายโปรแกรมใช้ร่วมกันผ่านเครือข่าย พูดภาษาเดียวกับ MySQL จึงต่อด้วยที่อยู่ <code>mysql://</code></p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p class=\"lead\">phai-sql-server opens Phai SQL files for many programs to share over the network. It speaks MySQL's protocol, so you connect with a <code>mysql://</code> address.</p>\n")?;
    }
    out.text("\n<h2>")?;
    phs_put!(out, (req.tr("เมื่อไรใช้แบบเซิร์ฟเวอร์", "When to use the server")))?;
    out.text("</h2>\n<table>\n  <tr><th></th><th>")?;
    phs_put!(out, (req.tr("ในตัวเว็บ (ไฟล์)", "Inside the site (a file)")))?;
    out.text("</th><th>")?;
    phs_put!(out, (req.tr("แบบเซิร์ฟเวอร์", "As a server")))?;
    out.text("</th></tr>\n  <tr><td>")?;
    phs_put!(out, (req.tr("ใครใช้ข้อมูล", "Who uses the data")))?;
    out.text("</td><td>")?;
    phs_put!(out, (req.tr("เว็บนี้เว็บเดียว", "This site alone")))?;
    out.text("</td><td>")?;
    phs_put!(out, (req.tr("หลายเว็บ หลายโปรแกรม หรือ Phai DB Studio ขณะเว็บรัน", "Many sites, many programs, or Phai DB Studio while the site runs")))?;
    out.text("</td></tr>\n  <tr><td>")?;
    phs_put!(out, (req.tr("ตั้งอะไรบ้าง", "What to set up")))?;
    out.text("</td><td>")?;
    phs_put!(out, (req.tr("ไม่ต้องตั้ง", "Nothing")))?;
    out.text("</td><td>")?;
    phs_put!(out, (req.tr("รัน phai-sql-server และตั้งผู้ใช้", "Run phai-sql-server and set up a user")))?;
    out.text("</td></tr>\n  <tr><td>")?;
    phs_put!(out, (req.tr("อ่านหน้าแรก (ร้านตัวอย่าง)", "Reading the front page (sample shop)")))?;
    out.text("</td><td>0.1 ms</td><td>")?;
    phs_put!(out, (req.tr("1.8 ms (ผ่าน socket และ login ครั้งแรกของแต่ละ thread)", "1.8 ms (through a socket, and a login the first time on each thread)")))?;
    out.text("</td></tr>\n</table>\n\n<h2>")?;
    phs_put!(out, (req.tr("ตั้งเซิร์ฟเวอร์", "Set up the server")))?;
    out.text("</h2>\n<pre><code># ")?;
    phs_put!(out, (req.tr("ผู้ใช้ของเว็บ (รหัสผ่านจาก PHAI_PASSWORD หรือบรรทัดแรกที่พิมพ์)", "The site's user (the password from PHAI_PASSWORD, or the first line typed)")))?;
    out.text("\nphai-sql-server /var/lib/phai-sql --set-password shop\n\n# ")?;
    phs_put!(out, (req.tr("เปิดเซิร์ฟเวอร์ ฟังแค่เครื่องนี้", "Start the server, listening on this machine only")))?;
    out.text("\nphai-sql-server /var/lib/phai-sql --listen 127.0.0.1:3307</code></pre>\n")?;
    if req.lang() == "th" {
    out.text("<p>แต่ละฐานคือไฟล์ <code>ชื่อ.phdb</code> ในโฟลเดอร์นั้น สร้างฐานของเว็บด้วย <code>CREATE DATABASE shop</code> (ผ่าน Phai DB Studio หรือ <code>mysql</code> ตัวไหนก็ได้)\nphai-sql-server ฟังแค่ <code>127.0.0.1</code> ถ้าไม่สั่งเป็นอื่น และไม่มี TLS ถ้าไม่ได้ให้ใบรับรอง (<code>--tls-cert</code>/<code>--tls-key</code>): ให้อยู่เครื่องเดียวกับเว็บ หรือคุยผ่าน VPN</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>Each database is a file <code>name.phdb</code> in that folder. Make the site's database with <code>CREATE DATABASE shop</code> (from Phai DB Studio or any <code>mysql</code> client).\nphai-sql-server listens only on <code>127.0.0.1</code> unless told otherwise, and has no TLS unless given a certificate (<code>--tls-cert</code>/<code>--tls-key</code>): keep it on the same machine as the site, or talk over a VPN.</p>\n")?;
    }
    out.text("\n<h2>")?;
    phs_put!(out, (req.tr("ที่อยู่", "The address")))?;
    out.text("</h2>\n<pre><code>PHS_DB=mysql://shop:")?;
    phs_put!(out, (req.tr("รหัสผ่าน", "password")))?;
    out.text("@127.0.0.1:3307/shop</code></pre>\n")?;
    if req.lang() == "th" {
    out.text("<p>ใช้ SQL แบบเดียวกับ <a href=\"/manual/database\">ฐานข้อมูลไผ่ในตัวเว็บ</a>: id ที่เพิ่มเองเขียน <code>BIGINT AUTO_INCREMENT PRIMARY KEY</code> แบบ MySQL หรือ <code>INTEGER PRIMARY KEY</code> ก็ได้\nเลขของแถวที่เพิ่งเพิ่มคือ <code>db.0.last_insert_id()?</code></p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>The SQL is the same as <a href=\"/manual/database\">Phai SQL inside the site</a>: write an id that counts itself as <code>BIGINT AUTO_INCREMENT PRIMARY KEY</code>, as in MySQL, or as <code>INTEGER PRIMARY KEY</code>.\nThe id of the row just added is <code>db.0.last_insert_id()?</code></p>\n")?;
    }
    out.text("\n")?;
    if req.lang() == "th" {
    out.text("<div class=\"note\">phai-sql-server ให้เวลา login แต่ละครั้งรวม 10 วินาที (กันคนที่ส่งทีละไบต์ค้างไว้) การตรวจรหัสผ่านตั้งใจให้ช้า ถ้า build เว็บแบบ debug ให้ไลบรารีถูก optimize ด้วย\n<code>[profile.dev.package.\"*\"] opt-level = 3</code> ใน <code>Cargo.toml</code> ไม่อย่างนั้นเครื่องที่ทำงานหนักอาจ login ไม่ทัน และเว็บได้ error \"failed to fill whole buffer\"</div>\n")?;
    } else if req.lang() == "en" {
    out.text("<div class=\"note\">phai-sql-server gives each login 10 seconds in all (against someone who sends one byte at a time to hold it open), and checking the password is slow on purpose. If you build the site in debug, have the libraries optimized with\n<code>[profile.dev.package.\"*\"] opt-level = 3</code> in <code>Cargo.toml</code>; otherwise a busy machine may not finish the login in time, and the site gets the error \"failed to fill whole buffer\".</div>\n")?;
    }
    out.text("\n<h2>")?;
    phs_put!(out, (req.tr("ทดสอบแล้ว", "Tested")))?;
    out.text("</h2>\n")?;
    if req.lang() == "th" {
    out.text("<p>เทสต์ของร้านตัวอย่าง <code>shop-any</code> เปิด phai-sql-server ในโปรเซสของมันเอง สร้างผู้ใช้และฐาน แล้วรันชุดเดียวกับฐานอื่น ผ่านทุกข้อ</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>The sample shop <code>shop-any</code>'s test starts phai-sql-server in its own process, makes the user and the database, then runs the same set as for the other databases. Every test passes.</p>\n")?;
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
