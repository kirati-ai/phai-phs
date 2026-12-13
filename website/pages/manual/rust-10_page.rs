// Written by phs from pages/manual/rust-10.phs and layouts/manual.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::prelude::*;

pub fn render(req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
     let title = "10. อ่าน error ของคอมไพเลอร์"; 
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
    out.text("<h1>10. อ่าน error ของคอมไพเลอร์</h1>\n<p class=\"lead\">คอมไพเลอร์ของ Rust ไม่ได้ดุ มันเป็นครูที่ละเอียดที่สุดที่คุณจะได้เจอ</p>\n\n<h2>อ่าน error อย่างไร</h2>\n<pre><code>error[E0382]: borrow of moved value: `name`\n --&gt; src/main.rs:4:20\n  |\n2 |     let name = String::from(\"ไผ่\");\n  |         ---- move occurs because `name` has type `String`, which does not implement the `Copy` trait\n3 |     let other = name;\n  |                 ---- value moved here\n4 |     println!(\"{}\", name);\n  |                    ^^^^ value borrowed here after move\n  |\nhelp: consider cloning the value if the performance cost is acceptable\n  |\n3 |     let other = name.clone();\n  |                     ++++++++</code></pre>\n<ol>\n  <li><b>บรรทัดแรก</b> คือปัญหาโดยรวม และรหัส <code>E0382</code></li>\n  <li><b><code>--&gt;</code></b> บอกไฟล์ บรรทัด และคอลัมน์ ใน Phai Studio ดับเบิลคลิกในแท็บ Errors เพื่อไปที่นั่น</li>\n  <li><b>เส้นใต้</b> ชี้แต่ละจุดที่เกี่ยวข้อง พร้อมคำอธิบายสั้น ๆ อ่านตามลำดับเลขบรรทัด จะเห็นเรื่องราวว่าเกิดอะไรขึ้น</li>\n  <li><b><code>help:</code></b> คือวิธีแก้ที่คอมไพเลอร์แนะนำ บ่อยครั้งแก้ตามนี้ได้เลย</li>\n</ol>\n<div class=\"note\">ใน Phai Studio กด <kbd>Ctrl+.</kbd> ที่เส้นหยัก มักมีปุ่มแก้ให้อัตโนมัติ และถ้าอยากรู้ละเอียด เปิดหน้า <code>https://doc.rust-lang.org/error_codes/E0382.html</code> (เปลี่ยนเลขตามรหัส)</div>\n\n<h2>error ที่มือใหม่เจอบ่อย</h2>\n<table>\n  <tr><th>ข้อความ (ส่วนสำคัญ)</th><th>แปลว่า</th><th>แก้อย่างไร</th></tr>\n  <tr><td><code>cannot assign twice to immutable variable</code></td><td>แก้ค่าตัวแปรที่ไม่ได้ประกาศ <code>mut</code></td><td><code>let mut x</code></td></tr>\n  <tr><td><code>mismatched types: expected i32, found f64</code></td><td>ชนิดไม่ตรงกับที่ต้องการ</td><td>แปลงด้วย <code>as</code> หรือ <code>.parse()</code> หรือแก้ชนิดที่ประกาศไว้</td></tr>\n  <tr><td><code>mismatched types: expected i32, found ()</code></td><td>ฟังก์ชันควรคืนค่า แต่บรรทัดสุดท้ายมี <code>;</code></td><td>ลบ <code>;</code> ท้ายบรรทัดที่คืนค่า</td></tr>\n  <tr><td><code>borrow of moved value</code></td><td>ใช้ตัวแปรหลังจากยกให้คนอื่นไปแล้ว</td><td>ส่งเป็น <code>&amp;x</code> แทน หรือ <code>.clone()</code></td></tr>\n  <tr><td><code>cannot borrow `x` as mutable because it is also borrowed as immutable</code></td><td>แก้ค่าขณะที่ยังมีคนยืมอ่านอยู่</td><td>ใช้ค่าที่ยืมให้เสร็จก่อน แล้วค่อยแก้ หรือสลับลำดับ</td></tr>\n  <tr><td><code>cannot borrow `x` as mutable, as it is not declared as mutable</code></td><td>ยืมแก้ตัวแปรที่ไม่มี <code>mut</code></td><td><code>let mut x</code></td></tr>\n  <tr><td><code>cannot find value `x` in this scope</code></td><td>ไม่มีตัวแปรชื่อนี้ตรงนี้ (สะกดผิด หรือประกาศไว้ใน <code>{ }</code> อื่น)</td><td>ตรวจชื่อ และตำแหน่งที่ประกาศ</td></tr>\n  <tr><td><code>cannot find type `HashMap` in this scope</code></td><td>ยังไม่ได้ <code>use</code></td><td><code>use std::collections::HashMap;</code> (หรือกด <kbd>Ctrl+.</kbd>)</td></tr>\n  <tr><td><code>non-exhaustive patterns</code></td><td><code>match</code> ไม่ครบทุกกรณี</td><td>เพิ่มกรณีที่ขาด หรือ <code>_ =&gt;</code></td></tr>\n  <tr><td><code>the `?` operator can only be used in a function that returns `Result`</code></td><td>ใช้ <code>?</code> ในฟังก์ชันที่ไม่ได้คืน <code>Result</code></td><td>เปลี่ยนชนิดที่คืน หรือใช้ <code>match</code></td></tr>\n  <tr><td><code>`Foo` doesn't implement `std::fmt::Display`</code></td><td>พิมพ์ด้วย <code>{}</code> ไม่ได้</td><td>ใช้ <code>{:?}</code> กับ <code>#[derive(Debug)]</code> หรือเขียน <code>impl Display</code></td></tr>\n  <tr><td><code>missing lifetime specifier</code></td><td>คืนค่าที่ยืมมา แต่คอมไพเลอร์ไม่รู้ว่ายืมจากอะไร</td><td>คืนเป็น <code>String</code> แทน <code>&amp;str</code> (ง่ายที่สุด) หรือใส่ lifetime ตาม help</td></tr>\n</table>\n\n<h2>warning ไม่ใช่ error</h2>\n<p>warning (สีเหลือง) ไม่ทำให้ build ล้มเหลว แต่ควรอ่าน เช่น <code>unused variable</code> (ประกาศแล้วไม่ใช้ ถ้าตั้งใจให้ขึ้นต้นชื่อด้วย <code>_</code>) หรือ <code>unused import</code> และ <b>Build &gt; Run Code Analysis</b> (Clippy) จะแนะนำวิธีเขียนที่ดีขึ้นเพิ่มเติม</p>\n\n<h2>เมื่อโปรแกรม panic ตอนรัน</h2>\n<pre><code>thread 'main' panicked at src/main.rs:12:18:\nindex out of bounds: the len is 3 but the index is 5</code></pre>\n<p>บอกไฟล์และบรรทัดชัดเจน รันด้วย <kbd>F5</kbd> แทน <kbd>Ctrl+F5</kbd> ดีบักเกอร์ของ Phai Studio จะหยุดตรงจุดที่ panic ให้ดูค่าตัวแปร (Locals) และเส้นทางที่มาถึง (Call Stack) ได้ทันที</p>\n\n<h2>ทัศนคติที่ช่วยได้</h2>\n<ul>\n  <li>แก้ทีละ error จาก<b>ข้อแรก</b> error ข้อหลัง ๆ มักเป็นผลพวงจากข้อแรก</li>\n  <li>error เยอะไม่ได้แปลว่าโค้ดแย่ บางทีลืม <code>}</code> ตัวเดียวก็ขึ้นเป็นสิบ</li>\n  <li>ทุกครั้งที่คอมไพเลอร์ติ คือบั๊กหนึ่งตัวที่ไม่หลุดไปถึงผู้ใช้</li>\n</ul>\n<p class=\"muted\">บทนี้มาจากบทเรียน Rust ในคู่มือของสตูดิโอไผ่ · Phai Studio</p>\n")?;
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
