// Written by phs from pages/manual/studio.phs and layouts/manual.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::page_26_studio::*;
use crate::phs_site::prelude::*;

pub fn render(page: &Page, req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
    let Page { .. } = page;
     let title = req.tr("เขียนจากไหน: สตูดิโอไผ่", "Where to write: Phai Studio"); 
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
    phs_put!(out, (req.tr("เขียนจากไหน: สตูดิโอไผ่", "Where to write: Phai Studio")))?;
    out.text("</h1>\n")?;
    if req.lang() == "th" {
    out.text("<p class=\"lead\">เว็บภาษาไผ่เขียนได้สองแบบ: ลากวางในสตูดิโอไผ่ · Phai Studio หรือพิมพ์เองด้วยตัวแก้โค้ดตัวไหนก็ได้ ทั้งสองแบบได้หน้า <code>.phs</code> เหมือนกัน และอยู่ในเว็บเดียวกันได้</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p class=\"lead\">There are two ways to write a PHS site: drag and drop in Phai Studio, or type it in any code editor. Both give <code>.phs</code> pages, and both can live in one site.</p>\n")?;
    }
    out.text("\n<table>\n  <tr><th>")?;
    phs_put!(out, (req.tr("แบบ", "Way")))?;
    out.text("</th><th>")?;
    phs_put!(out, (req.tr("เหมาะกับ", "Good for")))?;
    out.text("</th><th>")?;
    phs_put!(out, (req.tr("เริ่มอย่างไร", "How to start")))?;
    out.text("</th></tr>\n")?;
    if req.lang() == "th" {
    out.text("  <tr><td><b>ลากวาง</b> (เว็บฟอร์มไผ่)</td><td>ระบบในสำนักงาน หน้ากรอกข้อมูล หน้าจัดการตาราง</td><td>สตูดิโอไผ่ &gt; โปรเจกต์ใหม่ &gt; เว็บฟอร์มไผ่</td></tr>\n  <tr><td><b>พิมพ์เองใน Studio</b> (เว็บไซต์ไผ่)</td><td>เว็บที่อยากคุมหน้าตาทุกจุด เช่น ร้านค้า เว็บแนะนำตัว</td><td>สตูดิโอไผ่ &gt; โปรเจกต์ใหม่ &gt; เว็บไซต์ไผ่</td></tr>\n  <tr><td><b>พิมพ์เองในตัวแก้อื่น</b></td><td>คนที่มีตัวแก้โค้ดคู่มืออยู่แล้ว</td><td><code>phs new</code> แล้ว <code>phs dev</code></td></tr>\n")?;
    } else if req.lang() == "en" {
    out.text("  <tr><td><b>Drag and drop</b> (Phai web form)</td><td>Office systems, data entry, managing tables</td><td>Phai Studio &gt; New Project &gt; Phai web form</td></tr>\n  <tr><td><b>Typing in Studio</b> (Phai website)</td><td>Sites whose look you want to control fully, such as a shop</td><td>Phai Studio &gt; New Project &gt; Phai website</td></tr>\n  <tr><td><b>Typing in another editor</b></td><td>People who already have a favourite editor</td><td><code>phs new</code>, then <code>phs dev</code></td></tr>\n")?;
    }
    out.text("</table>\n\n<h2>")?;
    phs_put!(out, (req.tr("1. เตรียมเครื่อง", "1. Get ready")))?;
    out.text("</h2>\n")?;
    if req.lang() == "th" {
    out.text("<ol>\n  <li>ติดตั้ง Rust และ <code>phs</code> ตาม<a href=\"/manual/install\">หน้าติดตั้ง</a> (ข้อ 1 และ 2) ให้พิมพ์ <code>phs --version</code> แล้วเห็นเลขรุ่น</li>\n  <li>ดาวน์โหลดสตูดิโอไผ่จาก <a href=\"https://phai-studio.monrak.net/\">phai-studio.monrak.net</a> ฟรี มีทั้ง Windows และ Linux</li>\n</ol>\n<p>Studio หา <code>phs</code> จาก PATH เอง ถ้าบอกว่าไม่พบ ให้ตรวจว่าโฟลเดอร์ของ <code>phs</code> อยู่ใน PATH แล้วเปิด Studio ใหม่</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<ol>\n  <li>Install Rust and <code>phs</code> as the <a href=\"/manual/install\">install page</a> says (steps 1 and 2), until <code>phs --version</code> shows a version number</li>\n  <li>Download Phai Studio from <a href=\"https://phai-studio.monrak.net/\">phai-studio.monrak.net</a>: free, for Windows and Linux</li>\n</ol>\n<p>Studio finds <code>phs</code> on PATH by itself. If it says phs is not there, check that the folder of <code>phs</code> is in PATH, then open Studio again.</p>\n")?;
    }
    out.text("\n<h2>")?;
    phs_put!(out, (req.tr("2. ทำหน้าแรกแบบลากวาง", "2. A first page by drag and drop")))?;
    out.text("</h2>\n")?;
    crate::phs_site::part_3_shots_part::render(req, out)?;
    out.text("\n")?;
    if req.lang() == "th" {
    out.text("<ol>\n  <li>ไฟล์ &gt; โปรเจกต์ใหม่ เลือกหมวดเว็บ แล้วเลือก <b>เว็บฟอร์มไผ่</b> ได้เว็บที่มีฟอร์มแรก <code>pages/index.phf</code>: ช่องชื่อ ปุ่มทักทาย และตารางผู้มาเยือนที่ผูกฐานข้อมูลไว้แล้ว</li>\n  <li>ลากของจากกล่องเครื่องมือทางซ้ายลงบนหน้า จัดที่ และตั้งข้อความในคุณสมบัติทางขวา</li>\n  <li>ตั้งชื่อ method ที่ปุ่มจะเรียกในเหตุการณ์ Click ของปุ่ม เช่น <code>greet_click</code></li>\n  <li>เขียนว่าปุ่มทำอะไรใน <code>pages/index.rs</code> (ตัวอย่างข้างล่าง)</li>\n  <li>กด <b>F5</b> Studio build แล้วเปิดเว็บให้ดู แก้แล้วบันทึก หน้าที่เปิดอยู่โหลดใหม่เอง ถ้าเขียนผิด รายการข้อผิดพลาดบอกบรรทัด ดับเบิลคลิกแล้วไปที่บรรทัดนั้น</li>\n</ol>\n<div class=\"note\">build ครั้งแรกใช้เวลาหลายนาที และต้องต่อเน็ต เพราะส่วนฐานข้อมูลใช้ไลบรารีจาก crates.io ครั้งต่อ ๆ ไปเร็วกว่ามาก</div>\n")?;
    } else if req.lang() == "en" {
    out.text("<ol>\n  <li>File &gt; New Project, the Web group, <b>Phai web form</b>. The new site has its first form, <code>pages/index.phf</code>: a name box, a greeting button, and a table of visitors already bound to the database</li>\n  <li>Drag things from the toolbox on the left onto the page, put them in place, and set their words in the properties on the right</li>\n  <li>In the button's Click event, name the method it calls, such as <code>greet_click</code></li>\n  <li>Write what the button does in <code>pages/index.rs</code> (below)</li>\n  <li>Press <b>F5</b>: Studio builds the site and opens it. Save a change and the open page reloads by itself. If something is wrong, the error list names the line, and a double click takes you there</li>\n</ol>\n<div class=\"note\">The first build takes several minutes and needs the network, because the database part uses libraries from crates.io. Later builds are much quicker.</div>\n")?;
    }
    out.text("<pre><code>")?;
    phs_put!(out, ( GREET ))?;
    out.text("</code></pre>\n<p>")?;
    phs_put!(out, (req.tr("หน้าที่ได้ (รูปที่ 4) เป็น HTML ธรรมดา ใช้ได้บนมือถือ และไม่ต้องมี JavaScript", "The page you get (picture 4) is plain HTML: it works on a phone and needs no JavaScript.")))?;
    out.text("</p>\n")?;
    if req.lang() == "th" {
    out.text("<p>สีในสตูดิโอกับบนเว็บไม่เหมือนกัน: หน้าเว็บใช้ <code>theme.css</code> ของเว็บ (ถ้าไม่มี ใช้ธีมสว่าง) และวางของเรียงจากบนลงล่างให้พอดีทุกจอ</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>The colours in Studio and on the web differ: the web page takes the site's <code>theme.css</code> (a light theme when there is none), and sets things one under another so they fit every screen.</p>\n")?;
    }
    out.text("\n<h2>")?;
    phs_put!(out, (req.tr("3. ไฟล์ไหนของใคร", "3. Whose file is whose")))?;
    out.text("</h2>\n<table>\n  <tr><th>")?;
    phs_put!(out, (req.tr("ไฟล์", "File")))?;
    out.text("</th><th>")?;
    phs_put!(out, (req.tr("ใครเขียน", "Written by")))?;
    out.text("</th><th>")?;
    phs_put!(out, (req.tr("คืออะไร", "What it is")))?;
    out.text("</th></tr>\n")?;
    if req.lang() == "th" {
    out.text("  <tr><td><code>index.phf</code></td><td>คุณ ลากวางใน Studio</td><td>ฟอร์ม: อะไรอยู่ตรงไหน ผูกตารางไหน</td></tr>\n  <tr><td><code>index.rs</code></td><td>คุณ (Studio สร้างให้ครั้งแรกครั้งเดียว)</td><td>ปุ่มไหนทำอะไร เพิ่มปุ่มใหม่ทีหลัง ก็เพิ่ม method ของมันที่นี่</td></tr>\n  <tr><td><code>index.phs</code>, <code>index_ui.rs</code></td><td>Studio ทุกครั้งที่บันทึก</td><td>หน้าเว็บที่ได้จากฟอร์ม อย่าแก้ด้วยมือ เพราะครั้งหน้าจะถูกเขียนทับ</td></tr>\n  <tr><td><code>public/phai-form.css</code></td><td>Studio ทุกครั้งที่บันทึก</td><td>หน้าตา อยากเปลี่ยนให้แก้ <code>theme.css</code></td></tr>\n")?;
    } else if req.lang() == "en" {
    out.text("  <tr><td><code>index.phf</code></td><td>You, by drag and drop</td><td>The form: what is where, and which table is bound</td></tr>\n  <tr><td><code>index.rs</code></td><td>You (Studio makes it once)</td><td>What each button does. For a button added later, add its method here</td></tr>\n  <tr><td><code>index.phs</code>, <code>index_ui.rs</code></td><td>Studio, on every save</td><td>The web page made from the form. Don't edit it by hand: the next save writes over it</td></tr>\n  <tr><td><code>public/phai-form.css</code></td><td>Studio, on every save</td><td>The look. To change it, edit <code>theme.css</code></td></tr>\n")?;
    }
    out.text("</table>\n\n<h2>")?;
    phs_put!(out, (req.tr("4. วางอะไรได้บ้าง", "4. What you can place")))?;
    out.text("</h2>\n")?;
    if req.lang() == "th" {
    out.text("<p>ข้อความ ปุ่ม ช่องกรอกบรรทัดเดียวและหลายบรรทัด ช่องติ๊ก ช่องเลือก รายการ ตาราง แถบเลื่อน แถบความคืบหน้า รูป และกราฟ\nของที่หน้าเว็บแสดงไม่ได้ (เช่น ตัวจับเวลา) Studio บอกชื่อตัวนั้นให้ ไม่หายไปเงียบ ๆ</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>Labels, buttons, text boxes of one line and of many, check boxes, drop-downs, lists, tables, sliders, progress bars, pictures and charts.\nIf you place something a web page cannot show (a timer, say), Studio names it; nothing goes missing quietly.</p>\n")?;
    }
    out.text("\n<h2>")?;
    phs_put!(out, (req.tr("5. ก่อนเปิดให้คนเข้า", "5. Before you let people in")))?;
    out.text("</h2>\n")?;
    if req.lang() == "th" {
    out.text("<p>ตารางที่ผูกฐานข้อมูลเริ่มมาให้<b>เพิ่ม แก้ และลบได้จากหน้าเว็บ</b> และหน้าเว็บใครก็เปิดได้\nถ้าคนทั่วไปไม่ควรแก้ ให้เปิด ReadOnly และปิด AllowAddRows กับ AllowDeleteRows ในคุณสมบัติของตาราง หรือปิดใน <code>load</code>:</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>A table bound to the database starts with rows that <b>can be added, changed and deleted from the web page</b>, and anyone can open a web page.\nIf visitors should not change it, turn ReadOnly on and AllowAddRows and AllowDeleteRows off in the table's properties, or close it in <code>load</code>:</p>\n")?;
    }
    out.text("<pre><code>")?;
    phs_put!(out, ( CLOSED ))?;
    out.text("</code></pre>\n")?;
    if req.lang() == "th" {
    out.text("<p>เอาขึ้นเซิร์ฟเวอร์ใช้ <code>phs pack</code> เหมือนเว็บภาษาไผ่ทุกเว็บ ดู<a href=\"/manual/install\">หน้าติดตั้ง</a> ข้อ 3 ถึง 5 (ตอนนี้ยังสั่งจากเมนูของ Studio ไม่ได้)</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>To put it on a server, use <code>phs pack</code> as for every PHS site: see <a href=\"/manual/install\">the install page</a>, steps 3 to 5 (there is no Studio menu for it yet).</p>\n")?;
    }
    out.text("\n<h2 id=\"php\">")?;
    phs_put!(out, (req.tr("6. แปลงเว็บ PHP เดิมเป็น PHS (กำลังพัฒนา)", "6. Convert a PHP site to PHS (in development)")))?;
    out.text("</h2>\n")?;
    if req.lang() == "th" {
    out.text("<div class=\"note\"><b>ตัวแปลงกำลังอยู่ในช่วงพัฒนา</b> ลองได้แล้ว แต่ยังไม่ครบทุกเว็บ ตรวจเว็บที่ได้ให้ครบทุกหน้าก่อนใช้จริง และเก็บเว็บเดิมไว้</div>\n<ol>\n  <li>ในสตูดิโอไผ่: เครื่องมือ &gt; <b>แปลงเว็บ PHP...</b></li>\n  <li>เลือกโฟลเดอร์เว็บ PHP และโฟลเดอร์ที่จะเขียนเว็บใหม่ แพลตฟอร์มให้ตัวแปลงดูเอง หรือเลือก PHP ล้วน หรือ Yii 2</li>\n  <li>ถ้าจะย้ายฐานข้อมูล MySQL หรือ MariaDB ด้วย ให้เลือกย้ายเข้า phai-sql แล้วใส่ที่อยู่ของฐานข้อมูลหรือไฟล์ dump</li>\n  <li>กด <b>แปลง</b> เสร็จแล้วกด <b>เปิดรายงาน</b> ไฟล์ <code>CONVERT.md</code> บอกจุดที่ต้องดูเองพร้อมโค้ดของจุดนั้น</li>\n</ol>\n<p>เว็บเดิมถูกอ่านอย่างเดียว ไม่มีไฟล์ไหนถูกแก้ ตอนนี้รองรับ PHP ล้วนและ Yii 2 เว็บที่ใช้ framework อื่น ตัวแปลงอ่านแบบ PHP ล้วนแล้วบอกส่วนที่ต้องทำเอง</p>\n<p>ที่ยังไม่ได้: เว็บแบบไฟล์ละหน้า (<code>index.php</code>, <code>about.php</code>) ตอนนี้ได้โค้ดที่แปลงเป็น Rust แล้ว แต่ยังไม่ได้หน้าที่เปิดดูได้ทันที ต้องเขียนหน้า <code>.phs</code> มาเรียกโค้ดนั้นเอง</p>\n<p>ไม่ใช้ Studio ก็สั่งเองได้:</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<div class=\"note\"><b>The converter is in development.</b> You can try it now, but it does not handle every site yet. Check every page of the result before you rely on it, and keep the old site.</div>\n<ol>\n  <li>In Phai Studio: Tools &gt; <b>Convert a PHP Site...</b></li>\n  <li>Choose the PHP site's folder and the folder for the new site. Let the converter find the platform, or choose Pure PHP or Yii 2</li>\n  <li>To move a MySQL or MariaDB database too, choose to move it into phai-sql and give the database's address or a dump file</li>\n  <li>Press <b>Convert</b>, then <b>Open the report</b>: <code>CONVERT.md</code> names each place you need to look at, with its code</li>\n</ol>\n<p>The old site is only read; none of its files change. Pure PHP and Yii 2 are supported for now. A site on another framework is read as pure PHP, and the report names what is left for you to do.</p>\n<p>Not there yet: for a site with a file per page (<code>index.php</code>, <code>about.php</code>) you get its code as Rust, but no pages that open right away; you write the <code>.phs</code> pages that call that code.</p>\n<p>Without Studio, run it yourself:</p>\n")?;
    }
    out.text("<pre><code>phs convert ")?;
    phs_put!(out, (req.tr("เว็บเดิม", "old-site")))?;
    out.text(" --out ")?;
    phs_put!(out, (req.tr("เว็บใหม่", "new-site")))?;
    out.text("\ncd ")?;
    phs_put!(out, (req.tr("เว็บใหม่", "new-site")))?;
    out.text("\nphs dev</code></pre>\n")?;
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
