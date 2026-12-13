// Written by phs from pages/manual/rust-05.phs and layouts/manual.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::prelude::*;

pub fn render(req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
     let title = "5. struct, enum และ match"; 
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
    out.text("<h1>5. struct, enum และ match</h1>\n<p class=\"lead\">สร้างชนิดข้อมูลของตัวเอง</p>\n\n<h2>struct: รวมข้อมูลหลายอย่างเป็นก้อนเดียว</h2>\n<pre><code>struct Product {\n    name: String,\n    price: f64,\n    stock: u32,\n}\n\nfn main() {\n    let mut p = Product {\n        name: String::from(\"กาแฟ\"),\n        price: 45.0,\n        stock: 10,\n    };\n    p.stock -= 1;\n    println!(\"{} เหลือ {} ชิ้น\", p.name, p.stock);\n}</code></pre>\n\n<h2>impl: ใส่ความสามารถให้ struct</h2>\n<pre><code>impl Product {\n    // ฟังก์ชันสร้าง (เรียกว่า associated function) ไม่มี self\n    fn new(name: &amp;str, price: f64) -&gt; Product {\n        Product { name: name.to_string(), price, stock: 0 }\n    }\n\n    // method: มี &amp;self = ยืมตัวมันเองมาอ่าน\n    fn total_value(&amp;self) -&gt; f64 {\n        self.price * self.stock as f64\n    }\n\n    // &amp;mut self = ยืมตัวมันเองมาแก้\n    fn restock(&amp;mut self, amount: u32) {\n        self.stock += amount;\n    }\n}\n\nfn main() {\n    let mut tea = Product::new(\"ชาเย็น\", 40.0);\n    tea.restock(5);\n    println!(\"มูลค่า {}\", tea.total_value());   // 200\n}</code></pre>\n\n<h3>พิมพ์ struct ออกมาดู</h3>\n<pre><code>#[derive(Debug)]\nstruct Point { x: i32, y: i32 }\n\nlet p = Point { x: 1, y: 2 };\nprintln!(\"{:?}\", p);    // Point { x: 1, y: 2 }\nprintln!(\"{:#?}\", p);   // แบบหลายบรรทัด อ่านง่าย</code></pre>\n\n<h2>enum: ค่าที่เป็นได้หนึ่งในหลายแบบ</h2>\n<pre><code>enum Payment {\n    Cash,\n    Card(String),               // เก็บเลขบัตรไว้ด้วย\n    Transfer { bank: String, reference: u64 },\n}</code></pre>\n<p>enum ของ Rust ไม่ใช่แค่รายชื่อ แต่ละแบบเก็บข้อมูลของตัวเองได้ ใช้คู่กับ <code>match</code>:</p>\n<pre><code>fn describe(p: &amp;Payment) -&gt; String {\n    match p {\n        Payment::Cash =&gt; \"เงินสด\".to_string(),\n        Payment::Card(number) =&gt; format!(\"บัตร {number}\"),\n        Payment::Transfer { bank, reference } =&gt; format!(\"โอนผ่าน {bank} อ้างอิง {reference}\"),\n    }\n}</code></pre>\n<p>ถ้าวันหนึ่งเพิ่ม <code>Payment::QrCode</code> คอมไพเลอร์จะชี้ทุก <code>match</code> ที่ยังไม่ได้จัดการแบบใหม่ ไม่มีทางลืม</p>\n\n<h2>Option: ค่าที่อาจไม่มี</h2>\n<p>Rust ไม่มี <code>null</code> ค่าที่อาจไม่มีใช้ <code>Option</code> ซึ่งเป็น enum ธรรมดา:</p>\n<pre><code>enum Option&lt;T&gt; {   // มีอยู่แล้วในภาษา ไม่ต้องเขียนเอง\n    Some(T),        // มีค่า\n    None,           // ไม่มี\n}</code></pre>\n<pre><code>fn find_price(name: &amp;str) -&gt; Option&lt;f64&gt; {\n    match name {\n        \"กาแฟ\" =&gt; Some(45.0),\n        \"ชา\" =&gt; Some(40.0),\n        _ =&gt; None,\n    }\n}\n\nfn main() {\n    match find_price(\"โกโก้\") {\n        Some(p) =&gt; println!(\"ราคา {p}\"),\n        None =&gt; println!(\"ไม่มีขาย\"),\n    }\n\n    // แบบสั้น เมื่อสนใจแค่กรณีที่มีค่า\n    if let Some(p) = find_price(\"ชา\") {\n        println!(\"ชา {p} บาท\");\n    }\n\n    // ใช้ค่าสำรองเมื่อไม่มี\n    let price = find_price(\"น้ำ\").unwrap_or(0.0);\n}</code></pre>\n<div class=\"note\">เพราะ <code>Option</code> บังคับให้จัดการกรณี <code>None</code> ก่อนใช้ค่า บั๊กแบบ \"NullReferenceException\" ที่พบบ่อยในภาษาอื่นจึงแทบไม่เกิดใน Rust</div>\n\n<div class=\"try\">\n<ol>\n<li>สร้าง <code>struct Student { name: String, scores: Vec&lt;u32&gt; }</code> พร้อม method <code>average(&amp;self) -&gt; f64</code></li>\n<li>สร้าง <code>enum Shape { Circle(f64), Rect(f64, f64) }</code> และฟังก์ชัน <code>area</code> ที่ใช้ <code>match</code></li>\n<li>เขียนฟังก์ชันหาตัวเลขที่มากที่สุดในรายการ คืน <code>Option&lt;i32&gt;</code> (รายการว่างคืน <code>None</code>)</li>\n</ol>\n</div>\n<p class=\"muted\">บทนี้มาจากบทเรียน Rust ในคู่มือของสตูดิโอไผ่ · Phai Studio</p>\n")?;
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
