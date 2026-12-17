// Written by phs from pages/manual/rust-01.phs and layouts/manual.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::prelude::*;

pub fn render(req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
     let title = "1. เริ่มต้นกับ Rust"; 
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
    out.text("<h1>1. เริ่มต้นกับ Rust</h1>\n<p class=\"lead\">Rust คืออะไร ทำไมถึงน่าเรียน และโปรแกรมแรกของคุณ</p>\n\n<h2>Rust คืออะไร</h2>\n<p>Rust เป็นภาษาโปรแกรมที่ได้โปรแกรมเร็วเท่า C และ C++ แต่ปลอดภัยกว่ามาก คอมไพเลอร์ของ Rust ตรวจโค้ดอย่างละเอียดก่อนจะยอมสร้างโปรแกรมให้ จึงจับบั๊กประเภทที่ภาษาอื่นปล่อยหลุดไปถึงผู้ใช้ได้ตั้งแต่ตอนเขียน เช่น ใช้หน่วยความจำที่คืนไปแล้ว ลืมจัดการกรณีที่ไม่มีค่า หรือสองเธรดแก้ข้อมูลเดียวกันพร้อมกัน</p>\n<p>Rust ใช้สร้างได้ทั้งโปรแกรมบน Windows, เว็บเซิร์ฟเวอร์, เครื่องมือบรรทัดคำสั่ง, เกม ไปจนถึงระบบปฏิบัติการ</p>\n\n<h2>ภาษาคอมไพล์ หมายความว่าอะไร</h2>\n<p>โค้ด Rust ที่คุณเขียน (ไฟล์ <code>.rs</code>) คอมพิวเตอร์ยังรันไม่ได้ทันที ต้องผ่าน<b>คอมไพเลอร์</b> (<code>rustc</code>) ก่อน มันจะแปลงโค้ดเป็นไฟล์ <code>.exe</code> ที่รันได้เลย ขั้นตอนนี้เรียกว่า <b>build</b> ถ้าโค้ดผิด คอมไพเลอร์จะไม่ยอมสร้าง <code>.exe</code> และบอกว่าผิดตรงไหน</p>\n\n<h2>Cargo: ผู้ช่วยจัดการโปรเจกต์</h2>\n<p>ใน Rust แทบไม่มีใครเรียก <code>rustc</code> เอง เราใช้ <b>Cargo</b> ซึ่งมากับ Rust อยู่แล้ว Cargo ทำหน้าที่สร้างโปรเจกต์ build รันเทสต์ และดาวน์โหลดไลบรารี (ใน Rust เรียกไลบรารีว่า <b>crate</b>) จาก <a href=\"https://crates.io\">crates.io</a></p>\n<table>\n  <tr><th>คำสั่ง</th><th>ทำอะไร</th><th>ใน Phai Studio</th></tr>\n  <tr><td><code>cargo new ชื่อ</code></td><td>สร้างโปรเจกต์ใหม่</td><td>File &gt; New project</td></tr>\n  <tr><td><code>cargo build</code></td><td>build</td><td><kbd>Ctrl+B</kbd></td></tr>\n  <tr><td><code>cargo run</code></td><td>build แล้วรัน</td><td><kbd>Ctrl+F5</kbd></td></tr>\n  <tr><td><code>cargo test</code></td><td>รันเทสต์</td><td><kbd>Ctrl+R, T</kbd></td></tr>\n  <tr><td><code>cargo add ชื่อ</code></td><td>เพิ่ม crate</td><td>Project &gt; Manage Crates</td></tr>\n</table>\n\n<h2>โครงสร้างโปรเจกต์</h2>\n<pre><code>hello/\n├── Cargo.toml      ← ชื่อโปรเจกต์ เวอร์ชัน และ crate ที่ใช้\n└── src/\n    └── main.rs     ← โปรแกรมเริ่มทำงานที่นี่</code></pre>\n\n<h2>โปรแกรมแรก</h2>\n<pre><code>fn main() {\n    println!(\"สวัสดี Rust!\");\n}</code></pre>\n<ul>\n  <li><code>fn</code> คือการประกาศฟังก์ชัน <code>main</code> เป็นฟังก์ชันพิเศษ โปรแกรมเริ่มที่นี่เสมอ</li>\n  <li><code>{ }</code> ครอบสิ่งที่อยู่ในฟังก์ชัน</li>\n  <li><code>println!</code> พิมพ์ข้อความแล้วขึ้นบรรทัดใหม่ เครื่องหมาย <code>!</code> บอกว่ามันเป็น <b>macro</b> (ตอนนี้คิดว่าเป็นฟังก์ชันชนิดพิเศษไปก่อน)</li>\n  <li>ทุกคำสั่งจบด้วย <code>;</code></li>\n</ul>\n\n<h3>ใส่ค่าลงในข้อความ</h3>\n<pre><code>fn main() {\n    let name = \"ไผ่\";\n    let age = 7;\n    println!(\"ชื่อ {name} อายุ {age} ปี\");\n    println!(\"ปีหน้าอายุ {} ปี\", age + 1);\n}</code></pre>\n<p>เขียนชื่อตัวแปรใน <code>{ }</code> ได้เลย หรือใช้ <code>{}</code> เปล่า ๆ แล้วใส่ค่าตามหลัง</p>\n\n<h3>Comment</h3>\n<pre><code>// บรรทัดนี้คอมไพเลอร์ไม่อ่าน ใช้อธิบายโค้ด\n/* หรือแบบ\n   หลายบรรทัด */\n/// comment สามขีด ใช้อธิบายฟังก์ชันที่อยู่ข้างล่าง แสดงตอนเอาเมาส์ชี้</code></pre>\n\n<div class=\"try\">สร้างโปรเจกต์ใหม่แบบ console ใน Phai Studio หรือ <code>cargo new hello</code> แก้ <code>main.rs</code> ให้พิมพ์ชื่อของคุณสามบรรทัด กด <kbd>Ctrl+F5</kbd> แล้วลองลบ <code>;</code> ออกหนึ่งตัวเพื่อดูว่าคอมไพเลอร์บอกอะไร</div>\n<p class=\"muted\">บทนี้มาจากบทเรียน Rust ในคู่มือของสตูดิโอไผ่ · Phai Studio</p>\n")?;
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
