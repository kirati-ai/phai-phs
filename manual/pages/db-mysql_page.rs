// Written by phs from pages/db-mysql.phs and layouts/main.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::prelude::*;

pub fn render(req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
     let title = "MySQL และ MariaDB"; 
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
    out.text("\n<h1>MySQL และ MariaDB</h1>\n<p class=\"lead\">ฐานข้อมูลที่โฮสต์ส่วนใหญ่มีให้ ใช้ได้ทั้ง MySQL, MariaDB, Percona Server และ TiDB ด้วยที่อยู่แบบเดียวกัน</p>\n\n<h2>ที่อยู่</h2>\n<pre><code>PHS_DB=mysql://shop:รหัสผ่าน@127.0.0.1:3306/shop</code></pre>\n<ul>\n  <li>พอร์ตไม่ได้เขียน = 3306 (TiDB ใช้ 4000) เขียน <code>mariadb://</code> แทน <code>mysql://</code> ก็ได้</li>\n  <li>เซิร์ฟเวอร์อยู่เครื่องอื่น: ต่อท้าย <code>?ssl=1</code> ให้คุยกันผ่าน TLS</li>\n  <li>รหัสผ่านที่มี <code>@</code> <code>:</code> <code>/</code> เขียนแบบ % (<code>@</code> คือ <code>%40</code>)</li>\n</ul>\n\n<h2>เตรียมฐานข้อมูลให้เว็บ</h2>\n<p>รันครั้งเดียวด้วยผู้ดูแลของ MySQL (<code>mysql -u root -p</code>): ฐานของเว็บ และผู้ใช้ที่มีสิทธิ์แค่ในฐานนั้น</p>\n<pre><code>CREATE DATABASE shop CHARACTER SET utf8mb4 COLLATE utf8mb4_0900_ai_ci;\nCREATE USER 'shop'@'127.0.0.1' IDENTIFIED BY 'รหัสผ่านยาวๆ';\nCREATE USER 'shop'@'localhost' IDENTIFIED BY 'รหัสผ่านยาวๆ';\nGRANT ALL ON shop.* TO 'shop'@'127.0.0.1';\nGRANT ALL ON shop.* TO 'shop'@'localhost';</code></pre>\n<ul>\n  <li><b><code>utf8mb4</code></b> เก็บภาษาไทยและ emoji ได้ครบ (<code>utf8</code> แบบเก่าของ MySQL เก็บได้แค่ 3 ไบต์ต่อตัวอักษร)</li>\n  <li><b>ผู้ใช้สองแถว</b> MySQL แยก <code>127.0.0.1</code> (ต่อผ่าน TCP) กับ <code>localhost</code> ออกจากกัน</li>\n  <li>เมื่อสร้างตารางแล้ว ลดสิทธิ์เหลือแค่ที่เว็บใช้ได้: <code>REVOKE ALL ON shop.* FROM ...; GRANT SELECT, INSERT, UPDATE, DELETE ON shop.* TO ...;</code></li>\n</ul>\n\n<h2>ต่างจากฐานอื่นตรงไหน</h2>\n<table>\n  <tr><th>เรื่อง</th><th>MySQL</th></tr>\n  <tr><td>id ที่เพิ่มเอง</td><td><code>id BIGINT AUTO_INCREMENT PRIMARY KEY</code></td></tr>\n  <tr><td>เลขของแถวที่เพิ่งเพิ่ม</td><td><code>db.0.last_insert_id()?</code> หลัง <code>INSERT</code> บนการเชื่อมต่อเดียวกัน</td></tr>\n  <tr><td>ข้อความยาว</td><td><code>VARCHAR(200)</code>, ยาวมาก <code>TEXT</code></td></tr>\n  <tr><td>ที่ของค่า</td><td><code>?</code> เหมือนที่เขียน</td></tr>\n</table>\n\n<h2>การเชื่อมต่อที่หลุด</h2>\n<p>MySQL ปิดการเชื่อมต่อที่ว่างนานกว่า <code>wait_timeout</code> (8 ชั่วโมง) และทุกการเชื่อมต่อเมื่อรีสตาร์ต phs-db ต่อใหม่ให้เอง\nในการทดสอบ ผู้ดูแลสั่ง <code>KILL</code> การเชื่อมต่อของเว็บ: คำสั่งถัดไปของเว็บได้ error หนึ่งครั้ง คำสั่งหลังจากนั้นต่อใหม่และได้ข้อมูลครบ</p>\n\n<h2>ทดสอบแล้ว</h2>\n<p>MySQL 8.0.27 บนเครื่องเดียวกับเว็บ ร้านตัวอย่าง <code>shop-any</code> ผ่านทุกข้อ: ตารางและสินค้าภาษาไทย, เลขใบสั่ง, สั่งพร้อมกันสามชิ้น, ล้มกลางทางแล้วย้อนทั้งหมด,\nค่าที่พยายามเป็น SQL, 4 thread สั่งพร้อมกัน 100 ใบ, และการเชื่อมต่อที่ถูกตัด อ่านหน้าแรกบนการเชื่อมต่อที่ถือไว้ 1.8 ms\nMariaDB, Percona และ TiDB พูดโปรโตคอลเดียวกัน แต่ยังไม่ได้รันกับเว็บ</p>\n")?;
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
