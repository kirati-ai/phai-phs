//! Step 4: the Rust of a page, written from its checked nodes, with a map from every place in
//! what is written back to the `.phs` (or layout) it came from, so a compiler error is shown at
//! the line its writer wrote (docs/phs.md 8).

use crate::page::{At, Node, Page};
use crate::tags::Code;
use crate::{Error, Pos, Result};

/// One piece of a source copied into the Rust: where it starts in each.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapEntry {
    pub gen: Pos,
    pub file: String,
    pub src: Pos,
}

/// The Rust of one generated file, and its map.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Output {
    pub code: String,
    pub map: Vec<MapEntry>,
}

impl Output {
    /// The source place of a place in the written Rust: (file, line, column).
    pub fn source_of(&self, at: Pos) -> Option<(&str, Pos)> {
        let i = self.map.partition_point(|e| e.gen <= at);
        let e = self.map.get(i.checked_sub(1)?)?;
        let pos = if at.line == e.gen.line { Pos::new(e.src.line, e.src.col + (at.col - e.gen.col)) } else { Pos::new(e.src.line + (at.line - e.gen.line), at.col) };
        Some((&e.file, pos))
    }
}

/// Writes text and keeps its place.
struct W {
    out: Output,
    pos: Pos,
}

impl W {
    fn new() -> W {
        W { out: Output::default(), pos: Pos::new(1, 1) }
    }

    fn push(&mut self, s: &str) {
        self.pos = self.pos.after(s);
        self.out.code.push_str(s);
    }

    /// Code from a source, copied as it is, with a map entry at its start.
    fn code(&mut self, file: &str, c: &Code) {
        // the code's own leading spaces are kept, so columns stay the same
        self.out.map.push(MapEntry { gen: self.pos, file: file.to_string(), src: c.pos });
        self.push(&c.text);
    }

    /// A map entry for glue that belongs to a source line (a `?;` after a value).
    fn mark(&mut self, file: &str, src: Pos) {
        self.out.map.push(MapEntry { gen: self.pos, file: file.to_string(), src });
    }
}

/// A Rust string literal of `s`.
pub fn literal(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\0' => out.push_str("\\0"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// A part a page may call: the module of its data (`Part`), if it has a `.rs`, and of its render.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartRef {
    pub data_mod: Option<String>,
    pub view_mod: String,
}

/// Everything about one file to write.
pub struct Job<'a> {
    /// The page or part, its name in the site (`pages/shop.phs`).
    pub file: &'a str,
    pub page: &'a Page,
    /// The layout, if the page has one, and its name.
    pub layout: Option<(&'a str, &'a Page)>,
    /// The module of the page's `.rs` (`super::page_1_shop`): its `Page` or `Part`.
    pub data_mod: Option<&'a str>,
    /// `Page` or `Part`.
    pub data_type: &'a str,
    /// The fields of the data struct, when it is a struct the compiler could read.
    pub fields: Option<&'a [String]>,
    /// Finds a part by name.
    pub part: &'a dyn Fn(&str) -> Option<PartRef>,
    /// `phs build --release`: `<?debug ?>` is refused.
    pub release: bool,
}

