// Written by phs from pages/manual/rust-02.phs and layouts/manual.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::prelude::*;

pub fn render(req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
     let title = "2. ตัวแปร ชนิดข้อมูล ฟังก์ชัน"; 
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
    out.text("<h1>2. ตัวแปร ชนิดข้อมูล ฟังก์ชัน</h1>\n<p class=\"lead\">พื้นฐานที่ทุกโปรแกรมต้องใช้</p>\n\n<h2>ตัวแปรด้วย let</h2>\n<pre><code>let price = 120;\nprintln!(\"{price}\");</code></pre>\n<p>ใน Rust ตัวแปร<b>แก้ไม่ได้</b>โดยค่าเริ่มต้น ถ้าต้องการแก้ ต้องบอกด้วย <code>mut</code> (มาจาก mutable)</p>\n<pre><code>let mut count = 0;\ncount = count + 1;   // ได้ เพราะมี mut\ncount += 1;          // แบบย่อ\n\nlet total = 10;\ntotal = 20;          // error: cannot assign twice to immutable variable</code></pre>\n<div class=\"note\">ทำไมต้องแก้ไม่ได้? เพราะส่วนใหญ่ค่าไม่ได้เปลี่ยน การบังคับให้เขียน <code>mut</code> ทำให้คนอ่านโค้ดรู้ทันทีว่าตัวแปรไหนจะเปลี่ยนค่า และคอมไพเลอร์ช่วยจับได้ถ้าเผลอแก้</div>\n\n<h3>Shadowing: ประกาศชื่อเดิมซ้ำ</h3>\n<pre><code>let input = \"42\";\nlet input: i32 = input.parse().unwrap();  // ชื่อเดิม แต่เป็นตัวแปรใหม่ ชนิดใหม่\nprintln!(\"{}\", input + 1);  // 43</code></pre>\n\n<h2>ชนิดข้อมูลพื้นฐาน</h2>\n<table>\n  <tr><th>ชนิด</th><th>เก็บอะไร</th><th>ตัวอย่าง</th></tr>\n  <tr><td><code>i32</code></td><td>จำนวนเต็ม (บวกหรือลบ) ใช้บ่อยที่สุด</td><td><code>-5</code>, <code>2024</code></td></tr>\n  <tr><td><code>i64</code>, <code>u8</code>, <code>u32</code>, <code>u64</code></td><td>จำนวนเต็มขนาดอื่น <code>u</code> = ไม่ติดลบ</td><td><code>255u8</code></td></tr>\n  <tr><td><code>usize</code></td><td>จำนวนเต็มที่ใช้นับตำแหน่งและขนาด</td><td><code>list.len()</code></td></tr>\n  <tr><td><code>f64</code></td><td>ทศนิยม</td><td><code>3.14</code></td></tr>\n  <tr><td><code>bool</code></td><td>จริง/เท็จ</td><td><code>true</code>, <code>false</code></td></tr>\n  <tr><td><code>char</code></td><td>ตัวอักษรหนึ่งตัว (ใส่ <code>' '</code>)</td><td><code>'ก'</code>, <code>'A'</code></td></tr>\n  <tr><td><code>&amp;str</code></td><td>ข้อความที่อ่านอย่างเดียว (ใส่ <code>\" \"</code>)</td><td><code>\"สวัสดี\"</code></td></tr>\n  <tr><td><code>String</code></td><td>ข้อความที่แก้ไขและเพิ่มได้</td><td><code>String::from(\"ไผ่\")</code></td></tr>\n</table>\n<p>ส่วนใหญ่ไม่ต้องบอกชนิด Rust เดาให้จากค่า แต่จะบอกเองก็ได้ด้วย <code>:</code></p>\n<pre><code>let a = 5;          // Rust รู้ว่าเป็น i32\nlet b: f64 = 5.0;   // บอกเอง\nlet c = 10 / 3;     // 3  (จำนวนเต็มหารกันได้จำนวนเต็ม)\nlet d = 10.0 / 3.0; // 3.3333333333333335</code></pre>\n<div class=\"warn\">Rust ไม่แปลงชนิดให้อัตโนมัติ <code>5 + 2.0</code> คือ error ต้องแปลงเองด้วย <code>as</code> เช่น <code>5 as f64 + 2.0</code></div>\n\n<h3>Tuple และ array</h3>\n<pre><code>let point = (10, 20);            // tuple: หลายค่า ต่างชนิดกันได้\nprintln!(\"x = {}\", point.0);\n\nlet days = [\"จ\", \"อ\", \"พ\"];        // array: ชนิดเดียวกัน จำนวนคงที่\nprintln!(\"{}\", days[0]);          // \"จ\"\nprintln!(\"มี {} วัน\", days.len());</code></pre>\n\n<h2>ฟังก์ชัน</h2>\n<pre><code>fn add(a: i32, b: i32) -> i32 {\n    a + b\n}\n\nfn greet(name: &amp;str) {\n    println!(\"สวัสดี {name}\");\n}\n\nfn main() {\n    let sum = add(3, 4);\n    greet(\"ไผ่\");\n    println!(\"{sum}\");\n}</code></pre>\n<ul>\n  <li>พารามิเตอร์ต้องบอกชนิดเสมอ</li>\n  <li><code>-&gt; i32</code> บอกชนิดของค่าที่คืน ถ้าไม่คืนอะไรก็ไม่ต้องเขียน</li>\n  <li><b>บรรทัดสุดท้ายที่ไม่มี <code>;</code> คือค่าที่คืน</b> (เขียน <code>return a + b;</code> ก็ได้ แต่คนเขียน Rust นิยมแบบไม่มี <code>;</code>)</li>\n</ul>\n<div class=\"warn\">เผลอใส่ <code>;</code> หลัง <code>a + b</code> จะได้ error \"mismatched types\" เพราะบรรทัดนั้นกลายเป็นคำสั่ง ไม่คืนค่าแล้ว</div>\n\n<h3>Block ก็มีค่า</h3>\n<pre><code>let grade = {\n    let score = 75;\n    if score &gt;= 50 { \"ผ่าน\" } else { \"ไม่ผ่าน\" }\n};</code></pre>\n\n<div class=\"try\">เขียนฟังก์ชัน <code>fn area(width: f64, height: f64) -&gt; f64</code> คืนพื้นที่สี่เหลี่ยม แล้วพิมพ์พื้นที่ของห้องขนาด 3.5 × 4 เมตร จากนั้นเขียน <code>fn celsius_to_f(c: f64) -&gt; f64</code> (สูตร c × 9 / 5 + 32)</div>\n<p class=\"muted\">บทนี้มาจากบทเรียน Rust ในคู่มือของสตูดิโอไผ่ · Phai Studio</p>\n")?;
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
