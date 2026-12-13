// Written by phs from pages/index.phs and layouts/main.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::page_1_index::*;
use crate::phs_site::prelude::*;

pub fn render(page: &Page, req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
    let Page { items, .. } = page;
     let title = "สินค้า"; 
    out.text("<!DOCTYPE html>\n<html lang=\"th\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>")?;
    out.value(&( title ))?;
    out.text(" · ")?;
    out.value(&( site_name() ))?;
    out.text("</title>\n<link rel=\"stylesheet\" href=\"/site.css\">\n</head>\n<body>\n<main>\n")?;
    out.text("<h1>สินค้าทั้งหมด ")?;
    out.value(&( thai_digits(items.len()) ))?;
    out.text(" รายการ</h1>\n<ul>\n")?;
     for p in items { 
    out.text("  <li><a href=\"/product/")?;
    out.url_part(&( p.id ))?;
    out.text("\">")?;
    out.value(&( p.name ))?;
    out.text("</a> ")?;
    out.value(&( baht(p.price) ))?;
    out.text("</li>\n")?;
     } 
    out.text("</ul>\n")?;
    out.text("</main>\n</body>\n</html>\n")?;
    Ok(())
}