/// The Rust of a page or part: one `render` function.
pub fn page(job: &Job) -> Result<Output> {
    let mut w = W::new();
    let sources = match job.layout {
        Some((lf, _)) => format!("{} and {lf}", job.file),
        None => job.file.to_string(),
    };
    w.push(&format!("// Written by phs from {sources}: do not edit here; change the .phs (docs/phs.md).\n"));
    w.push("#![allow(unused_variables, unused_imports, unused_parens, unreachable_code, clippy::all)]\n");
    if let Some(m) = job.data_mod {
        w.push(&format!("use {m}::*;\n"));
    }
    w.push("use crate::phs_site::prelude::*;\n\n");
    let data = match job.data_mod {
        Some(_) => format!("{}: &{}, ", job.data_type.to_lowercase(), job.data_type),
        None => String::new(),
    };
    w.push(&format!("pub fn render({data}req: &Request, out: &mut Out<'_>) -> ::std::io::Result<()> {{\n"));
    if let (Some(fields), Some(_)) = (job.fields, job.data_mod) {
        let var = job.data_type.to_lowercase();
        w.push(&format!("    let {} {{ {}.. }} = {var};\n", job.data_type, fields.iter().map(|f| format!("{f}, ")).collect::<String>()));
    }
    // with a layout, the page's first lets run before it, so the layout sees them
    let mut hoisted = 0;
    if job.layout.is_some() {
        let mut seen = 0;
        for n in &job.page.nodes {
            if seen >= job.page.lets_first {
                break;
            }
            if let Node::Stmt(c) = n {
                w.push("    ");
                w.code(job.file, c);
                w.push("\n");
                seen += 1;
                hoisted += 1;
            } else if !matches!(n, Node::Text(_)) {
                break;
            }
        }
    }
    match job.layout {
        Some((lf, layout)) => {
            for n in &layout.nodes {
                if let Node::Slot(_) = n {
                    nodes(&mut w, job, job.file, &job.page.nodes, hoisted)?;
                } else {
                    node(&mut w, job, lf, n)?;
                }
            }
        }
        None => nodes(&mut w, job, job.file, &job.page.nodes, 0)?,
    }
    w.push("    Ok(())\n}\n");
    Ok(w.out)
}

fn nodes(w: &mut W, job: &Job, file: &str, list: &[Node], skip_stmts: usize) -> Result<()> {
    let mut skipped = 0;
    for n in list {
        if skipped < skip_stmts {
            match n {
                Node::Stmt(_) => {
                    skipped += 1;
                    continue;
                }
                Node::Text(t) if t.trim().is_empty() => continue,
                _ => {}
            }
        }
        node(w, job, file, n)?;
    }
    Ok(())
}

fn node(w: &mut W, job: &Job, file: &str, n: &Node) -> Result<()> {
    match n {
        Node::Text(t) => {
            if !t.is_empty() {
                // a page saved with Windows line ends (CR LF) is written with LF: a browser reads
                // CR LF as LF before anything else (HTML's "normalize newlines", in <pre>,
                // <textarea> and <script> too), so the page is the same, smaller, and the same
                // bytes whichever system built it
                let t = if t.contains("\r\n") { std::borrow::Cow::Owned(t.replace("\r\n", "\n")) } else { std::borrow::Cow::Borrowed(t.as_str()) };
                w.push(&format!("    out.text({})?;\n", literal(&t)));
            }
        }
        Node::Value { code, at } => value(w, file, code, *at, false),
        Node::Debug { code, at } => {
            if job.release {
                return Err(Error::new(code.pos, "ยังมี <?debug ?> อยู่: เอาออกก่อน build สำหรับขึ้นเว็บ", "a <?debug ?> is still here: take it out before a release build").in_file(file));
            }
            value(w, file, code, *at, true)
        }
        Node::Raw(code) => {
            w.push("    out.raw(&(");
            w.code(file, code);
            w.push("))?;\n");
        }
        Node::Stmt(code) => {
            w.push("    ");
            w.code(file, code);
            w.push("\n");
        }
        Node::Part { name, arg, pos } => {
            let Some(p) = (job.part)(name) else {
                return Err(Error::new(*pos, format!("ไม่มี parts/{name}.phs"), format!("there is no parts/{name}.phs")).in_file(file));
            };
            match (arg, &p.data_mod) {
                (Some(a), Some(dm)) => {
                    w.push(&format!("    {{ let part: &{dm}::Part = &("));
                    w.code(file, a);
                    w.push(&format!("); {}::render(part, req, out)", p.view_mod));
                    w.mark(file, *pos);
                    w.push("?; }\n");
                }
                (None, None) => {
                    w.mark(file, *pos);
                    w.push(&format!("    {}::render(req, out)?;\n", p.view_mod));
                }
                (Some(_), None) => {
                    return Err(Error::new(*pos, format!("parts/{name} ไม่รับค่า: ประกาศ pub struct Part ใน parts/{name}.rs ก่อน"), format!("parts/{name} takes no value: declare pub struct Part in parts/{name}.rs first")).in_file(file));
                }
                (None, Some(_)) => {
                    return Err(Error::new(*pos, format!("parts/{name} ต้องการค่า: <?part \"{name}\" ค่า ?>"), format!("parts/{name} needs a value: <?part \"{name}\" value ?>")).in_file(file));
                }
            }
        }
        Node::Slot(_) => {}
        Node::Csrf(false) => w.push("    out.text(&req.csrf_field())?;\n"),
        Node::Csrf(true) => w.push("    out.csrf_for_action(req)?;\n"),
        Node::Nonce => w.push("    out.text(&req.nonce_attr())?;\n"),
        // PHS's signature (crates/phs/src/sign.rs): nothing at run time on a site that switched it off
        Node::Sign | Node::SignHere(_) => w.push("    out.sign()?;\n"),
    }
    Ok(())
}

