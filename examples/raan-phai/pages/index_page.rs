// Written by phs from pages/index.phs and layouts/main.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::page_1_index::*;
use crate::phs_site::prelude::*;

pub fn render(page: &Page, req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
    let Page { count, picks, .. } = page;
     let title = "หน้าแรก"; 
    out.text("<!DOCTYPE html>\n<html lang=\"th\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>")?;
    phs_put!(out, ( title ))?;
    out.text(" · ")?;
    phs_put!(out, ( shop_name() ))?;
    out.text("</title>\n<link rel=\"stylesheet\" href=\"/site.css\">\n</head>\n<body>\n<header><a class=\"brand\" href=\"/\">")?;
    phs_put!(out, ( shop_name() ))?;
    out.text("</a> <nav><a href=\"/products\">สินค้าทั้งหมด</a></nav></header>\n<main>\n")?;
    out.text("<h1>ยินดีต้อนรับสู่")?;
    phs_put!(out, ( shop_name() ))?;
    out.text("</h1>\n<p>งานไผ่ทำมือ ")?;
    phs_put!(out, ( thai_digits(count) ))?;
    out.text(" แบบ ส่งทั่วไทย</p>\n<h2>แนะนำ</h2>\n<div class=\"cards\">\n")?;
     for p in picks { 
    out.text("  ")?;
    { let part: &crate::phs_site::part_1_card::Part = &( p ); crate::phs_site::part_1_card_part::render(part, req, out)?; }
    out.text("\n")?;
     } 
    out.text("</div>\n")?;
    out.text("</main>\n<footer>ภาษาไผ่ พัฒนาด้วยภาษา Rust · หน้านี้สร้างจาก <code>.phs</code></footer>\n")?;
    out.sign()?;
    out.text("</body>\n</html>\n")?;
    Ok(())
}
