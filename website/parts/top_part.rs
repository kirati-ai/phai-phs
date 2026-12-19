// Written by phs from parts/top.phs: do not edit here; change the .phs (docs/phs.md).
#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]
use crate::phs_site::part_4_top::*;
use crate::phs_site::prelude::*;

pub fn render(part: &Part, req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {
    out.text("<header class=\"top\">\n  <div class=\"wrap top-row\">\n    <a class=\"brand\" href=\"/\"><img src=\"")?;
    phs_put_url!(out, ( BUILD.asset("/logo-3d.svg") ))?;
    out.text("\" alt=\"\" width=\"86\" height=\"46\"><span><small>PHAI HYPERTEXT SERVER</small><b>")?;
    phs_put!(out, (req.tr("ภาษาไผ่ · PHS", "PHS")))?;
    out.text("</b></span></a>\n    <span class=\"badge\" title=\"")?;
    phs_put!(out, (req.tr("ยังไม่ออกรุ่นจริง ลองใช้และแจ้งปัญหาได้", "Not released yet: try it and tell us what goes wrong")))?;
    out.text("\">")?;
    phs_put!(out, (req.tr("รุ่นทดสอบ", "Test")))?;
    out.text(" ")?;
    phs_put!(out, ( version().0 ))?;
    out.text("</span>\n    <nav class=\"nav\" aria-label=\"")?;
    phs_put!(out, (req.tr("เมนูหลัก", "Main menu")))?;
    out.text("\">\n      <a href=\"/#install\"><svg class=\"ni\" viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"M12 3v12M7 10l5 5 5-5M4 20h16\"/></svg>")?;
    phs_put!(out, (req.tr("ติดตั้ง", "Install")))?;
    out.text("</a>\n      <a href=\"/#what\"><svg class=\"ni\" viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM12 11v5M12 7.5v.5\"/></svg>")?;
    phs_put!(out, (req.tr("คืออะไร", "What it is")))?;
    out.text("</a>\n      <a href=\"/#db\"><svg class=\"ni\" viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"M4 6c0-1.7 3.6-3 8-3s8 1.3 8 3-3.6 3-8 3-8-1.3-8-3zM4 6v12c0 1.7 3.6 3 8 3s8-1.3 8-3V6M4 12c0 1.7 3.6 3 8 3s8-1.3 8-3\"/></svg>")?;
    phs_put!(out, (req.tr("ฐานข้อมูล", "Databases")))?;
    out.text("</a>\n      <a href=\"/changes\"")?;
     if req.path() == "/changes" { 
    out.text(" aria-current=\"page\"")?;
     } 
    out.text("><svg class=\"ni\" viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"M3 12a9 9 0 1 0 3-6.7M3 4v4.5h4.5M12 7.5V12l3 2\"/></svg>")?;
    phs_put!(out, (req.tr("ความเปลี่ยนแปลง", "Changes")))?;
    out.text("</a>\n      <a class=\"btn sm\" href=\"/manual\"")?;
     if part == "manual" { 
    out.text(" aria-current=\"page\"")?;
     } 
    out.text("><svg class=\"ni\" viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"M4 5.5A2.5 2.5 0 0 1 6.5 3H20v15H6.5A2.5 2.5 0 0 0 4 20.5zM4 20.5A2.5 2.5 0 0 0 6.5 23H20v-5\"/></svg>")?;
    phs_put!(out, (req.tr("คู่มือ", "Manual")))?;
    out.text("</a>\n")?;
     if req.lang() == "en" { 
    out.text("      <a class=\"lang\" href=\"")?;
    phs_put_url!(out, ( req.lang_href("th") ))?;
    out.text("\" hreflang=\"th\" lang=\"th\" title=\"อ่านเป็นภาษาไทย\"><svg class=\"ni\" viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM3.5 9h17M3.5 15h17M12 3c2.5 2.7 3.5 5.7 3.5 9s-1 6.3-3.5 9c-2.5-2.7-3.5-5.7-3.5-9s1-6.3 3.5-9z\"/></svg>ไทย</a>\n")?;
     } else { 
    out.text("      <a class=\"lang\" href=\"")?;
    phs_put_url!(out, ( req.lang_href("en") ))?;
    out.text("\" hreflang=\"en\" lang=\"en\" title=\"Read in English\"><svg class=\"ni\" viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM3.5 9h17M3.5 15h17M12 3c2.5 2.7 3.5 5.7 3.5 9s-1 6.3-3.5 9c-2.5-2.7-3.5-5.7-3.5-9s1-6.3 3.5-9z\"/></svg>EN</a>\n")?;
     } 
    out.text("    </nav>\n  </div>\n</header>")?;
    Ok(())
}
