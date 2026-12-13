// Written by phs from pages/manual/rust-08.phs and layouts/manual.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::prelude::*;

pub fn render(req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
     let title = "8. trait และ generic"; 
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
    out.text("<h1>8. trait และ generic</h1>\n<p class=\"lead\">เขียนโค้ดครั้งเดียว ใช้ได้กับหลายชนิด</p>\n\n<h2>trait: ความสามารถที่หลายชนิดมีร่วมกัน</h2>\n<p>trait คล้าย interface ในภาษาอื่น บอกว่า \"ชนิดใดที่มี trait นี้ ต้องทำสิ่งเหล่านี้ได้\"</p>\n<pre><code>trait Describe {\n    fn describe(&amp;self) -&gt; String;\n\n    // method ที่มีค่าเริ่มต้น ชนิดไหนไม่เขียนเองก็ได้อันนี้\n    fn shout(&amp;self) -&gt; String {\n        self.describe().to_uppercase()\n    }\n}\n\nstruct Cat { name: String }\nstruct Car { brand: String, year: u32 }\n\nimpl Describe for Cat {\n    fn describe(&amp;self) -&gt; String {\n        format!(\"แมวชื่อ {}\", self.name)\n    }\n}\n\nimpl Describe for Car {\n    fn describe(&amp;self) -&gt; String {\n        format!(\"รถ {} ปี {}\", self.brand, self.year)\n    }\n}</code></pre>\n\n<h3>รับอะไรก็ได้ที่มี trait</h3>\n<pre><code>fn show(item: &amp;impl Describe) {\n    println!(\"{}\", item.describe());\n}\n\nfn main() {\n    show(&amp;Cat { name: \"ส้ม\".into() });\n    show(&amp;Car { brand: \"ไผ่มอเตอร์\".into(), year: 2024 });\n\n    // รายการที่ปนหลายชนิด: ใช้ Box&lt;dyn Trait&gt;\n    let things: Vec&lt;Box&lt;dyn Describe&gt;&gt; = vec![\n        Box::new(Cat { name: \"ดำ\".into() }),\n        Box::new(Car { brand: \"ทดลอง\".into(), year: 2020 }),\n    ];\n    for t in &amp;things {\n        println!(\"{}\", t.describe());\n    }\n}</code></pre>\n<div class=\"note\">ใน Phai Studio ฟอร์มที่คุณออกแบบจะได้ trait ชื่อประมาณ <code>MainWindowEvents</code> แล้วโค้ดของคุณ <code>impl</code> trait นั้น ฟังก์ชันอย่าง <code>greet_clicked</code> คือ method ของ trait นั่นเอง</div>\n\n<h2>trait ที่ Rust มีให้และใช้บ่อย</h2>\n<table>\n  <tr><th>trait</th><th>ทำให้ทำอะไรได้</th><th>ได้มาด้วย</th></tr>\n  <tr><td><code>Debug</code></td><td>พิมพ์ด้วย <code>{:?}</code></td><td><code>#[derive(Debug)]</code></td></tr>\n  <tr><td><code>Clone</code></td><td><code>.clone()</code> สำเนา</td><td><code>#[derive(Clone)]</code></td></tr>\n  <tr><td><code>PartialEq</code></td><td>เทียบด้วย <code>==</code></td><td><code>#[derive(PartialEq)]</code></td></tr>\n  <tr><td><code>Default</code></td><td><code>Default::default()</code> ค่าเริ่มต้น</td><td><code>#[derive(Default)]</code></td></tr>\n  <tr><td><code>Display</code></td><td>พิมพ์ด้วย <code>{}</code></td><td>เขียน <code>impl</code> เอง</td></tr>\n</table>\n<pre><code>use std::fmt;\n\n#[derive(Debug, Clone, PartialEq)]\nstruct Money(f64);\n\nimpl fmt::Display for Money {\n    fn fmt(&amp;self, f: &amp;mut fmt::Formatter) -&gt; fmt::Result {\n        write!(f, \"{:.2} บาท\", self.0)\n    }\n}\n// println!(\"{}\", Money(45.5));  →  45.50 บาท</code></pre>\n\n<h2>generic: ชนิดเป็นตัวแปร</h2>\n<pre><code>// T คือชนิดอะไรก็ได้ ที่เทียบมากน้อยได้ (PartialOrd) และคัดลอกได้ (Copy)\nfn largest&lt;T: PartialOrd + Copy&gt;(list: &amp;[T]) -&gt; Option&lt;T&gt; {\n    let mut best = *list.first()?;\n    for &amp;x in list {\n        if x &gt; best {\n            best = x;\n        }\n    }\n    Some(best)\n}\n\nfn main() {\n    println!(\"{:?}\", largest(&amp;[3, 9, 2]));        // Some(9)\n    println!(\"{:?}\", largest(&amp;[1.5, 0.2]));       // Some(1.5)\n    println!(\"{:?}\", largest(&amp;['ก', 'ฮ', 'ม']));  // Some('ฮ')\n}</code></pre>\n<p><code>Vec&lt;T&gt;</code>, <code>Option&lt;T&gt;</code>, <code>Result&lt;T, E&gt;</code> ที่ใช้มาตลอดก็คือ generic</p>\n\n<h2>Lifetime (รู้จักไว้ก่อน)</h2>\n<p>บางครั้งจะเห็น <code>&amp;'a str</code> เครื่องหมาย <code>'a</code> คือ <b>lifetime</b> บอกคอมไพเลอร์ว่าค่าที่ยืมมาอยู่ได้นานแค่ไหน ส่วนใหญ่ Rust เดาให้เอง เมื่อจำเป็นต้องเขียน คอมไพเลอร์จะบอกพร้อมตัวอย่าง มือใหม่ยังไม่ต้องกังวลเรื่องนี้</p>\n<pre><code>// คืนข้อความที่ยาวกว่า: ผลลัพธ์อยู่ได้นานเท่ากับ a และ b\nfn longer&lt;'a&gt;(a: &amp;'a str, b: &amp;'a str) -&gt; &amp;'a str {\n    if a.chars().count() &gt;= b.chars().count() { a } else { b }\n}</code></pre>\n\n<div class=\"try\">สร้าง trait <code>Area</code> ที่มี <code>fn area(&amp;self) -&gt; f64</code> ให้ <code>Circle</code> และ <code>Square</code> ใส่ทั้งสองลงใน <code>Vec&lt;Box&lt;dyn Area&gt;&gt;</code> แล้วหาพื้นที่รวม</div>\n<p class=\"muted\">บทนี้มาจากบทเรียน Rust ในคู่มือของสตูดิโอไผ่ · Phai Studio</p>\n")?;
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
