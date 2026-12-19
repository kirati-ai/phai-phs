// Written by phs from pages/manual/rust-09.phs and layouts/manual.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::prelude::*;

pub fn render(req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
     let title = "9. โมดูล crate และเทสต์"; 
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
    out.text("<h1>9. โมดูล crate และเทสต์</h1>\n<p class=\"lead\">จัดโค้ดให้เป็นระเบียบ ใช้ไลบรารีของคนอื่น และพิสูจน์ว่าโค้ดถูก</p>\n\n<h2>แยกโค้ดเป็นหลายไฟล์ด้วย mod</h2>\n<pre><code>src/\n├── main.rs\n├── shop.rs        ← โมดูล shop\n└── report.rs      ← โมดูล report</code></pre>\n<pre><code>// main.rs\nmod shop;           // บอกว่ามีไฟล์ shop.rs\nmod report;\n\nuse shop::Product;  // ดึงชื่อมาใช้สั้น ๆ\n\nfn main() {\n    let p = Product::new(\"กาแฟ\", 45.0);\n    report::print(&amp;p);\n}</code></pre>\n<pre><code>// shop.rs\npub struct Product {       // pub = ไฟล์อื่นมองเห็น\n    pub name: String,\n    pub price: f64,\n}\n\nimpl Product {\n    pub fn new(name: &amp;str, price: f64) -&gt; Product {\n        Product { name: name.into(), price }\n    }\n}</code></pre>\n<pre><code>// report.rs\nuse crate::shop::Product;  // crate:: = เริ่มจากรากของโปรเจกต์\n\npub fn print(p: &amp;Product) {\n    println!(\"{} ราคา {}\", p.name, p.price);\n}</code></pre>\n<p>ทุกอย่างเป็น <b>ส่วนตัว</b>โดยค่าเริ่มต้น ต้องใส่ <code>pub</code> ถึงจะใช้จากไฟล์อื่นได้</p>\n\n<h2>ใช้ crate จาก crates.io</h2>\n<p>ใน Phai Studio เปิด <b>Project &gt; Manage Crates</b> ค้นหา แล้วกด Add (เท่ากับ <code>cargo add ชื่อ</code>) Cargo จะเพิ่มบรรทัดใน <code>Cargo.toml</code>:</p>\n<pre><code>[dependencies]\nrand = \"0.8\"\nserde = { version = \"1\", features = [\"derive\"] }</code></pre>\n<pre><code>use rand::Rng;\n\nfn main() {\n    let n = rand::thread_rng().gen_range(1..=6);\n    println!(\"ทอยได้ {n}\");\n}</code></pre>\n<div class=\"note\">ก่อนใช้ crate ไหน ดูที่ crates.io ว่ามีคนดาวน์โหลดเยอะไหม อัปเดตล่าสุดเมื่อไร และอ่านตัวอย่างในหน้าเอกสาร (docs.rs)</div>\n\n<h2>เขียนเทสต์</h2>\n<p>เทสต์คือโค้ดที่ตรวจว่าโค้ดของเราทำงานถูก เขียนไว้ในไฟล์เดียวกันได้เลย:</p>\n<pre><code>pub fn vat(price: f64) -&gt; f64 {\n    price * 0.07\n}\n\npub fn grade(score: u32) -&gt; char {\n    match score {\n        80..=100 =&gt; 'A',\n        70..=79 =&gt; 'B',\n        60..=69 =&gt; 'C',\n        50..=59 =&gt; 'D',\n        _ =&gt; 'F',\n    }\n}\n\n#[cfg(test)]            // คอมไพล์เฉพาะตอนรันเทสต์\nmod tests {\n    use super::*;       // ใช้ทุกอย่างจากไฟล์ข้างบน\n\n    #[test]\n    fn vat_is_seven_percent() {\n        assert_eq!(vat(100.0), 7.0);\n    }\n\n    #[test]\n    fn grades_follow_the_ranges() {\n        assert_eq!(grade(85), 'A');\n        assert_eq!(grade(50), 'D');\n        assert_eq!(grade(10), 'F');\n    }\n\n    #[test]\n    #[should_panic]\n    fn reading_past_the_end_panics() {\n        let v: Vec&lt;i32&gt; = vec![];\n        let _ = v[0];\n    }\n}</code></pre>\n<table>\n  <tr><th>macro</th><th>ตรวจอะไร</th></tr>\n  <tr><td><code>assert!(x)</code></td><td><code>x</code> เป็นจริง</td></tr>\n  <tr><td><code>assert_eq!(a, b)</code></td><td><code>a == b</code> ถ้าไม่เท่าจะแสดงทั้งสองค่า</td></tr>\n  <tr><td><code>assert_ne!(a, b)</code></td><td><code>a != b</code></td></tr>\n</table>\n<p>ใน Phai Studio กด <kbd>Ctrl+R, T</kbd> ผลแต่ละเทสต์ขึ้นในแท็บ Tests ดับเบิลคลิกเทสต์ที่ไม่ผ่านเพื่อไปที่โค้ด และใช้ <b>Test &gt; Analyze Code Coverage</b> ดูว่าบรรทัดไหนยังไม่มีเทสต์ไปถึง (แถบแดงที่ขอบซ้าย)</p>\n\n<div class=\"try\">เพิ่มเทสต์ให้ฟังก์ชันที่คุณเขียนในบทก่อน ๆ อย่างน้อยฟังก์ชันละ 2 เทสต์ ลองทำให้เทสต์หนึ่งไม่ผ่านโดยตั้งใจ แล้วดูว่า Phai Studio แสดงผลอย่างไร</div>\n<p class=\"muted\">บทนี้มาจากบทเรียน Rust ในคู่มือของสตูดิโอไผ่ · Phai Studio</p>\n")?;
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
