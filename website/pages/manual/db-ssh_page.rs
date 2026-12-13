// Written by phs from pages/manual/db-ssh.phs and layouts/manual.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::prelude::*;

pub fn render(req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
     let title = "ต่อฐานข้อมูลผ่าน SSH"; 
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
    { let part: &crate::phs_site::part_1_dbpick::Part = &( req.path() ); crate::phs_site::part_1_dbpick_part::render(part, req, out)?; }
    out.text("\n<h1>ต่อฐานข้อมูลผ่าน SSH</h1>\n<p class=\"lead\">ฐานข้อมูลที่เปิดให้ต่อได้แค่จากเครื่องของมันเอง เว็บต่อได้ผ่าน SSH โดยไม่ต้องเปิดพอร์ตของฐานออกสู่เครือข่าย ใช้ได้กับทุกฐานในหมวดนี้ที่เป็นเซิร์ฟเวอร์</p>\n\n<h2>เมื่อไรใช้</h2>\n<ul>\n  <li>ฐานข้อมูลอยู่อีกเครื่อง ฟังแค่ <code>127.0.0.1</code> ของเครื่องนั้น และเปิดให้เข้าได้แค่ SSH</li>\n  <li>เครือข่ายระหว่างสองเครื่องไม่น่าไว้ใจ และฐานนั้นไม่มี TLS</li>\n</ul>\n<div class=\"warn\">SSH ไม่ได้มาเพื่อความเร็ว: ทุกคำสั่งต้องไปกลับผ่านเครือข่ายหนึ่งรอบ ในการทดสอบราว 10 ms (ดูข้างล่าง) ถ้าเว็บกับฐานอยู่เครื่องเดียวกัน หรือฐานมี TLS (<code>?ssl=1</code>) ต่อตรงดีกว่า</div>\n\n<h2>ที่อยู่</h2>\n<pre><code>PHS_DB=mysql://shop:รหัสฐาน@127.0.0.1:3306/shop?ssh=web@db.example:22&amp;ssh_key_file=/etc/phs/keys/shop-ssh&amp;ssh_host_key=SHA256:...</code></pre>\n<table>\n  <tr><th>ส่วน</th><th>ความหมาย</th></tr>\n  <tr><td><code>127.0.0.1:3306</code> หลัง <code>@</code></td><td>ที่ที่<b>เครื่องปลายทาง</b>หาฐานเจอ (ไม่ใช่เครื่องของเว็บ)</td></tr>\n  <tr><td><code>ssh=ผู้ใช้@เครื่อง:พอร์ต</code></td><td>เซิร์ฟเวอร์ SSH ที่จะผ่าน</td></tr>\n  <tr><td><code>ssh_key_file=</code></td><td>กุญแจ OpenSSH แบบ ed25519 ที่ไม่มี passphrase ให้อ่านได้เฉพาะผู้ใช้ของเว็บ (หรือ <code>ssh_password=</code> แทนกุญแจ)</td></tr>\n  <tr><td><code>ssh_host_key=SHA256:...</code></td><td>ลายนิ้วมือกุญแจของเซิร์ฟเวอร์ <b>ควรใส่เสมอ</b> ถ้าไม่ใส่ จะยอมรับกุญแจใดก็ได้</td></tr>\n</table>\n<p>ลายนิ้วมือของเซิร์ฟเวอร์ ดูบนเครื่องนั้นเอง: <code>ssh-keygen -lf /etc/ssh/ssh_host_ed25519_key.pub</code> ใช้ได้ทั้ง <code>mysql://</code>, <code>postgres://</code>, <code>sqlserver://</code> และ <code>firebird://</code></p>\n\n<h2>เตรียมเครื่องปลายทาง</h2>\n<pre><code># ผู้ใช้ของเว็บ ไม่มี shell ใช้แค่ส่งต่อไปที่ฐาน\nadduser -D -s /sbin/nologin web\nmkdir -p /home/web/.ssh &amp;&amp; cat shop-ssh.pub &gt;&gt; /home/web/.ssh/authorized_keys\n\n# /etc/ssh/sshd_config: ให้ผู้ใช้นี้ส่งต่อได้ ไปได้แค่พอร์ตของฐาน\nMatch User web\n    AllowTcpForwarding local\n    PermitOpen 127.0.0.1:3306\n    X11Forwarding no\n    PermitTTY no</code></pre>\n<ul>\n  <li>sshd หลายเครื่อง (รวมทั้งที่ตั้งมาแน่น) ตั้ง <code>AllowTcpForwarding no</code> ไว้ ต้องเปิดเป็น <code>local</code> ให้ผู้ใช้ของเว็บคนเดียว</li>\n  <li><code>PermitOpen</code> จำกัดให้ไปได้แค่ฐานนั้น ถ้ากุญแจหลุด ก็ใช้ไปที่อื่นไม่ได้</li>\n  <li>สร้างกุญแจบนเครื่องของเว็บ: <code>ssh-keygen -t ed25519 -N \"\" -f /etc/phs/keys/shop-ssh</code></li>\n</ul>\n\n<h2>ทดสอบแล้ว</h2>\n<p>MariaDB 11.8 ในเครื่อง Alpine (VirtualBox) ผ่าน sshd ของเครื่องนั้น จากเว็บบน Windows (13 ธ.ค. 2026):</p>\n<table>\n  <tr><th>เรื่อง</th><th>ผล</th></tr>\n  <tr><td>เปิดการเชื่อมต่อ (SSH + login ฐาน)</td><td>0.28-0.43 วินาที ครั้งเดียวต่อ thread</td></tr>\n  <tr><td>ภาษาไทย, ข้อมูล 300 KB</td><td>กลับมาครบ</td></tr>\n  <tr><td>transaction ที่ย้อน</td><td>ย้อนครบ</td></tr>\n  <tr><td>กุญแจของเซิร์ฟเวอร์ไม่ตรงกับ <code>ssh_host_key</code></td><td>ปฏิเสธ พร้อมบอกว่าอาจมีคนดักกลางทาง</td></tr>\n  <tr><td>ความเร็วต่อคำสั่ง</td><td>9-11 ms ต่อคำสั่ง เร็วเท่าหรือเร็วกว่าอุโมงค์ <code>ssh -L</code> ของ OpenSSH เอง (12-15 ms) บนทางเดียวกัน ที่เหลือคือเครือข่ายของ VM ที่ใช้ทดสอบ</td></tr>\n</table>\n<p>เดิมช้ากว่านี้ (32-43 ms) เพราะคำขอหนึ่งถูกส่งเป็นหลายท่อน แต่ละท่อนรอการตอบรับของ TCP บนเซิร์ฟเวอร์ Linux แก้แล้ว (2026-12-13) ให้คำขอหนึ่งส่งครั้งเดียว ทุกคำสั่งยังต้องไปกลับหนึ่งรอบ หน้าที่ถามฐานหลายครั้ง ให้รวมเป็นคำสั่งเดียว (JOIN, <code>IN (...)</code>)</p>\n<p>เทสต์อยู่ใน <code>crates/phs-db</code>: <code>through_a_real_ssh_server</code> (รันเมื่อตั้ง <code>PHS_DB_SSH_TRY</code>)</p>\n")?;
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
