// Written by phs from pages/manual/install.phs and layouts/manual.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::page_12_install::*;
use crate::phs_site::prelude::*;

pub fn render(page: &Page, req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
    let Page { .. } = page;
     let title = "ติดตั้ง"; 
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
    out.text("<h1>ติดตั้ง</h1>\n<p class=\"lead\">เครื่องที่เขียนเว็บต้องมี Rust ส่วนเซิร์ฟเวอร์ไม่ต้องมีอะไรนอกจาก <code>phs</code> กับไฟล์ของเว็บ</p>\n\n<table>\n  <tr><th>เครื่อง</th><th>ต้องมี</th><th>เพราะอะไร</th></tr>\n  <tr><td><b>เครื่องที่เขียน</b> (Windows, Linux, macOS)</td><td>Rust และ <code>phs</code></td><td><code>phs dev</code> และ <code>phs build</code> แปลงหน้าเป็น Rust แล้วเรียก compiler ของ Rust</td></tr>\n  <tr><td><b>เซิร์ฟเวอร์</b> (Linux)</td><td><code>phs</code> ไฟล์เดียว</td><td>ขึ้นไปแค่เว็บที่ build แล้ว (<code>.phsa</code>) ไม่มี Rust ไม่มีตัวแปลภาษา</td></tr>\n</table>\n<p>ติดตั้งครั้งเดียวบนเครื่องที่เขียน แล้วเซิร์ฟเวอร์สะอาด ไม่มีอะไรต้องอัปเดตบนเซิร์ฟเวอร์นอกจากตัวเว็บเอง</p>\n\n<h2>1. ติดตั้ง Rust บนเครื่องที่เขียน</h2>\n<p>ดาวน์โหลดตัวติดตั้งจาก <a href=\"https://rustup.rs\">rustup.rs</a> (เว็บทางการของ Rust) แล้วทำตามที่มันบอก</p>\n<table>\n  <tr><th>OS</th><th>ที่ต้องรู้</th></tr>\n  <tr><td>Windows</td><td>รัน <code>rustup-init.exe</code> ถ้ามันบอกว่ายังไม่มี Visual Studio Build Tools (C++) ให้ยอมติดตั้งตามที่เสนอ</td></tr>\n  <tr><td>Linux</td><td>ต้องมีตัว link ของ C ก่อน เช่น Debian/Ubuntu <code>sudo apt install build-essential</code>, Alpine <code>apk add build-base</code></td></tr>\n  <tr><td>macOS</td><td><code>xcode-select --install</code> ก่อน แล้วจึงติดตั้ง Rust</td></tr>\n</table>\n<p>เสร็จแล้วเปิดหน้าต่างคำสั่งใหม่ พิมพ์ <code>cargo --version</code> ต้องเห็นเลขรุ่น</p>\n\n<h2>2. ติดตั้ง <code>phs</code></h2>\n<div class=\"warn\">รุ่นทดลองนี้ยังไม่มีตัวติดตั้งสำเร็จรูป ต้อง build <code>phs</code> จากต้นฉบับ ตัวติดตั้งไฟล์เดียวสำหรับเครื่องที่เขียนอยู่ในแผนถัดไป</div>\n<p>วางต้นฉบับสามชุดนี้ไว้ข้างกันในโฟลเดอร์เดียว (เพราะ <code>phs</code> ใช้ชิ้นส่วนของ phai-os และร้านที่ใช้ฐานข้อมูลใช้ phai-sql):</p>\n<pre><code>งานของฉัน/\n├── phai-phs/     ← ภาษาไผ่\n├── phai-os/      ← ชิ้นส่วนที่ phs ใช้ (HTTP, การเข้ารหัส, กำแพง)\n└── phai-sql/     ← ฐานข้อมูลไผ่ (เมื่อเว็บใช้ฐานข้อมูล)</code></pre>\n<p>แล้ว build:</p>\n<pre><code>cd phai-phs\ncargo build --release -p phs-cli</code></pre>\n<p>ได้ <code>target/release/phs</code> (บน Windows คือ <code>phs.exe</code>) ใส่โฟลเดอร์นี้ไว้ใน PATH หรือคัดลอกไฟล์ไปไว้ในที่ที่อยู่ใน PATH แล้วลอง <code>phs --version</code></p>\n<div class=\"note\">เว็บที่ <code>phs new</code> สร้าง ชี้กลับมาที่ต้นฉบับ <code>phai-phs</code> ที่ใช้ build <code>phs</code> อย่าย้ายโฟลเดอร์ต้นฉบับหลัง build ถ้าย้าย ให้ build <code>phs</code> ใหม่</div>\n\n<h2>3. ทำให้เครื่องที่เขียน build ให้ Linux ได้</h2>\n<p>เซิร์ฟเวอร์ส่วนใหญ่เป็น Linux ถ้าคุณเขียนบน Windows หรือ macOS ให้เพิ่มเป้าหมายนี้ครั้งเดียว:</p>\n<pre><code>rustup target add x86_64-unknown-linux-musl</code></pre>\n<p>แบบ musl ได้โปรแกรมที่ไม่พึ่งไลบรารีของเครื่อง จึงรันได้บน Linux ทุกค่าย (Debian, Ubuntu, RHEL, Alpine, Phai Server)</p>\n\n<h2>4. ติดตั้งบนเซิร์ฟเวอร์ Linux</h2>\n<p>build <code>phs</code> ให้ Linux บนเครื่องที่เขียน แล้วคัดลอกไปพร้อมโฟลเดอร์ <code>packaging/</code>:</p>\n<pre><code>cargo build --release -p phs-cli --target x86_64-unknown-linux-musl\n# คัดลอก target/x86_64-unknown-linux-musl/release/phs ไปไว้ใน packaging/ บนเซิร์ฟเวอร์</code></pre>\n<p>บนเซิร์ฟเวอร์ (ด้วย root):</p>\n<pre><code>sh install.sh</code></pre>\n<p><code>install.sh</code> ใส่ <code>phs</code> ใน <code>/usr/bin</code> สร้างผู้ใช้ <code>phs</code> สร้างโฟลเดอร์ <code>/etc/phs</code>, <code>/var/lib/phs</code>, <code>/var/log/phs</code>\nและตั้งบริการให้ (systemd หรือ OpenRC แล้วแต่เครื่องมี) รันซ้ำเมื่อไรก็ได้: มันอัปเดต <code>phs</code> และเก็บค่าที่ตั้งไว้</p>\n\n<h2>5. เอาเว็บขึ้น</h2>\n<p>บนเครื่องที่เขียน สร้างกุญแจลงนามครั้งเดียว แล้วห่อเว็บ:</p>\n<pre><code>phs key new ร้าน                 # ได้ ร้าน.key (เก็บไว้เอง ห้ามหลุด) และ ร้าน.pub\nphs pack --target x86_64-unknown-linux-musl --sign ร้าน.key</code></pre>\n<p>ได้ไฟล์ <code>target/ชื่อเว็บ.phsa</code> ไฟล์เดียว (ชื่อตาม <code>name</code> ใน <code>Cargo.toml</code> ตัวอย่างนี้คือ <code>shop.phsa</code>) ข้างในมีโปรแกรมของเว็บและ <code>public/</code></p>\n<p>บนเซิร์ฟเวอร์:</p>\n<pre><code>")?;
    out.value(&( SERVER ))?;
    out.text("</code></pre>\n<p><code>phs serve</code> เห็นไฟล์แล้วตรวจลายเซ็นและเริ่มเว็บให้เอง เมื่อมีรุ่นใหม่ คัดลอก <code>.phsa</code> ทับได้เลย\nรุ่นใหม่ถูกลองก่อน ใช้ได้จึงสลับ คนที่เปิดเว็บอยู่ไม่หลุด</p>\n<div class=\"note\">ใน <code>/etc/phs/keys/</code> มีกุญแจเมื่อไร เซิร์ฟเวอร์รับเฉพาะ <code>.phsa</code> ที่กุญแจเหล่านั้นลงนาม ไฟล์ที่ถูกแก้แม้ไบต์เดียวไม่ขึ้น</div>\n<p>หน้า nginx หรือ Apache: ใช้ตัวอย่าง <code>packaging/nginx-phs.conf</code> และ <code>packaging/apache-phs.conf</code> (ภาษาไผ่ตอบแบบ FastCGI เหมือน php-fpm)\nหรือให้ภาษาไผ่ตอบเองโดยตั้ง <code>listen = \"0.0.0.0:80\"</code> และ <code>fastcgi = false</code></p>\n\n<div class=\"try\">ยังไม่มีเซิร์ฟเวอร์ก็ลองได้: บนเครื่องที่เขียน <code>phs build --release</code> แล้วรัน <code>target/release/ชื่อเว็บ --listen 127.0.0.1:9000</code> นี่คือโปรแกรมตัวเดียวกับที่ขึ้นเซิร์ฟเวอร์</div>\n")?;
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
