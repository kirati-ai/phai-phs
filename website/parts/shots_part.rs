// Written by phs from parts/shots.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::prelude::*;

pub fn render(req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
    out.text("<div class=\"shots\" data-shots>\n  <div class=\"slides\">\n    <figure class=\"slide\"><img src=\"")?;
    phs_put_url!(out, ( BUILD.asset("/studio/design.webp") ))?;
    out.text("\" width=\"1280\" height=\"760\" loading=\"lazy\" alt=\"")?;
    phs_put!(out, (req.tr("สตูดิโอไผ่เปิดฟอร์มของหน้าเว็บ มีกล่องเครื่องมืออยู่ทางซ้าย", "Phai Studio with a web page's form open, the toolbox on the left")))?;
    out.text("\"><figcaption><b>")?;
    phs_put!(out, (req.tr("1. ลากวาง", "1. Lay it out")))?;
    out.text("</b> ")?;
    phs_put!(out, (req.tr("หยิบปุ่ม ช่อง และตารางจากกล่องเครื่องมือทางซ้าย", "Take buttons, boxes and tables from the toolbox on the left")))?;
    out.text("</figcaption></figure>\n    <figure class=\"slide\"><img src=\"")?;
    phs_put_url!(out, ( BUILD.asset("/studio/code.webp") ))?;
    out.text("\" width=\"1280\" height=\"760\" loading=\"lazy\" alt=\"")?;
    phs_put!(out, (req.tr("โค้ดของปุ่มในสตูดิโอไผ่", "The button's code in Phai Studio")))?;
    out.text("\"><figcaption><b>")?;
    phs_put!(out, (req.tr("2. บอกว่าปุ่มทำอะไร", "2. Say what the button does")))?;
    out.text("</b> ")?;
    phs_put!(out, (req.tr("เขียน Rust ไม่กี่บรรทัดในไฟล์ของหน้า", "A few lines of Rust in the page's own file")))?;
    out.text("</figcaption></figure>\n    <figure class=\"slide\"><img src=\"")?;
    phs_put_url!(out, ( BUILD.asset("/studio/phs.webp") ))?;
    out.text("\" width=\"1280\" height=\"760\" loading=\"lazy\" alt=\"")?;
    phs_put!(out, (req.tr("หน้า .phs ที่สตูดิโอไผ่เขียนจากฟอร์ม", "The .phs page Phai Studio wrote from the form")))?;
    out.text("\"><figcaption><b>")?;
    phs_put!(out, (req.tr("3. ได้หน้า .phs", "3. Get a .phs page")))?;
    out.text("</b> ")?;
    phs_put!(out, (req.tr("Studio เขียนให้ทุกครั้งที่บันทึก", "Studio writes it on every save")))?;
    out.text("</figcaption></figure>\n    <figure class=\"slide\"><img src=\"")?;
    phs_put_url!(out, ( BUILD.asset("/studio/page.webp") ))?;
    out.text("\" width=\"1280\" height=\"760\" loading=\"lazy\" alt=\"")?;
    phs_put!(out, (req.tr("หน้าเว็บเดียวกันในเบราว์เซอร์ มีตารางจากฐานข้อมูล", "The same page in a browser, with a table from the database")))?;
    out.text("\"><figcaption><b>")?;
    phs_put!(out, (req.tr("4. เปิดในเบราว์เซอร์", "4. Open it in a browser")))?;
    out.text("</b> ")?;
    phs_put!(out, (req.tr("หน้าเดียวกันที่ PHS ส่ง ตารางมาจากฐานข้อมูล", "The same page served by PHS, its table from the database")))?;
    out.text("</figcaption></figure>\n  </div>\n  <div class=\"shots-bar\"><span class=\"dots\"></span><button class=\"pause\" type=\"button\" hidden data-pause=\"")?;
    phs_put!(out, (req.tr("หยุดเลื่อน", "Pause")))?;
    out.text("\" data-play=\"")?;
    phs_put!(out, (req.tr("เลื่อนต่อ", "Play")))?;
    out.text("\"></button></div>\n</div>\n<script src=\"")?;
    out.local_url(&( BUILD.asset("/shots.js") ))?;
    out.text("\" defer")?;
    out.text(&req.nonce_attr())?;
    out.text("></script>")?;
    Ok(())
}
