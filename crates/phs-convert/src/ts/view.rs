//! Template converter for Node web apps (convert-blueprint 10.2, PHS-ท5):
//! converts EJS (`<%= x %>`, `<%- x %>`, `<% ... %>`) and Handlebars (`{{x}}`, `{{{x}}}`,
//! `{{#if ...}}`, `{{/if}}`, `{{#each ...}}`, `{{/each}}`) into `.phs` pages.

use crate::Hard;

/// Converted template output.
pub struct ViewOut {
    pub phs: String,
    pub spots: Vec<Hard>,
}

/// Converts an EJS template to `.phs`.
pub fn convert_ejs(src: &str) -> ViewOut {
    let mut out = String::with_capacity(src.len() + 32);
    let mut spots = Vec::new();
    let mut rest = src;
    let mut line = 1u32;

    while let Some(start) = rest.find("<%") {
        let before = &rest[..start];
        line += before.bytes().filter(|&b| b == b'\n').count() as u32;
        out.push_str(before);
        let after_open = &rest[start + 2..];
        let Some(end) = after_open.find("%>") else {
            out.push_str(&rest[start..]);
            spots.push(Hard {
                line,
                what: "unclosed EJS tag".into(),
                code: rest[start..].lines().next().unwrap_or("").trim().to_string(),
                missing: None,
            });
            rest = "";
            break;
        };
        let raw_body = &after_open[..end];
        let (kind, expr) = if let Some(e) = raw_body.strip_prefix('=') {
            ('=', e.trim())
        } else if let Some(e) = raw_body.strip_prefix('-') {
            ('-', e.trim())
        } else if let Some(e) = raw_body.strip_prefix('#') {
            ('#', e.trim())
        } else {
            (' ', raw_body.trim())
        };
        match kind {
            '=' => out.push_str(&format!("<?= {expr} ?>")),
            '-' => {
                out.push_str(&format!("<?= raw({expr}) ?>"));
                spots.push(Hard {
                    line,
                    what: "unescaped EJS output <%- ... %> — verify XSS safety".into(),
                    code: format!("<%-{expr}%>"),
                    missing: None,
                });
            }
            '#' => out.push_str(&format!("<!-- {expr} -->")),
            _ => out.push_str(&format!("<?phs {expr} ?>")),
        }
        line += raw_body.bytes().filter(|&b| b == b'\n').count() as u32;
        rest = &after_open[end + 2..];
    }
    out.push_str(rest);
    ViewOut { phs: out, spots }
}

/// Converts a Handlebars / Mustache template to `.phs`.
pub fn convert_handlebars(src: &str) -> ViewOut {
    let mut out = String::with_capacity(src.len() + 32);
    let mut spots = Vec::new();
    let mut rest = src;
    let mut line = 1u32;

    while let Some(start) = rest.find("{{") {
        let before = &rest[..start];
        line += before.bytes().filter(|&b| b == b'\n').count() as u32;
        out.push_str(before);
        let after = &rest[start..];
        if let Some(body_start) = after.strip_prefix("{{{") {
            if let Some(end) = body_start.find("}}}") {
                let expr = body_start[..end].trim();
                out.push_str(&format!("<?= raw({expr}) ?>"));
                spots.push(Hard {
                    line,
                    what: "unescaped Handlebars output {{{ ... }}} — verify XSS safety".into(),
                    code: format!("{{{{{{{expr}}}}}}}"),
                    missing: None,
                });
                rest = &body_start[end + 3..];
                continue;
            }
        }
        let body_start = &after[2..];
        let Some(end) = body_start.find("}}") else {
            out.push_str(after);
            break;
        };
        let expr = body_start[..end].trim();
        if let Some(cond) = expr.strip_prefix("#if ") {
            out.push_str(&format!("<?phs if {} {{ ?>", cond.trim()));
        } else if expr == "else" {
            out.push_str("<?phs } else { ?>");
        } else if expr == "/if" || expr == "/each" {
            out.push_str("<?phs } ?>");
        } else if let Some(list) = expr.strip_prefix("#each ") {
            out.push_str(&format!("<?phs for item in {} {{ ?>", list.trim()));
        } else if expr.starts_with('!') {
            out.push_str(&format!("<!-- {} -->", expr.trim_start_matches('!').trim()));
        } else {
            out.push_str(&format!("<?= {expr} ?>"));
        }
        line += expr.bytes().filter(|&b| b == b'\n').count() as u32;
        rest = &body_start[end + 2..];
    }
    out.push_str(rest);
    ViewOut { phs: out, spots }
}
