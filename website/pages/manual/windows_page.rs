// Written by phs from pages/manual/windows.phs and layouts/manual.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::prelude::*;

pub fn render(req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
     let title = "รันบน Windows กับ XAMPP, DesktopServer"; 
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
    out.text("<h1>รันบน Windows กับ XAMPP, DesktopServer</h1>\n<p class=\"lead\">มี Apache อยู่ในเครื่องแล้ว (XAMPP, DesktopServer, Laragon, WampServer) ก็ใช้ภาษาไผ่ร่วมกันได้ เว็บ PHP เดิมอยู่ครบ\nเว็บภาษาไผ่ได้ชื่อของตัวเอง และ Apache เปิดปิดเว็บภาษาไผ่ไปพร้อมกับตัวเอง</p>\n\n<h2>ทำงานอย่างไร</h2>\n<p>PHP เป็นโมดูลที่อยู่ในตัว Apache ส่วนเว็บภาษาไผ่เป็นโปรแกรมของตัวเอง (build เป็น Rust แล้ว) Apache จึงรับคนที่เข้ามาที่พอร์ต 80 ตามเดิม\nแล้วส่งต่อให้เว็บภาษาไผ่ที่ฟังอยู่ในเครื่อง (เช่น <code>127.0.0.1:8090</code>) คนที่เปิดเว็บไม่เห็นพอร์ตนี้</p>\n<table>\n  <tr><th>ตัว</th><th>ไฟล์ตั้งค่าของ Apache</th><th>ลองแล้ว</th></tr>\n  <tr><td>DesktopServer</td><td><code>D:\\DesktopServer\\apache24\\conf\\httpd.conf</code></td><td>ลองแล้ว (Apache 2.4, 2026-12-13)</td></tr>\n  <tr><td>XAMPP</td><td><code>C:\\xampp\\apache\\conf\\httpd.conf</code></td><td>Apache 2.4 ตัวเดียวกัน ยังไม่ได้ลองบนเครื่องจริง</td></tr>\n  <tr><td>Laragon</td><td><code>C:\\laragon\\bin\\apache\\httpd-…\\conf\\httpd.conf</code></td><td>ยังไม่ได้ลอง</td></tr>\n  <tr><td>WampServer</td><td><code>C:\\wamp64\\bin\\apache\\apache2.4.…\\conf\\httpd.conf</code></td><td>ยังไม่ได้ลอง</td></tr>\n</table>\n\n<h2>1. build เว็บแบบไม่มีหน้าต่าง</h2>\n<p>Windows เปิดหน้าต่างดำให้ทุกโปรแกรมแบบ console ที่ Apache เปิด และถ้าใครปิดหน้าต่างนั้น เว็บก็หยุด จึง build แบบไม่มีหน้าต่าง:</p>\n<pre><code>cd ร้าน\nphs build --release --no-window</code></pre>\n<p>ได้โปรแกรมใน <code>target\\no-window\\release\\</code> คัดลอกโปรแกรมนั้นกับโฟลเดอร์ <code>public\\</code> ไปไว้ที่เดียวกัน เช่น <code>C:\\phs\\ร้าน\\</code></p>\n\n<h2>2. เปิดโมดูลของ Apache</h2>\n<p>ใน <code>httpd.conf</code> เอา <code>#</code> หน้าสามบรรทัดนี้ออก:</p>\n<pre><code>LoadModule headers_module modules/mod_headers.so\nLoadModule proxy_module modules/mod_proxy.so\nLoadModule proxy_http_module modules/mod_proxy_http.so</code></pre>\n\n<h2>3. เพิ่มไฟล์ตั้งค่าของเว็บ</h2>\n<p>สร้าง <code>conf\\extra\\phs-ร้าน.conf</code> แล้วเพิ่ม <code>Include conf/extra/phs-ร้าน.conf</code> ไว้บรรทัดสุดท้ายของ <code>httpd.conf</code></p>\n<pre><code># Apache เปิดเว็บตอนเริ่ม และเว็บหยุดเองเมื่อ Apache หยุด\nCustomLog \"|C:/phs/ร้าน/ร้าน.exe --listen 127.0.0.1:8090 --root C:/phs/ร้าน --until-stdin-closes\" \"%h\"\n\n# localhost ไว้ก่อน: ชื่อที่ไม่มีใครรู้จักไปที่ตัวแรก เว็บเดิมจึงเหมือนเดิม\n&lt;VirtualHost *:80&gt;\n    ServerName localhost\n    ServerAlias 127.0.0.1\n&lt;/VirtualHost&gt;\n\n&lt;VirtualHost *:80&gt;\n    ServerName ร้าน.localhost\n    ProxyPreserveHost On\n    ProxyPass / http://127.0.0.1:8090/\n    ProxyPassReverse / http://127.0.0.1:8090/\n    RequestHeader set X-Forwarded-Proto \"http\"\n&lt;/VirtualHost&gt;</code></pre>\n<p>ชื่อที่ลงท้ายด้วย <code>.localhost</code> เบราว์เซอร์ส่งมาที่เครื่องตัวเองเสมอ ไม่ต้องแก้ไฟล์ hosts ใช้ชื่อเป็นภาษาอังกฤษจะง่ายที่สุด เช่น <code>shop.localhost</code></p>\n\n<h2>4. ตรวจแล้วเริ่ม Apache ใหม่</h2>\n<pre><code>C:\\xampp\\apache\\bin\\httpd.exe -t</code></pre>\n<p>ต้องได้ <code>Syntax OK</code> แล้วกด Stop และ Start Apache ในหน้าควบคุม (XAMPP Control Panel, DesktopServerManager) เปิด <code>http://shop.localhost/</code></p>\n\n<div class=\"note\"><b>ทำไมมีเว็บสองตัวในรายการโปรแกรม:</b> Apache บน Windows มีสองตัว (ตัวหลักและตัวลูก) แต่ละตัวเปิดเว็บหนึ่งครั้ง\nตัวที่สองเห็นว่าพอร์ตมีคนใช้แล้วก็รอเงียบ ๆ ถ้าตัวแรกหยุด ตัวที่สองรับต่อทันที และทั้งสองหยุดเมื่อ Apache หยุด</div>\n\n<h2>เมื่อมีรุ่นใหม่</h2>\n<p>build ใหม่ด้วย <code>phs build --release --no-window</code> แล้วเปลี่ยนชื่อโปรแกรมเก่าก่อน (Windows ยอมให้เปลี่ยนชื่อโปรแกรมที่รันอยู่ แต่ไม่ยอมให้เขียนทับ)\nคัดลอกตัวใหม่ไปแทน แล้วเริ่ม Apache ใหม่</p>\n\n<h2>ไม่มี Apache</h2>\n<p>เว็บภาษาไผ่ตอบเองได้ เปิดหน้าต่างคำสั่งแล้วรัน <code>ร้าน.exe --listen 127.0.0.1:8080</code> ใช้ build ปกติ (ไม่ใส่ <code>--no-window</code>)\nIIS และ nginx บน Windows ยังไม่ได้ลอง</p>\n<p>เซิร์ฟเวอร์ที่เปิดเว็บให้คนทั่วไปเข้า ใช้ Linux ตาม<a href=\"/manual/install\">หน้าติดตั้ง</a></p>\n")?;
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
