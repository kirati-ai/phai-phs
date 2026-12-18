// Written by phs from pages/download.phs and layouts/main.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::prelude::*;

pub fn render(req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
     let title = req.tr("ดาวน์โหลด · ภาษาไผ่ · PHS", "Download · PHS"); 
     let v = version().0; 
    out.text("<!doctype html>\n<html lang=\"")?;
    phs_put!(out, ( req.lang() ))?;
    out.text("\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>")?;
    phs_put!(out, ( title ))?;
    out.text("</title>\n<meta name=\"description\" content=\"")?;
    phs_put!(out, (req.tr("ภาษาไผ่ · PHS: เขียนเว็บเป็นหน้า HTML ผสมโค้ด แล้วทำงานเป็นโปรแกรม Rust เร็ว ปลอดภัยตั้งแต่ต้น ฟรี ภาษาไทยก่อน", "PHS: write the web as HTML pages with code inside, run as one Rust program. Fast, safe from the start, free, Thai first.")))?;
    out.text("\">\n<link rel=\"stylesheet\" href=\"")?;
    phs_put_url!(out, ( BUILD.asset("/site.css") ))?;
    out.text("\">\n<link rel=\"icon\" href=\"")?;
    phs_put_url!(out, ( BUILD.asset("/logo.svg") ))?;
    out.text("\">\n<script src=\"")?;
    out.local_url(&( BUILD.asset("/speed.js") ))?;
    out.text("\" defer")?;
    out.text(&req.nonce_attr())?;
    out.text("></script>\n</head>\n<body>\n<div id=\"grid-bg\" aria-hidden=\"true\"></div>\n")?;
    { let part: &crate::phs_site::part_3_top::Part = &( "main" ); crate::phs_site::part_3_top_part::render(part, req, out)?; }
    out.text("\n<main>\n")?;
    out.text("<section class=\"band\">\n  <div class=\"wrap narrow\">\n    <span class=\"label\">")?;
    phs_put!(out, (req.tr("ดาวน์โหลด", "Download")))?;
    out.text("</span>\n    <h1 class=\"page-h\">")?;
    phs_put!(out, (req.tr("ดาวน์โหลดภาษาไผ่", "Download PHS")))?;
    out.text(" ")?;
    phs_put!(out, ( v ))?;
    out.text("</h1>\n")?;
    if req.lang() == "th" {
    out.text("    <p class=\"sub\">ใช้ฟรี ทุกชุดมีตัว <code>phs</code> และต้นฉบับที่เว็บใหม่ใช้ build อยู่ข้างใน นี่เป็น<b>รุ่นทดสอบ</b>: ลองใช้ได้เต็มที่ เจออะไรแปลกบอกกันได้\n    รูปแบบบางอย่างอาจเปลี่ยนก่อนรุ่น 1.0 (บอกไว้ทุกครั้งใน<a href=\"/changes\">ความเปลี่ยนแปลง</a>)</p>\n")?;
    } else if req.lang() == "en" {
    out.text("    <p class=\"sub\">Free to use. Every package holds <code>phs</code> and the source new sites build on. This is a <b>test version</b>: use it fully and tell us what goes wrong;\n    some formats may change before 1.0 (always written in <a href=\"/changes\">Changes</a>).</p>\n")?;
    }
    out.text("\n    <table class=\"dl\">\n      <tr><th>")?;
    phs_put!(out, (req.tr("ไฟล์", "File")))?;
    out.text("</th><th>")?;
    phs_put!(out, (req.tr("สำหรับ", "For")))?;
    out.text("</th></tr>\n      <tr><td><a href=\"/download/phs-")?;
    out.url_part(&( v ))?;
    out.text("-windows-x86_64.zip\">phs-")?;
    phs_put!(out, ( v ))?;
    out.text("-windows-x86_64.zip</a></td><td>")?;
    phs_put!(out, (req.tr("Windows 10 และ 11 (64 บิต): เครื่องที่เขียนเว็บ", "Windows 10 and 11 (64-bit): where you write sites")))?;
    out.text("</td></tr>\n      <tr><td><a href=\"/download/phs-")?;
    out.url_part(&( v ))?;
    out.text("-linux-x86_64.tar.gz\">phs-")?;
    phs_put!(out, ( v ))?;
    out.text("-linux-x86_64.tar.gz</a></td><td>")?;
    phs_put!(out, (req.tr("Linux บนเครื่อง Intel และ AMD: เซิร์ฟเวอร์ หรือเครื่องที่เขียน", "Linux on Intel and AMD: a server, or where you write")))?;
    out.text("</td></tr>\n      <tr><td><a href=\"/download/phs-")?;
    out.url_part(&( v ))?;
    out.text("-linux-aarch64.tar.gz\">phs-")?;
    phs_put!(out, ( v ))?;
    out.text("-linux-aarch64.tar.gz</a></td><td>")?;
    phs_put!(out, (req.tr("Linux บน ARM 64 บิต (Raspberry Pi 4 ขึ้นไป, เซิร์ฟเวอร์ ARM)", "Linux on 64-bit ARM (Raspberry Pi 4 and later, ARM servers)")))?;
    out.text("</td></tr>\n      <tr><td><a href=\"/download/phai-phs-")?;
    out.url_part(&( v ))?;
    out.text("-src.tar.gz\">phai-phs-")?;
    phs_put!(out, ( v ))?;
    out.text("-src.tar.gz</a></td><td>")?;
    phs_put!(out, (req.tr("ต้นฉบับทั้งหมด ไว้อ่านและเรียน (build ได้โดยไม่ต่อเน็ต)", "The whole source, to read and learn from (builds offline)")))?;
    out.text("</td></tr>\n      <tr><td><a href=\"/download/SHA256SUMS\">SHA256SUMS</a></td><td>")?;
    phs_put!(out, (req.tr("ตรวจว่าไฟล์ที่ได้ครบและไม่ถูกแก้", "Check that what you got is whole and unchanged")))?;
    out.text("</td></tr>\n    </table>\n\n    <h2>")?;
    phs_put!(out, (req.tr("Windows: เครื่องที่เขียนเว็บ", "Windows: where you write")))?;
    out.text("</h2>\n    <ol>\n")?;
    if req.lang() == "th" {
    out.text("      <li>ติดตั้ง Rust จาก <a href=\"https://rustup.rs\">rustup.rs</a> (ยอมให้ติดตั้ง Build Tools ของ C++ ตามที่มันเสนอ)</li>\n      <li>แตก zip ไว้ที่ใดก็ได้ เช่น <code>C:\\phs</code> แล้วใส่โฟลเดอร์นั้นใน PATH (โฟลเดอร์ <code>src</code> ข้าง <code>phs.exe</code> ต้องอยู่ด้วย)</li>\n      <li>เปิด PowerShell ใหม่ แล้วสร้างเว็บแรก:</li>\n")?;
    } else if req.lang() == "en" {
    out.text("      <li>Install Rust from <a href=\"https://rustup.rs\">rustup.rs</a> (let it install the C++ Build Tools it offers)</li>\n      <li>Unzip anywhere, say <code>C:\\phs</code>, and put that folder in PATH (keep the <code>src</code> folder beside <code>phs.exe</code>)</li>\n      <li>Open a new PowerShell and make a first site:</li>\n")?;
    }
    out.text("    </ol>\n<pre><code>phs new ")?;
    phs_put!(out, (req.tr("ร้าน", "shop")))?;
    out.text("\ncd ")?;
    phs_put!(out, (req.tr("ร้าน", "shop")))?;
    out.text("\nphs dev        # ")?;
    phs_put!(out, (req.tr("เปิด", "open")))?;
    out.text(" http://127.0.0.1:8080</code></pre>\n\n    <h2>")?;
    phs_put!(out, (req.tr("Linux: เซิร์ฟเวอร์", "Linux: the server")))?;
    out.text("</h2>\n")?;
    if req.lang() == "th" {
    out.text("    <p>ด้วย root: ใส่ <code>phs</code> ที่ <code>/usr/local/bin</code> ต้นฉบับที่ <code>/usr/local/share/phs/src</code> สร้างผู้ใช้ <code>phs</code>\n    โฟลเดอร์ <code>/etc/phs</code>, <code>/var/lib/phs</code>, <code>/var/log/phs</code> และบริการ (systemd หรือ OpenRC) รันซ้ำด้วยชุดใหม่ได้ทุกเมื่อ ค่าที่ตั้งไว้ไม่ถูกเขียนทับ</p>\n")?;
    } else if req.lang() == "en" {
    out.text("    <p>As root: <code>phs</code> goes to <code>/usr/local/bin</code>, the source to <code>/usr/local/share/phs/src</code>, and it makes the user <code>phs</code>,\n    the folders <code>/etc/phs</code>, <code>/var/lib/phs</code>, <code>/var/log/phs</code> and the service (systemd or OpenRC). Run it again with a newer package any time: your settings are never written over.</p>\n")?;
    }
    out.text("<pre><code>sha256sum -c SHA256SUMS --ignore-missing   # ")?;
    phs_put!(out, (req.tr("ตรวจไฟล์ก่อน (ในโฟลเดอร์ที่ดาวน์โหลด)", "check the files first (in the download folder)")))?;
    out.text("\ntar xzf phs-")?;
    phs_put!(out, ( v ))?;
    out.text("-linux-x86_64.tar.gz\ncd phs-")?;
    phs_put!(out, ( v ))?;
    out.text("-linux-x86_64\nsudo sh install.sh</code></pre>\n")?;
    if req.lang() == "th" {
    out.text("    <p>ไม่ใช้ root (<code>sh install.sh</code>) ได้ <code>~/.local/bin/phs</code> ไว้เขียนเว็บบน Linux ด้วย <code>phs new</code> และ <code>phs dev</code>;\n    ถอนด้วย <code>sh install.sh --uninstall</code> (เว็บและข้อมูลยังอยู่) หรือ <code>--uninstall --purge</code> (เอาออกหมด)\n    ต่อจากนี้: <a href=\"/manual/install\">หน้าติดตั้งของคู่มือ</a> บอกการห่อเว็บขึ้นเซิร์ฟเวอร์ และ nginx หรือ Apache ด้านหน้า (HTTPS)</p>\n")?;
    } else if req.lang() == "en" {
    out.text("    <p>Without root (<code>sh install.sh</code>) you get <code>~/.local/bin/phs</code>, to write sites on Linux with <code>phs new</code> and <code>phs dev</code>.\n    Remove it with <code>sh install.sh --uninstall</code> (sites and data stay) or <code>--uninstall --purge</code> (all gone).\n    Next: the <a href=\"/manual/install\">manual's install page</a> tells how to pack a site for the server, with nginx or Apache in front (HTTPS).</p>\n")?;
    }
    out.text("\n    <h2>")?;
    phs_put!(out, (req.tr("ใบอนุญาต", "Licence")))?;
    out.text("</h2>\n")?;
    if req.lang() == "th" {
    out.text("    <p>ใบอนุญาตไผ่ 1.1: ใช้ฟรี ของที่คุณสร้างด้วย PHS เป็นของคุณ ขายได้ ไฟล์ที่ดาวน์โหลดจากหน้านี้แจกต่อได้โดยไม่แก้ ต้นฉบับเปิดให้อ่านและเรียน\n    การแก้ตัว PHS เองแล้วแจกต้องได้รับอนุญาต ลายเซ็นท้ายหน้าของ PHS คงอยู่ทุกหน้า (อ่านทั้งฉบับใน <code>LICENSE</code> ที่มากับทุกชุด)</p>\n")?;
    } else if req.lang() == "en" {
    out.text("    <p>The Phai License 1.1: free to use; what you make with PHS is yours, to sell too. The files on this page may be passed on unchanged; the source is open to read and learn from.\n    Changing PHS itself and giving it out needs permission. PHS's signature stays at the end of every page (read it all in the <code>LICENSE</code> in every package).</p>\n")?;
    }
    out.text("  </div>\n</section>\n")?;
    out.text("</main>\n")?;
    crate::phs_site::part_2_foot_part::render(req, out)?;
    out.text("\n")?;
    out.sign()?;
    out.text("</body>\n</html>\n")?;
    Ok(())
}
