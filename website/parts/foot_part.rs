// Written by phs from parts/foot.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::prelude::*;

pub fn render(req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
    out.text("<footer class=\"foot\">\n  <div class=\"wrap\">\n    <div class=\"foot-head\">\n      <img src=\"")?;
    phs_put_url!(out, ( BUILD.asset("/logo-3d.svg") ))?;
    out.text("\" alt=\"")?;
    phs_put!(out, (req.tr("ภาษาไผ่ · PHS", "PHS")))?;
    out.text("\" width=\"180\" height=\"97\">\n      <div>\n")?;
    if req.lang() == "th" {
    out.text("        <p class=\"foot-lead\">ภาษาไผ่ · PHS เป็นวิทยาทาน: ใช้ฟรีทุกงาน ซอร์สโค้ดเปิดให้อ่านและเรียน พัฒนาโดยครอบครัวไผ่ของ <a href=\"https://www.monrak.net/\">Monrak Net</a>\n        เราได้เรียนรู้มากมายจากซอฟต์แวร์ของคนอื่น จึงให้ซอฟต์แวร์ตระกูลไผ่คืนกลับไป</p>\n        <p class=\"foot-note\">ตอนนี้เป็น<b>รุ่นทดสอบ ")?;
    phs_put!(out, ( version().0 ))?;
    out.text("</b> ยังไม่ออกรุ่นจริง ทุกการเปลี่ยนแปลงและการแก้บั๊กบันทึกพร้อมวันที่ใน <a href=\"/changes\">ความเปลี่ยนแปลง</a></p>\n")?;
    } else if req.lang() == "en" {
    out.text("        <p class=\"foot-lead\">PHS is given as a gift: free for any work, its source open to read and to learn from, made by the Phai family of <a href=\"https://www.monrak.net/\">Monrak Net</a>.\n        We have learned so much from other people's software; the Phai family of software is our way of giving back.</p>\n        <p class=\"foot-note\">This is <b>test version ")?;
    phs_put!(out, ( version().0 ))?;
    out.text("</b>, not released yet. Every change and every fix is written down with its date in <a href=\"/changes\">Changes</a>.</p>\n")?;
    }
    out.text("      </div>\n    </div>\n    <div class=\"foot-cols\">\n      <div>\n        <h4>")?;
    phs_put!(out, (req.tr("ภาษาไผ่", "PHS")))?;
    out.text("</h4>\n        <a href=\"/#install\">")?;
    phs_put!(out, (req.tr("ติดตั้ง", "Install")))?;
    out.text("</a>\n        <a href=\"/#what\">")?;
    phs_put!(out, (req.tr("คืออะไร", "What it is")))?;
    out.text("</a>\n        <a href=\"/#safe\">")?;
    phs_put!(out, (req.tr("ความปลอดภัย", "Safety")))?;
    out.text("</a>\n        <a href=\"/#db\">")?;
    phs_put!(out, (req.tr("ฐานข้อมูล", "Databases")))?;
    out.text("</a>\n        <a href=\"/speed\">")?;
    phs_put!(out, (req.tr("ความเร็ว", "Speed")))?;
    out.text("</a>\n        <a href=\"/changes\">")?;
    phs_put!(out, (req.tr("ความเปลี่ยนแปลง", "Changes")))?;
    out.text("</a>\n        <a href=\"")?;
    phs_put_url!(out, ( SOURCE ))?;
    out.text("\">")?;
    phs_put!(out, (req.tr("ซอร์สโค้ดบน GitHub", "Source on GitHub")))?;
    out.text("</a>\n      </div>\n      <div>\n        <h4>")?;
    phs_put!(out, (req.tr("เรียน", "Learn")))?;
    out.text("</h4>\n        <a href=\"/manual/start\">")?;
    phs_put!(out, (req.tr("ภาษาไผ่คืออะไร", "What PHS is")))?;
    out.text("</a>\n        <a href=\"/manual/install\">")?;
    phs_put!(out, (req.tr("ติดตั้ง", "Install")))?;
    out.text("</a>\n        <a href=\"/manual/studio\">")?;
    phs_put!(out, (req.tr("ลากวางด้วยสตูดิโอไผ่", "Drag and drop in Phai Studio")))?;
    out.text("</a>\n        <a href=\"/manual/tutorial\">")?;
    phs_put!(out, (req.tr("ร้านแรก ทีละขั้น", "A first shop")))?;
    out.text("</a>\n        <a href=\"/manual/rust-01\">")?;
    phs_put!(out, (req.tr("เรียน Rust 11 บท", "Rust in 11 lessons")))?;
    out.text("</a>\n      </div>\n      <div>\n        <h4>")?;
    phs_put!(out, (req.tr("ตระกูลไผ่", "The Phai family")))?;
    out.text("</h4>\n")?;
     for k in FAMILY { 
    out.text("        <a href=\"")?;
    phs_put_url!(out, ( k.href ))?;
    out.text("\">")?;
    phs_put!(out, ( kin_name_in(k, req.lang()) ))?;
    out.text("</a>\n")?;
     } 
    out.text("      </div>\n      <div>\n        <h4>")?;
    phs_put!(out, (req.tr("สิทธิ์", "Rights")))?;
    out.text("</h4>\n        <span>")?;
    phs_put!(out, (req.tr("ใบอนุญาตไผ่ 1.1: ใช้ฟรี ของที่สร้างขายได้ ลายเซ็นท้ายหน้าคงอยู่", "Phai License 1.1: free to use, what you make is yours to sell, the signature at the end of each page stays")))?;
    out.text("</span>\n        <span>")?;
    phs_put!(out, (req.tr("ชุดที่ดาวน์โหลดแจกต่อได้โดยไม่แก้ แก้ตัว PHS แล้วแจกต้องได้รับอนุญาต", "The downloads may be passed on unchanged; giving out a changed PHS needs permission")))?;
    out.text("</span>\n        <span>")?;
    phs_put!(out, (req.tr("ชื่อและโลโก้ภาษาไผ่ เป็นของ Monrak Net", "The PHS name and logo belong to Monrak Net")))?;
    out.text("</span>\n      </div>\n    </div>\n    <p class=\"copy\">Copyright © 2026 Phai Family by Monrak Net (")?;
    phs_put!(out, (req.tr("กีรติ กิจติคุณ", "Kirati Kittikhun")))?;
    out.text(") · ")?;
    phs_put!(out, (req.tr("ภาษาไผ่ พัฒนาด้วยภาษา Rust · เว็บนี้เขียนด้วยภาษาไผ่", "PHS is made in Rust · this site is written in PHS")))?;
    out.text("</p>\n    <p class=\"copy build\" title=\"")?;
    phs_put!(out, (req.tr("รหัสรุ่นคำนวณจากทุกไฟล์ของเว็บ เปลี่ยนเมื่อเว็บเปลี่ยน", "The build id comes from every file of the site and changes whenever the site does")))?;
    out.text("\">")?;
    phs_put!(out, (req.tr("รุ่นเว็บ", "Site version")))?;
    out.text(" <code>")?;
    phs_put!(out, ( BUILD.id ))?;
    out.text("</code> · ")?;
     if req.lang() == "en" { 
    phs_put!(out, ( BUILD.utc() ))?;
     } else { 
    phs_put!(out, ( BUILD.thai() ))?;
     } 
    out.text("</p>\n    ")?;
    out.sign()?;
    out.text("\n  </div>\n</footer>")?;
    Ok(())
}
