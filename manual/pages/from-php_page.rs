// Written by phs from pages/from-php.phs and layouts/main.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::page_3_from_php::*;
use crate::phs_site::prelude::*;

pub fn render(page: &Page, req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
    let Page { .. } = page;
     let title = "มาจาก PHP"; 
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
    out.text("><svg class=\"ni\" viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"")?;
    out.value(&( it.icon ))?;
    out.text("\"/></svg><span>")?;
    out.value(&( it.title ))?;
    out.text("</span></a>\n")?;
     } 
    out.text("</div></details>\n")?;
     } 
    out.text("<p class=\"nav-none\" hidden>ไม่พบหน้าที่ตรงกัน</p></div>\n</nav>\n<div class=\"nav-shade\"></div>\n<main>\n<button class=\"nav-open\" type=\"button\" title=\"เปิดเมนู\" aria-label=\"เปิดเมนู\"><svg class=\"ni\" viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"M4 6h16M4 12h16M4 18h16\"/></svg></button>\n")?;
    out.text("<h1>มาจาก PHP</h1>\n<p class=\"lead\">ถ้าคุณเขียน PHP เป็น คุณเขียนภาษาไผ่ได้เกือบทั้งหมดแล้ว หน้านี้บอกว่าอะไรเหมือน อะไรต่าง</p>\n\n<h2>หน้าเดียวกัน สองภาษา</h2>\n<h3>PHP</h3>\n<pre><code>")?;
    out.value(&( PHP ))?;
    out.text("</code></pre>\n<h3>ภาษาไผ่</h3>\n<pre><code>")?;
    out.value(&( PHS ))?;
    out.text("</code></pre>\n<p>สังเกตสามอย่าง: ไม่มี <code>htmlspecialchars</code> (escape ให้เสมอ), ไม่มี SQL ในหน้า (อยู่ใน <code>.rs</code>), และ URL สวยตั้งแต่แรก (<code>/product/2</code> ไม่ต้องตั้ง rewrite)</p>\n\n<h2>ตารางเทียบ</h2>\n<table>\n  <tr><th>PHP</th><th>ภาษาไผ่</th><th>หมายเหตุ</th></tr>\n  <tr><td><code>&lt;?php echo $x; ?&gt;</code>, <code>&lt;?= $x ?&gt;</code></td><td><code>&lt;?= x ?&gt;</code></td><td>escape ให้เสมอ ตามที่ที่ค่าอยู่ ไม่มี <code>echo</code></td></tr>\n  <tr><td><code>htmlspecialchars($x)</code></td><td>ไม่ต้องเขียน</td><td>อยากได้ HTML ดิบต้องตั้งใจ: <code>&lt;?raw ?&gt;</code> กับค่าชนิด <code>Html</code></td></tr>\n  <tr><td><code>&lt;?php if ($a): ?&gt; ... &lt;?php endif; ?&gt;</code></td><td><code>&lt;?phs if a { ?&gt; ... &lt;?phs } ?&gt;</code></td><td>ปีกกาเปิดปิดแบบ Rust</td></tr>\n  <tr><td><code>foreach ($items as $p)</code></td><td><code>&lt;?phs for p in items { ?&gt;</code></td><td></td></tr>\n  <tr><td><code>include 'header.php'</code></td><td><code>&lt;?phs layout \"main\" ?&gt;</code>, <code>&lt;?part \"card\" p ?&gt;</code></td><td>layout ห่อหน้า part ใช้ซ้ำ</td></tr>\n  <tr><td><code>product.php?id=2</code></td><td><code>pages/product/[id].phs</code> ได้ <code>/product/2</code></td><td><code>req.param(\"id\")</code></td></tr>\n  <tr><td><code>$_GET['q']</code></td><td><code>req.query(\"q\")</code></td><td>ได้ <code>Option</code>: ไม่มีค่าก็รู้ ไม่มี notice</td></tr>\n  <tr><td><code>$_POST</code></td><td><code>form! { pub struct Order { qty: u32 } }</code> และ <code>post_order</code></td><td>แปลงชนิดให้ ผิดชนิดได้หน้าเดิมพร้อมข้อความ</td></tr>\n  <tr><td>token กัน CSRF ที่เขียนเอง</td><td>ไม่ต้องเขียน</td><td>ทุก <code>&lt;form method=\"post\"&gt;</code> ใส่และตรวจให้</td></tr>\n  <tr><td><code>$_SESSION['user']</code></td><td><code>req.session(\"user\")</code>, <code>req.set_session(\"user\", ...)</code></td><td>เข้าระบบแล้วเรียก <code>req.renew_session()</code></td></tr>\n  <tr><td><code>header('Location: /x'); exit;</code></td><td><code>Ok(Reply::redirect(\"/x\"))</code></td><td>ไปเว็บอื่นได้เฉพาะ <code>Reply::redirect_away</code> ที่ตั้งใจ</td></tr>\n  <tr><td><code>json_encode</code> + <code>header('Content-Type: ...')</code></td><td><code>Ok(Reply::json(&amp;x))</code></td><td>หน้า API: <code>pages/api/x.rs</code> ที่มี <code>pub fn get</code></td></tr>\n  <tr><td><code>$_FILES</code>, <code>move_uploaded_file</code></td><td><code>req.uploads()</code>, <code>save_to</code></td><td></td></tr>\n  <tr><td><code>password_hash</code>, <code>password_verify</code></td><td><code>phs::secure::hash_password</code>, <code>verify_password</code></td><td></td></tr>\n  <tr><td><code>new PDO(...)</code></td><td><code>Db</code> และ <code>open_db</code> ใน <code>src/site.rs</code></td><td>ดู <a href=\"/database\">ต่อฐานข้อมูล</a></td></tr>\n  <tr><td><code>number_format($x, 2) . ' บาท'</code></td><td><code>baht(x)</code></td><td>มี <code>thai_digits</code>, <code>thai_date</code> ด้วย</td></tr>\n  <tr><td><code>php.ini</code></td><td><code>/etc/phs/sites/ชื่อ.toml</code></td><td>ตั้งค่าต่อเว็บ</td></tr>\n  <tr><td>คัดลอกไฟล์ <code>.php</code> ขึ้นเซิร์ฟเวอร์</td><td>คัดลอก <code>.phsa</code> ไฟล์เดียว</td><td>ลงนามได้ สลับรุ่นไม่ตัดคนใช้</td></tr>\n</table>\n\n<h2>สิ่งที่ต่าง และต้องปรับความคิด</h2>\n<ul>\n  <li><b>ต้อง build ก่อน</b> แต่ <code>phs dev</code> build ให้เองทุกครั้งที่บันทึก ผลที่ได้คือความผิดส่วนใหญ่เจอตั้งแต่ตอนนี้ ไม่ใช่ตอนลูกค้าเปิดหน้า</li>\n  <li><b>ชนิดของข้อมูลชัด</b> ตัวแปรที่อาจไม่มีค่าเป็น <code>Option</code> และต้องบอกว่าถ้าไม่มีจะทำอะไร ไม่มี <code>null</code> หลุดไปถึงหน้าเว็บ</li>\n  <li><b>หน้าแสดงอย่างเดียว</b> PHP ให้เขียนทุกอย่างในหน้า ภาษาไผ่แยกงานคิดไปไว้ใน <code>.rs</code> หน้าจึงอ่านง่าย และทดสอบงานคิดได้โดยไม่ต้องเปิดเบราว์เซอร์</li>\n  <li><b>ไม่มีตัวแปรที่ค้างข้ามคำขอโดยไม่ตั้งใจ</b> ทุกคำขอเริ่มใหม่หมด เหมือน PHP แต่ไม่ต้องเปิดฐานข้อมูลใหม่ทุกครั้ง</li>\n</ul>\n\n<div class=\"try\">เอาหน้า PHP หน้าหนึ่งของคุณที่ไม่ยาว เขียนใหม่เป็น <code>.phs</code> กับ <code>.rs</code> ตามตาราง แล้ววัดทั้งสองแบบด้วย <code>phs bench URL</code></div>\n")?;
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
