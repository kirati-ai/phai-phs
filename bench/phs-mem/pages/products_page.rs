// Written by phs from pages/products.phs and layouts/main.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::page_1_products::*;
use crate::phs_site::prelude::*;

pub fn render(page: &Page, req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
    let Page { products, .. } = page;
     let title = "สินค้าทั้งหมด"; 
    out.text("<!DOCTYPE html>\n<html lang=\"th\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>")?;
    phs_put!(out, ( title ))?;
    out.text(" · ")?;
    phs_put!(out, ( shop_name() ))?;
    out.text("</title>\n<link rel=\"stylesheet\" href=\"/site.css\">\n</head>\n<body>\n<header><a class=\"brand\" href=\"/\">")?;
    phs_put!(out, ( shop_name() ))?;
    out.text("</a> <nav><a href=\"/products\">สินค้าทั้งหมด</a></nav></header>\n<main>\n")?;
    out.text("<h1>สินค้าทั้งหมด ")?;
    phs_put!(out, ( thai_digits(products.len()) ))?;
    out.text(" รายการ</h1>\n<table>\n<thead><tr><th>#</th><th>สินค้า</th><th class=\"num\">ราคา</th><th class=\"num\">คงเหลือ</th></tr></thead>\n<tbody>\n")?;
     for p in products { 
    out.text("<tr class=\"")?;
     if !p.in_stock() { 
    out.text("out")?;
     } 
    out.text("\">\n  <td>")?;
    phs_put!(out, ( p.id ))?;
    out.text("</td>\n  <td><a href=\"")?;
    phs_put_url!(out, ( p.url() ))?;
    out.text("\">")?;
    phs_put!(out, ( p.name ))?;
    out.text("</a></td>\n  <td class=\"num\">")?;
    phs_put!(out, ( baht(p.price) ))?;
    out.text("</td>\n  <td class=\"num\">")?;
     if p.in_stock() { 
    phs_put!(out, ( p.stock ))?;
     } else { 
    out.text("หมด")?;
     } 
    out.text("</td>\n</tr>\n")?;
     } 
    out.text("</tbody>\n</table>\n<script")?;
    out.text(&req.nonce_attr())?;
    out.text(">const products = ")?;
    out.script(&( products.len() ))?;
    out.text(";</script>\n")?;
    out.text("</main>\n<footer>ภาษาไผ่ พัฒนาด้วยภาษา Rust · หน้านี้สร้างจาก <code>.phs</code></footer>\n")?;
    out.sign()?;
    out.text("</body>\n</html>\n")?;
    Ok(())
}
