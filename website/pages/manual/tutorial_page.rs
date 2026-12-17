// Written by phs from pages/manual/tutorial.phs and layouts/manual.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::page_25_tutorial::*;
use crate::phs_site::prelude::*;

pub fn render(page: &Page, req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
    let Page { .. } = page;
     let title = req.tr("ร้านแรก ทีละขั้น", "A first shop, step by step"); 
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
    out.text("<h1>")?;
    phs_put!(out, (req.tr("ร้านแรก ทีละขั้น", "A first shop, step by step")))?;
    out.text("</h1>\n")?;
    if req.lang() == "th" {
    out.text("<p class=\"lead\">ทำร้านค้าเล็ก ๆ มีหน้ารายการสินค้า หน้าสินค้าแต่ละชิ้น และฟอร์มสั่งซื้อ</p>\n<p>ทำตามทีละขั้น ทุกขั้นบันทึกแล้วดูผลในเบราว์เซอร์ได้ทันที โค้ดทั้งหมดในหน้านี้คือร้านตัวอย่างที่ build และรันได้จริง (<code>manual/examples/shop</code>)</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p class=\"lead\">Make a small shop: a product list, a page for each product, and an order form.</p>\n<p>Follow it one step at a time; after each step, save and see the result in the browser at once. All the code on this page is the sample shop, which really builds and runs (<code>manual/examples/shop</code>).</p>\n")?;
    }
    out.text("\n<h2>")?;
    phs_put!(out, (req.tr("1. สร้างเว็บ", "1. Make the site")))?;
    out.text("</h2>\n<pre><code>phs new shop ")?;
    phs_put!(out, (req.tr("ร้านของฉัน", "\"My shop\"")))?;
    out.text("\ncd shop\nphs dev</code></pre>\n")?;
    if req.lang() == "th" {
    out.text("<p>เปิด http://127.0.0.1:8080 จะเห็นหน้าแรกที่ <code>phs new</code> ทำให้ ปล่อย <code>phs dev</code> รันทิ้งไว้ ทุกครั้งที่บันทึกไฟล์ มัน build ใหม่และรีเฟรชเบราว์เซอร์ให้เอง</p>\n<div class=\"note\">ถ้าบันทึกแล้วโค้ดผิด <code>phs dev</code> บอกไฟล์และบรรทัดที่ผิด และเว็บรุ่นล่าสุดที่ build ผ่านยังรันอยู่ต่อ</div>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>Open http://127.0.0.1:8080 and you will see the first page <code>phs new</code> made. Leave <code>phs dev</code> running: each time you save a file, it builds again and refreshes the browser for you.</p>\n<div class=\"note\">If you save code with a mistake, <code>phs dev</code> names the file and line, and the last version that built keeps running.</div>\n")?;
    }
    out.text("\n<h2>")?;
    phs_put!(out, (req.tr("2. สินค้าของร้าน:", "2. The shop's products:")))?;
    out.text(" <code>src/site.rs</code></h2>\n")?;
    if req.lang() == "th" {
    out.text("<p>ทุกอย่างใน <code>src/site.rs</code> ทุกหน้ามองเห็น ตอนนี้ใส่สินค้าไว้ในโค้ดก่อน หน้า <a href=\"/manual/database\">ต่อฐานข้อมูล</a> จะย้ายไปไว้ในฐานข้อมูลไผ่</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>Every page sees everything in <code>src/site.rs</code>. For now the products are in the code; the <a href=\"/manual/database\">database</a> page moves them into Phai SQL.</p>\n")?;
    }
    out.text("<pre><code>")?;
    phs_put!(out, ( SITE ))?;
    out.text("</code></pre>\n\n<h2>")?;
    phs_put!(out, (req.tr("3. หน้ารายการสินค้า:", "3. The product list:")))?;
    out.text(" <code>pages/index.phs</code> ")?;
    phs_put!(out, (req.tr("และ", "and")))?;
    out.text(" <code>pages/index.rs</code></h2>\n")?;
    if req.lang() == "th" {
    out.text("<p>หน้าแบ่งเป็นสองไฟล์: <code>.rs</code> เตรียมข้อมูล <code>.phs</code> แสดง</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>A page is split into two files: the <code>.rs</code> gets the data ready, the <code>.phs</code> shows it.</p>\n")?;
    }
    out.text("<pre><code>")?;
    phs_put!(out, ( INDEX_RS ))?;
    out.text("</code></pre>\n")?;
    if req.lang() == "th" {
    out.text("<p><code>load</code> ถูกเรียกทุกครั้งที่มีคนเปิดหน้า สิ่งที่มันคืน (<code>Page</code>) คือสิ่งที่หน้า <code>.phs</code> เห็น: ฟิลด์ <code>items</code> ใช้ในหน้าได้เลย</p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p><code>load</code> is called each time someone opens the page. What it returns (<code>Page</code>) is what the <code>.phs</code> page sees: the field <code>items</code> can be used in the page as it is.</p>\n")?;
    }
    out.text("<pre><code>")?;
    phs_put!(out, ( INDEX_PHS ))?;
    out.text("</code></pre>\n")?;
    if req.lang() == "th" {
    out.text("<ul>\n  <li><code>&lt;?phs layout \"main\" ?&gt;</code> ใช้โครง <code>layouts/main.phs</code> หัวเว็บ ท้ายเว็บ อยู่ที่นั่นที่เดียว</li>\n  <li><code>&lt;?phs let title = \"สินค้า\"; ?&gt;</code> ตั้งชื่อหน้า layout เอาไปใส่ใน <code>&lt;title&gt;</code></li>\n  <li><code>thai_digits</code> และ <code>baht</code> มีมาให้: ๓ และ 1,290.00 บาท</li>\n  <li><code>&lt;?= p.name ?&gt;</code> escape ให้เสมอ ชื่อสินค้าที่มี <code>&lt;script&gt;</code> ก็แสดงเป็นตัวหนังสือ ไม่รัน</li>\n</ul>\n")?;
    } else if req.lang() == "en" {
    out.text("<ul>\n  <li><code>&lt;?phs layout \"main\" ?&gt;</code> uses the frame <code>layouts/main.phs</code>: the site's header and footer live there and nowhere else</li>\n  <li><code>&lt;?phs let title = \"สินค้า\"; ?&gt;</code> sets the page's title; the layout puts it in <code>&lt;title&gt;</code></li>\n  <li><code>thai_digits</code> and <code>baht</code> come built in: ๓ and 1,290.00 บาท</li>\n  <li><code>&lt;?= p.name ?&gt;</code> is always escaped: a product name holding <code>&lt;script&gt;</code> shows as text and never runs</li>\n</ul>\n")?;
    }
    out.text("\n<h2>")?;
    phs_put!(out, (req.tr("4. หน้าสินค้าแต่ละชิ้น:", "4. A page for each product:")))?;
    out.text(" <code>pages/product/[id].phs</code></h2>\n")?;
    if req.lang() == "th" {
    out.text("<p>ชื่อไฟล์ที่มี <code>[ ]</code> รับค่าจาก URL: <code>/product/2</code> ได้ <code>req.param(\"id\")</code> เป็น <code>\"2\"</code></p>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>A file name with <code>[ ]</code> takes a value from the URL: <code>/product/2</code> gives <code>req.param(\"id\")</code> as <code>\"2\"</code>.</p>\n")?;
    }
    out.text("<pre><code>")?;
    phs_put!(out, ( PRODUCT_RS ))?;
    out.text("</code></pre>\n")?;
    if req.lang() == "th" {
    out.text("<ul>\n  <li><code>.map_err(|_| not_found())?</code> และ <code>.ok_or_else(not_found)?</code>: id ที่ไม่ใช่ตัวเลข หรือไม่มีสินค้า ได้หน้า 404 ไม่ใช่หน้าพัง</li>\n  <li><code>form!</code> บอกว่าฟอร์มส่งอะไรมา และเป็นชนิดไหน: <code>qty</code> เป็นจำนวนเต็มไม่ติดลบ</li>\n  <li><code>post_order</code> รับฟอร์มที่ <code>action=\"?order\"</code> เก็บไว้ใน session แล้วพากลับมาหน้าเดิม</li>\n</ul>\n")?;
    } else if req.lang() == "en" {
    out.text("<ul>\n  <li><code>.map_err(|_| not_found())?</code> and <code>.ok_or_else(not_found)?</code>: an id that is not a number, or has no product, gets a 404 page, not a broken one</li>\n  <li><code>form!</code> says what the form sends and of what type: <code>qty</code> is a whole number, not negative</li>\n  <li><code>post_order</code> takes the form at <code>action=\"?order\"</code>, keeps it in the session, and leads back to the same page</li>\n</ul>\n")?;
    }
    out.text("<pre><code>")?;
    phs_put!(out, ( PRODUCT_PHS ))?;
    out.text("</code></pre>\n<p>")?;
    phs_put!(out, (req.tr("ฟอร์มไม่ต้องใส่ token กัน CSRF เอง ภาษาไผ่ใส่ให้ตอน build และตรวจให้ทุกครั้งที่ส่งมา", "You don't put a CSRF token in the form yourself: PHS adds it at build time and checks it every time the form is sent.")))?;
    out.text("</p>\n\n<h2>")?;
    phs_put!(out, (req.tr("5. ลองให้มันผิด", "5. Make it go wrong")))?;
    out.text("</h2>\n<table>\n  <tr><th>")?;
    phs_put!(out, (req.tr("ลองทำ", "Try")))?;
    out.text("</th><th>")?;
    phs_put!(out, (req.tr("ได้อะไร", "What you get")))?;
    out.text("</th></tr>\n")?;
    if req.lang() == "th" {
    out.text("  <tr><td>พิมพ์ <code>abc</code> ในช่องจำนวน (ส่งด้วยเครื่องมืออื่นที่ไม่ตรวจชนิดก่อน)</td><td>หน้าเดิมกลับมา (422) พร้อม \"ต้องเป็นจำนวนเต็มไม่ติดลบ\" ข้างช่อง</td></tr>\n  <tr><td>ส่งฟอร์มจากเว็บอื่น หรือไม่มี token</td><td>403 โค้ดของคุณไม่ถูกเรียกเลย</td></tr>\n  <tr><td>เปิด <code>/product/99</code> หรือ <code>/product/abc</code></td><td>404</td></tr>\n  <tr><td>ลบ <code>pub price</code> ออกจาก <code>Product</code> แล้วบันทึก</td><td><code>phs dev</code> บอกว่าหน้าไหน บรรทัดไหนใช้ <code>price</code> อยู่ เว็บรุ่นเดิมยังรันต่อ</td></tr>\n")?;
    } else if req.lang() == "en" {
    out.text("  <tr><td>Type <code>abc</code> in the quantity box (sent with another tool that does not check the type first)</td><td>The same page comes back (422) with \"must be a whole number, not negative\" beside the box</td></tr>\n  <tr><td>Send the form from another site, or with no token</td><td>403; your code is never called</td></tr>\n  <tr><td>Open <code>/product/99</code> or <code>/product/abc</code></td><td>404</td></tr>\n  <tr><td>Remove <code>pub price</code> from <code>Product</code> and save</td><td><code>phs dev</code> says which page and line still use <code>price</code>; the old version keeps running</td></tr>\n")?;
    }
    out.text("</table>\n\n<h2>")?;
    phs_put!(out, (req.tr("6. เอาขึ้นเว็บ", "6. Put it online")))?;
    out.text("</h2>\n<pre><code>phs build --release</code></pre>\n")?;
    if req.lang() == "th" {
    out.text("<p>ได้โปรแกรมไฟล์เดียวใน <code>target/release/</code> ที่มีทุกหน้าอยู่ข้างใน วิธีเอาขึ้นเซิร์ฟเวอร์อยู่ในหน้า <a href=\"/manual/install\">ติดตั้ง</a> ข้อ 5</p>\n\n<div class=\"try\">เพิ่มหน้า <code>pages/about.phs</code> ที่บอกว่าร้านอยู่ที่ไหน (ไม่ต้องมี <code>.rs</code> ถ้าหน้าไม่มีข้อมูลต้องดึง) แล้วใส่ลิงก์ไปหน้านั้นใน <code>layouts/main.phs</code></div>\n")?;
    } else if req.lang() == "en" {
    out.text("<p>You get one program in <code>target/release/</code> with every page inside it. How to put it on a server is on the <a href=\"/manual/install\">Install</a> page, step 5.</p>\n\n<div class=\"try\">Add a page <code>pages/about.phs</code> that says where the shop is (it needs no <code>.rs</code> if the page has no data to fetch), then put a link to it in <code>layouts/main.phs</code>.</div>\n")?;
    }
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
