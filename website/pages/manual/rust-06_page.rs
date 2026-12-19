// Written by phs from pages/manual/rust-06.phs and layouts/manual.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::prelude::*;

pub fn render(req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
     let title = "6. จัดการข้อผิดพลาด"; 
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
    out.text("<h1>6. จัดการข้อผิดพลาด</h1>\n<p class=\"lead\">panic, Result และเครื่องหมาย ?</p>\n\n<h2>สองแบบของข้อผิดพลาด</h2>\n<ul>\n  <li><b>ข้อผิดพลาดที่คาดได้</b> เช่น ไฟล์ไม่มี ผู้ใช้พิมพ์ตัวเลขผิด เน็ตหลุด ควรจัดการและบอกผู้ใช้ ใช้ <code>Result</code></li>\n  <li><b>บั๊ก</b> สิ่งที่ไม่ควรเกิดเลยถ้าโค้ดถูก เช่น อ่านตำแหน่งเกินขนาดรายการ Rust จะ <code>panic</code> คือหยุดโปรแกรมพร้อมบอกว่าเกิดที่ไหน</li>\n</ul>\n\n<h2>panic</h2>\n<pre><code>let list = vec![1, 2, 3];\nlet x = list[10];   // panic: index out of bounds: the len is 3 but the index is 10\npanic!(\"ไม่ควรมาถึงตรงนี้\");  // สั่ง panic เอง</code></pre>\n<p>ใน Phai Studio ถ้ารันด้วย <kbd>F5</kbd> ดีบักเกอร์จะหยุดตรงจุดที่ panic ให้ดูค่าตัวแปรและ Call Stack ได้ทันที</p>\n\n<h2>Result: สำเร็จ หรือ ผิดพลาด</h2>\n<pre><code>enum Result&lt;T, E&gt; {   // มีอยู่แล้วในภาษา\n    Ok(T),             // สำเร็จ ได้ค่า T\n    Err(E),            // ผิดพลาด ได้รายละเอียด E\n}</code></pre>\n<pre><code>fn main() {\n    let input = \"12a\";\n    match input.parse::&lt;i32&gt;() {\n        Ok(n) =&gt; println!(\"ได้ตัวเลข {n}\"),\n        Err(e) =&gt; println!(\"ไม่ใช่ตัวเลข: {e}\"),\n    }\n}</code></pre>\n\n<h3>เขียนฟังก์ชันที่คืน Result เอง</h3>\n<pre><code>fn withdraw(balance: f64, amount: f64) -&gt; Result&lt;f64, String&gt; {\n    if amount &lt;= 0.0 {\n        return Err(\"จำนวนเงินต้องมากกว่าศูนย์\".to_string());\n    }\n    if amount &gt; balance {\n        return Err(format!(\"เงินไม่พอ มี {balance} แต่จะถอน {amount}\"));\n    }\n    Ok(balance - amount)\n}</code></pre>\n\n<h2>เครื่องหมาย ? : ส่งต่อข้อผิดพลาด</h2>\n<p>เมื่อฟังก์ชันของเราเองก็คืน <code>Result</code> ใส่ <code>?</code> หลังสิ่งที่อาจผิดพลาด ถ้าผิด มันจะคืน <code>Err</code> ออกจากฟังก์ชันทันที ถ้าสำเร็จ ได้ค่าข้างในมาใช้ต่อ</p>\n<pre><code>use std::fs;\n\nfn read_total(path: &amp;str) -&gt; Result&lt;i32, Box&lt;dyn std::error::Error&gt;&gt; {\n    let text = fs::read_to_string(path)?;     // ไฟล์ไม่มี? คืน Err เลย\n    let mut total = 0;\n    for line in text.lines() {\n        total += line.trim().parse::&lt;i32&gt;()?;  // ไม่ใช่ตัวเลข? คืน Err เลย\n    }\n    Ok(total)\n}\n\nfn main() {\n    match read_total(\"numbers.txt\") {\n        Ok(t) =&gt; println!(\"รวม {t}\"),\n        Err(e) =&gt; println!(\"อ่านไม่ได้: {e}\"),\n    }\n}</code></pre>\n<div class=\"note\"><code>Box&lt;dyn std::error::Error&gt;</code> แปลว่า \"ข้อผิดพลาดชนิดไหนก็ได้\" สะดวกเวลาฟังก์ชันอาจผิดได้หลายแบบ</div>\n\n<h2>unwrap และ expect</h2>\n<pre><code>let n: i32 = \"42\".parse().unwrap();                 // ผิดเมื่อไรก็ panic\nlet n: i32 = \"42\".parse().expect(\"ต้องเป็นตัวเลข\");  // panic พร้อมข้อความที่เราเขียน</code></pre>\n<p>ใช้ได้ตอนทดลองหรือเมื่อมั่นใจว่าไม่มีทางผิด แต่ในโปรแกรมจริงที่รับข้อมูลจากผู้ใช้ ควรใช้ <code>match</code>, <code>if let</code> หรือ <code>?</code> แทน</p>\n\n<h2>วิธีที่ใช้บ่อย</h2>\n<table>\n  <tr><th>เขียน</th><th>ได้อะไร</th></tr>\n  <tr><td><code>x.unwrap_or(0)</code></td><td>ค่าข้างใน หรือ 0 ถ้าผิด/ไม่มี</td></tr>\n  <tr><td><code>x.unwrap_or_default()</code></td><td>ค่าข้างใน หรือค่าว่างของชนิดนั้น</td></tr>\n  <tr><td><code>x.is_ok()</code>, <code>x.is_err()</code></td><td>สำเร็จไหม</td></tr>\n  <tr><td><code>x.ok()</code></td><td>แปลง <code>Result</code> เป็น <code>Option</code></td></tr>\n  <tr><td><code>x.map_err(|e| e.to_string())</code></td><td>เปลี่ยนชนิดของข้อผิดพลาด</td></tr>\n</table>\n\n<div class=\"try\">\n<ol>\n<li>ในโปรแกรมฟอร์มของคุณ อ่านตัวเลขจากช่องพิมพ์ด้วย <code>parse</code> ถ้าผิดให้แสดงข้อความเตือนใน label แทนการ panic</li>\n<li>เขียน <code>fn divide(a: f64, b: f64) -&gt; Result&lt;f64, String&gt;</code> ที่คืน Err เมื่อ b เป็นศูนย์</li>\n</ol>\n</div>\n<p class=\"muted\">บทนี้มาจากบทเรียน Rust ในคู่มือของสตูดิโอไผ่ · Phai Studio</p>\n")?;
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
