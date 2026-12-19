// Written by phs from pages/manual/windows.phs and layouts/manual.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::prelude::*;

pub fn render(req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
     let title = req.tr("รันบน Windows กับ XAMPP, DesktopServer", "Run on Windows with XAMPP, DesktopServer"); 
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
    { let part: &crate::phs_site::part_4_top::Part = &( "manual" ); crate::phs_site::part_4_top_part::render(part, req, out)?; }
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
    phs_put!(out, (req.tr("รันบน Windows กับ XAMPP, DesktopServer", "Run on Windows with XAMPP, DesktopServer")))?;
    out.text("</h1>\n")?;
    if req.lang() == "th" {
    out.text("<p class=\"lead\">มี Apache อยู่ในเครื่องแล้ว (XAMPP, DesktopServer, Laragon, WampServer) ก็ใช้ภาษาไผ่ร่วมกันได้ เว็บ PHP เดิมอยู่ครบ\nเว็บภาษาไผ่ได้ชื่อของตัวเอง และ Apache เปิดปิดเว็บภาษาไผ่ไปพร้อมกับตัวเอง</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p class=\"lead\">Already have Apache on the machine (XAMPP, DesktopServer, Laragon, WampServer)? PHS works alongside it. Your PHP sites stay as they are,\nthe PHS site gets a name of its own, and Apache starts and stops the PHS site along with itself.</p>\n")?;
    }
    out.text("\n<h2>")?;
    phs_put!(out, (req.tr("ทำงานอย่างไร", "How it works")))?;
    out.text("</h2>\n")?;
    if req.lang() == "th" {
    out.text("<p>PHP เป็นโมดูลที่อยู่ในตัว Apache ส่วนเว็บภาษาไผ่เป็นโปรแกรมของตัวเอง (build เป็น Rust แล้ว) Apache จึงรับคนที่เข้ามาที่พอร์ต 80 ตามเดิม\nแล้วส่งต่อให้เว็บภาษาไผ่ที่ฟังอยู่ในเครื่อง (เช่น <code>127.0.0.1:8090</code>) คนที่เปิดเว็บไม่เห็นพอร์ตนี้</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>PHP is a module inside Apache, while a PHS site is a program of its own (already built as Rust). So Apache takes visitors on port 80 as before\nand passes them on to the PHS site listening on the machine (e.g. <code>127.0.0.1:8090</code>). Visitors never see that port.</p>\n")?;
    }
    out.text("<table>\n  <tr><th>")?;
    phs_put!(out, (req.tr("ตัว", "Which")))?;
    out.text("</th><th>")?;
    phs_put!(out, (req.tr("ไฟล์ตั้งค่าของ Apache", "Apache's settings file")))?;
    out.text("</th><th>")?;
    phs_put!(out, (req.tr("ลองแล้ว", "Tried")))?;
    out.text("</th></tr>\n  <tr><td>DesktopServer</td><td><code>D:\\DesktopServer\\apache24\\conf\\httpd.conf</code></td><td>")?;
    phs_put!(out, (req.tr("ลองแล้ว (Apache 2.4, 2026-12-13)", "Tried (Apache 2.4, 2026-12-13)")))?;
    out.text("</td></tr>\n  <tr><td>XAMPP</td><td><code>C:\\xampp\\apache\\conf\\httpd.conf</code></td><td>")?;
    phs_put!(out, (req.tr("Apache 2.4 ตัวเดียวกัน ยังไม่ได้ลองบนเครื่องจริง", "The same Apache 2.4; not yet tried on a real machine")))?;
    out.text("</td></tr>\n  <tr><td>Laragon</td><td><code>C:\\laragon\\bin\\apache\\httpd-…\\conf\\httpd.conf</code></td><td>")?;
    phs_put!(out, (req.tr("ยังไม่ได้ลอง", "Not tried yet")))?;
    out.text("</td></tr>\n  <tr><td>WampServer</td><td><code>C:\\wamp64\\bin\\apache\\apache2.4.…\\conf\\httpd.conf</code></td><td>")?;
    phs_put!(out, (req.tr("ยังไม่ได้ลอง", "Not tried yet")))?;
    out.text("</td></tr>\n</table>\n\n<h2>")?;
    phs_put!(out, (req.tr("1. build เว็บแบบไม่มีหน้าต่าง", "1. Build the site with no window")))?;
    out.text("</h2>\n")?;
    if req.lang() == "th" {
    out.text("<p>Windows เปิดหน้าต่างดำให้ทุกโปรแกรมแบบ console ที่ Apache เปิด และถ้าใครปิดหน้าต่างนั้น เว็บก็หยุด จึง build แบบไม่มีหน้าต่าง:</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>Windows opens a black window for every console program Apache starts, and if anyone closes that window, the site stops. So build it with no window:</p>\n")?;
    }
    out.text("<pre><code>cd ร้าน\nphs build --release --no-window</code></pre>\n")?;
    if req.lang() == "th" {
    out.text("<p>ได้โปรแกรมใน <code>target\\no-window\\release\\</code> คัดลอกโปรแกรมนั้นกับโฟลเดอร์ <code>public\\</code> ไปไว้ที่เดียวกัน เช่น <code>C:\\phs\\ร้าน\\</code></p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>The program is in <code>target\\no-window\\release\\</code>. Copy it and the <code>public\\</code> folder to one place, e.g. <code>C:\\phs\\ร้าน\\</code>.</p>\n")?;
    }
    out.text("\n<h2>")?;
    phs_put!(out, (req.tr("2. เปิดโมดูลของ Apache", "2. Turn on Apache's modules")))?;
    out.text("</h2>\n")?;
    if req.lang() == "th" {
    out.text("<p>ใน <code>httpd.conf</code> เอา <code>#</code> หน้าสามบรรทัดนี้ออก:</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>In <code>httpd.conf</code>, remove the <code>#</code> in front of these three lines:</p>\n")?;
    }
    out.text("<pre><code>LoadModule headers_module modules/mod_headers.so\nLoadModule proxy_module modules/mod_proxy.so\nLoadModule proxy_http_module modules/mod_proxy_http.so</code></pre>\n\n<h2>")?;
    phs_put!(out, (req.tr("3. เพิ่มไฟล์ตั้งค่าของเว็บ", "3. Add the site's settings file")))?;
    out.text("</h2>\n")?;
    if req.lang() == "th" {
    out.text("<p>สร้าง <code>conf\\extra\\phs-ร้าน.conf</code> แล้วเพิ่ม <code>Include conf/extra/phs-ร้าน.conf</code> ไว้บรรทัดสุดท้ายของ <code>httpd.conf</code></p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>Make <code>conf\\extra\\phs-ร้าน.conf</code>, then add <code>Include conf/extra/phs-ร้าน.conf</code> as the last line of <code>httpd.conf</code>.</p>\n")?;
    }
    out.text("<pre><code># ")?;
    phs_put!(out, (req.tr("Apache เปิดเว็บตอนเริ่ม และเว็บหยุดเองเมื่อ Apache หยุด", "Apache starts the site when it starts, and the site stops by itself when Apache stops")))?;
    out.text("\nCustomLog \"|C:/phs/ร้าน/ร้าน.exe --listen 127.0.0.1:8090 --root C:/phs/ร้าน --until-stdin-closes\" \"%h\"\n\n# ")?;
    phs_put!(out, (req.tr("localhost ไว้ก่อน: ชื่อที่ไม่มีใครรู้จักไปที่ตัวแรก เว็บเดิมจึงเหมือนเดิม", "localhost first: a name nobody knows goes to the first one, so your old sites stay as they were")))?;
    out.text("\n&lt;VirtualHost *:80&gt;\n    ServerName localhost\n    ServerAlias 127.0.0.1\n&lt;/VirtualHost&gt;\n\n&lt;VirtualHost *:80&gt;\n    ServerName ร้าน.localhost\n    ProxyPreserveHost On\n    ProxyPass / http://127.0.0.1:8090/\n    ProxyPassReverse / http://127.0.0.1:8090/\n    RequestHeader set X-Forwarded-Proto \"http\"\n&lt;/VirtualHost&gt;</code></pre>\n")?;
    if req.lang() == "th" {
    out.text("<p>ชื่อที่ลงท้ายด้วย <code>.localhost</code> เบราว์เซอร์ส่งมาที่เครื่องตัวเองเสมอ ไม่ต้องแก้ไฟล์ hosts ใช้ชื่อเป็นภาษาอังกฤษจะง่ายที่สุด เช่น <code>shop.localhost</code></p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>A browser always sends a name ending in <code>.localhost</code> to its own machine, so there is no hosts file to edit. An English name is easiest, e.g. <code>shop.localhost</code>.</p>\n")?;
    }
    out.text("\n<h2>")?;
    phs_put!(out, (req.tr("4. ตรวจแล้วเริ่ม Apache ใหม่", "4. Check, then restart Apache")))?;
    out.text("</h2>\n<pre><code>C:\\xampp\\apache\\bin\\httpd.exe -t</code></pre>\n")?;
    if req.lang() == "th" {
    out.text("<p>ต้องได้ <code>Syntax OK</code> แล้วกด Stop และ Start Apache ในหน้าควบคุม (XAMPP Control Panel, DesktopServerManager) เปิด <code>http://shop.localhost/</code></p>\n\n<div class=\"note\"><b>ทำไมมีเว็บสองตัวในรายการโปรแกรม:</b> Apache บน Windows มีสองตัว (ตัวหลักและตัวลูก) แต่ละตัวเปิดเว็บหนึ่งครั้ง\nตัวที่สองเห็นว่าพอร์ตมีคนใช้แล้วก็รอเงียบ ๆ ถ้าตัวแรกหยุด ตัวที่สองรับต่อทันที และทั้งสองหยุดเมื่อ Apache หยุด</div>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>You should get <code>Syntax OK</code>. Then press Stop and Start for Apache in its control panel (XAMPP Control Panel, DesktopServerManager) and open <code>http://shop.localhost/</code>.</p>\n\n<div class=\"note\"><b>Why the site shows twice in the program list:</b> Apache on Windows runs as two processes (a parent and a child), and each starts the site once.\nThe second sees the port already taken and waits quietly. If the first stops, the second takes over at once, and both stop when Apache stops.</div>\n")?;
    }
    out.text("\n<h2>")?;
    phs_put!(out, (req.tr("เมื่อมีรุ่นใหม่", "When there is a new version")))?;
    out.text("</h2>\n")?;
    if req.lang() == "th" {
    out.text("<p>build ใหม่ด้วย <code>phs build --release --no-window</code> แล้วเปลี่ยนชื่อโปรแกรมเก่าก่อน (Windows ยอมให้เปลี่ยนชื่อโปรแกรมที่รันอยู่ แต่ไม่ยอมให้เขียนทับ)\nคัดลอกตัวใหม่ไปแทน แล้วเริ่ม Apache ใหม่</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>Build again with <code>phs build --release --no-window</code>, then rename the old program first (Windows lets you rename a running program, but not write over it).\nCopy the new one into its place, then restart Apache.</p>\n")?;
    }
    out.text("\n<h2>")?;
    phs_put!(out, (req.tr("ไม่มี Apache", "No Apache")))?;
    out.text("</h2>\n")?;
    if req.lang() == "th" {
    out.text("<p>เว็บภาษาไผ่ตอบเองได้ เปิดหน้าต่างคำสั่งแล้วรัน <code>ร้าน.exe --listen 127.0.0.1:8080</code> ใช้ build ปกติ (ไม่ใส่ <code>--no-window</code>)\nIIS และ nginx บน Windows ยังไม่ได้ลอง</p>\n<p>เซิร์ฟเวอร์ที่เปิดเว็บให้คนทั่วไปเข้า ใช้ Linux ตาม<a href=\"/manual/install\">หน้าติดตั้ง</a></p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>A PHS site can answer by itself: open a command window and run <code>ร้าน.exe --listen 127.0.0.1:8080</code>, from a normal build (without <code>--no-window</code>).\nIIS and nginx on Windows have not been tried yet.</p>\n<p>For a server open to the public, use Linux, as on the <a href=\"/manual/install\">Install</a> page.</p>\n")?;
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
