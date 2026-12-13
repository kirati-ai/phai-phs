// Written by phs from pages/index.phs and layouts/main.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::page_1_index::*;
use crate::phs_site::prelude::*;

pub fn render(page: &Page, req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
    let Page { .. } = page;
     let title = "หน้าแรก"; 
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
    out.text("<div class=\"hero\">\r\n  <img class=\"hero-logo\" src=\"/logo-3d.svg\" alt=\"โลโก้ภาษาไผ่ · PHS\" width=\"214\" height=\"115\">\r\n  <div>\r\n    <h1>คู่มือภาษาไผ่ · PHS</h1>\r\n    <p class=\"lead\"><b>เร็วแบบ Rust · แข็งแรงและเบาแบบไผ่</b> ภาษาฝั่งเซิร์ฟเวอร์ เขียนง่ายแบบหน้าเว็บ แล้วกลายเป็นโปรแกรม Rust ที่เร็วและปลอดภัย</p>\r\n  </div>\r\n</div>\r\n\r\n<h2>เริ่มจากตรงไหนดี</h2>\r\n<div class=\"cards\">\r\n  <a class=\"card\" href=\"/start\"><b>ภาษาไผ่คืออะไร</b><span>ทำอะไรได้ ต่างจากภาษาเว็บอื่นตรงไหน และเร็วแค่ไหน</span></a>\r\n  <a class=\"card\" href=\"/install\"><b>ติดตั้ง</b><span>เครื่องที่เขียนต้องมีอะไร และเซิร์ฟเวอร์ต้องมีอะไร (แทบไม่มีเลย)</span></a>\r\n  <a class=\"card\" href=\"/tutorial\"><b>ร้านแรก ทีละขั้น</b><span>ทำร้านค้าเล็ก ๆ มีหน้ารายการ หน้าสินค้า และฟอร์มสั่งซื้อ</span></a>\r\n  <a class=\"card\" href=\"/db\"><b>ต่อฐานข้อมูล</b><span>ฐานข้อมูลไผ่ในตัวเว็บ หรือ MySQL, PostgreSQL, SQL Server, Firebird ด้วยโค้ดชุดเดียวกัน</span></a>\r\n  <a class=\"card\" href=\"/rust-01\"><b>เรียน Rust ตั้งแต่ศูนย์</b><span>11 บท ตั้งแต่ตัวแปรไปจนถึงเธรด พร้อมแบบฝึกหัด ชุดเดียวกับในคู่มือของสตูดิโอไผ่</span></a>\r\n</div>\r\n\r\n<h2>หน้าตาของภาษา</h2>\r\n<pre><code>")?;
    out.value(&( HELLO ))?;
    out.text("</code></pre>\r\n<p>หน้า <code>.phs</code> คือ HTML ที่มีแท็ก <code>&lt;?= ?&gt;</code> แสดงค่า และ <code>&lt;?phs ?&gt;</code> สำหรับ <code>if</code> และ <code>for</code>\r\nส่วนงานคิด เช่น ดึงข้อมูลหรือรับฟอร์ม อยู่ในไฟล์ <code>.rs</code> คู่กัน แบบเดียวกับฟอร์ม <code>.phf</code> กับ <code>.rs</code> ของสตูดิโอไผ่</p>\r\n\r\n<h2>ถ้าคุณไม่เคยเขียน Rust เลย</h2>\r\n<p>ไม่เป็นไรครับ หน้า <code>.phs</code> ใช้ Rust แค่นิดเดียว (<code>if</code>, <code>for</code>, เรียกฟังก์ชัน) แนะนำให้ทำตามลำดับนี้:</p>\r\n<ol>\r\n  <li>อ่าน <a href=\"/start\">ภาษาไผ่คืออะไร</a> และ <a href=\"/install\">ติดตั้ง</a></li>\r\n  <li>ทำ <a href=\"/tutorial\">ร้านแรก ทีละขั้น</a> พิมพ์เองทีละขั้น อย่าคัดลอกทั้งก้อน</li>\r\n  <li>ย้ายร้านไปเก็บข้อมูลใน <a href=\"/database\">ฐานข้อมูลไผ่</a></li>\r\n  <li>อยากเข้าใจ Rust มากขึ้น อ่าน <a href=\"/rust-01\">เรียน Rust ตั้งแต่ศูนย์</a> 11 บท (ชุดเดียวกับในคู่มือของสตูดิโอไผ่)</li>\r\n</ol>\r\n\r\n<div class=\"note\">ภาษาไผ่ยังเป็นรุ่นทดลอง (2026-12) ทุกอย่างในคู่มือนี้ลองรันจริงแล้ว ส่วนที่ยังไม่พร้อมเขียนบอกไว้ตรง ๆ ในหน้านั้น ๆ</div>\r\n")?;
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
