// Written by phs from pages/manual/install.phs and layouts/manual.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::page_12_install::*;
use crate::phs_site::prelude::*;

pub fn render(page: &Page, req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
    let Page { .. } = page;
     let title = req.tr("ติดตั้ง", "Install"); 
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
    out.text("<h1>")?;
    phs_put!(out, (req.tr("ติดตั้ง", "Install")))?;
    out.text("</h1>\n")?;
    if req.lang() == "th" {
    out.text("<p class=\"lead\">เครื่องที่เขียนเว็บต้องมี Rust ส่วนเซิร์ฟเวอร์ไม่ต้องมีอะไรนอกจาก <code>phs</code> กับไฟล์ของเว็บ</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p class=\"lead\">The machine you write the site on needs Rust. The server needs nothing but <code>phs</code> and the site's files.</p>\n")?;
    }
    out.text("\n<table>\n  <tr><th>")?;
    phs_put!(out, (req.tr("เครื่อง", "Machine")))?;
    out.text("</th><th>")?;
    phs_put!(out, (req.tr("ต้องมี", "Needs")))?;
    out.text("</th><th>")?;
    phs_put!(out, (req.tr("เพราะอะไร", "Why")))?;
    out.text("</th></tr>\n")?;
    if req.lang() == "th" {
    out.text("  <tr><td><b>เครื่องที่เขียน</b> (Windows, Linux, macOS)</td><td>Rust และ <code>phs</code></td><td><code>phs dev</code> และ <code>phs build</code> แปลงหน้าเป็น Rust แล้วเรียก compiler ของ Rust</td></tr>\n  <tr><td><b>เซิร์ฟเวอร์</b> (Linux)</td><td><code>phs</code> ไฟล์เดียว</td><td>ขึ้นไปแค่เว็บที่ build แล้ว (<code>.phsa</code>) ไม่มี Rust ไม่มีตัวแปลภาษา</td></tr>\n")?;
    } else if req.lang() == "en" {
    out.text("  <tr><td><b>Your machine</b> (Windows, Linux, macOS)</td><td>Rust and <code>phs</code></td><td><code>phs dev</code> and <code>phs build</code> turn pages into Rust, then call Rust's compiler</td></tr>\n  <tr><td><b>The server</b> (Linux)</td><td><code>phs</code>, one file</td><td>Only the built site goes up (<code>.phsa</code>): no Rust, no interpreter</td></tr>\n")?;
    }
    out.text("</table>\n<p>")?;
    phs_put!(out, (req.tr("ติดตั้งครั้งเดียวบนเครื่องที่เขียน แล้วเซิร์ฟเวอร์สะอาด ไม่มีอะไรต้องอัปเดตบนเซิร์ฟเวอร์นอกจากตัวเว็บเอง", "Install once on your own machine and the server stays clean: nothing on it needs updating but the site itself.")))?;
    out.text("</p>\n\n<h2>")?;
    phs_put!(out, (req.tr("1. ติดตั้ง Rust บนเครื่องที่เขียน", "1. Install Rust on your machine")))?;
    out.text("</h2>\n")?;
    if req.lang() == "th" {
    out.text("<p>ดาวน์โหลดตัวติดตั้งจาก <a href=\"https://rustup.rs\">rustup.rs</a> (เว็บทางการของ Rust) แล้วทำตามที่มันบอก</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>Download the installer from <a href=\"https://rustup.rs\">rustup.rs</a> (Rust's official site) and follow what it says.</p>\n")?;
    }
    out.text("<table>\n  <tr><th>OS</th><th>")?;
    phs_put!(out, (req.tr("ที่ต้องรู้", "What to know")))?;
    out.text("</th></tr>\n")?;
    if req.lang() == "th" {
    out.text("  <tr><td>Windows</td><td>รัน <code>rustup-init.exe</code> ถ้ามันบอกว่ายังไม่มี Visual Studio Build Tools (C++) ให้ยอมติดตั้งตามที่เสนอ</td></tr>\n  <tr><td>Linux</td><td>ต้องมีตัว link ของ C ก่อน เช่น Debian/Ubuntu <code>sudo apt install build-essential</code>, Alpine <code>apk add build-base</code></td></tr>\n  <tr><td>macOS</td><td><code>xcode-select --install</code> ก่อน แล้วจึงติดตั้ง Rust</td></tr>\n")?;
    } else if req.lang() == "en" {
    out.text("  <tr><td>Windows</td><td>Run <code>rustup-init.exe</code>. If it says Visual Studio Build Tools (C++) are missing, accept the install it offers.</td></tr>\n  <tr><td>Linux</td><td>A C linker is needed first, e.g. Debian/Ubuntu <code>sudo apt install build-essential</code>, Alpine <code>apk add build-base</code></td></tr>\n  <tr><td>macOS</td><td><code>xcode-select --install</code> first, then install Rust</td></tr>\n")?;
    }
    out.text("</table>\n")?;
    if req.lang() == "th" {
    out.text("<p>เสร็จแล้วเปิดหน้าต่างคำสั่งใหม่ พิมพ์ <code>cargo --version</code> ต้องเห็นเลขรุ่น</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>When done, open a new command window and type <code>cargo --version</code>: you should see a version number.</p>\n")?;
    }
    out.text("\n<h2>")?;
    phs_put!(out, (req.tr("2. ติดตั้ง", "2. Install")))?;
    out.text(" <code>phs</code></h2>\n")?;
    if req.lang() == "th" {
    out.text("<div class=\"warn\">รุ่นทดลองนี้ยังไม่มีตัวติดตั้งสำเร็จรูป ต้อง build <code>phs</code> จากต้นฉบับ ตัวติดตั้งไฟล์เดียวสำหรับเครื่องที่เขียนอยู่ในแผนถัดไป</div>\n<p>วางต้นฉบับสามชุดนี้ไว้ข้างกันในโฟลเดอร์เดียว (เพราะ <code>phs</code> ใช้ชิ้นส่วนของ phai-os และร้านที่ใช้ฐานข้อมูลใช้ phai-sql):</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<div class=\"warn\">This preview has no ready-made installer yet: build <code>phs</code> from source. A one-file installer for your machine is in the next plan.</div>\n<p>Put these three source trees side by side in one folder (<code>phs</code> uses parts of phai-os, and a shop with a database uses phai-sql):</p>\n")?;
    }
    out.text("<pre><code>")?;
    phs_put!(out, (req.tr("งานของฉัน", "my-work")))?;
    out.text("/\n├── phai-phs/     ← ")?;
    phs_put!(out, (req.tr("ภาษาไผ่", "PHS")))?;
    out.text("\n├── phai-os/      ← ")?;
    phs_put!(out, (req.tr("ชิ้นส่วนที่ phs ใช้ (HTTP, การเข้ารหัส, กำแพง)", "parts phs uses (HTTP, encryption, the wall)")))?;
    out.text("\n└── phai-sql/     ← ")?;
    phs_put!(out, (req.tr("ฐานข้อมูลไผ่ (เมื่อเว็บใช้ฐานข้อมูล)", "Phai SQL (when the site uses a database)")))?;
    out.text("</code></pre>\n<p>")?;
    phs_put!(out, (req.tr("แล้ว build:", "Then build:")))?;
    out.text("</p>\n<pre><code>cd phai-phs\ncargo build --release -p phs-cli</code></pre>\n")?;
    if req.lang() == "th" {
    out.text("<p>ได้ <code>target/release/phs</code> (บน Windows คือ <code>phs.exe</code>) ใส่โฟลเดอร์นี้ไว้ใน PATH หรือคัดลอกไฟล์ไปไว้ในที่ที่อยู่ใน PATH แล้วลอง <code>phs --version</code></p>\n<div class=\"note\">เว็บที่ <code>phs new</code> สร้าง ชี้กลับมาที่ต้นฉบับ <code>phai-phs</code> ที่ใช้ build <code>phs</code> อย่าย้ายโฟลเดอร์ต้นฉบับหลัง build ถ้าย้าย ให้ build <code>phs</code> ใหม่</div>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>You get <code>target/release/phs</code> (<code>phs.exe</code> on Windows). Put that folder in your PATH, or copy the file somewhere already in PATH, then try <code>phs --version</code>.</p>\n<div class=\"note\">A site made by <code>phs new</code> points back at the <code>phai-phs</code> source that built <code>phs</code>. Don't move the source folder after building; if you do, build <code>phs</code> again.</div>\n")?;
    }
    out.text("\n<h2>")?;
    phs_put!(out, (req.tr("3. ทำให้เครื่องที่เขียน build ให้ Linux ได้", "3. Let your machine build for Linux")))?;
    out.text("</h2>\n")?;
    if req.lang() == "th" {
    out.text("<p>เซิร์ฟเวอร์ส่วนใหญ่เป็น Linux ถ้าคุณเขียนบน Windows หรือ macOS ให้เพิ่มเป้าหมายนี้ครั้งเดียว:</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>Most servers run Linux. If you write on Windows or macOS, add this target once:</p>\n")?;
    }
    out.text("<pre><code>rustup target add x86_64-unknown-linux-musl</code></pre>\n<p>")?;
    phs_put!(out, (req.tr("แบบ musl ได้โปรแกรมที่ไม่พึ่งไลบรารีของเครื่อง จึงรันได้บน Linux ทุกค่าย (Debian, Ubuntu, RHEL, Alpine, Phai Server)", "musl gives a program that does not depend on the machine's libraries, so it runs on every Linux (Debian, Ubuntu, RHEL, Alpine, Phai Server).")))?;
    out.text("</p>\n\n<h2>")?;
    phs_put!(out, (req.tr("4. ติดตั้งบนเซิร์ฟเวอร์ Linux", "4. Install on a Linux server")))?;
    out.text("</h2>\n")?;
    if req.lang() == "th" {
    out.text("<p>build <code>phs</code> ให้ Linux บนเครื่องที่เขียน แล้วคัดลอกไปพร้อมโฟลเดอร์ <code>packaging/</code>:</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>Build <code>phs</code> for Linux on your machine, then copy it over with the <code>packaging/</code> folder:</p>\n")?;
    }
    out.text("<pre><code>cargo build --release -p phs-cli --target x86_64-unknown-linux-musl\n# ")?;
    phs_put!(out, (req.tr("คัดลอก target/x86_64-unknown-linux-musl/release/phs ไปไว้ใน packaging/ บนเซิร์ฟเวอร์", "copy target/x86_64-unknown-linux-musl/release/phs into packaging/ on the server")))?;
    out.text("</code></pre>\n<p>")?;
    phs_put!(out, (req.tr("บนเซิร์ฟเวอร์ (ด้วย root):", "On the server (as root):")))?;
    out.text("</p>\n<pre><code>sh install.sh</code></pre>\n")?;
    if req.lang() == "th" {
    out.text("<p><code>install.sh</code> ใส่ <code>phs</code> ใน <code>/usr/bin</code> สร้างผู้ใช้ <code>phs</code> สร้างโฟลเดอร์ <code>/etc/phs</code>, <code>/var/lib/phs</code>, <code>/var/log/phs</code>\nและตั้งบริการให้ (systemd หรือ OpenRC แล้วแต่เครื่องมี) รันซ้ำเมื่อไรก็ได้: มันอัปเดต <code>phs</code> และเก็บค่าที่ตั้งไว้</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p><code>install.sh</code> puts <code>phs</code> in <code>/usr/bin</code>, makes the user <code>phs</code>, makes the folders <code>/etc/phs</code>, <code>/var/lib/phs</code>, <code>/var/log/phs</code>,\nand sets up the service (systemd or OpenRC, whichever the machine has). Run it again any time: it updates <code>phs</code> and keeps your settings.</p>\n")?;
    }
    out.text("\n<h2>")?;
    phs_put!(out, (req.tr("5. เอาเว็บขึ้น", "5. Put the site up")))?;
    out.text("</h2>\n<p>")?;
    phs_put!(out, (req.tr("บนเครื่องที่เขียน สร้างกุญแจลงนามครั้งเดียว แล้วห่อเว็บ:", "On your machine, make a signing key once, then pack the site:")))?;
    out.text("</p>\n<pre><code>phs key new ร้าน                 # ")?;
    phs_put!(out, (req.tr("ได้ ร้าน.key (เก็บไว้เอง ห้ามหลุด) และ ร้าน.pub", "gives ร้าน.key (keep it yourself, never let it out) and ร้าน.pub")))?;
    out.text("\nphs pack --target x86_64-unknown-linux-musl --sign ร้าน.key</code></pre>\n")?;
    if req.lang() == "th" {
    out.text("<p>ได้ไฟล์ <code>target/ชื่อเว็บ.phsa</code> ไฟล์เดียว (ชื่อตาม <code>name</code> ใน <code>Cargo.toml</code> ตัวอย่างนี้คือ <code>shop.phsa</code>) ข้างในมีโปรแกรมของเว็บและ <code>public/</code></p>\n<p>บนเซิร์ฟเวอร์:</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>You get one file, <code>target/site-name.phsa</code> (named after <code>name</code> in <code>Cargo.toml</code>; here it is <code>shop.phsa</code>), holding the site's program and <code>public/</code>.</p>\n<p>On the server:</p>\n")?;
    }
    out.text("<pre><code>")?;
    phs_put!(out, ( SERVER ))?;
    out.text("</code></pre>\n")?;
    if req.lang() == "th" {
    out.text("<p><code>phs serve</code> เห็นไฟล์แล้วตรวจลายเซ็นและเริ่มเว็บให้เอง เมื่อมีรุ่นใหม่ คัดลอก <code>.phsa</code> ทับได้เลย\nรุ่นใหม่ถูกลองก่อน ใช้ได้จึงสลับ คนที่เปิดเว็บอยู่ไม่หลุด</p>\n<div class=\"note\">ใน <code>/etc/phs/keys/</code> มีกุญแจเมื่อไร เซิร์ฟเวอร์รับเฉพาะ <code>.phsa</code> ที่กุญแจเหล่านั้นลงนาม ไฟล์ที่ถูกแก้แม้ไบต์เดียวไม่ขึ้น</div>\n<p>หน้า nginx หรือ Apache: ใช้ตัวอย่าง <code>packaging/nginx-phs.conf</code> และ <code>packaging/apache-phs.conf</code> (ภาษาไผ่ตอบแบบ FastCGI เหมือน php-fpm)\nหรือให้ภาษาไผ่ตอบเองโดยตั้ง <code>listen = \"0.0.0.0:80\"</code> และ <code>fastcgi = false</code></p>\n\n<div class=\"try\">ยังไม่มีเซิร์ฟเวอร์ก็ลองได้: บนเครื่องที่เขียน <code>phs build --release</code> แล้วรัน <code>target/release/ชื่อเว็บ --listen 127.0.0.1:9000</code> นี่คือโปรแกรมตัวเดียวกับที่ขึ้นเซิร์ฟเวอร์</div>\n")?;
    } else if req.lang() == "en" {
    out.text("<p><code>phs serve</code> sees the file, checks its signature and starts the site by itself. For a new version, just copy the new <code>.phsa</code> over the old one.\nThe new version is tried first and swapped in only if it works; people on the site are not dropped.</p>\n<div class=\"note\">As soon as <code>/etc/phs/keys/</code> holds keys, the server takes only a <code>.phsa</code> signed by one of them. A file changed by even one byte does not go up.</div>\n<p>Behind nginx or Apache: use the samples <code>packaging/nginx-phs.conf</code> and <code>packaging/apache-phs.conf</code> (PHS answers over FastCGI, as php-fpm does),\nor let PHS answer by itself by setting <code>listen = \"0.0.0.0:80\"</code> and <code>fastcgi = false</code>.</p>\n\n<div class=\"try\">No server yet? You can still try: on your machine run <code>phs build --release</code>, then <code>target/release/site-name --listen 127.0.0.1:9000</code>. That is the very same program that goes on the server.</div>\n")?;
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
