// Written by phs from parts/dbpick.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::part_1_dbpick::*;
use crate::phs_site::prelude::*;

pub fn render(part: &Part, req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
    out.text("<div class=\"dbpick\" role=\"navigation\" aria-label=\"")?;
    phs_put!(out, (req.tr("เลือกฐานข้อมูล", "Choose a database")))?;
    out.text("\">\n")?;
     for d in DBS { 
    out.text("<a href=\"")?;
    phs_put_url!(out, ( d.href ))?;
    out.text("\"")?;
     if part == d.href { 
    out.text(" class=\"here\" aria-current=\"page\"")?;
     } 
    out.text(">")?;
    phs_put!(out, ( db_name_in(d, req.lang()) ))?;
    out.text("</a>\n")?;
     } 
    out.text("</div>")?;
    Ok(())
}
