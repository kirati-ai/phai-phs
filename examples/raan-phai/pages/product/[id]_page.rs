// Written by phs from pages/product/[id].phs and layouts/main.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::page_3_id::*;
use crate::phs_site::prelude::*;

pub fn render(page: &Page, req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
    let Page { p, done, .. } = page;
     let title = &p.name; 
    out.text("<!DOCTYPE html>\r\n<html lang=\"th\">\r\n<head>\r\n<meta charset=\"utf-8\">\r\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\r\n<title>")?;
    out.value(&( title ))?;
    out.text(" · ")?;
    out.value(&( shop_name() ))?;
    out.text("</title>\r\n<link rel=\"stylesheet\" href=\"/site.css\">\r\n</head>\r\n<body>\r\n<header><a class=\"brand\" href=\"/\">")?;
    out.value(&( shop_name() ))?;
    out.text("</a> <nav><a href=\"/products\">สินค้าทั้งหมด</a></nav></header>\r\n<main>\r\n")?;
    out.text("<article class=\"product\">\n<h1>")?;
    out.value(&( p.name ))?;
    out.text("</h1>\n<p class=\"price\">")?;
    out.value(&( baht(p.price) ))?;
    out.text("</p>\n<p>")?;
    out.value(&( p.about ))?;
    out.text("</p>\n")?;
     match p.stock { 
     0 => { 
    out.text("<p class=\"out\">สินค้าหมด</p>")?;
     } 
     n => { 
    out.text("<p>คงเหลือ ")?;
    out.value(&( thai_digits(n) ))?;
    out.text(" ชิ้น</p>")?;
     } 
     } 
     if let Some(msg) = &done { 
    out.text("<p class=\"done\">")?;
    out.value(&( msg ))?;
    out.text("</p>\n")?;
     } 
    out.text("<form method=\"post\" action=\"?buy\">")?;
    out.text(&req.csrf_field())?;
    out.text("\n  <label>จำนวน <input name=\"qty\" type=\"number\" min=\"1\" value=\"1\"></label>\n  ")?;
     if let Some(e) = req.form_error("qty") { 
    out.text("<span class=\"error\">")?;
    out.value(&( e ))?;
    out.text("</span>")?;
     } 
    out.text("\n  <label>หมายเหตุ <input name=\"note\" value=\"\"></label>\n  <button>สั่งซื้อ</button>\n</form>\n</article>\n<script")?;
    out.text(&req.nonce_attr())?;
    out.text(">const product = ")?;
    out.script(&( p ))?;
    out.text(";</script>\n")?;
    out.text("</main>\r\n<footer>ภาษาไผ่ พัฒนาด้วยภาษา Rust · หน้านี้สร้างจาก <code>.phs</code></footer>\r\n</body>\r\n</html>\r\n")?;
    Ok(())
}
