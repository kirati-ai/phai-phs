// Written by phs from pages/manual/rust-07.phs and layouts/manual.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::prelude::*;

pub fn render(req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
     let title = "7. Vec, String, HashMap"; 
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
    out.text("<h1>7. Vec, String, HashMap</h1>\n<p class=\"lead\">เก็บข้อมูลหลายชิ้น และเครื่องมือจัดการรายการ</p>\n\n<h2>Vec: รายการที่ยืดหดได้</h2>\n<pre><code>let mut scores: Vec&lt;i32&gt; = Vec::new();\nscores.push(80);\nscores.push(65);\n\nlet names = vec![\"ก้อง\", \"นิด\", \"ต้น\"];   // สร้างพร้อมค่า\n\nprintln!(\"มี {} คน\", names.len());\nprintln!(\"คนแรก {}\", names[0]);         // เกินขนาด = panic\nif let Some(n) = names.get(5) {        // ปลอดภัย ได้ Option\n    println!(\"{n}\");\n}\n\nfor s in &amp;scores {                     // วนแบบยืม รายการยังอยู่\n    println!(\"{s}\");\n}\nscores.sort();\nscores.retain(|s| *s &gt;= 70);           // เก็บเฉพาะที่ผ่านเงื่อนไข\nlet last = scores.pop();               // เอาตัวท้ายออก ได้ Option</code></pre>\n\n<h2>String กับ &amp;str</h2>\n<table>\n  <tr><th></th><th><code>String</code></th><th><code>&amp;str</code></th></tr>\n  <tr><td>คืออะไร</td><td>ข้อความที่เป็นเจ้าของเอง แก้ไขได้</td><td>มุมมองไปยังข้อความที่มีอยู่แล้ว อ่านอย่างเดียว</td></tr>\n  <tr><td>ได้มาจาก</td><td><code>String::from(\"..\")</code>, <code>\"..\".to_string()</code>, <code>format!(..)</code></td><td><code>\"ข้อความในเครื่องหมายคำพูด\"</code>, <code>&amp;my_string</code></td></tr>\n  <tr><td>ใช้เป็นพารามิเตอร์</td><td>เมื่อฟังก์ชันต้องเก็บข้อความไว้</td><td>เมื่อแค่อ่าน (ส่วนใหญ่)</td></tr>\n</table>\n<pre><code>let mut s = String::from(\"สวัสดี\");\ns.push_str(\" ครับ\");\ns.push('!');\nlet full = format!(\"{s} วันนี้ {}\", 18);\n\nprintln!(\"{}\", s.contains(\"ครับ\"));     // true\nprintln!(\"{}\", s.replace(\"ครับ\", \"ค่ะ\"));\nfor word in \"ไผ่ สตูดิโอ ฟรี\".split(' ') {\n    println!(\"{word}\");\n}\nlet trimmed = \"  มีช่องว่าง  \".trim();</code></pre>\n<div class=\"warn\">ข้อความใน Rust เก็บแบบ UTF-8 อักษรไทยหนึ่งตัวใช้ 3 ไบต์ <code>s.len()</code> จึงนับ<b>ไบต์</b> ไม่ใช่ตัวอักษร นับตัวอักษรใช้ <code>s.chars().count()</code> และอย่าตัดข้อความด้วย <code>&amp;s[0..2]</code> กับภาษาไทย เพราะอาจตัดกลางตัวอักษรแล้ว panic ใช้ <code>s.chars().take(2).collect::&lt;String&gt;()</code> แทน</div>\n\n<h2>HashMap: เก็บคู่ คีย์ → ค่า</h2>\n<pre><code>use std::collections::HashMap;\n\nlet mut stock: HashMap&lt;String, u32&gt; = HashMap::new();\nstock.insert(\"กาแฟ\".to_string(), 10);\nstock.insert(\"ชา\".to_string(), 4);\n\nif let Some(n) = stock.get(\"กาแฟ\") {\n    println!(\"กาแฟเหลือ {n}\");\n}\n\n// นับคำ: ถ้ายังไม่มีให้เริ่มที่ 0 แล้วบวก 1\nlet mut counts = HashMap::new();\nfor word in \"ชา กาแฟ ชา ชา\".split(' ') {\n    *counts.entry(word).or_insert(0) += 1;\n}\n\nfor (name, n) in &amp;stock {\n    println!(\"{name}: {n}\");\n}</code></pre>\n\n<h2>Iterator และ closure</h2>\n<p>closure คือฟังก์ชันสั้น ๆ ไม่มีชื่อ เขียนแบบ <code>|x| x * 2</code> ใช้คู่กับ iterator เพื่อแปลงและกรองรายการได้สั้นและอ่านง่าย</p>\n<pre><code>let prices = vec![120, 45, 300, 80];\n\nlet total: i32 = prices.iter().sum();\nlet expensive: Vec&lt;i32&gt; = prices.iter().filter(|p| **p &gt; 100).cloned().collect();\nlet with_vat: Vec&lt;f64&gt; = prices.iter().map(|p| *p as f64 * 1.07).collect();\nlet max = prices.iter().max();                    // Option\nlet any_free = prices.iter().any(|p| *p == 0);    // false\nlet position = prices.iter().position(|p| *p == 300);  // Some(2)</code></pre>\n<div class=\"note\">ถ้ายังไม่ถนัด iterator เขียนด้วย <code>for</code> ธรรมดาก็ได้ผลเหมือนกัน ค่อย ๆ เปลี่ยนเมื่อคุ้นแล้ว</div>\n\n<div class=\"try\">\n<ol>\n<li>รับข้อความยาวหนึ่งย่อหน้า นับว่าแต่ละคำปรากฏกี่ครั้งด้วย <code>HashMap</code> แล้วพิมพ์คำที่ใช้บ่อยที่สุด</li>\n<li>จากรายการคะแนน หาค่าเฉลี่ย คะแนนสูงสุด และจำนวนคนที่ได้มากกว่า 50 ด้วย iterator</li>\n</ol>\n</div>\n<p class=\"muted\">บทนี้มาจากบทเรียน Rust ในคู่มือของสตูดิโอไผ่ · Phai Studio</p>\n")?;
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
