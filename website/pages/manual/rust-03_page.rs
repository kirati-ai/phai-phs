// Written by phs from pages/manual/rust-03.phs and layouts/manual.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::prelude::*;

pub fn render(req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
     let title = "3. เงื่อนไขและการวนซ้ำ"; 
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
    out.text("<h1>3. เงื่อนไขและการวนซ้ำ</h1>\n<p class=\"lead\">ให้โปรแกรมเลือกทำ และทำซ้ำ</p>\n\n<h2>if / else</h2>\n<pre><code>let temp = 36;\nif temp &gt; 37 {\n    println!(\"มีไข้\");\n} else if temp &lt; 35 {\n    println!(\"ตัวเย็นเกินไป\");\n} else {\n    println!(\"ปกติ\");\n}</code></pre>\n<p>เงื่อนไขต้องเป็น <code>bool</code> เท่านั้น <code>if count { }</code> แบบภาษาอื่นใช้ไม่ได้ ต้องเขียน <code>if count != 0 { }</code></p>\n<p>ตัวเปรียบเทียบ: <code>==</code> เท่ากับ, <code>!=</code> ไม่เท่า, <code>&lt;</code> <code>&gt;</code> <code>&lt;=</code> <code>&gt;=</code> และเชื่อมเงื่อนไขด้วย <code>&amp;&amp;</code> (และ), <code>||</code> (หรือ), <code>!</code> (ไม่)</p>\n\n<h3>if ให้ค่าได้</h3>\n<pre><code>let fee = if age &lt; 12 { 50 } else { 100 };</code></pre>\n\n<h2>for: วนตามช่วงหรือตามรายการ</h2>\n<pre><code>for i in 1..=5 {        // 1 ถึง 5\n    println!(\"รอบที่ {i}\");\n}\n\nfor i in 0..3 {         // 0, 1, 2 (ไม่รวม 3)\n    println!(\"{i}\");\n}\n\nlet fruits = [\"มะม่วง\", \"ทุเรียน\", \"มังคุด\"];\nfor f in fruits {\n    println!(\"{f}\");\n}\n\nfor (i, f) in fruits.iter().enumerate() {   // ได้ลำดับด้วย\n    println!(\"{}. {f}\", i + 1);\n}</code></pre>\n\n<h2>while และ loop</h2>\n<pre><code>let mut n = 10;\nwhile n &gt; 0 {\n    println!(\"{n}\");\n    n -= 1;\n}\n\nlet mut tries = 0;\nlet result = loop {        // วนไปเรื่อย ๆ จนกว่าจะ break\n    tries += 1;\n    if tries == 3 {\n        break tries * 10;  // ออกจาก loop พร้อมคืนค่า\n    }\n};\nprintln!(\"{result}\");      // 30</code></pre>\n<p><code>break</code> ออกจากวง, <code>continue</code> ข้ามไปรอบถัดไป</p>\n\n<h2>match: เลือกตามค่า</h2>\n<pre><code>let day = 3;\nlet name = match day {\n    1 =&gt; \"จันทร์\",\n    2 =&gt; \"อังคาร\",\n    3 =&gt; \"พุธ\",\n    4 | 5 =&gt; \"พฤหัสหรือศุกร์\",\n    6..=7 =&gt; \"สุดสัปดาห์\",\n    _ =&gt; \"ไม่มีวันนี้\",\n};</code></pre>\n<p><code>match</code> ต้องครอบคลุม<b>ทุกค่าที่เป็นไปได้</b> <code>_</code> หมายถึง \"อย่างอื่นทั้งหมด\" ถ้าลืม คอมไพเลอร์จะเตือนทันที นี่คือหนึ่งในเหตุผลที่โปรแกรม Rust บั๊กน้อย และจะเห็นพลังของ <code>match</code> จริง ๆ ใน<a href=\"/manual/rust-05\">บทที่ 5</a></p>\n\n<div class=\"try\">\n<ol>\n<li>พิมพ์สูตรคูณแม่ 2 ถึงแม่ 12 (ใช้ <code>for</code> ซ้อน <code>for</code>)</li>\n<li>FizzBuzz: พิมพ์ 1 ถึง 30 แต่ถ้าหาร 3 ลงตัวพิมพ์ <code>Fizz</code> หาร 5 ลงตัวพิมพ์ <code>Buzz</code> หารได้ทั้งสองพิมพ์ <code>FizzBuzz</code> (เศษจากการหารคือ <code>%</code>)</li>\n<li>เขียนฟังก์ชันรับคะแนน แล้วคืนเกรด A B C D F ด้วย <code>match</code> และช่วง <code>80..=100</code></li>\n</ol>\n</div>\n<p class=\"muted\">บทนี้มาจากบทเรียน Rust ในคู่มือของสตูดิโอไผ่ · Phai Studio</p>\n")?;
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
