// Written by phs from pages/rust-03.phs and layouts/main.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::prelude::*;

pub fn render(req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
     let title = "3. เงื่อนไขและการวนซ้ำ"; 
    out.text("<!doctype html>\n<html lang=\"th\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>")?;
    out.value(&( title ))?;
    out.text(" - ")?;
    out.value(&( site_name() ))?;
    out.text("</title>\n<link rel=\"stylesheet\" href=\"/help.css\">\n<link rel=\"icon\" href=\"/logo.svg\">\n<script")?;
    out.text(&req.nonce_attr())?;
    out.text(">try{if(JSON.parse(localStorage.getItem('phai-help-hidden'))&&innerWidth>860)document.documentElement.classList.add('nav-hidden')}catch(e){}</script>\n<script src=\"/help.js\" defer")?;
    out.text(&req.nonce_attr())?;
    out.text("></script>\n</head>\n<body>\n<div class=\"layout\">\n<nav id=\"nav\">\n<div class=\"nav-head\"><a class=\"brand\" href=\"/\"><img src=\"/logo.svg\" alt=\"\" width=\"26\" height=\"26\">")?;
    out.value(&( site_name() ))?;
    out.text("</a><button class=\"nav-close\" type=\"button\" title=\"ปิดเมนู\" aria-label=\"ปิดเมนู\"><svg class=\"ni\" viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"M15 6l-6 6 6 6M20 6l-6 6 6 6\"/></svg></button><input class=\"nav-search\" type=\"search\" placeholder=\"ค้นหาในเมนู…\" aria-label=\"ค้นหาในเมนู\"></div>\n<div class=\"nav-body\">\n<a href=\"/\"")?;
     if req.path() == "/" { 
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
    out.text("<h1>3. เงื่อนไขและการวนซ้ำ</h1>\n<p class=\"lead\">ให้โปรแกรมเลือกทำ และทำซ้ำ</p>\n\n<h2>if / else</h2>\n<pre><code>let temp = 36;\nif temp &gt; 37 {\n    println!(\"มีไข้\");\n} else if temp &lt; 35 {\n    println!(\"ตัวเย็นเกินไป\");\n} else {\n    println!(\"ปกติ\");\n}</code></pre>\n<p>เงื่อนไขต้องเป็น <code>bool</code> เท่านั้น <code>if count { }</code> แบบภาษาอื่นใช้ไม่ได้ ต้องเขียน <code>if count != 0 { }</code></p>\n<p>ตัวเปรียบเทียบ: <code>==</code> เท่ากับ, <code>!=</code> ไม่เท่า, <code>&lt;</code> <code>&gt;</code> <code>&lt;=</code> <code>&gt;=</code> และเชื่อมเงื่อนไขด้วย <code>&amp;&amp;</code> (และ), <code>||</code> (หรือ), <code>!</code> (ไม่)</p>\n\n<h3>if ให้ค่าได้</h3>\n<pre><code>let fee = if age &lt; 12 { 50 } else { 100 };</code></pre>\n\n<h2>for: วนตามช่วงหรือตามรายการ</h2>\n<pre><code>for i in 1..=5 {        // 1 ถึง 5\n    println!(\"รอบที่ {i}\");\n}\n\nfor i in 0..3 {         // 0, 1, 2 (ไม่รวม 3)\n    println!(\"{i}\");\n}\n\nlet fruits = [\"มะม่วง\", \"ทุเรียน\", \"มังคุด\"];\nfor f in fruits {\n    println!(\"{f}\");\n}\n\nfor (i, f) in fruits.iter().enumerate() {   // ได้ลำดับด้วย\n    println!(\"{}. {f}\", i + 1);\n}</code></pre>\n\n<h2>while และ loop</h2>\n<pre><code>let mut n = 10;\nwhile n &gt; 0 {\n    println!(\"{n}\");\n    n -= 1;\n}\n\nlet mut tries = 0;\nlet result = loop {        // วนไปเรื่อย ๆ จนกว่าจะ break\n    tries += 1;\n    if tries == 3 {\n        break tries * 10;  // ออกจาก loop พร้อมคืนค่า\n    }\n};\nprintln!(\"{result}\");      // 30</code></pre>\n<p><code>break</code> ออกจากวง, <code>continue</code> ข้ามไปรอบถัดไป</p>\n\n<h2>match: เลือกตามค่า</h2>\n<pre><code>let day = 3;\nlet name = match day {\n    1 =&gt; \"จันทร์\",\n    2 =&gt; \"อังคาร\",\n    3 =&gt; \"พุธ\",\n    4 | 5 =&gt; \"พฤหัสหรือศุกร์\",\n    6..=7 =&gt; \"สุดสัปดาห์\",\n    _ =&gt; \"ไม่มีวันนี้\",\n};</code></pre>\n<p><code>match</code> ต้องครอบคลุม<b>ทุกค่าที่เป็นไปได้</b> <code>_</code> หมายถึง \"อย่างอื่นทั้งหมด\" ถ้าลืม คอมไพเลอร์จะเตือนทันที นี่คือหนึ่งในเหตุผลที่โปรแกรม Rust บั๊กน้อย และจะเห็นพลังของ <code>match</code> จริง ๆ ใน<a href=\"/rust-05\">บทที่ 5</a></p>\n\n<div class=\"try\">\n<ol>\n<li>พิมพ์สูตรคูณแม่ 2 ถึงแม่ 12 (ใช้ <code>for</code> ซ้อน <code>for</code>)</li>\n<li>FizzBuzz: พิมพ์ 1 ถึง 30 แต่ถ้าหาร 3 ลงตัวพิมพ์ <code>Fizz</code> หาร 5 ลงตัวพิมพ์ <code>Buzz</code> หารได้ทั้งสองพิมพ์ <code>FizzBuzz</code> (เศษจากการหารคือ <code>%</code>)</li>\n<li>เขียนฟังก์ชันรับคะแนน แล้วคืนเกรด A B C D F ด้วย <code>match</code> และช่วง <code>80..=100</code></li>\n</ol>\n</div>\n<p class=\"muted\">บทนี้มาจากบทเรียน Rust ในคู่มือของสตูดิโอไผ่ · Phai Studio</p>\n")?;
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
    out.text("</div>\n<p class=\"muted\">ภาษาไผ่ พัฒนาด้วยภาษา Rust · คู่มือนี้เองก็เป็นเว็บภาษาไผ่</p>\n</main>\n</div>\n</body>\n</html>\n")?;
    Ok(())
}
