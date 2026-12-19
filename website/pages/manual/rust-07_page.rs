// Written by phs from pages/manual/rust-07.phs and layouts/manual.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::prelude::*;

pub fn render(req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
     let title = "7. Vec, String, HashMap"; 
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
    out.text("<h1>7. Vec, String, HashMap</h1>\n<p class=\"lead\">เก็บข้อมูลหลายชิ้น และเครื่องมือจัดการรายการ</p>\n\n<h2>Vec: รายการที่ยืดหดได้</h2>\n<pre><code>let mut scores: Vec&lt;i32&gt; = Vec::new();\nscores.push(80);\nscores.push(65);\n\nlet names = vec![\"ก้อง\", \"นิด\", \"ต้น\"];   // สร้างพร้อมค่า\n\nprintln!(\"มี {} คน\", names.len());\nprintln!(\"คนแรก {}\", names[0]);         // เกินขนาด = panic\nif let Some(n) = names.get(5) {        // ปลอดภัย ได้ Option\n    println!(\"{n}\");\n}\n\nfor s in &amp;scores {                     // วนแบบยืม รายการยังอยู่\n    println!(\"{s}\");\n}\nscores.sort();\nscores.retain(|s| *s &gt;= 70);           // เก็บเฉพาะที่ผ่านเงื่อนไข\nlet last = scores.pop();               // เอาตัวท้ายออก ได้ Option</code></pre>\n\n<h2>String กับ &amp;str</h2>\n<table>\n  <tr><th></th><th><code>String</code></th><th><code>&amp;str</code></th></tr>\n  <tr><td>คืออะไร</td><td>ข้อความที่เป็นเจ้าของเอง แก้ไขได้</td><td>มุมมองไปยังข้อความที่มีอยู่แล้ว อ่านอย่างเดียว</td></tr>\n  <tr><td>ได้มาจาก</td><td><code>String::from(\"..\")</code>, <code>\"..\".to_string()</code>, <code>format!(..)</code></td><td><code>\"ข้อความในเครื่องหมายคำพูด\"</code>, <code>&amp;my_string</code></td></tr>\n  <tr><td>ใช้เป็นพารามิเตอร์</td><td>เมื่อฟังก์ชันต้องเก็บข้อความไว้</td><td>เมื่อแค่อ่าน (ส่วนใหญ่)</td></tr>\n</table>\n<pre><code>let mut s = String::from(\"สวัสดี\");\ns.push_str(\" ครับ\");\ns.push('!');\nlet full = format!(\"{s} วันนี้ {}\", 18);\n\nprintln!(\"{}\", s.contains(\"ครับ\"));     // true\nprintln!(\"{}\", s.replace(\"ครับ\", \"ค่ะ\"));\nfor word in \"ไผ่ สตูดิโอ ฟรี\".split(' ') {\n    println!(\"{word}\");\n}\nlet trimmed = \"  มีช่องว่าง  \".trim();</code></pre>\n<div class=\"warn\">ข้อความใน Rust เก็บแบบ UTF-8 อักษรไทยหนึ่งตัวใช้ 3 ไบต์ <code>s.len()</code> จึงนับ<b>ไบต์</b> ไม่ใช่ตัวอักษร นับตัวอักษรใช้ <code>s.chars().count()</code> และอย่าตัดข้อความด้วย <code>&amp;s[0..2]</code> กับภาษาไทย เพราะอาจตัดกลางตัวอักษรแล้ว panic ใช้ <code>s.chars().take(2).collect::&lt;String&gt;()</code> แทน</div>\n\n<h2>HashMap: เก็บคู่ คีย์ → ค่า</h2>\n<pre><code>use std::collections::HashMap;\n\nlet mut stock: HashMap&lt;String, u32&gt; = HashMap::new();\nstock.insert(\"กาแฟ\".to_string(), 10);\nstock.insert(\"ชา\".to_string(), 4);\n\nif let Some(n) = stock.get(\"กาแฟ\") {\n    println!(\"กาแฟเหลือ {n}\");\n}\n\n// นับคำ: ถ้ายังไม่มีให้เริ่มที่ 0 แล้วบวก 1\nlet mut counts = HashMap::new();\nfor word in \"ชา กาแฟ ชา ชา\".split(' ') {\n    *counts.entry(word).or_insert(0) += 1;\n}\n\nfor (name, n) in &amp;stock {\n    println!(\"{name}: {n}\");\n}</code></pre>\n\n<h2>Iterator และ closure</h2>\n<p>closure คือฟังก์ชันสั้น ๆ ไม่มีชื่อ เขียนแบบ <code>|x| x * 2</code> ใช้คู่กับ iterator เพื่อแปลงและกรองรายการได้สั้นและอ่านง่าย</p>\n<pre><code>let prices = vec![120, 45, 300, 80];\n\nlet total: i32 = prices.iter().sum();\nlet expensive: Vec&lt;i32&gt; = prices.iter().filter(|p| **p &gt; 100).cloned().collect();\nlet with_vat: Vec&lt;f64&gt; = prices.iter().map(|p| *p as f64 * 1.07).collect();\nlet max = prices.iter().max();                    // Option\nlet any_free = prices.iter().any(|p| *p == 0);    // false\nlet position = prices.iter().position(|p| *p == 300);  // Some(2)</code></pre>\n<div class=\"note\">ถ้ายังไม่ถนัด iterator เขียนด้วย <code>for</code> ธรรมดาก็ได้ผลเหมือนกัน ค่อย ๆ เปลี่ยนเมื่อคุ้นแล้ว</div>\n\n<div class=\"try\">\n<ol>\n<li>รับข้อความยาวหนึ่งย่อหน้า นับว่าแต่ละคำปรากฏกี่ครั้งด้วย <code>HashMap</code> แล้วพิมพ์คำที่ใช้บ่อยที่สุด</li>\n<li>จากรายการคะแนน หาค่าเฉลี่ย คะแนนสูงสุด และจำนวนคนที่ได้มากกว่า 50 ด้วย iterator</li>\n</ol>\n</div>\n<p class=\"muted\">บทนี้มาจากบทเรียน Rust ในคู่มือของสตูดิโอไผ่ · Phai Studio</p>\n")?;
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
