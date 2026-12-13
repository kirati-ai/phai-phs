// Written by phs from pages/install.phs and layouts/main.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::page_10_install::*;
use crate::phs_site::prelude::*;

pub fn render(page: &Page, req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
    let Page { .. } = page;
     let title = "ติดตั้ง"; 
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
    out.text("<h1>ติดตั้ง</h1>\r\n<p class=\"lead\">เครื่องที่เขียนเว็บต้องมี Rust ส่วนเซิร์ฟเวอร์ไม่ต้องมีอะไรนอกจาก <code>phs</code> กับไฟล์ของเว็บ</p>\r\n\r\n<table>\r\n  <tr><th>เครื่อง</th><th>ต้องมี</th><th>เพราะอะไร</th></tr>\r\n  <tr><td><b>เครื่องที่เขียน</b> (Windows, Linux, macOS)</td><td>Rust และ <code>phs</code></td><td><code>phs dev</code> และ <code>phs build</code> แปลงหน้าเป็น Rust แล้วเรียก compiler ของ Rust</td></tr>\r\n  <tr><td><b>เซิร์ฟเวอร์</b> (Linux)</td><td><code>phs</code> ไฟล์เดียว</td><td>ขึ้นไปแค่เว็บที่ build แล้ว (<code>.phsa</code>) ไม่มี Rust ไม่มีตัวแปลภาษา</td></tr>\r\n</table>\r\n<p>ติดตั้งครั้งเดียวบนเครื่องที่เขียน แล้วเซิร์ฟเวอร์สะอาด ไม่มีอะไรต้องอัปเดตบนเซิร์ฟเวอร์นอกจากตัวเว็บเอง</p>\r\n\r\n<h2>1. ติดตั้ง Rust บนเครื่องที่เขียน</h2>\r\n<p>ดาวน์โหลดตัวติดตั้งจาก <a href=\"https://rustup.rs\">rustup.rs</a> (เว็บทางการของ Rust) แล้วทำตามที่มันบอก</p>\r\n<table>\r\n  <tr><th>OS</th><th>ที่ต้องรู้</th></tr>\r\n  <tr><td>Windows</td><td>รัน <code>rustup-init.exe</code> ถ้ามันบอกว่ายังไม่มี Visual Studio Build Tools (C++) ให้ยอมติดตั้งตามที่เสนอ</td></tr>\r\n  <tr><td>Linux</td><td>ต้องมีตัว link ของ C ก่อน เช่น Debian/Ubuntu <code>sudo apt install build-essential</code>, Alpine <code>apk add build-base</code></td></tr>\r\n  <tr><td>macOS</td><td><code>xcode-select --install</code> ก่อน แล้วจึงติดตั้ง Rust</td></tr>\r\n</table>\r\n<p>เสร็จแล้วเปิดหน้าต่างคำสั่งใหม่ พิมพ์ <code>cargo --version</code> ต้องเห็นเลขรุ่น</p>\r\n\r\n<h2>2. ติดตั้ง <code>phs</code></h2>\r\n<div class=\"warn\">รุ่นทดลองนี้ยังไม่มีตัวติดตั้งสำเร็จรูป ต้อง build <code>phs</code> จากต้นฉบับ ตัวติดตั้งไฟล์เดียวสำหรับเครื่องที่เขียนอยู่ในแผนถัดไป</div>\r\n<p>วางต้นฉบับสามชุดนี้ไว้ข้างกันในโฟลเดอร์เดียว (เพราะ <code>phs</code> ใช้ชิ้นส่วนของ phai-os และร้านที่ใช้ฐานข้อมูลใช้ phai-sql):</p>\r\n<pre><code>งานของฉัน/\r\n├── phai-phs/     ← ภาษาไผ่\r\n├── phai-os/      ← ชิ้นส่วนที่ phs ใช้ (HTTP, การเข้ารหัส, กำแพง)\r\n└── phai-sql/     ← ฐานข้อมูลไผ่ (เมื่อเว็บใช้ฐานข้อมูล)</code></pre>\r\n<p>แล้ว build:</p>\r\n<pre><code>cd phai-phs\r\ncargo build --release -p phs-cli</code></pre>\r\n<p>ได้ <code>target/release/phs</code> (บน Windows คือ <code>phs.exe</code>) ใส่โฟลเดอร์นี้ไว้ใน PATH หรือคัดลอกไฟล์ไปไว้ในที่ที่อยู่ใน PATH แล้วลอง <code>phs --version</code></p>\r\n<div class=\"note\">เว็บที่ <code>phs new</code> สร้าง ชี้กลับมาที่ต้นฉบับ <code>phai-phs</code> ที่ใช้ build <code>phs</code> อย่าย้ายโฟลเดอร์ต้นฉบับหลัง build ถ้าย้าย ให้ build <code>phs</code> ใหม่</div>\r\n\r\n<h2>3. ทำให้เครื่องที่เขียน build ให้ Linux ได้</h2>\r\n<p>เซิร์ฟเวอร์ส่วนใหญ่เป็น Linux ถ้าคุณเขียนบน Windows หรือ macOS ให้เพิ่มเป้าหมายนี้ครั้งเดียว:</p>\r\n<pre><code>rustup target add x86_64-unknown-linux-musl</code></pre>\r\n<p>แบบ musl ได้โปรแกรมที่ไม่พึ่งไลบรารีของเครื่อง จึงรันได้บน Linux ทุกค่าย (Debian, Ubuntu, RHEL, Alpine, Phai Server)</p>\r\n\r\n<h2>4. ติดตั้งบนเซิร์ฟเวอร์ Linux</h2>\r\n<p>build <code>phs</code> ให้ Linux บนเครื่องที่เขียน แล้วคัดลอกไปพร้อมโฟลเดอร์ <code>packaging/</code>:</p>\r\n<pre><code>cargo build --release -p phs-cli --target x86_64-unknown-linux-musl\r\n# คัดลอก target/x86_64-unknown-linux-musl/release/phs ไปไว้ใน packaging/ บนเซิร์ฟเวอร์</code></pre>\r\n<p>บนเซิร์ฟเวอร์ (ด้วย root):</p>\r\n<pre><code>sh install.sh</code></pre>\r\n<p><code>install.sh</code> ใส่ <code>phs</code> ใน <code>/usr/bin</code> สร้างผู้ใช้ <code>phs</code> สร้างโฟลเดอร์ <code>/etc/phs</code>, <code>/var/lib/phs</code>, <code>/var/log/phs</code>\r\nและตั้งบริการให้ (systemd หรือ OpenRC แล้วแต่เครื่องมี) รันซ้ำเมื่อไรก็ได้: มันอัปเดต <code>phs</code> และเก็บค่าที่ตั้งไว้</p>\r\n\r\n<h2>5. เอาเว็บขึ้น</h2>\r\n<p>บนเครื่องที่เขียน สร้างกุญแจลงนามครั้งเดียว แล้วห่อเว็บ:</p>\r\n<pre><code>phs key new ร้าน                 # ได้ ร้าน.key (เก็บไว้เอง ห้ามหลุด) และ ร้าน.pub\r\nphs pack --target x86_64-unknown-linux-musl --sign ร้าน.key</code></pre>\r\n<p>ได้ไฟล์ <code>target/ชื่อเว็บ.phsa</code> ไฟล์เดียว (ชื่อตาม <code>name</code> ใน <code>Cargo.toml</code> ตัวอย่างนี้คือ <code>shop.phsa</code>) ข้างในมีโปรแกรมของเว็บและ <code>public/</code></p>\r\n<p>บนเซิร์ฟเวอร์:</p>\r\n<pre><code>")?;
    out.value(&( SERVER ))?;
    out.text("</code></pre>\r\n<p><code>phs serve</code> เห็นไฟล์แล้วตรวจลายเซ็นและเริ่มเว็บให้เอง เมื่อมีรุ่นใหม่ คัดลอก <code>.phsa</code> ทับได้เลย\r\nรุ่นใหม่ถูกลองก่อน ใช้ได้จึงสลับ คนที่เปิดเว็บอยู่ไม่หลุด</p>\r\n<div class=\"note\">ใน <code>/etc/phs/keys/</code> มีกุญแจเมื่อไร เซิร์ฟเวอร์รับเฉพาะ <code>.phsa</code> ที่กุญแจเหล่านั้นลงนาม ไฟล์ที่ถูกแก้แม้ไบต์เดียวไม่ขึ้น</div>\r\n<p>หน้า nginx หรือ Apache: ใช้ตัวอย่าง <code>packaging/nginx-phs.conf</code> และ <code>packaging/apache-phs.conf</code> (ภาษาไผ่ตอบแบบ FastCGI เหมือน php-fpm)\r\nหรือให้ภาษาไผ่ตอบเองโดยตั้ง <code>listen = \"0.0.0.0:80\"</code> และ <code>fastcgi = false</code></p>\r\n\r\n<div class=\"try\">ยังไม่มีเซิร์ฟเวอร์ก็ลองได้: บนเครื่องที่เขียน <code>phs build --release</code> แล้วรัน <code>target/release/ชื่อเว็บ --listen 127.0.0.1:9000</code> นี่คือโปรแกรมตัวเดียวกับที่ขึ้นเซิร์ฟเวอร์</div>\r\n")?;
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
