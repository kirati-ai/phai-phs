// Written by phs from pages/manual/index.phs and layouts/manual.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::page_4_manual::*;
use crate::phs_site::prelude::*;

pub fn render(page: &Page, req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
    let Page { .. } = page;
     let title = req.tr("หน้าแรก", "Home"); 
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
    out.text("<div class=\"hero\">\n  <img class=\"hero-logo\" src=\"/logo-3d.svg\" alt=\"")?;
    phs_put!(out, (req.tr("โลโก้ภาษาไผ่ · PHS", "PHS logo")))?;
    out.text("\" width=\"214\" height=\"115\">\n  <div>\n    <h1>")?;
    phs_put!(out, (req.tr("คู่มือภาษาไผ่ · PHS", "The PHS manual")))?;
    out.text("</h1>\n")?;
    if req.lang() == "th" {
    out.text("    <p class=\"lead\"><b>เร็วแบบ Rust · แข็งแรงและเบาแบบไผ่</b> ภาษาฝั่งเซิร์ฟเวอร์ เขียนง่ายแบบหน้าเว็บ แล้วกลายเป็นโปรแกรม Rust ที่เร็วและปลอดภัย</p>\n")?;
    } else if req.lang() == "en" {
    out.text("    <p class=\"lead\"><b>Fast as Rust · strong and light as bamboo</b> A server-side language you write as easily as a web page, which becomes a fast, safe Rust program.</p>\n")?;
    }
    out.text("  </div>\n</div>\n\n<h2>")?;
    phs_put!(out, (req.tr("เริ่มจากตรงไหนดี", "Where to start")))?;
    out.text("</h2>\n<div class=\"cards\">\n  <a class=\"card\" href=\"/manual/start\"><b>")?;
    phs_put!(out, (req.tr("ภาษาไผ่คืออะไร", "What is PHS")))?;
    out.text("</b><span>")?;
    phs_put!(out, (req.tr("ทำอะไรได้ ต่างจากภาษาเว็บอื่นตรงไหน และเร็วแค่ไหน", "What it does, how it differs from other web languages, and how fast it is")))?;
    out.text("</span></a>\n  <a class=\"card\" href=\"/manual/install\"><b>")?;
    phs_put!(out, (req.tr("ติดตั้ง", "Install")))?;
    out.text("</b><span>")?;
    phs_put!(out, (req.tr("เครื่องที่เขียนต้องมีอะไร และเซิร์ฟเวอร์ต้องมีอะไร (แทบไม่มีเลย)", "What your own machine needs, and what the server needs (next to nothing)")))?;
    out.text("</span></a>\n  <a class=\"card\" href=\"/manual/studio\"><b>")?;
    phs_put!(out, (req.tr("เขียนจากไหน: สตูดิโอไผ่", "Where to write: Phai Studio")))?;
    out.text("</b><span>")?;
    phs_put!(out, (req.tr("ลากปุ่มและตารางลงหน้า ได้ออกมาเป็น PHS หรือพิมพ์เองก็ได้", "Drag buttons and tables onto a page and get PHS, or type it yourself")))?;
    out.text("</span></a>\n  <a class=\"card\" href=\"/manual/tutorial\"><b>")?;
    phs_put!(out, (req.tr("ร้านแรก ทีละขั้น", "A first shop, step by step")))?;
    out.text("</b><span>")?;
    phs_put!(out, (req.tr("ทำร้านค้าเล็ก ๆ มีหน้ารายการ หน้าสินค้า และฟอร์มสั่งซื้อ", "Make a small shop: a list, a product page and an order form")))?;
    out.text("</span></a>\n  <a class=\"card\" href=\"/manual/db\"><b>")?;
    phs_put!(out, (req.tr("ต่อฐานข้อมูล", "Databases")))?;
    out.text("</b><span>")?;
    phs_put!(out, (req.tr("ฐานข้อมูลไผ่ในตัวเว็บ หรือ MySQL, PostgreSQL, SQL Server, Firebird ด้วยโค้ดชุดเดียวกัน", "Phai SQL inside the site, or MySQL, PostgreSQL, SQL Server, Firebird, with the same code")))?;
    out.text("</span></a>\n  <a class=\"card\" href=\"/manual/rust-01\"><b>")?;
    phs_put!(out, (req.tr("เรียน Rust ตั้งแต่ศูนย์", "Rust from zero")))?;
    out.text("</b><span>")?;
    phs_put!(out, (req.tr("11 บท ตั้งแต่ตัวแปรไปจนถึงเธรด พร้อมแบบฝึกหัด ชุดเดียวกับในคู่มือของสตูดิโอไผ่", "11 chapters, from variables to threads, with exercises; the same set as in Phai Studio's guide")))?;
    out.text("</span></a>\n</div>\n\n<h2>")?;
    phs_put!(out, (req.tr("หน้าตาของภาษา", "What it looks like")))?;
    out.text("</h2>\n<pre><code>")?;
    phs_put!(out, ( HELLO ))?;
    out.text("</code></pre>\n")?;
    if req.lang() == "th" {
    out.text("<p>หน้า <code>.phs</code> คือ HTML ที่มีแท็ก <code>&lt;?= ?&gt;</code> แสดงค่า และ <code>&lt;?phs ?&gt;</code> สำหรับ <code>if</code> และ <code>for</code>\nส่วนงานคิด เช่น ดึงข้อมูลหรือรับฟอร์ม อยู่ในไฟล์ <code>.rs</code> คู่กัน แบบเดียวกับฟอร์ม <code>.phf</code> กับ <code>.rs</code> ของสตูดิโอไผ่</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>A <code>.phs</code> page is HTML with a <code>&lt;?= ?&gt;</code> tag to show a value and <code>&lt;?phs ?&gt;</code> for <code>if</code> and <code>for</code>.\nThe logic, such as fetching data or taking a form, lives in a <code>.rs</code> file beside it, just as a Phai Studio form has its <code>.phf</code> and its <code>.rs</code>.</p>\n")?;
    }
    out.text("\n<h2>")?;
    phs_put!(out, (req.tr("ถ้าคุณไม่เคยเขียน Rust เลย", "If you have never written Rust")))?;
    out.text("</h2>\n")?;
    if req.lang() == "th" {
    out.text("<p>ไม่เป็นไรครับ หน้า <code>.phs</code> ใช้ Rust แค่นิดเดียว (<code>if</code>, <code>for</code>, เรียกฟังก์ชัน) แนะนำให้ทำตามลำดับนี้:</p>\n<ol>\n  <li>อ่าน <a href=\"/manual/start\">ภาษาไผ่คืออะไร</a> และ <a href=\"/manual/install\">ติดตั้ง</a></li>\n  <li>เลือกว่าจะ<a href=\"/manual/studio\">เขียนจากไหน</a>: ลากวางในสตูดิโอไผ่ หรือพิมพ์เอง</li>\n  <li>ทำ <a href=\"/manual/tutorial\">ร้านแรก ทีละขั้น</a> พิมพ์เองทีละขั้น อย่าคัดลอกทั้งก้อน</li>\n  <li>ย้ายร้านไปเก็บข้อมูลใน <a href=\"/manual/database\">ฐานข้อมูลไผ่</a></li>\n  <li>อยากเข้าใจ Rust มากขึ้น อ่าน <a href=\"/manual/rust-01\">เรียน Rust ตั้งแต่ศูนย์</a> 11 บท (ชุดเดียวกับในคู่มือของสตูดิโอไผ่)</li>\n</ol>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>That's fine. A <code>.phs</code> page uses only a little Rust (<code>if</code>, <code>for</code>, calling a function). We suggest this order:</p>\n<ol>\n  <li>Read <a href=\"/manual/start\">What is PHS</a> and <a href=\"/manual/install\">Install</a></li>\n  <li>Choose <a href=\"/manual/studio\">where to write</a>: drag and drop in Phai Studio, or type it yourself</li>\n  <li>Do <a href=\"/manual/tutorial\">A first shop, step by step</a>, typing each step yourself rather than copying it all at once</li>\n  <li>Move the shop's data into <a href=\"/manual/database\">Phai SQL</a></li>\n  <li>To understand Rust better, read <a href=\"/manual/rust-01\">Rust from zero</a>, 11 chapters (the same set as in Phai Studio's guide)</li>\n</ol>\n")?;
    }
    out.text("\n<div class=\"note\">")?;
    phs_put!(out, (req.tr("ภาษาไผ่ยังเป็นรุ่นทดลอง (2026-12) ทุกอย่างในคู่มือนี้ลองรันจริงแล้ว ส่วนที่ยังไม่พร้อมเขียนบอกไว้ตรง ๆ ในหน้านั้น ๆ", "PHS is still a preview (2026-12). Everything in this manual has been run for real; what is not ready yet is said plainly on its page.")))?;
    out.text("</div>\n")?;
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
