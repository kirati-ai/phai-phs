// Written by phs from pages/index.phs and layouts/main.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::page_1_index::*;
use crate::phs_site::prelude::*;

pub fn render(page: &Page, req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
    let Page { count, picks, .. } = page;
     let title = "หน้าแรก"; 
    out.text("<!DOCTYPE html>\r\n<html lang=\"th\">\r\n<head>\r\n<meta charset=\"utf-8\">\r\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\r\n<title>")?;
    out.value(&( title ))?;
    out.text(" · ")?;
    out.value(&( shop_name() ))?;
    out.text("</title>\r\n<link rel=\"stylesheet\" href=\"/site.css\">\r\n</head>\r\n<body>\r\n<header><a class=\"brand\" href=\"/\">")?;
    out.value(&( shop_name() ))?;
    out.text("</a> <nav><a href=\"/products\">สินค้าทั้งหมด</a></nav></header>\r\n<main>\r\n")?;
    out.text("<h1>ยินดีต้อนรับสู่")?;
    out.value(&( shop_name() ))?;
    out.text("</h1>\n<p>งานไผ่ทำมือ ")?;
    out.value(&( thai_digits(count) ))?;
    out.text(" แบบ ส่งทั่วไทย</p>\n<h2>แนะนำ</h2>\n<div class=\"cards\">\n")?;
     for p in picks { 
    out.text("  ")?;
    { let part: &crate::phs_site::part_1_card::Part = &( p ); crate::phs_site::part_1_card_part::render(part, req, out)?; }
    out.text("\n")?;
     } 
    out.text("</div>\n")?;
    out.text("</main>\r\n<footer>ภาษาไผ่ พัฒนาด้วยภาษา Rust · หน้านี้สร้างจาก <code>.phs</code></footer>\r\n</body>\r\n</html>\r\n")?;
    Ok(())
}