fn value(w: &mut W, file: &str, code: &Code, at: At, debug: bool) {
    let f = if debug {
        "debug"
    } else {
        match at {
            At::Text | At::Attr => "value",
            At::Url => "url",
            At::UrlPart => "url_part",
            At::FormAction => "form_action",
            At::LocalUrl => "local_url",
            At::Script => "script",
        }
    };
    // text, attributes and the start of URLs: by phs_put! and phs_put_url!, which take a short way
    // for numbers and strings, chosen from the value's type when the page is compiled
    // (crates/phs/src/out.rs)
    if f == "value" {
        w.push("    phs_put!(out, (");
    } else if f == "url" {
        w.push("    phs_put_url!(out, (");
    } else {
        w.push(&format!("    out.{f}(&("));
    }
    w.code(file, code);
    // after a line comment, on a line of its own: `<?= a // note ?>` ended the call inside the
    // comment (Fable's review F-17)
    w.push(if code.text.contains("//") { "\n))?;\n" } else { "))?;\n" });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::page::{parse, FileKind};

    fn gen(src: &str, layout: Option<&str>) -> Output {
        let p = parse(src, FileKind::Page).unwrap();
        let l = layout.map(|l| parse(l, FileKind::Layout).unwrap());
        let fields = vec!["user".to_string(), "products".to_string()];
        let part = |n: &str| (n == "card").then(|| PartRef { data_mod: Some("super::part_card".into()), view_mod: "super::part_card_part".into() });
        page(&Job {
            file: "pages/shop.phs",
            page: &p,
            layout: l.as_ref().map(|l| ("layouts/main.phs", l)),
            data_mod: Some("super::page_1_shop"),
            data_type: "Page",
            fields: Some(&fields),
            part: &part,
            release: false,
        })
        .unwrap()
    }

    #[test]
    fn a_page_as_rust() {
        let o = gen("<h1><?= user.name ?></h1>\n<?phs for p in products { ?>\n<a href=\"<?= p.url ?>\"><?part \"card\" p ?></a>\n<?phs } ?>\n", None);
        assert!(o.code.contains("let Page { user, products, .. } = page;"), "{}", o.code);
        assert!(o.code.contains("phs_put!(out, ( user.name ))?;"));
        assert!(o.code.contains("phs_put_url!(out, ( p.url ))?;"));
        assert!(o.code.contains("{ let part: &super::part_card::Part = &( p ); super::part_card_part::render(part, req, out)?; }"));
        assert!(o.code.contains("out.text(\"</h1>\\n\")?;"));
        // the map leads back to the page
        let line = o.code.lines().position(|l| l.contains("user.name")).unwrap() as u32 + 1;
        let col = o.code.lines().nth(line as usize - 1).unwrap().find("user").unwrap() as u32 + 1;
        assert_eq!(o.source_of(Pos::new(line, col)), Some(("pages/shop.phs", Pos::new(1, 9))));
        let line = o.code.lines().position(|l| l.contains("p.url")).unwrap() as u32 + 1;
        let col = o.code.lines().nth(line as usize - 1).unwrap().rfind("url").unwrap() as u32 + 1;
        assert_eq!(o.source_of(Pos::new(line, col)), Some(("pages/shop.phs", Pos::new(3, 16))));
    }

    #[test]
    fn layouts_take_the_page_and_its_lets() {
        let o = gen("<?phs layout \"main\" ?>\n<?phs let title = \"ร้าน\"; ?>\n<p>x</p>\n", Some("<title><?= title ?></title><body><?slot ?></body>"));
        let let_at = o.code.find("let title").unwrap();
        let title_at = o.code.find("phs_put!(out, ( title ))").unwrap();
        let body_at = o.code.find("<p>x</p>").unwrap();
        assert!(let_at < title_at && title_at < body_at, "{}", o.code);
        assert_eq!(o.code.matches("let title").count(), 1);
        let line = o.code[..title_at].lines().count() as u32;
        // `    phs_put!(out, (` is 19 wide: column 21 is inside ` title `
        assert_eq!(o.source_of(Pos::new(line, 21)).unwrap().0, "layouts/main.phs");
    }

    #[test]
    fn a_line_comment_in_a_value_tag_ends_before_the_call() {
        // Fable's review F-17: `<?= a // note ?>` put `))?;` inside the comment
        let o = gen("<p><?= a // the name ?></p>\n", None);
        assert!(o.code.contains("// the name \n))?;") || o.code.contains("// the name\n))?;"), "{}", o.code);
    }

    #[test]
    fn debug_is_refused_in_a_release() {
        let p = parse("<?debug x ?>", FileKind::Page).unwrap();
        let part = |_: &str| None;
        let job = Job { file: "pages/a.phs", page: &p, layout: None, data_mod: None, data_type: "Page", fields: None, part: &part, release: true };
        assert!(page(&job).unwrap_err().en.contains("release"));
        assert!(page(&Job { release: false, ..job }).unwrap().code.contains("out.debug(&( x ))?;"));
    }

    #[test]
    fn a_form_sent_by_a_value_checks_where_it_goes() {
        // v3 HIGH-02: the token goes with a form only when its action stays on this site
        let o = gen("<form method=\"post\" action=\"<?= a ?>\"><button formaction=\"<?= b ?>\">x</button></form><form method=post action=\"/p/<?= id ?>\">y</form>", None);
        assert!(o.code.contains("out.form_action(&( a ))?;") && o.code.contains("out.csrf_for_action(req)?;"), "{}", o.code);
        assert!(o.code.contains("out.local_url(&( b ))?;"), "{}", o.code);
        assert!(o.code.contains("out.url_part(&( id ))?;") && o.code.contains("out.text(&req.csrf_field())?;"), "{}", o.code);
    }

    #[test]
    fn windows_line_ends_are_written_as_lf() {
        let unix = gen("<h1>\n<?= a ?>\n</h1>\n<pre>x\ny</pre>\n", None);
        let windows = gen("<h1>\r\n<?= a ?>\r\n</h1>\r\n<pre>x\r\ny</pre>\r\n", None);
        assert_eq!(unix.code, windows.code);
        assert!(!windows.code.contains("\\r"), "{}", windows.code);
        // a CR alone is left as it is (a browser makes it LF itself)
        assert!(gen("a\rb", None).code.contains("a\\rb"));
    }

    #[test]
    fn literals() {
        assert_eq!(literal("ไผ่ \"a\"\\\n\t"), "\"ไผ่ \\\"a\\\"\\\\\\n\\t\"");
    }
}
