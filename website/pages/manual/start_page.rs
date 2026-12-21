// Written by phs from pages/manual/start.phs and layouts/manual.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::prelude::*;

pub fn render(req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
     let title = req.tr("ภาษาไผ่คืออะไร", "What is PHS"); 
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
    phs_put!(out, (req.tr("ภาษาไผ่คืออะไร", "What is PHS")))?;
    out.text("</h1>\n<p class=\"lead\">")?;
    phs_put!(out, (req.tr("ภาษาสำหรับทำเว็บฝั่งเซิร์ฟเวอร์ เขียนง่ายแบบหน้าเว็บ แต่ทำงานเป็นโปรแกรม Rust", "A language for the server side of the web: you write it as easily as a web page, and it runs as a Rust program.")))?;
    out.text("</p>\n\n<h2>")?;
    phs_put!(out, (req.tr("หนึ่งไฟล์คือหนึ่งหน้า", "One file is one page")))?;
    out.text("</h2>\n")?;
    if req.lang() == "th" {
    out.text("<p>เขียนแบบที่คนทำเว็บคุ้นเคย: ไฟล์ <code>pages/shop.phs</code> คือหน้า <code>/shop</code> ข้างในเป็น HTML ธรรมดา\nตรงไหนอยากแสดงค่าก็ใส่ <code>&lt;?= ค่า ?&gt;</code> แก้ไฟล์แล้วบันทึก เบราว์เซอร์รีเฟรชให้เอง</p>\n<p>ก่อนขึ้นเว็บ ทุกหน้าถูกแปลงเป็นโค้ด Rust แล้ว <b>compile</b> เป็นโปรแกรมเดียว จึงได้สามอย่าง:</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>You write the way web people already know: the file <code>pages/shop.phs</code> is the page <code>/shop</code>, and inside it is plain HTML.\nWherever you want to show a value, put <code>&lt;?= value ?&gt;</code>. Edit the file, save, and the browser refreshes by itself.</p>\n<p>Before the site goes live, every page is turned into Rust code and <b>compiled</b> into one program. That gives you three things:</p>\n")?;
    }
    out.text("<table>\n  <tr><th>")?;
    phs_put!(out, (req.tr("ได้อะไร", "What you get")))?;
    out.text("</th><th>")?;
    phs_put!(out, (req.tr("เพราะอะไร", "Why")))?;
    out.text("</th></tr>\n")?;
    if req.lang() == "th" {
    out.text("  <tr><td><b>ผิดตรงไหน รู้ตั้งแต่ build</b></td><td>พิมพ์ชื่อตัวแปรผิด ลืมกรณีไม่มีข้อมูล ส่งชนิดผิด compiler ไม่ยอมสร้างโปรแกรม และบอกไฟล์กับบรรทัดใน <code>.phs</code> ที่คุณเขียน คนใช้เว็บจึงไม่เจอหน้าขาวกลางคัน</td></tr>\n  <tr><td><b>เร็ว</b></td><td>ไม่มีการแปลภาษาตอนมีคนเปิดหน้า บนเซิร์ฟเวอร์ Linux 4 core หน้าสินค้า 100 แถวตอบได้ราว 16,000 หน้าต่อวินาที หน้าที่อ่านฐานข้อมูลทุกคำขอราว 37,000 หน้าต่อวินาที ใช้หน่วยความจำราว 2 ถึง 6 MB</td></tr>\n  <tr><td><b>ปลอดภัยโดยไม่ต้องจำ</b></td><td>ทุกค่าถูก escape ตามที่ที่มันอยู่ ทุกฟอร์มมีตัวกัน CSRF และบน Linux แต่ละเว็บอยู่ในกำแพงของตัวเอง</td></tr>\n")?;
    } else if req.lang() == "en" {
    out.text("  <tr><td><b>Mistakes found at build time</b></td><td>A misspelt variable, a forgotten no-data case, a wrong type: the compiler will not make the program, and it names the file and line in the <code>.phs</code> you wrote. So visitors never meet a blank page halfway.</td></tr>\n  <tr><td><b>Fast</b></td><td>Nothing is interpreted when someone opens a page. On a 4-core Linux server a page of 100 products answers about 16,000 times a second, and a page that reads its database on every request about 37,000, in 2 to 6 MB of memory.</td></tr>\n  <tr><td><b>Safe without remembering to be</b></td><td>Every value is escaped for the place it is in, every form has a CSRF guard, and on Linux each site lives behind its own wall.</td></tr>\n")?;
    }
    out.text("</table>\n\n<h2>")?;
    phs_put!(out, (req.tr("ไฟล์ของเว็บหนึ่งเว็บ", "The files of one site")))?;
    out.text("</h2>\n<pre><code>")?;
    phs_put!(out, (req.tr("ร้านของฉัน", "my-shop")))?;
    out.text("/\n├── Cargo.toml            ← ")?;
    phs_put!(out, (req.tr("ชื่อเว็บ และไลบรารีที่ใช้", "the site's name and the libraries it uses")))?;
    out.text("\n├── pages/                ← ")?;
    phs_put!(out, (req.tr("ที่อยู่ของไฟล์ คือที่อยู่ของหน้า", "a file's path is the page's address")))?;
    out.text("\n│   ├── index.phs         ← /\n│   ├── index.rs          ← ")?;
    phs_put!(out, (req.tr("งานคิดของหน้า / (ดึงข้อมูล รับฟอร์ม)", "the logic of / (fetch data, take forms)")))?;
    out.text("\n│   └── product/\n│       ├── [id].phs      ← /product/42  (")?;
    phs_put!(out, (req.tr("req.param(\"id\") ได้ \"42\"", "req.param(\"id\") gives \"42\"")))?;
    out.text(")\n│       └── [id].rs\n├── layouts/main.phs      ← ")?;
    phs_put!(out, (req.tr("โครงที่ทุกหน้าใช้ร่วมกัน", "the frame every page shares")))?;
    out.text("\n├── parts/                ← ")?;
    phs_put!(out, (req.tr("ชิ้นส่วนที่ใช้ซ้ำ (การ์ดสินค้า ฯลฯ)", "pieces used again (a product card, ...)")))?;
    out.text("\n├── public/               ← ")?;
    phs_put!(out, (req.tr("css รูป ไฟล์ที่ส่งตรง", "css, images, files sent as they are")))?;
    out.text("\n└── src/site.rs           ← ")?;
    phs_put!(out, (req.tr("ฟังก์ชันและข้อมูลที่ทุกหน้าเห็น", "functions and data every page sees")))?;
    out.text("</code></pre>\n")?;
    if req.lang() == "th" {
    out.text("<p>ไฟล์ที่ลงท้าย <code>_page.rs</code> และ <code>src/phs_site.rs</code> phs เขียนให้ตอน build อย่าแก้เอง (เหมือน <code>_ui.rs</code> ของฟอร์มในสตูดิโอไผ่)</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>Files ending in <code>_page.rs</code>, and <code>src/phs_site.rs</code>, are written by phs at build time: don't edit them (as with a Phai Studio form's <code>_ui.rs</code>).</p>\n")?;
    }
    out.text("\n<h2>")?;
    phs_put!(out, (req.tr("แท็กทั้งหมด", "All the tags")))?;
    out.text("</h2>\n<table>\n  <tr><th>")?;
    phs_put!(out, (req.tr("แท็ก", "Tag")))?;
    out.text("</th><th>")?;
    phs_put!(out, (req.tr("ทำอะไร", "What it does")))?;
    out.text("</th></tr>\n")?;
    if req.lang() == "th" {
    out.text("  <tr><td><code>&lt;?= ค่า ?&gt;</code></td><td>แสดงค่า escape ให้เสมอตามที่ที่มันอยู่ (ข้อความ, attribute, URL, ใน <code>&lt;script&gt;</code>)</td></tr>\n  <tr><td><code>&lt;?phs ... ?&gt;</code></td><td><code>if</code>, <code>for</code>, <code>match</code>, <code>let</code> เขียนแบบ Rust มีปีกกาเปิดปิด</td></tr>\n  <tr><td><code>&lt;?part \"card\" p ?&gt;</code></td><td>ใส่ชิ้นส่วน <code>parts/card.phs</code></td></tr>\n  <tr><td><code>&lt;?raw html ?&gt;</code></td><td>HTML ที่เชื่อได้ (ค่าชนิด <code>Html</code> เท่านั้น)</td></tr>\n  <tr><td><code>&lt;?# ... ?&gt;</code></td><td>หมายเหตุ ไม่ส่งไปถึงเบราว์เซอร์</td></tr>\n  <tr><td><code>&lt;?debug ค่า ?&gt;</code></td><td>แสดงค่าเฉพาะตอน <code>phs dev</code></td></tr>\n  <tr><td><code>&lt;?slot ?&gt;</code></td><td>ใน layout เท่านั้น: ที่ที่เนื้อหาของหน้าลง</td></tr>\n")?;
    } else if req.lang() == "en" {
    out.text("  <tr><td><code>&lt;?= value ?&gt;</code></td><td>Shows a value, always escaped for the place it is in (text, attribute, URL, inside <code>&lt;script&gt;</code>)</td></tr>\n  <tr><td><code>&lt;?phs ... ?&gt;</code></td><td><code>if</code>, <code>for</code>, <code>match</code>, <code>let</code>, written as Rust, with opening and closing braces</td></tr>\n  <tr><td><code>&lt;?part \"card\" p ?&gt;</code></td><td>Puts in the piece <code>parts/card.phs</code></td></tr>\n  <tr><td><code>&lt;?raw html ?&gt;</code></td><td>Trusted HTML (values of type <code>Html</code> only)</td></tr>\n  <tr><td><code>&lt;?# ... ?&gt;</code></td><td>A note, never sent to the browser</td></tr>\n  <tr><td><code>&lt;?debug value ?&gt;</code></td><td>Shows a value only under <code>phs dev</code></td></tr>\n  <tr><td><code>&lt;?slot ?&gt;</code></td><td>In a layout only: where the page's content goes</td></tr>\n")?;
    }
    out.text("</table>\n")?;
    if req.lang() == "th" {
    out.text("<div class=\"note\">ในหน้า <code>.phs</code> เขียน <code>fn</code>, <code>mut</code>, <code>loop</code> หรือเรียกฐานข้อมูลไม่ได้ ตั้งใจให้เป็นแบบนี้: หน้าแค่แสดงค่า งานคิดอยู่ใน <code>.rs</code>\nหน้าจึงอ่านง่าย และไม่มีทางเผลอยิง SQL ทีละแถวในลูป</div>\n")?;
    } else if req.lang() == "en" {
    out.text("<div class=\"note\">A <code>.phs</code> page cannot have <code>fn</code>, <code>mut</code>, <code>loop</code>, or call the database. That is on purpose: a page only shows values, and the logic lives in the <code>.rs</code>.\nSo pages stay easy to read, and there is no way to slip into sending SQL one row at a time inside a loop.</div>\n")?;
    }
    out.text("\n<h2>")?;
    phs_put!(out, (req.tr("เครื่องมือ", "The tool")))?;
    out.text(" <code>phs</code></h2>\n<table>\n  <tr><th>")?;
    phs_put!(out, (req.tr("คำสั่ง", "Command")))?;
    out.text("</th><th>")?;
    phs_put!(out, (req.tr("ทำอะไร", "What it does")))?;
    out.text("</th></tr>\n  <tr><td><code>phs new ")?;
    phs_put!(out, (req.tr("ชื่อ", "name")))?;
    out.text("</code></td><td>")?;
    phs_put!(out, (req.tr("สร้างเว็บใหม่", "Makes a new site")))?;
    out.text("</td></tr>\n  <tr><td><code>phs dev</code></td><td>")?;
    phs_put!(out, (req.tr("รันที่ http://127.0.0.1:8080 แก้ไฟล์แล้ว build และรีเฟรชให้เอง", "Runs at http://127.0.0.1:8080; edit a file and it builds and refreshes by itself")
))?;
    out.text("</td></tr>\n  <tr><td><code>phs check</code></td><td>")?;
    phs_put!(out, (req.tr("ตรวจหน้าอย่างเดียว ไม่ build", "Checks the pages only, no build")))?;
    out.text("</td></tr>\n  <tr><td><code>phs audit</code></td><td>")?;
    phs_put!(out, (req.tr("ตรวจโค้ดของเว็บหาสิ่งที่ไม่ปลอดภัย (เช่น SQL ที่ต่อสตริงเอง)", "Looks through the site's code for unsafe things (such as SQL built by joining strings)")))?;
    out.text("</td></tr>\n  <tr><td><code>phs build --release</code></td><td>")?;
    phs_put!(out, (req.tr("build เป็นโปรแกรมสำหรับขึ้นเซิร์ฟเวอร์", "Builds the program for the server")))?;
    out.text("</td></tr>\n  <tr><td><code>phs pack --sign ")?;
    phs_put!(out, (req.tr("กุญแจ", "key")))?;
    out.text(".key</code></td><td>")?;
    phs_put!(out, (req.tr("ห่อทั้งเว็บเป็นไฟล์", "Packs the whole site into one")))?;
    out.text(" <code>.phsa</code> ")?;
    phs_put!(out, (req.tr("ไฟล์เดียว พร้อมลายเซ็น", "file, signed")))?;
    out.text("</td></tr>\n  <tr><td><code>phs serve</code></td><td>")?;
    phs_put!(out, (req.tr("บนเซิร์ฟเวอร์: รันทุกเว็บของเครื่อง สลับรุ่นใหม่โดยคนใช้ไม่หลุด", "On the server: runs every site on the machine, and swaps in new versions without dropping visitors")))?;
    out.text("</td></tr>\n  <tr><td><code>phs bench URL</code></td><td>")?;
    phs_put!(out, (req.tr("วัดความเร็วด้วยตัวเอง", "Measures speed for you")))?;
    out.text("</td></tr>\n</table>\n\n<h2>")?;
    phs_put!(out, (req.tr("บรรทัดท้ายหน้า", "The line at the end of each page")))?;
    out.text("</h2>\n")?;
    if req.lang() == "th" {
    out.text("<p>ทุกหน้าของเว็บใหม่มีบรรทัดเล็ก ๆ ท้ายหน้า \"หน้านี้ PHS สร้างใน X มิลลิวินาที · วัดอย่างไร\" เป็นค่าตั้งต้นของ PHS ไม่ใช่เงื่อนไขของใบอนุญาต\nใส่ <code>&lt;?sign ?&gt;</code> ในหน้าหรือ layout เพื่อวางมันตรงที่ต้องการ (เช่นใน footer) หรือปิดทั้งเว็บใน <code>Cargo.toml</code> แล้ว build ใหม่:</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>Every page of a new site has a small line at its end, \"This page was made by PHS in X ms · how it is measured\". It is PHS's default, not a term of the licence.\nPut <code>&lt;?sign ?&gt;</code> in a page or layout to place it where you want (in a footer, say), or switch it off for the whole site in <code>Cargo.toml</code> and build again:</p>\n")?;
    }
    out.text("<pre><code>[package.metadata.phs]\nsignature = false</code></pre>\n\n")?;
    if req.lang() == "th" {
    out.text("<div class=\"try\">อ่านหน้า <a href=\"/manual/install\">ติดตั้ง</a> แล้วพิมพ์ <code>phs new ลองดู</code>, <code>cd ลองดู</code>, <code>phs dev</code> เปิด http://127.0.0.1:8080 แก้ข้อความใน <code>pages/index.phs</code> แล้วดูเบราว์เซอร์เปลี่ยนเอง</div>\n")?;
    } else if req.lang() == "en" {
    out.text("<div class=\"try\">Read <a href=\"/manual/install\">Install</a>, then type <code>phs new try</code>, <code>cd try</code>, <code>phs dev</code>. Open http://127.0.0.1:8080, change some text in <code>pages/index.phs</code>, and watch the browser change by itself.</div>\n")?;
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
