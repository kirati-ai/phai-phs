// Written by phs from pages/manual/rust-06.phs and layouts/manual.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::prelude::*;

pub fn render(req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
     let title = "6. จัดการข้อผิดพลาด"; 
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
    out.text("<h1>6. จัดการข้อผิดพลาด</h1>\n<p class=\"lead\">panic, Result และเครื่องหมาย ?</p>\n\n<h2>สองแบบของข้อผิดพลาด</h2>\n<ul>\n  <li><b>ข้อผิดพลาดที่คาดได้</b> เช่น ไฟล์ไม่มี ผู้ใช้พิมพ์ตัวเลขผิด เน็ตหลุด ควรจัดการและบอกผู้ใช้ ใช้ <code>Result</code></li>\n  <li><b>บั๊ก</b> สิ่งที่ไม่ควรเกิดเลยถ้าโค้ดถูก เช่น อ่านตำแหน่งเกินขนาดรายการ Rust จะ <code>panic</code> คือหยุดโปรแกรมพร้อมบอกว่าเกิดที่ไหน</li>\n</ul>\n\n<h2>panic</h2>\n<pre><code>let list = vec![1, 2, 3];\nlet x = list[10];   // panic: index out of bounds: the len is 3 but the index is 10\npanic!(\"ไม่ควรมาถึงตรงนี้\");  // สั่ง panic เอง</code></pre>\n<p>ใน Phai Studio ถ้ารันด้วย <kbd>F5</kbd> ดีบักเกอร์จะหยุดตรงจุดที่ panic ให้ดูค่าตัวแปรและ Call Stack ได้ทันที</p>\n\n<h2>Result: สำเร็จ หรือ ผิดพลาด</h2>\n<pre><code>enum Result&lt;T, E&gt; {   // มีอยู่แล้วในภาษา\n    Ok(T),             // สำเร็จ ได้ค่า T\n    Err(E),            // ผิดพลาด ได้รายละเอียด E\n}</code></pre>\n<pre><code>fn main() {\n    let input = \"12a\";\n    match input.parse::&lt;i32&gt;() {\n        Ok(n) =&gt; println!(\"ได้ตัวเลข {n}\"),\n        Err(e) =&gt; println!(\"ไม่ใช่ตัวเลข: {e}\"),\n    }\n}</code></pre>\n\n<h3>เขียนฟังก์ชันที่คืน Result เอง</h3>\n<pre><code>fn withdraw(balance: f64, amount: f64) -&gt; Result&lt;f64, String&gt; {\n    if amount &lt;= 0.0 {\n        return Err(\"จำนวนเงินต้องมากกว่าศูนย์\".to_string());\n    }\n    if amount &gt; balance {\n        return Err(format!(\"เงินไม่พอ มี {balance} แต่จะถอน {amount}\"));\n    }\n    Ok(balance - amount)\n}</code></pre>\n\n<h2>เครื่องหมาย ? : ส่งต่อข้อผิดพลาด</h2>\n<p>เมื่อฟังก์ชันของเราเองก็คืน <code>Result</code> ใส่ <code>?</code> หลังสิ่งที่อาจผิดพลาด ถ้าผิด มันจะคืน <code>Err</code> ออกจากฟังก์ชันทันที ถ้าสำเร็จ ได้ค่าข้างในมาใช้ต่อ</p>\n<pre><code>use std::fs;\n\nfn read_total(path: &amp;str) -&gt; Result&lt;i32, Box&lt;dyn std::error::Error&gt;&gt; {\n    let text = fs::read_to_string(path)?;     // ไฟล์ไม่มี? คืน Err เลย\n    let mut total = 0;\n    for line in text.lines() {\n        total += line.trim().parse::&lt;i32&gt;()?;  // ไม่ใช่ตัวเลข? คืน Err เลย\n    }\n    Ok(total)\n}\n\nfn main() {\n    match read_total(\"numbers.txt\") {\n        Ok(t) =&gt; println!(\"รวม {t}\"),\n        Err(e) =&gt; println!(\"อ่านไม่ได้: {e}\"),\n    }\n}</code></pre>\n<div class=\"note\"><code>Box&lt;dyn std::error::Error&gt;</code> แปลว่า \"ข้อผิดพลาดชนิดไหนก็ได้\" สะดวกเวลาฟังก์ชันอาจผิดได้หลายแบบ</div>\n\n<h2>unwrap และ expect</h2>\n<pre><code>let n: i32 = \"42\".parse().unwrap();                 // ผิดเมื่อไรก็ panic\nlet n: i32 = \"42\".parse().expect(\"ต้องเป็นตัวเลข\");  // panic พร้อมข้อความที่เราเขียน</code></pre>\n<p>ใช้ได้ตอนทดลองหรือเมื่อมั่นใจว่าไม่มีทางผิด แต่ในโปรแกรมจริงที่รับข้อมูลจากผู้ใช้ ควรใช้ <code>match</code>, <code>if let</code> หรือ <code>?</code> แทน</p>\n\n<h2>วิธีที่ใช้บ่อย</h2>\n<table>\n  <tr><th>เขียน</th><th>ได้อะไร</th></tr>\n  <tr><td><code>x.unwrap_or(0)</code></td><td>ค่าข้างใน หรือ 0 ถ้าผิด/ไม่มี</td></tr>\n  <tr><td><code>x.unwrap_or_default()</code></td><td>ค่าข้างใน หรือค่าว่างของชนิดนั้น</td></tr>\n  <tr><td><code>x.is_ok()</code>, <code>x.is_err()</code></td><td>สำเร็จไหม</td></tr>\n  <tr><td><code>x.ok()</code></td><td>แปลง <code>Result</code> เป็น <code>Option</code></td></tr>\n  <tr><td><code>x.map_err(|e| e.to_string())</code></td><td>เปลี่ยนชนิดของข้อผิดพลาด</td></tr>\n</table>\n\n<div class=\"try\">\n<ol>\n<li>ในโปรแกรมฟอร์มของคุณ อ่านตัวเลขจากช่องพิมพ์ด้วย <code>parse</code> ถ้าผิดให้แสดงข้อความเตือนใน label แทนการ panic</li>\n<li>เขียน <code>fn divide(a: f64, b: f64) -&gt; Result&lt;f64, String&gt;</code> ที่คืน Err เมื่อ b เป็นศูนย์</li>\n</ol>\n</div>\n<p class=\"muted\">บทนี้มาจากบทเรียน Rust ในคู่มือของสตูดิโอไผ่ · Phai Studio</p>\n")?;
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
