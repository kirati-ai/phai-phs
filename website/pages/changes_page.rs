// Written by phs from pages/changes.phs and layouts/main.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::prelude::*;

pub fn render(req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
     let title = req.tr("ความเปลี่ยนแปลง · ภาษาไผ่ · PHS", "Changes · PHS"); 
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
    { let part: &crate::phs_site::part_4_top::Part = &( "main" ); crate::phs_site::part_4_top_part::render(part, req, out)?; }
    out.text("\n<main>\n")?;
    out.text("<section class=\"band\">\n  <div class=\"wrap narrow\">\n    <span class=\"label\">")?;
    phs_put!(out, (req.tr("ความเปลี่ยนแปลง", "Changes")))?;
    out.text("</span>\n    <h1 class=\"page-h\">")?;
    phs_put!(out, (req.tr("ทุกรุ่น ทุกการแก้บั๊ก บอกวันที่", "Every release, every fix, with its date")))?;
    out.text("</h1>\n")?;
    if req.lang() == "th" {
    out.text("    <p class=\"sub\">บันทึกนี้มาจากไฟล์ <code>CHANGELOG.md</code> ของโครงการโดยตรง ทุกครั้งที่ออกรุ่นหรือแก้บั๊ก จะเพิ่มบรรทัดที่นี่พร้อมวันที่</p>\n")?;
    } else if req.lang() == "en" {
    out.text("    <p class=\"sub\">This log comes straight from the project's <code>CHANGELOG.md</code>: every release and every fix adds a line here with its date. It is kept in Thai.</p>\n")?;
    }
    out.text("    <div class=\"legend\"><span class=\"k new\">")?;
    phs_put!(out, (req.tr("ใหม่", "New")))?;
    out.text("</span><span class=\"k fix\">")?;
    phs_put!(out, (req.tr("แก้บั๊ก", "Fix")))?;
    out.text("</span><span class=\"k sec\">")?;
    phs_put!(out, (req.tr("ความปลอดภัย", "Security")))?;
    out.text("</span><span class=\"k rel\">")?;
    phs_put!(out, (req.tr("ออกรุ่น", "Release")))?;
    out.text("</span></div>\n")?;
     for r in &releases() { 
    out.text("    <div class=\"rel-head\">\n      <h2>")?;
    phs_put!(out, ( r.version ))?;
    out.text("</h2>\n      <span class=\"badge\">")?;
    phs_put!(out, ( status_in(r.status, req.lang()) ))?;
    out.text("</span>\n    </div>\n")?;
     for d in &r.days { 
    out.text("    <div class=\"day\">\n      <h3><time datetime=\"")?;
    phs_put!(out, ( d.date ))?;
    out.text("\">")?;
    phs_put!(out, ( day_name_in(d.date, req.lang()) ))?;
    out.text("</time></h3>\n      <ul>\n")?;
     for c in &d.changes { 
    out.text("        <li><span class=\"k ")?;
    phs_put!(out, ( kind_class(c.kind) ))?;
    out.text("\">")?;
    phs_put!(out, ( kind_in(c.kind, req.lang()) ))?;
    out.text("</span><span>")?;
    phs_put!(out, ( c.text ))?;
    out.text("</span></li>\n")?;
     } 
    out.text("      </ul>\n    </div>\n")?;
     } 
     } 
    out.text("  </div>\n</section>\n")?;
    out.text("</main>\n")?;
    crate::phs_site::part_2_foot_part::render(req, out)?;
    out.text("\n")?;
    out.sign()?;
    out.text("</body>\n</html>\n")?;
    Ok(())
}
