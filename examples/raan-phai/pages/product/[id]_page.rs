// Written by phs from pages/product/[id].phs and layouts/main.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::page_3_id::*;
use crate::phs_site::prelude::*;

pub fn render(page: &Page, req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
    let Page { p, done, .. } = page;
     let title = &p.name; 
    out.text("<!DOCTYPE html>\n<html lang=\"th\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>")?;
    phs_put!(out, ( title ))?;
    out.text(" · ")?;
    phs_put!(out, ( shop_name() ))?;
    out.text("</title>\n<link rel=\"stylesheet\" href=\"/site.css\">\n</head>\n<body>\n<header><a class=\"brand\" href=\"/\">")?;
    phs_put!(out, ( shop_name() ))?;
    out.text("</a> <nav><a href=\"/products\">สินค้าทั้งหมด</a></nav></header>\n<main>\n")?;
    out.text("<article class=\"product\">\n<h1>")?;
    phs_put!(out, ( p.name ))?;
    out.text("</h1>\n<p class=\"price\">")?;
    phs_put!(out, ( baht(p.price) ))?;
    out.text("</p>\n<p>")?;
    phs_put!(out, ( p.about ))?;
    out.text("</p>\n")?;
     match p.stock { 
     0 => { 
    out.text("<p class=\"out\">สินค้าหมด</p>")?;
     } 
     n => { 
    out.text("<p>คงเหลือ ")?;
    phs_put!(out, ( thai_digits(n) ))?;
    out.text(" ชิ้น</p>")?;
     } 
     } 
     if let Some(msg) = &done { 
    out.text("<p class=\"done\">")?;
    phs_put!(out, ( msg ))?;
    out.text("</p>\n")?;
     } 
    out.text("<form method=\"post\" action=\"?buy\">")?;
    out.text(&req.csrf_field())?;
    out.text("\n  <label>จำนวน <input name=\"qty\" type=\"number\" min=\"1\" value=\"1\"></label>\n  ")?;
     if let Some(e) = req.form_error("qty") { 
    out.text("<span class=\"error\">")?;
    phs_put!(out, ( e ))?;
    out.text("</span>")?;
     } 
    out.text("\n  <label>หมายเหตุ <input name=\"note\" value=\"\"></label>\n  <button>สั่งซื้อ</button>\n</form>\n</article>\n<script")?;
    out.text(&req.nonce_attr())?;
    out.text(">const product = ")?;
    out.script(&( p ))?;
    out.text(";</script>\n")?;
    out.text("</main>\n<footer>ภาษาไผ่ พัฒนาด้วยภาษา Rust · หน้านี้สร้างจาก <code>.phs</code></footer>\n")?;
    out.sign()?;
    out.text("</body>\n</html>\n")?;
    Ok(())
}
