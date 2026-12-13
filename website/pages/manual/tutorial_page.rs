// Written by phs from pages/manual/tutorial.phs and layouts/manual.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::page_25_tutorial::*;
use crate::phs_site::prelude::*;

pub fn render(page: &Page, req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
    let Page { .. } = page;
     let title = "ร้านแรก ทีละขั้น"; 
    out.text("<!doctype html>\n<html lang=\"th\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>")?;
    out.value(&( title ))?;
    out.text(" - ")?;
    out.value(&( manual_name() ))?;
    out.text("</title>\n<link rel=\"stylesheet\" href=\"/site.css\">\n<link rel=\"stylesheet\" href=\"/help.css\">\n<link rel=\"icon\" href=\"/logo.svg\">\n<script")?;
    out.text(&req.nonce_attr())?;
    out.text(">try{if(JSON.parse(localStorage.getItem('phai-help-hidden'))&&innerWidth>860)document.documentElement.classList.add('nav-hidden')}catch(e){}</script>\n<script src=\"/help.js\" defer")?;
    out.text(&req.nonce_attr())?;
    out.text("></script>\n</head>\n<body>\n<div id=\"grid-bg\" aria-hidden=\"true\"></div>\n<header class=\"top\">\n  <div class=\"wrap top-row\">\n    <a class=\"brand\" href=\"/\"><img src=\"/logo-3d.svg\" alt=\"\" width=\"86\" height=\"46\"><span><small>PHAI HYPERTEXT SERVER</small><b>ภาษาไผ่ · PHS</b></span></a>\n    <span class=\"badge\" title=\"ยังไม่ออกรุ่นจริง ลองใช้และแจ้งปัญหาได้\">รุ่นทดสอบ ")?;
    out.value(&( version().0 ))?;
    out.text("</span>\n    <nav class=\"nav\" aria-label=\"เมนูหลัก\">\n      <a href=\"/#install\"><svg class=\"ni\" viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"M12 3v12M7 10l5 5 5-5M4 20h16\"/></svg>ติดตั้ง</a>\n      <a href=\"/#what\"><svg class=\"ni\" viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM12 11v5M12 7.5v.5\"/></svg>คืออะไร</a>\n      <a href=\"/#db\"><svg class=\"ni\" viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"M4 6c0-1.7 3.6-3 8-3s8 1.3 8 3-3.6 3-8 3-8-1.3-8-3zM4 6v12c0 1.7 3.6 3 8 3s8-1.3 8-3V6M4 12c0 1.7 3.6 3 8 3s8-1.3 8-3\"/></svg>ฐานข้อมูล</a>\n      <a href=\"/changes\"")?;
     if req.path() == "/changes" { 
    out.text(" aria-current=\"page\"")?;
     } 
    out.text("><svg class=\"ni\" viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"M3 12a9 9 0 1 0 3-6.7M3 4v4.5h4.5M12 7.5V12l3 2\"/></svg>ความเปลี่ยนแปลง</a>\n      <a class=\"btn sm\" href=\"/manual\" aria-current=\"page\"><svg class=\"ni\" viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"M4 5.5A2.5 2.5 0 0 1 6.5 3H20v15H6.5A2.5 2.5 0 0 0 4 20.5zM4 20.5A2.5 2.5 0 0 0 6.5 23H20v-5\"/></svg>คู่มือ</a>\n    </nav>\n  </div>\n</header>\n<div class=\"doc\">\n<nav id=\"nav\">\n<div class=\"nav-head\"><a class=\"brand\" href=\"/manual\">")?;
    out.value(&( manual_name() ))?;
    out.text("</a><button class=\"nav-close\" type=\"button\" title=\"ปิดเมนู\" aria-label=\"ปิดเมนู\"><svg class=\"ni\" viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"M15 6l-6 6 6 6M20 6l-6 6 6 6\"/></svg></button><input class=\"nav-search\" type=\"search\" placeholder=\"ค้นหาในเมนู…\" aria-label=\"ค้นหาในเมนู\"></div>\n<div class=\"nav-body\">\n<a href=\"/manual\"")?;
     if req.path() == "/manual" { 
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
    out.text("<h1>ร้านแรก ทีละขั้น</h1>\n<p class=\"lead\">ทำร้านค้าเล็ก ๆ มีหน้ารายการสินค้า หน้าสินค้าแต่ละชิ้น และฟอร์มสั่งซื้อ</p>\n<p>ทำตามทีละขั้น ทุกขั้นบันทึกแล้วดูผลในเบราว์เซอร์ได้ทันที โค้ดทั้งหมดในหน้านี้คือร้านตัวอย่างที่ build และรันได้จริง (<code>manual/examples/shop</code>)</p>\n\n<h2>1. สร้างเว็บ</h2>\n<pre><code>phs new shop ร้านของฉัน\ncd shop\nphs dev</code></pre>\n<p>เปิด http://127.0.0.1:8080 จะเห็นหน้าแรกที่ <code>phs new</code> ทำให้ ปล่อย <code>phs dev</code> รันทิ้งไว้ ทุกครั้งที่บันทึกไฟล์ มัน build ใหม่และรีเฟรชเบราว์เซอร์ให้เอง</p>\n<div class=\"note\">ถ้าบันทึกแล้วโค้ดผิด <code>phs dev</code> บอกไฟล์และบรรทัดที่ผิด และเว็บรุ่นล่าสุดที่ build ผ่านยังรันอยู่ต่อ</div>\n\n<h2>2. สินค้าของร้าน: <code>src/site.rs</code></h2>\n<p>ทุกอย่างใน <code>src/site.rs</code> ทุกหน้ามองเห็น ตอนนี้ใส่สินค้าไว้ในโค้ดก่อน หน้า <a href=\"/manual/database\">ต่อฐานข้อมูล</a> จะย้ายไปไว้ในฐานข้อมูลไผ่</p>\n<pre><code>")?;
    out.value(&( SITE ))?;
    out.text("</code></pre>\n\n<h2>3. หน้ารายการสินค้า: <code>pages/index.phs</code> และ <code>pages/index.rs</code></h2>\n<p>หน้าแบ่งเป็นสองไฟล์: <code>.rs</code> เตรียมข้อมูล <code>.phs</code> แสดง</p>\n<pre><code>")?;
    out.value(&( INDEX_RS ))?;
    out.text("</code></pre>\n<p><code>load</code> ถูกเรียกทุกครั้งที่มีคนเปิดหน้า สิ่งที่มันคืน (<code>Page</code>) คือสิ่งที่หน้า <code>.phs</code> เห็น: ฟิลด์ <code>items</code> ใช้ในหน้าได้เลย</p>\n<pre><code>")?;
    out.value(&( INDEX_PHS ))?;
    out.text("</code></pre>\n<ul>\n  <li><code>&lt;?phs layout \"main\" ?&gt;</code> ใช้โครง <code>layouts/main.phs</code> หัวเว็บ ท้ายเว็บ อยู่ที่นั่นที่เดียว</li>\n  <li><code>&lt;?phs let title = \"สินค้า\"; ?&gt;</code> ตั้งชื่อหน้า layout เอาไปใส่ใน <code>&lt;title&gt;</code></li>\n  <li><code>thai_digits</code> และ <code>baht</code> มีมาให้: ๓ และ 1,290.00 บาท</li>\n  <li><code>&lt;?= p.name ?&gt;</code> escape ให้เสมอ ชื่อสินค้าที่มี <code>&lt;script&gt;</code> ก็แสดงเป็นตัวหนังสือ ไม่รัน</li>\n</ul>\n\n<h2>4. หน้าสินค้าแต่ละชิ้น: <code>pages/product/[id].phs</code></h2>\n<p>ชื่อไฟล์ที่มี <code>[ ]</code> รับค่าจาก URL: <code>/product/2</code> ได้ <code>req.param(\"id\")</code> เป็น <code>\"2\"</code></p>\n<pre><code>")?;
    out.value(&( PRODUCT_RS ))?;
    out.text("</code></pre>\n<ul>\n  <li><code>.map_err(|_| not_found())?</code> และ <code>.ok_or_else(not_found)?</code>: id ที่ไม่ใช่ตัวเลข หรือไม่มีสินค้า ได้หน้า 404 ไม่ใช่หน้าพัง</li>\n  <li><code>form!</code> บอกว่าฟอร์มส่งอะไรมา และเป็นชนิดไหน: <code>qty</code> เป็นจำนวนเต็มไม่ติดลบ</li>\n  <li><code>post_order</code> รับฟอร์มที่ <code>action=\"?order\"</code> เก็บไว้ใน session แล้วพากลับมาหน้าเดิม</li>\n</ul>\n<pre><code>")?;
    out.value(&( PRODUCT_PHS ))?;
    out.text("</code></pre>\n<p>ฟอร์มไม่ต้องใส่ token กัน CSRF เอง ภาษาไผ่ใส่ให้ตอน build และตรวจให้ทุกครั้งที่ส่งมา</p>\n\n<h2>5. ลองให้มันผิด</h2>\n<table>\n  <tr><th>ลองทำ</th><th>ได้อะไร</th></tr>\n  <tr><td>พิมพ์ <code>abc</code> ในช่องจำนวน (ส่งด้วยเครื่องมืออื่นที่ไม่ตรวจชนิดก่อน)</td><td>หน้าเดิมกลับมา (422) พร้อม \"ต้องเป็นจำนวนเต็มไม่ติดลบ\" ข้างช่อง</td></tr>\n  <tr><td>ส่งฟอร์มจากเว็บอื่น หรือไม่มี token</td><td>403 โค้ดของคุณไม่ถูกเรียกเลย</td></tr>\n  <tr><td>เปิด <code>/product/99</code> หรือ <code>/product/abc</code></td><td>404</td></tr>\n  <tr><td>ลบ <code>pub price</code> ออกจาก <code>Product</code> แล้วบันทึก</td><td><code>phs dev</code> บอกว่าหน้าไหน บรรทัดไหนใช้ <code>price</code> อยู่ เว็บรุ่นเดิมยังรันต่อ</td></tr>\n</table>\n\n<h2>6. เอาขึ้นเว็บ</h2>\n<pre><code>phs build --release</code></pre>\n<p>ได้โปรแกรมไฟล์เดียวใน <code>target/release/</code> ที่มีทุกหน้าอยู่ข้างใน วิธีเอาขึ้นเซิร์ฟเวอร์อยู่ในหน้า <a href=\"/manual/install\">ติดตั้ง</a> ข้อ 5</p>\n\n<div class=\"try\">เพิ่มหน้า <code>pages/about.phs</code> ที่บอกว่าร้านอยู่ที่ไหน (ไม่ต้องมี <code>.rs</code> ถ้าหน้าไม่มีข้อมูลต้องดึง) แล้วใส่ลิงก์ไปหน้านั้นใน <code>layouts/main.phs</code></div>\n")?;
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
    out.text("</div>\n</main>\n</div>\n<footer class=\"foot\">\n  <div class=\"wrap\">\n    <div class=\"foot-head\">\n      <img src=\"/logo-3d.svg\" alt=\"ภาษาไผ่ · PHS\" width=\"180\" height=\"97\">\n      <div>\n        <p class=\"foot-lead\">ภาษาไผ่ · PHS เป็นวิทยาทาน: ใช้ฟรีทุกงาน เรียนได้ ต่อยอดได้ (MIT) พัฒนาโดยครอบครัวไผ่ของ <a href=\"https://www.monrak.net/\">Monrak Net</a>\n        เราได้เรียนรู้มากมายจากซอฟต์แวร์ของคนอื่น จึงให้ซอฟต์แวร์ตระกูลไผ่คืนกลับไป</p>\n        <p class=\"foot-note\">ตอนนี้เป็น<b>รุ่นทดสอบ ")?;
    out.value(&( version().0 ))?;
    out.text("</b> ยังไม่ออกรุ่นจริง ทุกการเปลี่ยนแปลงและการแก้บั๊กบันทึกพร้อมวันที่ใน <a href=\"/changes\">ความเปลี่ยนแปลง</a></p>\n      </div>\n    </div>\n    <div class=\"foot-cols\">\n      <div>\n        <h4>ภาษาไผ่</h4>\n        <a href=\"/#install\">ติดตั้ง</a>\n        <a href=\"/#what\">คืออะไร</a>\n        <a href=\"/#safe\">ความปลอดภัย</a>\n        <a href=\"/#db\">ฐานข้อมูล</a>\n        <a href=\"/changes\">ความเปลี่ยนแปลง</a>\n      </div>\n      <div>\n        <h4>เรียน</h4>\n        <a href=\"/manual/start\">ภาษาไผ่คืออะไร</a>\n        <a href=\"/manual/install\">ติดตั้ง</a>\n        <a href=\"/manual/tutorial\">ร้านแรก ทีละขั้น</a>\n        <a href=\"/manual/rust-01\">เรียน Rust 11 บท</a>\n      </div>\n      <div>\n        <h4>ตระกูลไผ่</h4>\n")?;
     for k in FAMILY { 
    out.text("        <a href=\"")?;
    out.url(&( k.href ))?;
    out.text("\">")?;
    out.value(&( k.name ))?;
    out.text("</a>\n")?;
     } 
    out.text("      </div>\n      <div>\n        <h4>สิทธิ์</h4>\n        <span>MIT License</span>\n        <span>ชื่อและโลโก้ภาษาไผ่ เป็นของ Monrak Net</span>\n      </div>\n    </div>\n    <p class=\"copy\">Copyright © 2026 Phai Family by Monrak Net (กีรติ กิจติคุณ) · ภาษาไผ่ พัฒนาด้วยภาษา Rust · เว็บนี้เขียนด้วยภาษาไผ่</p>\n    <p class=\"copy build\" title=\"รหัสรุ่นคำนวณจากทุกไฟล์ของเว็บ เปลี่ยนเมื่อเว็บเปลี่ยน / the build id changes whenever the site does\">รุ่นเว็บ <code>")?;
    out.value(&( BUILD.id ))?;
    out.text("</code> · build เมื่อ ")?;
    out.value(&( BUILD.thai() ))?;
    out.text("</p>\n  </div>\n</footer>\n</body>\n</html>\n")?;
    Ok(())
}
