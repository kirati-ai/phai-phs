// Written by phs from pages/product/[id].phs and layouts/main.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::page_2_id::*;
use crate::phs_site::prelude::*;

pub fn render(page: &Page, req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
    let Page { p, ordered, .. } = page;
     let title = &p.name; 
    out.text("<!DOCTYPE html>\n<html lang=\"th\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>")?;
    phs_put!(out, ( title ))?;
    out.text(" · ")?;
    phs_put!(out, ( site_name() ))?;
    out.text("</title>\n<link rel=\"stylesheet\" href=\"/site.css\">\n</head>\n<body>\n<main>\n")?;
    out.text("<h1>")?;
    phs_put!(out, ( p.name ))?;
    out.text("</h1>\n<p>ราคา ")?;
    phs_put!(out, ( baht(p.price) ))?;
    out.text("</p>\n")?;
     if let Some(n) = &ordered { 
    out.text("  <p>สั่งแล้ว ")?;
    phs_put!(out, ( n ))?;
    out.text(" ขอบคุณครับ</p>\n")?;
     } 
    out.text("<form method=\"post\" action=\"?order\">")?;
    out.text(&req.csrf_field())?;
    out.text("\n  <label>จำนวน <input name=\"qty\" type=\"number\" min=\"1\" value=\"1\"></label>\n  ")?;
     if let Some(e) = req.form_error("qty") { 
    out.text("<b>")?;
    phs_put!(out, ( e ))?;
    out.text("</b>")?;
     } 
    out.text("\n  <button>สั่งซื้อ</button>\n</form>\n<p><a href=\"/\">กลับหน้าสินค้า</a></p>\n")?;
    out.text("</main>\n")?;
    out.sign()?;
    out.text("</body>\n</html>\n")?;
    Ok(())
}
