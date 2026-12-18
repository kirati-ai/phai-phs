// Written by phs from pages/speed.phs and layouts/main.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::page_28_speed::*;
use crate::phs_site::prelude::*;

pub fn render(page: &Page, req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
    let Page { came, target, place, .. } = page;
     let title = req.tr("ความเร็ว · ภาษาไผ่ · PHS", "Speed · PHS"); 
    out.text("<!doctype html>\n<html lang=\"")?;
    phs_put!(out, ( req.lang() ))?;
    out.text("\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>")?;
    phs_put!(out, ( title ))?;
    out.text("</title>\n<meta name=\"description\" content=\"")?;
    phs_put!(out, (req.tr("ภาษาไผ่ · PHS: เขียนเว็บเป็นหน้า HTML ผสมโค้ด แล้วทำงานเป็นโปรแกรม Rust เร็ว ปลอดภัยตั้งแต่ต้น ฟรี ภาษาไทยก่อน", "PHS: write the web as HTML pages with code inside, run as one Rust program. Fast, safe from the start, free, Thai first.")))?;
    out.text("\">\n<link rel=\"stylesheet\" href=\"")?;
    phs_put_url!(out, ( BUILD.asset("/site.css") ))?;
    out.text("\">\n<link rel=\"icon\" href=\"")?;
    phs_put_url!(out, ( BUILD.asset("/logo.svg") ))?;
    out.text("\">\n<script src=\"")?;
    out.local_url(&( BUILD.asset("/speed.js") ))?;
    out.text("\" defer")?;
    out.text(&req.nonce_attr())?;
    out.text("></script>\n</head>\n<body>\n<div id=\"grid-bg\" aria-hidden=\"true\"></div>\n")?;
    { let part: &crate::phs_site::part_3_top::Part = &( "main" ); crate::phs_site::part_3_top_part::render(part, req, out)?; }
    out.text("\n<main>\n")?;
    out.text("<section class=\"band\">\n  <div class=\"wrap narrow\">\n    <span class=\"label\">")?;
    phs_put!(out, (req.tr("ความเร็ว", "Speed")))?;
    out.text("</span>\n    <h1 class=\"page-h\">")?;
    phs_put!(out, (req.tr("เร็วจริง และวัดได้เอง", "Fast, and you can measure it")))?;
    out.text("</h1>\n")?;
    if req.lang() == "th" {
    out.text("    <p class=\"sub\">ทุกตัวเลขในหน้านี้วัดบนเครื่องจริง บอกเครื่อง วันที่ และคำสั่งที่ใช้ ใครก็วัดซ้ำได้ และทุกหน้าของเว็บนี้บอกเวลาของตัวเองไว้ท้ายหน้า</p>\n")?;
    } else if req.lang() == "en" {
    out.text("    <p class=\"sub\">Every number on this page was measured on a real machine, with the machine, the date and the command written down, so anyone can measure again. Every page of this site also shows its own time at the bottom.</p>\n")?;
    }
    out.text("\n    <div class=\"live\" id=\"live\"\n      data-target=\"")?;
    phs_put!(out, ( target ))?;
    out.text("\"\n      data-place=\"")?;
    phs_put!(out, ( place ))?;
    out.text("\"\n      data-csrf=\"")?;
    phs_put!(out, ( req.csrf() ))?;
    out.text("\"\n      data-wait=\"")?;
    phs_put!(out, (req.tr("กำลังวัด…", "Measuring…")))?;
    out.text("\"\n      data-fail=\"")?;
    phs_put!(out, (req.tr("วัดไม่ได้ ลองใหม่อีกครั้ง", "Could not measure, try again")))?;
    out.text("\"\n      data-cant=\"")?;
    phs_put!(out, (req.tr("วัดเว็บนั้นจากหน้านี้ไม่ได้ (ไม่ใช่ https)", "That site cannot be measured from this page (not https)")))?;
    out.text("\"\n      data-server=\"")?;
    phs_put!(out, (req.tr("ใช้เวลาสร้างหน้า (ค่ากลาง)", "took to make the page (median)")))?;
    out.text("\"\n      data-no-server=\"")?;
    phs_put!(out, (req.tr("เว็บนั้นยังไม่ให้อ่านเวลาสร้างหน้า (phs รุ่นก่อน 2026-12-18)", "that site does not let its page time be read yet (phs before 2026-12-18)")))?;
    out.text("\"\n      data-total=\"")?;
    phs_put!(out, (req.tr("ไปกลับจากเครื่องคุณ (ค่ากลาง)", "round trip from your machine (median)")))?;
    out.text("\"\n      data-times=\"")?;
    phs_put!(out, (req.tr("ครั้ง", "requests")))?;
    out.text("\"\n      data-down=\"")?;
    phs_put!(out, (req.tr("ดาวน์โหลด", "Download")))?;
    out.text("\"\n      data-up=\"")?;
    phs_put!(out, (req.tr("อัปโหลด", "Upload")))?;
    out.text("\"\n      data-net-note=\"")?;
    phs_put!(out, (req.tr("(กับ phai-phs.monrak.net)", "(with phai-phs.monrak.net)")))?;
    out.text("\">\n")?;
     if let Some(c) = &came { 
    out.text("      <div class=\"live-now came\">\n        <span>")?;
    phs_put!(out, (req.tr("หน้าที่คุณเพิ่งเปิด", "The page you just opened")))?;
     if !c.site.is_empty() { 
    out.text(" ")?;
    phs_put!(out, (req.tr("บน", "on")))?;
    out.text(" <i>")?;
    phs_put!(out, ( c.site ))?;
    out.text("</i>")?;
     } 
    out.text(" ")?;
    phs_put!(out, (req.tr("PHS สร้างใน", "was made by PHS in")))?;
    out.text("</span>\n        <b>")?;
    phs_put!(out, ( c.ms ))?;
    out.text("</b>\n        <span>")?;
    phs_put!(out, (req.tr("มิลลิวินาที", "ms")))?;
    out.text("</span>\n      </div>\n      <p class=\"came-note\">")?;
    phs_put!(out, (req.tr("เวลานี้วัดบนเซิร์ฟเวอร์ของเว็บนั้น ตั้งแต่คำขอมาถึงจนหน้าทั้งหน้าเขียนเสร็จ ไม่รวมเวลาเดินทางของเครือข่าย", "This time was taken on that site's server, from the moment the request arrived until the whole page was written, without the network's travel time.")))?;
    out.text("</p>\n      <p>")?;
    phs_put!(out, (req.tr("กดปุ่ม เครื่องของคุณจะขอหน้าแรกของ", "Press the button: your machine asks for the home page of")))?;
    out.text(" <i>")?;
    phs_put!(out, ( place ))?;
    out.text("</i> ")?;
    phs_put!(out, (req.tr("20 ครั้ง แล้ววัดความเร็วอินเทอร์เน็ตของคุณ ทั้งดาวน์โหลดและอัปโหลด", "20 times, then measures your internet's speed, download and upload.")))?;
    out.text("</p>\n")?;
     } else { 
    out.text("      <div class=\"live-now\">\n        <span>")?;
    phs_put!(out, (req.tr("หน้านี้ phs สร้างใน", "phs made this page in")))?;
    out.text("</span>\n        <b class=\"took-n\">–</b>\n        <span>")?;
    phs_put!(out, (req.tr("มิลลิวินาที", "ms")))?;
    out.text("</span>\n      </div>\n      <p>")?;
    phs_put!(out, (req.tr("กดปุ่ม เครื่องของคุณจะขอหน้าแรกของเว็บนี้ 20 ครั้ง แล้ววัดความเร็วอินเทอร์เน็ตของคุณ ทั้งดาวน์โหลดและอัปโหลด", "Press the button: your machine asks for this site's home page 20 times, then measures your internet's speed, download and upload.")))?;
    out.text("</p>\n")?;
     } 
    out.text("      <button type=\"button\" class=\"btn sm\" id=\"measure\">")?;
    phs_put!(out, (req.tr("วัดเลย", "Measure")))?;
    out.text("</button>\n      <dl class=\"live-out\" id=\"live-out\" hidden></dl>\n      <div class=\"machine\" id=\"machine\" hidden\n        data-os=\"")?;
    phs_put!(out, (req.tr("ระบบ", "System")))?;
    out.text("\"\n        data-browser=\"")?;
    phs_put!(out, (req.tr("เบราว์เซอร์", "Browser")))?;
    out.text("\"\n        data-cpu=\"CPU\"\n        data-threads=\"")?;
    phs_put!(out, (req.tr("thread", "threads")))?;
    out.text("\"\n        data-ram=\"")?;
    phs_put!(out, (req.tr("หน่วยความจำ", "Memory")))?;
    out.text("\"\n        data-ram-more=\"")?;
    phs_put!(out, (req.tr("8 GB ขึ้นไป", "8 GB or more")))?;
    out.text("\"\n        data-ram-about=\"")?;
    phs_put!(out, (req.tr("ราว", "about")))?;
    out.text("\"\n        data-screen=\"")?;
    phs_put!(out, (req.tr("หน้าจอ", "Screen")))?;
    out.text("\"\n        data-net=\"")?;
    phs_put!(out, (req.tr("เครือข่าย", "Network")))?;
    out.text("\"\n        data-unknown=\"")?;
    phs_put!(out, (req.tr("เบราว์เซอร์นี้ไม่บอก", "this browser does not say")))?;
    out.text("\">\n        <h3>")?;
    phs_put!(out, (req.tr("เครื่องของคุณ", "Your machine")))?;
    out.text("</h3>\n        <dl class=\"live-out\" id=\"machine-out\"></dl>\n        <p class=\"came-note\">")?;
    phs_put!(out, (req.tr("อ่านจากเบราว์เซอร์ในเครื่องของคุณเอง ไม่ส่งไปที่ไหน รุ่นของ CPU และขนาดหน่วยความจำจริง เบราว์เซอร์ไม่ให้เว็บใดรู้", "Read from the browser on your own machine and sent nowhere. The CPU's model and the real size of the memory no browser tells a website.")))?;
    out.text("</p>\n      </div>\n\n")?;
     if came.is_none() { 
    out.text("    <h2>")?;
    phs_put!(out, (req.tr("หน้า 100 แถว", "A page of 100 rows")))?;
    out.text("</h2>\n    <p class=\"sub\">")?;
    phs_put!(out, (req.tr("ตารางสินค้า 100 แถว ขนาด 19 KB ราคาเป็นบาททุกแถว ทุกคำขอสร้างหน้าใหม่ทั้งหน้า", "A table of 100 products, 19 KB, a price in baht on every row; every request makes the whole page again.")))?;
    out.text("</p>\n    <div class=\"bars\">\n")?;
     for r in &SPEED_ROWS { 
    out.text("      <div class=\"bar-row\">\n        <span class=\"bar-name\">")?;
    phs_put!(out, ( r.name(req.lang()) ))?;
    out.text("</span>\n        <svg class=\"bar\" viewBox=\"0 0 100 10\" preserveAspectRatio=\"none\" aria-hidden=\"true\"><rect width=\"")?;
    phs_put!(out, ( bar(r, &SPEED_ROWS) ))?;
    out.text("\" height=\"10\" rx=\"1.5\"/></svg>\n        <span class=\"bar-n\"><b>")?;
    phs_put!(out, ( grouped(r.per_sec) ))?;
    out.text("</b> ")?;
    phs_put!(out, (req.tr("หน้า/วินาที", "pages/s")))?;
    out.text(" · ")?;
    phs_put!(out, ( r.p50 ))?;
    out.text(" ms</span>\n      </div>\n")?;
     } 
    out.text("    </div>\n\n    <h2>")?;
    phs_put!(out, (req.tr("หน้าที่อ่านฐานข้อมูลทุกคำขอ", "A page that reads its database on every request")))?;
    out.text("</h2>\n    <p class=\"sub\">")?;
    phs_put!(out, (req.tr("หน้าร้านอ่านสินค้าจากฐานข้อมูลไผ่ทุกครั้งที่มีคนเปิด ไม่มีแคช", "A shop page reads its products from Phai SQL every time it is opened, with no cache.")))?;
    out.text("</p>\n    <div class=\"bars\">\n")?;
     for r in &SPEED_DB { 
    out.text("      <div class=\"bar-row\">\n        <span class=\"bar-name\">")?;
    phs_put!(out, ( r.name(req.lang()) ))?;
    out.text("</span>\n        <svg class=\"bar\" viewBox=\"0 0 100 10\" preserveAspectRatio=\"none\" aria-hidden=\"true\"><rect width=\"")?;
    phs_put!(out, ( bar(r, &SPEED_DB) ))?;
    out.text("\" height=\"10\" rx=\"1.5\"/></svg>\n        <span class=\"bar-n\"><b>")?;
    phs_put!(out, ( grouped(r.per_sec) ))?;
    out.text("</b> ")?;
    phs_put!(out, (req.tr("หน้า/วินาที", "pages/s")))?;
    out.text(" · ")?;
    phs_put!(out, ( r.p50 ))?;
    out.text(" ms</span>\n      </div>\n")?;
     } 
    out.text("    </div>\n    <p class=\"note-s\">")?;
    phs_put!(out, (req.tr("ตัวเลขหลัง · คือเวลาที่ครึ่งหนึ่งของคำขอตอบเสร็จภายในนั้น", "The number after · is the time within which half of the requests were answered.")))?;
    out.text("</p>\n\n    <h2>")?;
    phs_put!(out, (req.tr("วัดอย่างไร", "How it was measured")))?;
    out.text("</h2>\n    <table class=\"spec\">\n      <tr><td>")?;
    phs_put!(out, (req.tr("เครื่อง", "Machine")))?;
    out.text("</td><td>")?;
    phs_put!(out, (req.tr("เซิร์ฟเวอร์ Linux 4 core (Intel Xeon Skylake) หน่วยความจำ 8 GB", "A Linux server, 4 cores (Intel Xeon Skylake), 8 GB of memory")))?;
    out.text("</td></tr>\n      <tr><td>")?;
    phs_put!(out, (req.tr("ตัววัด", "Load")))?;
    out.text("</td><td>")?;
    phs_put!(out, (req.tr("รันบนเครื่องเดียวกัน แย่ง 4 core เดียวกัน (ตัวเลขจริงจึงสูงกว่านี้)", "Run on the same machine, sharing the same 4 cores (so the real numbers are higher)")))?;
    out.text("</td></tr>\n      <tr><td>")?;
    phs_put!(out, (req.tr("ผู้ใช้พร้อมกัน", "At once")))?;
    out.text("</td><td>")?;
    phs_put!(out, (req.tr("8 การเชื่อมต่อ ใช้การเชื่อมต่อเดิมต่อ ครั้งละ 4 วินาที 3 รอบ (ค่ากลาง)", "8 connections kept open, 4 seconds each, 3 rounds (the median)")))?;
    out.text("</td></tr>\n      <tr><td>")?;
    phs_put!(out, (req.tr("รอบห้า", "Round five")))?;
    out.text("</td><td>")?;
    phs_put!(out, (req.tr("ด่านตรวจความเร็ว: รุ่นนี้กับรุ่นก่อนรันพร้อมกัน วัดสลับกัน 7 รอบ เร็วขึ้น 16.2% จากรอบก่อน", "The speed gate: this build and the one before run side by side, measured in turns for 7 rounds: 16.2 % faster than the round before")))?;
    out.text("</td></tr>\n      <tr><td>")?;
    phs_put!(out, (req.tr("วันที่", "Date")))?;
    out.text("</td><td>")?;
    phs_put!(out, (req.tr("13 ธันวาคม 2569", "13 December 2026")))?;
    out.text("</td></tr>\n    </table>\n    <p>")?;
    phs_put!(out, (req.tr("วัดเว็บของคุณเองด้วยคำสั่งเดียวกัน:", "Measure your own site with the same command:")))?;
    out.text("</p>\n    <pre><code>phs bench http://127.0.0.1:8080/ --conns 8 --seconds 4 --keep</code></pre>\n")?;
     } 
    out.text("\n    <h2>")?;
    phs_put!(out, (req.tr("ทำไมเร็ว", "Why it is fast")))?;
    out.text("</h2>\n    <ul class=\"why\">\n      <li>")?;
    phs_put!(out, (req.tr("หน้า .phs ถูกแปลเป็นโปรแกรม Rust ตั้งแต่ตอน build ตอนมีคนเปิดหน้าจึงไม่มีอะไรต้องแปลอีก", "A .phs page becomes Rust when the site is built, so nothing is interpreted when someone opens it.")))?;
    out.text("</li>\n      <li>")?;
    phs_put!(out, (req.tr("ตัวจองหน่วยความจำของไผ่เอง แบ่งเป็นหลายส่วน หลาย thread ทำงานพร้อมกันโดยไม่ต้องต่อคิว", "Phai's own memory allocator, split into shards, so many threads work at once without queueing.")))?;
    out.text("</li>\n      <li>")?;
    phs_put!(out, (req.tr("หน้าที่เสร็จทั้งหน้าออกไปพร้อมหัวในการเขียนครั้งเดียว ไม่คัดลอกซ้ำ", "A finished page leaves with its head in a single write, copied no more than it must.")))?;
    out.text("</li>\n      <li>")?;
    phs_put!(out, (req.tr("ไฟล์ css และ js ที่มีรหัสรุ่นในที่อยู่ เบราว์เซอร์เก็บไว้หนึ่งปี ไม่ต้องถามอีก", "Files whose address carries the build id are kept by the browser for a year, never asked for again.")))?;
    out.text("</li>\n    </ul>\n  </div>\n</section>\n")?;
    out.text("</main>\n")?;
    crate::phs_site::part_2_foot_part::render(req, out)?;
    out.text("\n")?;
    out.sign()?;
    out.text("</body>\n</html>\n")?;
    Ok(())
}
