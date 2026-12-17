// Written by phs from parts/card.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::part_1_card::*;
use crate::phs_site::prelude::*;

pub fn render(part: &Part, req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
    out.text("<a class=\"card\" href=\"")?;
    phs_put_url!(out, ( part.url() ))?;
    out.text("\">\n  <strong>")?;
    phs_put!(out, ( part.name ))?;
    out.text("</strong>\n  <span>")?;
    phs_put!(out, ( baht(part.price) ))?;
    out.text("</span>\n</a>")?;
    Ok(())
}
