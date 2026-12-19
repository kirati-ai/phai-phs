// Written by phs from pages/index.phs and layouts/main.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::prelude::*;

pub fn render(req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
     let title = req.tr("ภาษาไผ่ · PHS: เขียนเว็บง่าย ทำงานเป็น Rust", "PHS: write the web simply, run it as Rust"); 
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
    { let part: &crate::phs_site::part_4_top::Part = &( "main" ); crate::phs_site::part_4_top_part::render(part, req, out)?; }
    out.text("\n<main>\n")?;
    out.text("<section class=\"hero\">\n  <div class=\"wrap hero-grid\">\n    <div>\n      <span class=\"label\">")?;
    phs_put!(out, (req.tr("วิทยาทาน · ฟรี · ภาษาไทยก่อน", "A gift · free · Thai first")))?;
    out.text("</span>\n      <h1>")?;
    phs_put!(out, (req.tr("เขียนเว็บง่าย", "Write the web simply")))?;
    out.text("<br><em>")?;
    phs_put!(out, (req.tr("ทำงานเป็น Rust", "run it as Rust")))?;
    out.text("</em></h1>\n")?;
    if req.lang() == "th" {
    out.text("      <p class=\"lead\">ภาษาไผ่ · PHS ให้คุณเขียนหน้าเว็บเป็น HTML ที่มีโค้ดแทรกอยู่ ไฟล์ละหน้า แบบที่คนทำเว็บคุ้นมือ\n      ก่อนขึ้นเว็บ ทุกหน้าถูกแปลงเป็น Rust แล้วรวมเป็นโปรแกรมเดียว เร็ว ผิดตรงไหนรู้ตั้งแต่ build และปลอดภัยโดยไม่ต้องจำ</p>\n")?;
    } else if req.lang() == "en" {
    out.text("      <p class=\"lead\">PHS lets you write web pages as HTML with code inside, one file a page, the way web makers are used to.\n      Before the site goes up, every page is turned into Rust and built into one program: fast, every mistake found at build time, and safe without having to remember how.</p>\n")?;
    }
    out.text("      <div class=\"cta\">\n        <a class=\"btn\" href=\"/download\">")?;
    phs_put!(out, (req.tr("ดาวน์โหลด", "Download")))?;
    out.text(" ")?;
    phs_put!(out, ( version().0 ))?;
    out.text("</a>\n        <a class=\"btn ghost\" href=\"/manual/start\">")?;
    phs_put!(out, (req.tr("เริ่มเลย", "Start")))?;
    out.text("</a>\n        <a class=\"btn ghost\" href=\"/manual\">")?;
    phs_put!(out, (req.tr("อ่านคู่มือ", "Read the manual")))?;
    out.text("</a>\n        <a class=\"btn ghost\" href=\"")?;
    phs_put_url!(out, ( SOURCE ))?;
    out.text("\">")?;
    phs_put!(out, (req.tr("ซอร์สโค้ด", "Source")))?;
    out.text("</a>\n      </div>\n      <p class=\"tested\">")?;
    phs_put!(out, (req.tr("รุ่นทดสอบ", "Test version")))?;
    out.text(" ")?;
    phs_put!(out, ( version().0 ))?;
    out.text(" · ")?;
    phs_put!(out, (req.tr("ยังไม่ออกรุ่นจริง", "not released yet")))?;
    out.text(" · <a href=\"/changes\">")?;
    phs_put!(out, (req.tr("ดูว่าเปลี่ยนอะไรไปบ้าง", "see what has changed")))?;
    out.text("</a></p>\n    </div>\n    <div class=\"hero-art\">\n      <img class=\"hero-logo\" src=\"")?;
    phs_put_url!(out, ( BUILD.asset("/logo-3d.svg") ))?;
    out.text("\" alt=\"")?;
    phs_put!(out, (req.tr("โลโก้ภาษาไผ่ · PHS", "The PHS logo")))?;
    out.text("\" width=\"428\" height=\"230\">\n    </div>\n  </div>\n</section>\n\n<section id=\"install\" class=\"band install\">\n  <div class=\"wrap\">\n    <span class=\"label\">")?;
    phs_put!(out, (req.tr("ติดตั้ง", "Install")))?;
    out.text("</span>\n    <h2>")?;
    phs_put!(out, (req.tr("ติดตั้งภาษาไผ่", "Install PHS")))?;
    out.text("</h2>\n")?;
    if req.lang() == "th" {
    out.text("    <p class=\"sub\">เครื่องที่เขียนเว็บใช้ Windows หรือ Linux ก็ได้ ส่วนเซิร์ฟเวอร์ที่เปิดเว็บให้คนเข้าเป็น Linux\n    ดาวน์โหลดชุดของเครื่องคุณจาก<a href=\"/download\">หน้าดาวน์โหลด</a> แล้วทำตามขั้นข้างล่าง (ละเอียดใน<a href=\"/manual/install\">หน้าติดตั้งของคู่มือ</a>)</p>\n")?;
    } else if req.lang() == "en" {
    out.text("    <p class=\"sub\">The machine you write on can run Windows or Linux; the server that opens the site to people runs Linux.\n    Get the package for your machine from the <a href=\"/download\">download page</a>, then follow the steps below (in full on the <a href=\"/manual/install\">manual's install page</a>).</p>\n")?;
    }
    out.text("    <div class=\"grid g2 os\">\n      <div class=\"card os-card\">\n        <div class=\"os-head\"><svg class=\"os-ic\" viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"M3 5.5 10.5 4.5v7H3zM12 4.3 21 3v8.5h-9zM3 12.5h7.5v7L3 18.5zM12 12.5h9V21l-9-1.3z\"/></svg><b>")?;
    phs_put!(out, (req.tr("Windows · เครื่องที่เขียน", "Windows · where you write")))?;
    out.text("</b></div>\n        <ol class=\"os-steps\">\n")?;
    if req.lang() == "th" {
    out.text("          <li>ติดตั้ง Rust จาก <b>rustup.rs</b> (ยอมให้ติดตั้ง Build Tools ของ C++ ตามที่มันเสนอ)</li>\n          <li><a href=\"/download\">ดาวน์โหลด</a> zip ของ Windows แตกไว้ แล้วใส่โฟลเดอร์นั้นไว้ใน PATH</li>\n          <li>สร้างเว็บแรกแล้วเปิดดู</li>\n")?;
    } else if req.lang() == "en" {
    out.text("          <li>Install Rust from <b>rustup.rs</b> (let it install the C++ Build Tools it offers)</li>\n          <li><a href=\"/download\">Download</a> the Windows zip, unzip it and put that folder in PATH</li>\n          <li>Make a first site and open it</li>\n")?;
    }
    out.text("        </ol>\n        <div class=\"code-win\"><div class=\"code-bar\"><i></i><i></i><i></i><span>PowerShell</span></div>\n<pre><code>phs new ")?;
    phs_put!(out, (req.tr("ร้าน", "shop")))?;
    out.text("\ncd ")?;
    phs_put!(out, (req.tr("ร้าน", "shop")))?;
    out.text("\nphs dev        <span class=\"c\"># ")?;
    phs_put!(out, (req.tr("เปิด", "open")))?;
    out.text(" http://127.0.0.1:8080</span></code></pre></div>\n        <p class=\"os-note\">")?;
    phs_put!(out, (req.tr("มี XAMPP, DesktopServer หรือ Apache ตัวอื่นอยู่แล้ว: เว็บภาษาไผ่ใช้ร่วมกับเว็บ PHP เดิมได้ และ Apache เปิดปิดให้เอง", "Already have XAMPP, DesktopServer or another Apache: a PHS site lives beside the PHP sites there, and Apache starts and stops it.")))?;
    out.text(" <a href=\"/manual/windows\">")?;
    phs_put!(out, (req.tr("ดูวิธี", "See how")))?;
    out.text("</a></p>\n      </div>\n      <div class=\"card os-card\">\n        <div class=\"os-head\"><svg class=\"os-ic\" viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"M5 4h14v12H5zM9 20h6M12 16v4\"/></svg><b>")?;
    phs_put!(out, (req.tr("Linux · เซิร์ฟเวอร์", "Linux · the server")))?;
    out.text("</b></div>\n        <ol class=\"os-steps\">\n")?;
    if req.lang() == "th" {
    out.text("          <li><a href=\"/download\">ดาวน์โหลด</a>ชุดของ Linux แตกแล้วติดตั้ง: ใส่ <code>phs</code> ใน /usr/local/bin สร้างผู้ใช้ phs และบริการให้ (systemd หรือ OpenRC)</li>\n          <li>บนเครื่องที่เขียน ห่อเว็บพร้อมลายเซ็น แล้วคัดลอกขึ้นไป</li>\n          <li>ตั้ง nginx หรือ Apache ส่งต่อมาที่เว็บ เว็บรุ่นใหม่สลับเองโดยคนใช้ไม่หลุด</li>\n")?;
    } else if req.lang() == "en" {
    out.text("          <li><a href=\"/download\">Download</a> the Linux package, unpack and install it: <code>phs</code> goes in /usr/local/bin, with the user phs and its service (systemd or OpenRC)</li>\n          <li>On the machine you write on, pack the site with your signature and copy it up</li>\n          <li>Set nginx or Apache to pass requests to the site; a new version swaps in without dropping anyone</li>\n")?;
    }
    out.text("        </ol>\n        <div class=\"code-win\"><div class=\"code-bar\"><i></i><i></i><i></i><span>bash</span></div>\n<pre><code>tar xzf phs-")?;
    phs_put!(out, ( version().0 ))?;
    out.text("-linux-x86_64.tar.gz && cd phs-")?;
    phs_put!(out, ( version().0 ))?;
    out.text("-linux-x86_64\nsudo sh install.sh\nphs pack --target x86_64-unknown-linux-musl --sign ")?;
    phs_put!(out, (req.tr("ร้าน", "shop")))?;
    out.text(".key\n<span class=\"c\"># ")?;
    phs_put!(out, (req.tr("บนเซิร์ฟเวอร์", "on the server")))?;
    out.text("</span>\nsudo cp ")?;
    phs_put!(out, (req.tr("ร้าน", "shop")))?;
    out.text(".phsa /var/lib/phs/sites/</code></pre></div>\n        <p class=\"os-note\">")?;
    phs_put!(out, (req.tr("ใช้ได้ทั้ง Debian, Ubuntu, RHEL, Alpine และ Arch เว็บนี้เองก็รันแบบนี้", "Works on Debian, Ubuntu, RHEL, Alpine and Arch. This site runs this way itself.")))?;
    out.text("</p>\n      </div>\n    </div>\n  </div>\n</section>\n\n<section id=\"what\" class=\"band\">\n  <div class=\"wrap\">\n    <span class=\"label\">")?;
    phs_put!(out, (req.tr("คืออะไร", "What it is")))?;
    out.text("</span>\n    <h2>")?;
    phs_put!(out, (req.tr("หนึ่งไฟล์คือหนึ่งหน้า", "One file is one page")))?;
    out.text("</h2>\n    <div class=\"what\">\n      <div>\n")?;
    if req.lang() == "th" {
    out.text("        <p class=\"sub\">ไฟล์ <code>pages/shop.phs</code> คือหน้า <code>/shop</code> ข้างในเป็น HTML ตรงไหนอยากแสดงค่าก็ใส่ <code>&lt;?= ค่า ?&gt;</code>\n    งานคิดของหน้า (ดึงข้อมูล รับฟอร์ม) อยู่ในไฟล์ <code>.rs</code> ข้างกัน หน้าจึงอ่านง่าย</p>\n        <p class=\"sub\">ไม่ต้องเรียนภาษาใหม่ทั้งภาษา: แท็กมีแค่ไม่กี่ตัว ส่วนที่เป็น Rust คือ if, for และการเรียกฟังก์ชัน ที่เหลือเป็น HTML ที่คุณรู้จักอยู่แล้ว</p>\n        <p class=\"sub\">เว็บสองภาษาก็อยู่ในไฟล์เดียวกัน: <code>&lt;?t \"ไทย\" | \"English\" ?&gt;</code> สำหรับคำสั้น และ <code>&lt;?th ?&gt; … &lt;?en ?&gt; … &lt;?/lang ?&gt;</code> สำหรับย่อหน้า หน้านี้เองก็เขียนแบบนี้</p>\n")?;
    } else if req.lang() == "en" {
    out.text("        <p class=\"sub\">The file <code>pages/shop.phs</code> is the page <code>/shop</code>. Inside is HTML; wherever a value should show, write <code>&lt;?= value ?&gt;</code>.\n    The page's thinking (fetching data, taking a form) sits in the <code>.rs</code> file beside it, so the page stays easy to read.</p>\n        <p class=\"sub\">No whole new language to learn: there are only a few tags, the Rust in them is if, for and calling functions, and the rest is the HTML you already know.</p>\n        <p class=\"sub\">A site in two languages stays in the same files: <code>&lt;?t \"ไทย\" | \"English\" ?&gt;</code> for a few words and <code>&lt;?th ?&gt; … &lt;?en ?&gt; … &lt;?/lang ?&gt;</code> for paragraphs. This page is written that way.</p>\n")?;
    }
    out.text("        <a class=\"btn ghost\" href=\"/manual/start\">")?;
    phs_put!(out, (req.tr("ดูแท็กทั้งหมด", "See every tag")))?;
    out.text("</a>\n      </div>\n      <div class=\"code-win\" aria-label=\"")?;
    phs_put!(out, (req.tr("ตัวอย่างหน้า pages/shop.phs", "A page: pages/shop.phs")))?;
    out.text("\">\n        <div class=\"code-bar\"><i></i><i></i><i></i><span>pages/shop.phs</span></div>\n<pre><code><span class=\"t\">&lt;h1&gt;</span>")?;
    phs_put!(out, (req.tr("สินค้าทั้งหมด", "All products")))?;
    out.text("<span class=\"t\">&lt;/h1&gt;</span>\n<span class=\"k\">&lt;?phs</span> for p in &amp;page.products { <span class=\"k\">?&gt;</span>\n  <span class=\"t\">&lt;a</span> <span class=\"a\">href</span>=<span class=\"s\">\"/product/<span class=\"k\">&lt;?=</span> p.id <span class=\"k\">?&gt;</span>\"</span><span class=\"t\">&gt;</span>\n    <span class=\"k\">&lt;?=</span> p.name <span class=\"k\">?&gt;</span> · <span class=\"k\">&lt;?=</span> baht(p.price) <span class=\"k\">?&gt;</span>\n  <span class=\"t\">&lt;/a&gt;</span>\n<span class=\"k\">&lt;?phs</span> } <span class=\"k\">?&gt;</span></code></pre>\n      </div>\n    </div>\n    <div class=\"grid g3\">\n")?;
    if req.lang() == "th" {
    out.text("      <div class=\"card\"><span class=\"ic red\">1</span><b>ผิดตรงไหน รู้ตั้งแต่ build</b><span>พิมพ์ชื่อผิด ลืมกรณีไม่มีข้อมูล ส่งชนิดผิด compiler ไม่ยอมสร้างโปรแกรม และบอกบรรทัดในไฟล์ .phs ที่คุณเขียน คนใช้เว็บจึงไม่เจอหน้าพังกลางคัน</span></div>\n      <div class=\"card\"><span class=\"ic green\">2</span><b>เร็ว เบา</b><span>ไม่มีการแปลภาษาตอนมีคนเปิดหน้า บนเซิร์ฟเวอร์ Linux 4 core หน้าสินค้า 100 แถวตอบได้ราว 16,000 หน้าต่อวินาที หน้าที่อ่านฐานข้อมูลทุกคำขอราว 37,000 หน้าต่อวินาที ครึ่งหนึ่งตอบภายในไม่ถึง 1 มิลลิวินาที ใช้หน่วยความจำราว 2 ถึง 6 MB</span></div>\n      <div class=\"card\"><span class=\"ic red\">3</span><b>ปลอดภัยโดยไม่ต้องจำ</b><span>ทุกค่าถูก escape ตามที่ที่มันอยู่ ทุกฟอร์มมีตัวกัน CSRF และบน Linux แต่ละเว็บอยู่ในกำแพงของตัวเอง</span></div>\n")?;
    } else if req.lang() == "en" {
    out.text("      <div class=\"card\"><span class=\"ic red\">1</span><b>Mistakes found at build time</b><span>A name mistyped, a case with no data forgotten, a wrong type passed: the compiler will not make the program, and it names the line in the .phs file you wrote. People never meet a page that breaks halfway.</span></div>\n      <div class=\"card\"><span class=\"ic green\">2</span><b>Fast and light</b><span>Nothing is interpreted when someone opens a page. On a 4-core Linux server a page of 100 products answers about 16,000 times a second, and a page that reads its database on every request about 37,000; half of them in under a millisecond, in 2 to 6 MB of memory.</span></div>\n      <div class=\"card\"><span class=\"ic red\">3</span><b>Safe without remembering</b><span>Every value is escaped for the place it is in, every form carries a CSRF guard, and on Linux each site lives behind its own wall.</span></div>\n")?;
    }
    out.text("    </div>\n  </div>\n</section>\n\n<section id=\"studio\" class=\"band studio\">\n  <div class=\"wrap\">\n    <span class=\"label\">")?;
    phs_put!(out, (req.tr("สตูดิโอไผ่", "Phai Studio")))?;
    out.text("</span>\n    <h2>")?;
    phs_put!(out, (req.tr("ลากวางเป็นหน้าเว็บ ได้ออกมาเป็น PHS", "Drag and drop a web page, get PHS")))?;
    out.text("</h2>\n    <div class=\"what\">\n      <div>\n")?;
    if req.lang() == "th" {
    out.text("        <p class=\"sub\">ไม่อยากเริ่มจาก HTML ก็ได้ เปิดสตูดิโอไผ่ · Phai Studio แล้วลากปุ่ม ช่องกรอก และตารางลงบนหน้า แบบเดียวกับทำโปรแกรม Windows\n        กดบันทึก Studio เขียนหน้า <code>.phs</code> ให้เอง คุณเขียนแค่ว่าปุ่มไหนทำอะไร</p>\n        <ul class=\"ticks\">\n          <li><b>เริ่มมาก็ใช้ได้</b> เว็บใหม่มีปุ่ม ตาราง และฐานข้อมูลพร้อมแล้ว กด F5 เปิดดูได้เลย</li>\n          <li><b>ตารางผูกฐานข้อมูล</b> แบ่งหน้า เพิ่ม แก้ ลบแถวบนหน้าเว็บได้โดยไม่ต้องเขียนเอง</li>\n          <li><b>หน้าที่ได้เป็น HTML ธรรมดา</b> ใช้ได้บนมือถือ และไม่ต้องมี JavaScript</li>\n          <li><b>ฟรี</b> มีทั้ง Windows และ Linux</li>\n        </ul>\n")?;
    } else if req.lang() == "en" {
    out.text("        <p class=\"sub\">You need not start from HTML. Open Phai Studio and drag buttons, text boxes and tables onto the page, the way you would make a Windows program.\n        Press save and Studio writes the <code>.phs</code> page for you; you write only what each button does.</p>\n        <ul class=\"ticks\">\n          <li><b>Works from the start</b> A new site already has a button, a table and a database: press F5 to open it.</li>\n          <li><b>Tables bound to the database</b> Shown a page at a time, with rows added, changed and deleted on the web page, and no code for it.</li>\n          <li><b>Plain HTML pages</b> They work on a phone and need no JavaScript.</li>\n          <li><b>Free</b> For Windows and Linux.</li>\n        </ul>\n")?;
    }
    out.text("        <div class=\"cta\">\n          <a class=\"btn\" href=\"https://phai-studio.monrak.net/\">")?;
    phs_put!(out, (req.tr("โหลดสตูดิโอไผ่", "Get Phai Studio")))?;
    out.text("</a>\n          <a class=\"btn ghost\" href=\"/manual/studio\">")?;
    phs_put!(out, (req.tr("ทำหน้าแรก", "Make a first page")))?;
    out.text("</a>\n        </div>\n    <p class=\"sub\">")?;
    phs_put!(out, (req.tr("ชอบพิมพ์เองก็ได้เหมือนกัน: ใช้ Studio เป็นตัวแก้โค้ด หรือใช้ตัวแก้ตัวไหนก็ได้คู่กับ", "Prefer to type? Use Studio as a code editor, or any editor you like with")))?;
    out.text(" <code>phs dev</code> ")?;
    phs_put!(out, (req.tr("ทั้งสองแบบอยู่ในเว็บเดียวกันได้", "Both kinds of page live in one site.")))?;
    out.text("</p>\n    <div class=\"card php\">\n      <b>")?;
    phs_put!(out, (req.tr("มีเว็บ PHP อยู่แล้ว", "Already have a PHP site?")))?;
    out.text(" <span class=\"k fix\">")?;
    phs_put!(out, (req.tr("กำลังพัฒนา", "In development")))?;
    out.text("</span></b>\n      <span>")?;
    phs_put!(out, (req.tr("สตูดิโอไผ่มีตัวแปลงเว็บ PHP เป็น PHS ในเมนูเครื่องมือ มันอ่านเว็บเดิมอย่างเดียว ไม่แก้ แล้วเขียนเว็บใหม่พร้อมรายงานว่าจุดไหนต้องดูเอง ลองได้แล้ว แต่ยังไม่ครบทุกเว็บ", "Phai Studio has a converter from PHP to PHS in its Tools menu. It only reads your old site, never changes it, and writes a new one with a report of the places you need to look at. You can try it now; it does not handle every site yet.")))?;
    out.text("\n      <a href=\"/manual/studio#php\">")?;
    phs_put!(out, (req.tr("ดูวิธีแปลง", "How to convert")))?;
    out.text("</a></span>\n    </div>\n      </div>\n      ")?;
    crate::phs_site::part_3_shots_part::render(req, out)?;
    out.text("\n    </div>\n  </div>\n</section>\n\n<section class=\"band tint\">\n  <div class=\"wrap\">\n    <span class=\"label\">")?;
    phs_put!(out, (req.tr("ทำงานอย่างไร", "How it works")))?;
    out.text("</span>\n    <h2>")?;
    phs_put!(out, (req.tr("จากเครื่องที่เขียน ถึงเซิร์ฟเวอร์", "From where you write to the server")))?;
    out.text("</h2>\n    <ol class=\"steps\">\n      <li><code>phs new ")?;
    phs_put!(out, (req.tr("ร้าน", "shop")))?;
    out.text("</code><span>")?;
    phs_put!(out, (req.tr("สร้างเว็บใหม่ พร้อมหน้าแรก", "Makes a new site with its first page")))?;
    out.text("</span></li>\n      <li><code>phs dev</code><span>")?;
    phs_put!(out, (req.tr("เปิดดูที่เครื่องตัวเอง แก้ไฟล์แล้วบันทึก เบราว์เซอร์รีเฟรชให้เอง", "Opens it on your own machine; save a file and the browser reloads by itself")))?;
    out.text("</span></li>\n      <li><code>phs pack --sign</code><span>")?;
    phs_put!(out, (req.tr("ห่อทั้งเว็บเป็นไฟล์ .phsa ไฟล์เดียว พร้อมลายเซ็นของคุณ", "Packs the whole site into one .phsa file, with your signature")))?;
    out.text("</span></li>\n      <li><code>phs serve</code><span>")?;
    phs_put!(out, (req.tr("บนเซิร์ฟเวอร์ Linux: รันทุกเว็บของเครื่อง เปลี่ยนรุ่นใหม่โดยคนใช้ไม่หลุด", "On the Linux server: runs every site of the machine, swaps in new versions without dropping anyone")))?;
    out.text("</span></li>\n    </ol>\n    <p class=\"sub\">")?;
    phs_put!(out, (req.tr("เครื่องที่เขียนต้องมี Rust ส่วนเซิร์ฟเวอร์ไม่ต้องมีอะไรนอกจาก", "The machine you write on needs Rust; the server needs nothing but")))?;
    out.text(" <code>phs</code> ")?;
    phs_put!(out, (req.tr("ไฟล์เดียวกับไฟล์ของเว็บ ไม่มีตัวแปลภาษาให้ต้องอัปเดต", "(one file) and the site's file. No interpreter to keep updated.")))?;
    out.text("</p>\n  </div>\n</section>\n\n<section id=\"safe\" class=\"band\">\n  <div class=\"wrap\">\n    <span class=\"label\">")?;
    phs_put!(out, (req.tr("ความปลอดภัย", "Safety")))?;
    out.text("</span>\n    <h2>")?;
    phs_put!(out, (req.tr("ค่าเริ่มต้นที่ปลอดภัย ตั้งแต่บรรทัดแรก", "Safe defaults from the first line")))?;
    out.text("</h2>\n    <div class=\"grid g2 checks\">\n")?;
    if req.lang() == "th" {
    out.text("      <p><b>escape ตามที่</b>ข้อความ attribute URL และใน script แต่ละที่ escape คนละแบบ ภาษาไผ่รู้เองว่าค่าอยู่ที่ไหน</p>\n      <p><b>CSRF ทุกฟอร์ม</b>ใส่ให้เองทุก <code>&lt;form method=\"post\"&gt;</code> และตรวจทั้งหัวคำขอและตัวกันก่อนอ่านฟอร์ม</p>\n      <p><b>CSP ทุกหน้า</b>script วิ่งได้เฉพาะจากเว็บเองหรือที่มีรหัสของคำตอบนั้น</p>\n      <p><b>กำแพงต่อเว็บ</b>บน Linux แต่ละเว็บอ่านได้แค่ของตัวเอง เขียนได้แค่โฟลเดอร์ข้อมูลของมัน และเรียกโปรแกรมอื่นไม่ได้</p>\n      <p><b>phs audit</b>ตรวจโค้ดของเว็บหาสิ่งที่ไม่ปลอดภัย เช่น SQL ที่ต่อข้อความเอง</p>\n      <p><b>ลงนามทุกรุ่น</b>เซิร์ฟเวอร์รันเฉพาะไฟล์เว็บที่ลงนามด้วยกุญแจที่คุณให้ไว้</p>\n      <p><b>ทนการถล่ม</b>คนที่ส่งช้า ๆ ค้างไว้ หรือเปิดการเชื่อมต่อทีละมาก ๆ ถูกตัด เว็บยังตอบคนอื่นได้</p>\n      <p><b>ทดสอบด้วยการโจมตี</b>ทุกส่วนที่รับข้อมูลจากข้างนอกถูก fuzz และมีชุดโจมตีที่รู้จักเป็นเทสต์ประจำ</p>\n")?;
    } else if req.lang() == "en" {
    out.text("      <p><b>Escaped by place</b>Text, attributes, URLs and scripts each escape differently; PHS knows where each value is.</p>\n      <p><b>CSRF on every form</b>Added to every <code>&lt;form method=\"post\"&gt;</code> by itself, and both the request's headers and the guard are checked before the form is read.</p>\n      <p><b>CSP on every page</b>Scripts run only from the site itself or when they carry that answer's code.</p>\n      <p><b>A wall for each site</b>On Linux each site reads only its own files, writes only its data folder, and cannot run other programs.</p>\n      <p><b>phs audit</b>Reads the site's code for what is unsafe, such as SQL put together from text.</p>\n      <p><b>Every version signed</b>The server runs only site files signed with a key you gave it.</p>\n      <p><b>Stands a flood</b>Those who send slowly and hang on, or open many connections at once, are cut off; the site still answers everyone else.</p>\n      <p><b>Tested by attack</b>Every part that takes data from outside is fuzzed, and a set of known attacks runs as regular tests.</p>\n")?;
    }
    out.text("    </div>\n  </div>\n</section>\n\n<section id=\"db\" class=\"band tint\">\n  <div class=\"wrap\">\n    <span class=\"label\">")?;
    phs_put!(out, (req.tr("ฐานข้อมูล", "Databases")))?;
    out.text("</span>\n    <h2>")?;
    phs_put!(out, (req.tr("โค้ดชุดเดียว ต่อได้หลายฐาน", "One code, many databases")))?;
    out.text("</h2>\n")?;
    if req.lang() == "th" {
    out.text("    <p class=\"sub\">เริ่มที่ฐานข้อมูลไผ่ที่อยู่ในโปรแกรมเดียวกับเว็บ ไม่ต้องตั้งเซิร์ฟเวอร์ วันหลังย้ายไปฐานอื่นด้วยการเปลี่ยนที่อยู่ใน <code>PHS_DB</code> อย่างเดียว\n    ทุกฐานเก็บข้อความไทยและอังกฤษได้ครบ ทุกฐานในรายการนี้ทดสอบกับร้านตัวอย่างแล้ว (ชื่อสินค้าภาษาไทย) ยกเว้น Firebird</p>\n")?;
    } else if req.lang() == "en" {
    out.text("    <p class=\"sub\">Start with Phai SQL, which lives in the same program as the site: no server to set up. Later, move to another database by changing the address in <code>PHS_DB</code> alone.\n    Every database keeps Thai and English text whole, and every one listed here has been tested with the sample shop (Thai product names), except Firebird.</p>\n")?;
    }
    out.text("    <div class=\"chips\">\n")?;
     for d in DBS { 
    out.text("      <a href=\"")?;
    phs_put_url!(out, ( d.href ))?;
    out.text("\">")?;
    phs_put!(out, ( db_name_in(d, req.lang()) ))?;
    out.text("</a>\n")?;
     } 
    out.text("    </div>\n  </div>\n</section>\n\n<section class=\"band\">\n  <div class=\"wrap learn\">\n    <div>\n      <span class=\"label\">")?;
    phs_put!(out, (req.tr("เรียน", "Learn")))?;
    out.text("</span>\n      <h2>")?;
    phs_put!(out, (req.tr("ยังไม่เคยเขียน Rust ก็เริ่มได้", "Never written Rust? You can still start")))?;
    out.text("</h2>\n      <p class=\"sub\">")?;
    phs_put!(out, (req.tr("คู่มือภาษาไทยพาทำร้านแรกทีละขั้น และมีบทเรียน Rust 11 บท ตั้งแต่ตัวแปรจนถึงการจัดการข้อผิดพลาด", "The manual walks you through a first shop step by step, and has 11 Rust lessons, from variables to handling errors (the lessons are in Thai for now).")))?;
    out.text("</p>\n      <div class=\"cta\">\n        <a class=\"btn\" href=\"/manual/tutorial\">")?;
    phs_put!(out, (req.tr("ร้านแรก ทีละขั้น", "A first shop")))?;
    out.text("</a>\n        <a class=\"btn ghost\" href=\"/manual/rust-01\">")?;
    phs_put!(out, (req.tr("เรียน Rust", "Learn Rust")))?;
    out.text("</a>\n      </div>\n    </div>\n    <div class=\"card note\">\n      <b>")?;
    phs_put!(out, (req.tr("รุ่นทดสอบ", "Test version")))?;
    out.text(" ")?;
    phs_put!(out, ( version().0 ))?;
    out.text("</b>\n")?;
    if req.lang() == "th" {
    out.text("      <span>ยังไม่มีตัวติดตั้งสำเร็จรูป ตอนนี้ build จากต้นฉบับตาม<a href=\"/manual/install\">หน้าติดตั้ง</a> ทุกการเปลี่ยนแปลงและการแก้บั๊กบันทึกพร้อมวันที่ไว้ที่<a href=\"/changes\">ความเปลี่ยนแปลง</a></span>\n")?;
    } else if req.lang() == "en" {
    out.text("      <span>There is no ready installer yet: build it from source as the <a href=\"/manual/install\">install page</a> says. Every change and every fix is written down with its date in <a href=\"/changes\">Changes</a>.</span>\n")?;
    }
    out.text("    </div>\n  </div>\n</section>\n")?;
    out.text("</main>\n")?;
    crate::phs_site::part_2_foot_part::render(req, out)?;
    out.text("\n")?;
    out.sign()?;
    out.text("</body>\n</html>\n")?;
    Ok(())
}
