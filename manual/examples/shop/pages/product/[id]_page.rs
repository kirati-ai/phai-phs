// Written by phs from pages/product/[id].phs and layouts/main.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::page_2_id::*;
use crate::phs_site::prelude::*;

pub fn render(page: &Page, req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
    let Page { p, ordered, .. } = page;
     let title = &p.name; 
    out.text("<!DOCTYPE html>\n<html lang=\"th\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>")?;
    out.value(&( title ))?;
    out.text(" · ")?;
    out.value(&( site_name() ))?;
    out.text("</title>\n<link rel=\"stylesheet\" href=\"/site.css\">\n</head>\n<body>\n<main>\n")?;
    out.text("<h1>")?;
    out.value(&( p.name ))?;
    out.text("</h1>\r\n<p>ราคา ")?;
    out.value(&( baht(p.price) ))?;
    out.text("</p>\r\n")?;
     if let Some(n) = &ordered { 
    out.text("  <p>สั่งแล้ว ")?;
    out.value(&( n ))?;
    out.text(" ขอบคุณครับ</p>\r\n")?;
     } 
    out.text("<form method=\"post\" action=\"?order\">")?;
    out.text(&req.csrf_field())?;
    out.text("\r\n  <label>จำนวน <input name=\"qty\" type=\"number\" min=\"1\" value=\"1\"></label>\r\n  ")?;
     if let Some(e) = req.form_error("qty") { 
    out.text("<b>")?;
    out.value(&( e ))?;
    out.text("</b>")?;
     } 
    out.text("\r\n  <button>สั่งซื้อ</button>\r\n</form>\r\n<p><a href=\"/\">กลับหน้าสินค้า</a></p>\r\n")?;
    out.text("</main>\n</body>\n</html>\n")?;
    Ok(())
}
