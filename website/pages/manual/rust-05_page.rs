// Written by phs from pages/manual/rust-05.phs and layouts/manual.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::prelude::*;

pub fn render(req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
     let title = "5. struct, enum และ match"; 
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
    out.text("<h1>5. struct, enum และ match</h1>\n<p class=\"lead\">สร้างชนิดข้อมูลของตัวเอง</p>\n\n<h2>struct: รวมข้อมูลหลายอย่างเป็นก้อนเดียว</h2>\n<pre><code>struct Product {\n    name: String,\n    price: f64,\n    stock: u32,\n}\n\nfn main() {\n    let mut p = Product {\n        name: String::from(\"กาแฟ\"),\n        price: 45.0,\n        stock: 10,\n    };\n    p.stock -= 1;\n    println!(\"{} เหลือ {} ชิ้น\", p.name, p.stock);\n}</code></pre>\n\n<h2>impl: ใส่ความสามารถให้ struct</h2>\n<pre><code>impl Product {\n    // ฟังก์ชันสร้าง (เรียกว่า associated function) ไม่มี self\n    fn new(name: &amp;str, price: f64) -&gt; Product {\n        Product { name: name.to_string(), price, stock: 0 }\n    }\n\n    // method: มี &amp;self = ยืมตัวมันเองมาอ่าน\n    fn total_value(&amp;self) -&gt; f64 {\n        self.price * self.stock as f64\n    }\n\n    // &amp;mut self = ยืมตัวมันเองมาแก้\n    fn restock(&amp;mut self, amount: u32) {\n        self.stock += amount;\n    }\n}\n\nfn main() {\n    let mut tea = Product::new(\"ชาเย็น\", 40.0);\n    tea.restock(5);\n    println!(\"มูลค่า {}\", tea.total_value());   // 200\n}</code></pre>\n\n<h3>พิมพ์ struct ออกมาดู</h3>\n<pre><code>#[derive(Debug)]\nstruct Point { x: i32, y: i32 }\n\nlet p = Point { x: 1, y: 2 };\nprintln!(\"{:?}\", p);    // Point { x: 1, y: 2 }\nprintln!(\"{:#?}\", p);   // แบบหลายบรรทัด อ่านง่าย</code></pre>\n\n<h2>enum: ค่าที่เป็นได้หนึ่งในหลายแบบ</h2>\n<pre><code>enum Payment {\n    Cash,\n    Card(String),               // เก็บเลขบัตรไว้ด้วย\n    Transfer { bank: String, reference: u64 },\n}</code></pre>\n<p>enum ของ Rust ไม่ใช่แค่รายชื่อ แต่ละแบบเก็บข้อมูลของตัวเองได้ ใช้คู่กับ <code>match</code>:</p>\n<pre><code>fn describe(p: &amp;Payment) -&gt; String {\n    match p {\n        Payment::Cash =&gt; \"เงินสด\".to_string(),\n        Payment::Card(number) =&gt; format!(\"บัตร {number}\"),\n        Payment::Transfer { bank, reference } =&gt; format!(\"โอนผ่าน {bank} อ้างอิง {reference}\"),\n    }\n}</code></pre>\n<p>ถ้าวันหนึ่งเพิ่ม <code>Payment::QrCode</code> คอมไพเลอร์จะชี้ทุก <code>match</code> ที่ยังไม่ได้จัดการแบบใหม่ ไม่มีทางลืม</p>\n\n<h2>Option: ค่าที่อาจไม่มี</h2>\n<p>Rust ไม่มี <code>null</code> ค่าที่อาจไม่มีใช้ <code>Option</code> ซึ่งเป็น enum ธรรมดา:</p>\n<pre><code>enum Option&lt;T&gt; {   // มีอยู่แล้วในภาษา ไม่ต้องเขียนเอง\n    Some(T),        // มีค่า\n    None,           // ไม่มี\n}</code></pre>\n<pre><code>fn find_price(name: &amp;str) -&gt; Option&lt;f64&gt; {\n    match name {\n        \"กาแฟ\" =&gt; Some(45.0),\n        \"ชา\" =&gt; Some(40.0),\n        _ =&gt; None,\n    }\n}\n\nfn main() {\n    match find_price(\"โกโก้\") {\n        Some(p) =&gt; println!(\"ราคา {p}\"),\n        None =&gt; println!(\"ไม่มีขาย\"),\n    }\n\n    // แบบสั้น เมื่อสนใจแค่กรณีที่มีค่า\n    if let Some(p) = find_price(\"ชา\") {\n        println!(\"ชา {p} บาท\");\n    }\n\n    // ใช้ค่าสำรองเมื่อไม่มี\n    let price = find_price(\"น้ำ\").unwrap_or(0.0);\n}</code></pre>\n<div class=\"note\">เพราะ <code>Option</code> บังคับให้จัดการกรณี <code>None</code> ก่อนใช้ค่า บั๊กแบบ \"NullReferenceException\" ที่พบบ่อยในภาษาอื่นจึงแทบไม่เกิดใน Rust</div>\n\n<div class=\"try\">\n<ol>\n<li>สร้าง <code>struct Student { name: String, scores: Vec&lt;u32&gt; }</code> พร้อม method <code>average(&amp;self) -&gt; f64</code></li>\n<li>สร้าง <code>enum Shape { Circle(f64), Rect(f64, f64) }</code> และฟังก์ชัน <code>area</code> ที่ใช้ <code>match</code></li>\n<li>เขียนฟังก์ชันหาตัวเลขที่มากที่สุดในรายการ คืน <code>Option&lt;i32&gt;</code> (รายการว่างคืน <code>None</code>)</li>\n</ol>\n</div>\n<p class=\"muted\">บทนี้มาจากบทเรียน Rust ในคู่มือของสตูดิโอไผ่ · Phai Studio</p>\n")?;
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
