// Written by phs from pages/manual/rust-02.phs and layouts/manual.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::prelude::*;

pub fn render(req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
     let title = "2. ตัวแปร ชนิดข้อมูล ฟังก์ชัน"; 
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
    out.text("<h1>2. ตัวแปร ชนิดข้อมูล ฟังก์ชัน</h1>\n<p class=\"lead\">พื้นฐานที่ทุกโปรแกรมต้องใช้</p>\n\n<h2>ตัวแปรด้วย let</h2>\n<pre><code>let price = 120;\nprintln!(\"{price}\");</code></pre>\n<p>ใน Rust ตัวแปร<b>แก้ไม่ได้</b>โดยค่าเริ่มต้น ถ้าต้องการแก้ ต้องบอกด้วย <code>mut</code> (มาจาก mutable)</p>\n<pre><code>let mut count = 0;\ncount = count + 1;   // ได้ เพราะมี mut\ncount += 1;          // แบบย่อ\n\nlet total = 10;\ntotal = 20;          // error: cannot assign twice to immutable variable</code></pre>\n<div class=\"note\">ทำไมต้องแก้ไม่ได้? เพราะส่วนใหญ่ค่าไม่ได้เปลี่ยน การบังคับให้เขียน <code>mut</code> ทำให้คนอ่านโค้ดรู้ทันทีว่าตัวแปรไหนจะเปลี่ยนค่า และคอมไพเลอร์ช่วยจับได้ถ้าเผลอแก้</div>\n\n<h3>Shadowing: ประกาศชื่อเดิมซ้ำ</h3>\n<pre><code>let input = \"42\";\nlet input: i32 = input.parse().unwrap();  // ชื่อเดิม แต่เป็นตัวแปรใหม่ ชนิดใหม่\nprintln!(\"{}\", input + 1);  // 43</code></pre>\n\n<h2>ชนิดข้อมูลพื้นฐาน</h2>\n<table>\n  <tr><th>ชนิด</th><th>เก็บอะไร</th><th>ตัวอย่าง</th></tr>\n  <tr><td><code>i32</code></td><td>จำนวนเต็ม (บวกหรือลบ) ใช้บ่อยที่สุด</td><td><code>-5</code>, <code>2024</code></td></tr>\n  <tr><td><code>i64</code>, <code>u8</code>, <code>u32</code>, <code>u64</code></td><td>จำนวนเต็มขนาดอื่น <code>u</code> = ไม่ติดลบ</td><td><code>255u8</code></td></tr>\n  <tr><td><code>usize</code></td><td>จำนวนเต็มที่ใช้นับตำแหน่งและขนาด</td><td><code>list.len()</code></td></tr>\n  <tr><td><code>f64</code></td><td>ทศนิยม</td><td><code>3.14</code></td></tr>\n  <tr><td><code>bool</code></td><td>จริง/เท็จ</td><td><code>true</code>, <code>false</code></td></tr>\n  <tr><td><code>char</code></td><td>ตัวอักษรหนึ่งตัว (ใส่ <code>' '</code>)</td><td><code>'ก'</code>, <code>'A'</code></td></tr>\n  <tr><td><code>&amp;str</code></td><td>ข้อความที่อ่านอย่างเดียว (ใส่ <code>\" \"</code>)</td><td><code>\"สวัสดี\"</code></td></tr>\n  <tr><td><code>String</code></td><td>ข้อความที่แก้ไขและเพิ่มได้</td><td><code>String::from(\"ไผ่\")</code></td></tr>\n</table>\n<p>ส่วนใหญ่ไม่ต้องบอกชนิด Rust เดาให้จากค่า แต่จะบอกเองก็ได้ด้วย <code>:</code></p>\n<pre><code>let a = 5;          // Rust รู้ว่าเป็น i32\nlet b: f64 = 5.0;   // บอกเอง\nlet c = 10 / 3;     // 3  (จำนวนเต็มหารกันได้จำนวนเต็ม)\nlet d = 10.0 / 3.0; // 3.3333333333333335</code></pre>\n<div class=\"warn\">Rust ไม่แปลงชนิดให้อัตโนมัติ <code>5 + 2.0</code> คือ error ต้องแปลงเองด้วย <code>as</code> เช่น <code>5 as f64 + 2.0</code></div>\n\n<h3>Tuple และ array</h3>\n<pre><code>let point = (10, 20);            // tuple: หลายค่า ต่างชนิดกันได้\nprintln!(\"x = {}\", point.0);\n\nlet days = [\"จ\", \"อ\", \"พ\"];        // array: ชนิดเดียวกัน จำนวนคงที่\nprintln!(\"{}\", days[0]);          // \"จ\"\nprintln!(\"มี {} วัน\", days.len());</code></pre>\n\n<h2>ฟังก์ชัน</h2>\n<pre><code>fn add(a: i32, b: i32) -> i32 {\n    a + b\n}\n\nfn greet(name: &amp;str) {\n    println!(\"สวัสดี {name}\");\n}\n\nfn main() {\n    let sum = add(3, 4);\n    greet(\"ไผ่\");\n    println!(\"{sum}\");\n}</code></pre>\n<ul>\n  <li>พารามิเตอร์ต้องบอกชนิดเสมอ</li>\n  <li><code>-&gt; i32</code> บอกชนิดของค่าที่คืน ถ้าไม่คืนอะไรก็ไม่ต้องเขียน</li>\n  <li><b>บรรทัดสุดท้ายที่ไม่มี <code>;</code> คือค่าที่คืน</b> (เขียน <code>return a + b;</code> ก็ได้ แต่คนเขียน Rust นิยมแบบไม่มี <code>;</code>)</li>\n</ul>\n<div class=\"warn\">เผลอใส่ <code>;</code> หลัง <code>a + b</code> จะได้ error \"mismatched types\" เพราะบรรทัดนั้นกลายเป็นคำสั่ง ไม่คืนค่าแล้ว</div>\n\n<h3>Block ก็มีค่า</h3>\n<pre><code>let grade = {\n    let score = 75;\n    if score &gt;= 50 { \"ผ่าน\" } else { \"ไม่ผ่าน\" }\n};</code></pre>\n\n<div class=\"try\">เขียนฟังก์ชัน <code>fn area(width: f64, height: f64) -&gt; f64</code> คืนพื้นที่สี่เหลี่ยม แล้วพิมพ์พื้นที่ของห้องขนาด 3.5 × 4 เมตร จากนั้นเขียน <code>fn celsius_to_f(c: f64) -&gt; f64</code> (สูตร c × 9 / 5 + 32)</div>\n<p class=\"muted\">บทนี้มาจากบทเรียน Rust ในคู่มือของสตูดิโอไผ่ · Phai Studio</p>\n")?;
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
