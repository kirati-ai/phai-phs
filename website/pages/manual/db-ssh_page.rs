// Written by phs from pages/manual/db-ssh.phs and layouts/manual.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::prelude::*;

pub fn render(req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
     let title = req.tr("ต่อฐานข้อมูลผ่าน SSH", "Connect to a database through SSH"); 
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
    { let part: &crate::phs_site::part_1_dbpick::Part = &( req.path() ); crate::phs_site::part_1_dbpick_part::render(part, req, out)?; }
    out.text("\n<h1>")?;
    phs_put!(out, (req.tr("ต่อฐานข้อมูลผ่าน SSH", "Connect to a database through SSH")))?;
    out.text("</h1>\n")?;
    if req.lang() == "th" {
    out.text("<p class=\"lead\">ฐานข้อมูลที่เปิดให้ต่อได้แค่จากเครื่องของมันเอง เว็บต่อได้ผ่าน SSH โดยไม่ต้องเปิดพอร์ตของฐานออกสู่เครือข่าย ใช้ได้กับทุกฐานในหมวดนี้ที่เป็นเซิร์ฟเวอร์</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p class=\"lead\">A database that only takes connections from its own machine: the site reaches it through SSH, without opening the database's port to the network. Works with every server database in this section.</p>\n")?;
    }
    out.text("\n<h2>")?;
    phs_put!(out, (req.tr("เมื่อไรใช้", "When to use it")))?;
    out.text("</h2>\n")?;
    if req.lang() == "th" {
    out.text("<ul>\n  <li>ฐานข้อมูลอยู่อีกเครื่อง ฟังแค่ <code>127.0.0.1</code> ของเครื่องนั้น และเปิดให้เข้าได้แค่ SSH</li>\n  <li>เครือข่ายระหว่างสองเครื่องไม่น่าไว้ใจ และฐานนั้นไม่มี TLS</li>\n</ul>\n<div class=\"warn\">SSH ไม่ได้มาเพื่อความเร็ว: ทุกคำสั่งต้องไปกลับผ่านเครือข่ายหนึ่งรอบ ในการทดสอบราว 10 ms (ดูข้างล่าง) ถ้าเว็บกับฐานอยู่เครื่องเดียวกัน หรือฐานมี TLS (<code>?ssl=1</code>) ต่อตรงดีกว่า</div>\n")?;
    } else if req.lang() == "en" {
    out.text("<ul>\n  <li>The database is on another machine, listens only on that machine's <code>127.0.0.1</code>, and the machine lets in only SSH</li>\n  <li>The network between the two machines cannot be trusted, and the database has no TLS</li>\n</ul>\n<div class=\"warn\">SSH is not here for speed: every statement makes one round trip over the network, about 10 ms in the test (see below). If the site and the database are on the same machine, or the database has TLS (<code>?ssl=1</code>), connect directly instead.</div>\n")?;
    }
    out.text("\n<h2>")?;
    phs_put!(out, (req.tr("ที่อยู่", "The address")))?;
    out.text("</h2>\n<pre><code>PHS_DB=mysql://shop:")?;
    phs_put!(out, (req.tr("รหัสฐาน", "db-password")))?;
    out.text("@127.0.0.1:3306/shop?ssh=web@db.example:22&amp;ssh_key_file=/etc/phs/keys/shop-ssh&amp;ssh_host_key=SHA256:...</code></pre>\n<table>\n  <tr><th>")?;
    phs_put!(out, (req.tr("ส่วน", "Part")))?;
    out.text("</th><th>")?;
    phs_put!(out, (req.tr("ความหมาย", "Meaning")))?;
    out.text("</th></tr>\n")?;
    if req.lang() == "th" {
    out.text("  <tr><td><code>127.0.0.1:3306</code> หลัง <code>@</code></td><td>ที่ที่<b>เครื่องปลายทาง</b>หาฐานเจอ (ไม่ใช่เครื่องของเว็บ)</td></tr>\n  <tr><td><code>ssh=ผู้ใช้@เครื่อง:พอร์ต</code></td><td>เซิร์ฟเวอร์ SSH ที่จะผ่าน</td></tr>\n  <tr><td><code>ssh_key_file=</code></td><td>กุญแจ OpenSSH แบบ ed25519 ที่ไม่มี passphrase ให้อ่านได้เฉพาะผู้ใช้ของเว็บ (หรือ <code>ssh_password=</code> แทนกุญแจ)</td></tr>\n  <tr><td><code>ssh_host_key=SHA256:...</code></td><td>ลายนิ้วมือกุญแจของเซิร์ฟเวอร์ <b>ควรใส่เสมอ</b> ถ้าไม่ใส่ จะยอมรับกุญแจใดก็ได้</td></tr>\n")?;
    } else if req.lang() == "en" {
    out.text("  <tr><td><code>127.0.0.1:3306</code> after <code>@</code></td><td>Where the <b>far machine</b> finds the database (not the site's machine)</td></tr>\n  <tr><td><code>ssh=user@host:port</code></td><td>The SSH server to go through</td></tr>\n  <tr><td><code>ssh_key_file=</code></td><td>An ed25519 OpenSSH key with no passphrase, readable only by the site's user (or <code>ssh_password=</code> in place of a key)</td></tr>\n  <tr><td><code>ssh_host_key=SHA256:...</code></td><td>The fingerprint of the server's key. <b>Always give it</b>: without it, any key is accepted</td></tr>\n")?;
    }
    out.text("</table>\n")?;
    if req.lang() == "th" {
    out.text("<p>ลายนิ้วมือของเซิร์ฟเวอร์ ดูบนเครื่องนั้นเอง: <code>ssh-keygen -lf /etc/ssh/ssh_host_ed25519_key.pub</code> ใช้ได้ทั้ง <code>mysql://</code>, <code>postgres://</code>, <code>sqlserver://</code> และ <code>firebird://</code></p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>Look up the server's fingerprint on that machine itself: <code>ssh-keygen -lf /etc/ssh/ssh_host_ed25519_key.pub</code>. Works with <code>mysql://</code>, <code>postgres://</code>, <code>sqlserver://</code> and <code>firebird://</code>.</p>\n")?;
    }
    out.text("\n<h2>")?;
    phs_put!(out, (req.tr("เตรียมเครื่องปลายทาง", "Prepare the far machine")))?;
    out.text("</h2>\n<pre><code># ")?;
    phs_put!(out, (req.tr("ผู้ใช้ของเว็บ ไม่มี shell ใช้แค่ส่งต่อไปที่ฐาน", "The site's user: no shell, used only to forward to the database")))?;
    out.text("\nadduser -D -s /sbin/nologin web\nmkdir -p /home/web/.ssh &amp;&amp; cat shop-ssh.pub &gt;&gt; /home/web/.ssh/authorized_keys\n\n# /etc/ssh/sshd_config: ")?;
    phs_put!(out, (req.tr("ให้ผู้ใช้นี้ส่งต่อได้ ไปได้แค่พอร์ตของฐาน", "let this user forward, only to the database's port")))?;
    out.text("\nMatch User web\n    AllowTcpForwarding local\n    PermitOpen 127.0.0.1:3306\n    X11Forwarding no\n    PermitTTY no</code></pre>\n")?;
    if req.lang() == "th" {
    out.text("<ul>\n  <li>sshd หลายเครื่อง (รวมทั้งที่ตั้งมาแน่น) ตั้ง <code>AllowTcpForwarding no</code> ไว้ ต้องเปิดเป็น <code>local</code> ให้ผู้ใช้ของเว็บคนเดียว</li>\n  <li><code>PermitOpen</code> จำกัดให้ไปได้แค่ฐานนั้น ถ้ากุญแจหลุด ก็ใช้ไปที่อื่นไม่ได้</li>\n  <li>สร้างกุญแจบนเครื่องของเว็บ: <code>ssh-keygen -t ed25519 -N \"\" -f /etc/phs/keys/shop-ssh</code></li>\n</ul>\n")?;
    } else if req.lang() == "en" {
    out.text("<ul>\n  <li>Many sshd setups (hardened ones too) have <code>AllowTcpForwarding no</code>; turn it to <code>local</code> for the site's user alone</li>\n  <li><code>PermitOpen</code> lets it reach only that database: if the key leaks, it cannot be used to go anywhere else</li>\n  <li>Make the key on the site's machine: <code>ssh-keygen -t ed25519 -N \"\" -f /etc/phs/keys/shop-ssh</code></li>\n</ul>\n")?;
    }
    out.text("\n<h2>")?;
    phs_put!(out, (req.tr("ทดสอบแล้ว", "Tested")))?;
    out.text("</h2>\n<p>")?;
    phs_put!(out, (req.tr("MariaDB 11.8 ในเครื่อง Alpine (VirtualBox) ผ่าน sshd ของเครื่องนั้น จากเว็บบน Windows (13 ธ.ค. 2026):", "MariaDB 11.8 in an Alpine machine (VirtualBox), through that machine's sshd, from a site on Windows (13 Dec 2026):")))?;
    out.text("</p>\n<table>\n  <tr><th>")?;
    phs_put!(out, (req.tr("เรื่อง", "What")))?;
    out.text("</th><th>")?;
    phs_put!(out, (req.tr("ผล", "Result")))?;
    out.text("</th></tr>\n  <tr><td>")?;
    phs_put!(out, (req.tr("เปิดการเชื่อมต่อ (SSH + login ฐาน)", "Opening the connection (SSH + database login)")))?;
    out.text("</td><td>")?;
    phs_put!(out, (req.tr("0.28-0.43 วินาที ครั้งเดียวต่อ thread", "0.28-0.43 seconds, once per thread")))?;
    out.text("</td></tr>\n  <tr><td>")?;
    phs_put!(out, (req.tr("ภาษาไทย, ข้อมูล 300 KB", "Thai, 300 KB of data")))?;
    out.text("</td><td>")?;
    phs_put!(out, (req.tr("กลับมาครบ", "Came back whole")))?;
    out.text("</td></tr>\n  <tr><td>")?;
    phs_put!(out, (req.tr("transaction ที่ย้อน", "A rolled-back transaction")))?;
    out.text("</td><td>")?;
    phs_put!(out, (req.tr("ย้อนครบ", "Fully rolled back")))?;
    out.text("</td></tr>\n  <tr><td>")?;
    phs_put!(out, (req.tr("กุญแจของเซิร์ฟเวอร์ไม่ตรงกับ", "The server's key does not match")))?;
    out.text(" <code>ssh_host_key</code></td><td>")?;
    phs_put!(out, (req.tr("ปฏิเสธ พร้อมบอกว่าอาจมีคนดักกลางทาง", "Refused, with a warning that someone may be listening in between")))?;
    out.text("</td></tr>\n  <tr><td>")?;
    phs_put!(out, (req.tr("ความเร็วต่อคำสั่ง", "Speed per statement")))?;
    out.text("</td><td>")?;
    phs_put!(out, (req.tr("9-11 ms ต่อคำสั่ง เร็วเท่าหรือเร็วกว่าอุโมงค์", "9-11 ms per statement, as fast as or faster than OpenSSH's own")))?;
    out.text(" <code>ssh -L</code> ")?;
    phs_put!(out, (req.tr("ของ OpenSSH เอง (12-15 ms) บนทางเดียวกัน ที่เหลือคือเครือข่ายของ VM ที่ใช้ทดสอบ", "tunnel (12-15 ms) on the same path; the rest is the test VM's network")))?;
    out.text("</td></tr>\n</table>\n")?;
    if req.lang() == "th" {
    out.text("<p>เดิมช้ากว่านี้ (32-43 ms) เพราะคำขอหนึ่งถูกส่งเป็นหลายท่อน แต่ละท่อนรอการตอบรับของ TCP บนเซิร์ฟเวอร์ Linux แก้แล้ว (2026-12-13) ให้คำขอหนึ่งส่งครั้งเดียว ทุกคำสั่งยังต้องไปกลับหนึ่งรอบ หน้าที่ถามฐานหลายครั้ง ให้รวมเป็นคำสั่งเดียว (JOIN, <code>IN (...)</code>)</p>\n<p>เทสต์อยู่ใน <code>crates/phs-db</code>: <code>through_a_real_ssh_server</code> (รันเมื่อตั้ง <code>PHS_DB_SSH_TRY</code>)</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>It used to be slower (32-43 ms), because one request was sent in several pieces, and each piece waited for TCP's acknowledgement on a Linux server. Fixed (2026-12-13): one request is now sent at once. Every statement still makes one round trip, so a page that asks the database many times should join them into one statement (JOIN, <code>IN (...)</code>).</p>\n<p>The test is in <code>crates/phs-db</code>: <code>through_a_real_ssh_server</code> (runs when <code>PHS_DB_SSH_TRY</code> is set)</p>\n")?;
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
