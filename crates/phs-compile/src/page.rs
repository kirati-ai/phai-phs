//! Step 3b: a page's pieces checked together: the Rust of every tag, the blocks `{ }` the
//! statements open and close, and the HTML around every value. What comes out is a list of
//! [`Node`]s that only needs writing out as Rust ([`crate::gen`]).

use crate::html::{Place, Tokenizer};
use crate::rust::{self, Kind, Tok, Token};
use crate::tags::{self, Code, Piece};
use crate::{Error, Pos, Result};

/// Where a value goes, once checked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum At {
    Text,
    Attr,
    Url,
    UrlPart,
    FormAction,
    LocalUrl,
    Script,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    Text(String),
    Value { code: Code, at: At },
    Raw(Code),
    Debug { code: Code, at: At },
    Stmt(Code),
    Part { name: String, arg: Option<Code>, pos: Pos },
    Slot(Pos),
    /// The CSRF field, right after a `<form method="post">` start tag; `true` when its `action`
    /// began with a value, so the field is left out if that led to another site.
    Csrf(bool),
    /// ` nonce="..."` inside a `<script>` start tag.
    Nonce,
    /// PHS's signature (crates/phs/src/sign.rs): just before the last `</body>` of a page or
    /// layout that is a whole document, else at its end. Always written; at run time it is the
    /// line, or nothing on a site whose `Cargo.toml` says `signature = false`.
    Sign,
    /// `<?sign ?>`: the signature where the site puts it (a part or a layout may hold it).
    SignHere(Pos),
}

/// What kind of file a page is: a layout holds one `<?slot ?>`, a page or part none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileKind {
    Page,
    Part,
    Layout,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Page {
    pub nodes: Vec<Node>,
    /// `<?phs layout "main" ?>`, and where.
    pub layout: Option<(String, Pos)>,
    /// How many of the first nodes are `let` statements that come before any text: with a layout
    /// they run first, so the layout sees them (`<?= title ?>` in the layout's `<title>`).
    pub lets_first: usize,
    /// The file is a whole HTML document (a doctype, `<html>`, `<head>` or `<body>`): it carries
    /// [`Node::Sign`] (a part never does).
    pub document: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BlockKind {
    If,
    For,
    Match,
    Arm,
    Other,
}

struct Block {
    kind: BlockKind,
    pos: Pos,
    mark: crate::html::Mark,
    floor: usize,
}

/// Checks a page and gives its nodes. `file` names it in errors.
pub fn parse(src: &str, kind: FileKind) -> Result<Page> {
    let items = tags::read(src)?;
    let mut html = Tokenizer::new();
    let mut nodes = Vec::new();
    let mut layout = None;
    let mut lets_first = 0;
    let mut only_lets_so_far = true;
    let mut blocks: Vec<Block> = Vec::new();
    let mut slots = 0;
    // the `action` values (At::FormAction) of the form whose start tag has not ended yet
    let mut actions: Vec<usize> = Vec::new();
    for item in items {
        let in_match = blocks.last().is_some_and(|b| b.kind == BlockKind::Match);
        match item.piece {
            Piece::Text(t) => {
                if in_match {
                    if t.trim().is_empty() {
                        continue;
                    }
                    return Err(Error::new(item.pos, "มีข้อความระหว่างแขนของ match: ใส่ไว้ในแขน { }", "text between the arms of a match: put it inside an arm { }"));
                }
                if !t.trim().is_empty() {
                    only_lets_so_far = false;
                }
                html.feed(&t, item.pos);
                let mut marks: Vec<(usize, Node)> = html.post_forms.iter().map(|&(a, from_value)| (a, Node::Csrf(from_value))).collect();
                // The action values (`<?= ?>` at the start of `action`, even one inside an `if`)
                // belong to the first form whose start tag ends here. A post form's are
                // remembered (`out.form_action`) and its field reads them (`csrf_for_action`), so
                // the field is left out when one led elsewhere; any other form's are plain URLs:
                // the flag is one post form's alone, and a get form sent elsewhere never takes the
                // token from a later post form (nor a post form's token go where an action in an
                // `if` led: its field read only the action's static start before).
                if let Some(&post) = html.forms_ended.first() {
                    if post && !actions.is_empty() {
                        if let Some((_, Node::Csrf(from_value))) = marks.first_mut() {
                            *from_value = true;
                        }
                    }
                    for i in actions.drain(..) {
                        if let (false, Node::Value { at, .. } | Node::Debug { at, .. }) = (post, &mut nodes[i]) {
                            *at = At::Url;
                        }
                    }
                }
                marks.extend(html.scripts.iter().map(|&a| (a, Node::Nonce)));
                // before each `</body>` (its `<`, found back from where the tag ended): all but
                // the last of the file are taken away at the end
                for &end in &html.body_ends {
                    let at = end_tag_start(&t[..end]);
                    marks.push((at, Node::Sign));
                }
                marks.sort_by_key(|(a, _)| *a);
                let mut from = 0;
                for (at, node) in marks {
                    nodes.push(Node::Text(t[from..at].to_string()));
                    nodes.push(node);
                    from = at;
                }
                nodes.push(Node::Text(t[from..].to_string()));
            }
            Piece::Echo(code) => {
                no_arms(in_match, item.pos)?;
                only_lets_so_far = false;
                let at = value_place(&code, &mut html, item.pos)?;
                if at == At::FormAction {
                    actions.push(nodes.len());
                }
                nodes.push(Node::Value { code, at });
            }
            Piece::Debug(code) => {
                no_arms(in_match, item.pos)?;
                only_lets_so_far = false;
                let at = value_place(&code, &mut html, item.pos)?;
                if at == At::FormAction {
                    actions.push(nodes.len());
                }
                nodes.push(Node::Debug { code, at });
            }
            Piece::Raw(code) => {
                let tokens = rust::lex(&code)?;
                rust::check(&tokens, Kind::Expr)?;
                no_arms(in_match, item.pos)?;
                only_lets_so_far = false;
                need_text(&mut html, item.pos, "<?raw ?>")?;
                nodes.push(Node::Raw(code));
            }
            Piece::Part { name, arg } => {
                if let Some(a) = &arg {
                    let tokens = rust::lex(a)?;
                    rust::check(&tokens, Kind::Expr)?;
                }
                no_arms(in_match, item.pos)?;
                only_lets_so_far = false;
                need_text(&mut html, item.pos, "<?part ?>")?;
                nodes.push(Node::Part { name, arg, pos: item.pos });
            }
            Piece::Slot => {
                if kind != FileKind::Layout {
                    return Err(Error::new(item.pos, "<?slot ?> มีได้ใน layouts/ เท่านั้น", "<?slot ?> belongs in layouts/ only"));
                }
                if !blocks.is_empty() {
                    return Err(Error::new(item.pos, "<?slot ?> อยู่ใน { } ไม่ได้: หน้าลงที่เดียวครั้งเดียว", "<?slot ?> cannot be inside { }: the page goes in once, in one place"));
                }
                need_text(&mut html, item.pos, "<?slot ?>")?;
                slots += 1;
                if slots > 1 {
                    return Err(Error::new(item.pos, "layout มี <?slot ?> ได้ตัวเดียว", "a layout has one <?slot ?>"));
                }
                nodes.push(Node::Slot(item.pos));
            }
            Piece::Sign => {
                need_text(&mut html, item.pos, "<?sign ?>")?;
                nodes.push(Node::SignHere(item.pos));
            }
            Piece::Comment => {}
            Piece::Stmt(code) => {
                let tokens = rust::lex(&code)?;
                if let Some(name) = layout_directive(&tokens)? {
                    if kind != FileKind::Page {
                        return Err(Error::new(item.pos, "layout ใช้ได้ในหน้าเท่านั้น", "layout is for pages only"));
                    }
                    if layout.is_some() || !blocks.is_empty() || nodes.iter().any(|n| !matches!(n, Node::Text(t) if t.trim().is_empty()) && !is_let(n)) {
                        return Err(Error::new(item.pos, "<?phs layout ?> ต้องอยู่บนสุดของหน้า ครั้งเดียว", "<?phs layout ?> goes once, at the top of the page"));
                    }
                    layout = Some((name, item.pos));
                    continue;
                }
                rust::check(&tokens, Kind::Stmt)?;
                let first = tokens.first().and_then(Token::ident).unwrap_or("");
                if first == "let" {
                    if !tokens.last().is_some_and(|t| t.is(";")) {
                        return Err(Error::new(item.pos, "let ต้องจบด้วย ;", "a let ends with ;"));
                    }
                    if blocks.is_empty() && only_lets_so_far {
                        lets_first = nodes.iter().filter(|n| !matches!(n, Node::Text(_))).count() + 1;
                    }
                } else if in_match && !opens_arm(&tokens) && !tokens.first().is_some_and(|t| t.is("}")) {
                    return Err(Error::new(item.pos, "ใน match มีได้แค่แขน (Pattern => { )", "inside a match only arms may go (Pattern => { )"));
                } else if !tokens.iter().any(|t| t.is("{") || t.is("}")) {
                    return Err(Error::new(
                        item.pos,
                        "<?phs ?> รับ let, if, for, match, else และ } : แสดงค่าใช้ <?= ?>",
                        "<?phs ?> takes let, if, for, match, else and }: to show a value use <?= ?>",
                    ));
                } else {
                    only_lets_so_far = false;
                }
                blocks_of(&tokens, &mut blocks, &mut html)?;
                nodes.push(Node::Stmt(code));
                // a `match x {` block takes arms; an arm's own block is ordinary
            }
        }
    }
    if let Some(b) = blocks.last() {
        return Err(Error::new(b.pos, "{ นี้ไม่มี } ปิด", "this { is never closed by }"));
    }
    html.finish();
    if let Some(p) = html.problems.first() {
        return Err(Error::new(p.pos, p.th.clone(), p.en.clone()));
    }
    // a part file's last line break is the file's, not the part's: `<?part ?>` on its own line
    // already ends with one
    if kind == FileKind::Part {
        if let Some(Node::Text(t)) = nodes.last_mut() {
            if t.ends_with('\n') {
                t.pop();
                if t.ends_with('\r') {
                    t.pop();
                }
            }
        }
    }
    if kind == FileKind::Layout && slots == 0 {
        return Err(Error::new(Pos::new(1, 1), "layout ต้องมี <?slot ?> บอกที่ที่หน้าลง", "a layout needs a <?slot ?> where the page goes"));
    }
    // PHS's signature: once, before the file's last `</body>`; a document without one has it at
    // its end; a part, or a page that is not a document (a fragment for htmx), has none
    let doctype = nodes.iter().any(|n| matches!(n, Node::Text(t) if t.to_ascii_lowercase().contains("<!doctype")));
    let document = kind != FileKind::Part && (html.document || doctype);
    let last = nodes.iter().rposition(|n| matches!(n, Node::Sign));
    let mut kept: Vec<Node> = Vec::with_capacity(nodes.len());
    let mut joined = false;
    for (i, n) in nodes.into_iter().enumerate() {
        match n {
            Node::Sign if !(document && Some(i) == last) => joined = true,
            // the text on either side of a mark taken away is one text again
            Node::Text(t) if joined && matches!(kept.last(), Some(Node::Text(_))) => {
                if let Some(Node::Text(before)) = kept.last_mut() {
                    before.push_str(&t);
                }
                joined = false;
            }
            n => {
                joined = false;
                kept.push(n);
            }
        }
    }
    let mut nodes = kept;
    if document && last.is_none() {
        nodes.push(Node::Sign);
    }
    Ok(Page { nodes, layout, lets_first, document })
}

/// Where the end tag that ends `text` begins: its last `</` (`</body >`, `</BODY>`), or the end
/// when none is there (the tag began in text before a tag of phs).
fn end_tag_start(text: &str) -> usize {
    text.rfind("</").unwrap_or(text.len())
}

/// Checks a value's Rust and gives the place it falls.
fn value_place(code: &Code, html: &mut Tokenizer, pos: Pos) -> Result<At> {
    let tokens = rust::lex(code)?;
    rust::check(&tokens, Kind::Expr)?;
    let at = match html.place() {
        Place::Text => At::Text,
        Place::Attr => At::Attr,
        Place::Url => At::Url,
        Place::UrlPart => At::UrlPart,
        Place::FormAction => At::FormAction,
        Place::LocalUrl => At::LocalUrl,
        Place::Script => At::Script,
        // one value is known when the site is built: a file of the site's own with its version
        // (`<script src="<?= BUILD.asset("/app.js") ?>">`), nothing from a visitor or the database
        Place::Refused(_, en) if en.starts_with("no values in <script src>") && html.value_empty() && fixed_asset(&code.text) => At::LocalUrl,
        Place::Refused(th, en) => return Err(Error::new(pos, th, en)),
    };
    html.placed();
    Ok(at)
}

/// `BUILD.asset("/a/path.js")`: a path of the site itself, written in the page, letters, digits
/// and `/ . _ -` only, not `//` (another host).
fn fixed_asset(text: &str) -> bool {
    let Some(lit) = text.trim().strip_prefix("BUILD.asset(\"").and_then(|r| r.strip_suffix("\")")) else { return false };
    lit.starts_with('/') && !lit.starts_with("//") && !lit.contains("..") && lit.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'/' | b'.' | b'_' | b'-'))
}

fn is_let(n: &Node) -> bool {
    matches!(n, Node::Stmt(c) if c.text.trim_start().starts_with("let"))
}

fn no_arms(in_match: bool, pos: Pos) -> Result<()> {
    if in_match {
        return Err(Error::new(pos, "ค่าอยู่ระหว่างแขนของ match ไม่ได้: ใส่ไว้ในแขน { }", "a value cannot sit between the arms of a match: put it inside an arm { }"));
    }
    Ok(())
}

/// `<?raw ?>`, `<?part ?>` and `<?slot ?>` bring HTML: only where HTML may start (the text of an
/// element, not `title`, `textarea`, an attribute or a script).
fn need_text(html: &mut Tokenizer, pos: Pos, what: &str) -> Result<()> {
    if html.place() == Place::Text && html.in_data() {
        Ok(())
    } else {
        Err(Error::new(pos, format!("{what} ใส่ HTML ได้เฉพาะในเนื้อความของแท็ก ไม่ใช่ใน attribute, title, textarea หรือ script"), format!("{what} brings HTML: only in an element's text, not in an attribute, title, textarea or script")))
    }
}

/// `layout "main"`: the name, or `None` when the statement is something else.
fn layout_directive(tokens: &[Token]) -> Result<Option<String>> {
    if tokens.first().and_then(Token::ident) != Some("layout") {
        return Ok(None);
    }
    match (tokens.get(1).map(|t| &t.tok), tokens.len()) {
        (Some(Tok::Str(s)), 2) if s.starts_with('"') => {
            let name = &s[1..s.len() - 1];
            if !tags::part_name_ok(name) {
                return Err(Error::new(tokens[1].pos, format!("ชื่อ layout \"{name}\" ใช้ไม่ได้: ชื่อไฟล์ใน layouts/ เท่านั้น"), format!("the layout name \"{name}\" is not allowed: only a file of layouts/")));
            }
            Ok(Some(name.to_string()))
        }
        _ => Err(Error::new(tokens[0].pos, "เขียน layout แบบนี้: <?phs layout \"main\" ?>", "write a layout as <?phs layout \"main\" ?>")),
    }
}

fn opens_arm(tokens: &[Token]) -> bool {
    tokens.iter().any(|t| t.is("=>")) && tokens.last().is_some_and(|t| t.is("{"))
}

/// Opens and closes blocks for every `{` and `}` of a statement.
fn blocks_of(tokens: &[Token], blocks: &mut Vec<Block>, html: &mut Tokenizer) -> Result<()> {
    let first = tokens.first().and_then(Token::ident).unwrap_or("");
    for (i, t) in tokens.iter().enumerate() {
        if t.is("{") {
            let kind = if opens_arm(&tokens[..=i]) && blocks.last().is_some_and(|b| b.kind == BlockKind::Match) {
                BlockKind::Arm
            } else {
                // the word that begins this part of the statement: `} else if x {` is an if
                let words: Vec<&str> = tokens[..i].iter().filter_map(Token::ident).collect();
                match words.iter().rev().find(|w| matches!(**w, "if" | "for" | "match" | "else")).copied().unwrap_or(first) {
                    "if" | "else" => BlockKind::If,
                    "for" => BlockKind::For,
                    "match" => BlockKind::Match,
                    _ => BlockKind::Other,
                }
            };
            // `} else {` and `} else if x {`: the else starts where its if did
            if tokens[..i].iter().filter_map(Token::ident).any(|w| w == "else") {
                html.start_else();
            }
            let mark = html.mark();
            let floor = html.enter_block();
            blocks.push(Block { kind, pos: t.pos, mark, floor });
        } else if t.is("}") {
            let Some(b) = blocks.pop() else {
                return Err(Error::new(t.pos, "} นี้ไม่มี { ให้ปิด", "this } closes no {"));
            };
            let what = match b.kind {
                BlockKind::If => ("if", "if"),
                BlockKind::For => ("for", "for"),
                BlockKind::Match => ("match", "match"),
                BlockKind::Arm => ("แขนของ match", "a match arm"),
                BlockKind::Other => ("{ }", "{ }"),
            };
            html.leave_block(&b.mark, b.floor, t.pos, what);
            if let Some(p) = html.problems.first() {
                return Err(Error::new(p.pos, p.th.clone(), p.en.clone()));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nodes(src: &str) -> Vec<String> {
        parse(src, FileKind::Page)
            .unwrap()
            .nodes
            .iter()
            .map(|n| match n {
                Node::Text(t) => format!("T{t}"),
                Node::Value { code, at } => format!("{at:?}:{}", code.text.trim()),
                Node::Raw(c) => format!("Raw:{}", c.text.trim()),
                Node::Debug { code, at } => format!("Debug{at:?}:{}", code.text.trim()),
                Node::Stmt(c) => format!("S:{}", c.text.trim()),
                Node::Part { name, .. } => format!("Part:{name}"),
                Node::Slot(_) => "Slot".into(),
                Node::Csrf(false) => "Csrf".into(),
                Node::Csrf(true) => "CsrfFor".into(),
                Node::Nonce => "Nonce".into(),
                Node::Sign => "Sign".into(),
                Node::SignHere(_) => "SignHere".into(),
            })
            .collect()
    }

    fn err(src: &str) -> Error {
        parse(src, FileKind::Page).unwrap_err()
    }

    #[test]
    fn each_value_knows_its_place() {
        let n = nodes("<a href=\"<?= u ?>\" title=\"<?= t ?>\"><?= x ?></a><script>var a = <?= j ?>;</script><img src=\"/i/<?= id ?>.png\">");
        assert_eq!(n, vec!["T<a href=\"", "Url:u", "T\" title=\"", "Attr:t", "T\">", "Text:x", "T</a><script", "Nonce", "T>var a = ", "Script:j", "T;</script><img src=\"/i/", "UrlPart:id", "T.png\">"]);
        assert_eq!(nodes("<p><?debug a ?></p>")[1], "DebugText:a");
    }

    #[test]
    fn spec_section_5_refusals() {
        for (src, says) in [
            ("<a onclick=\"<?= x ?>\">", "on...="),
            ("<style><?= x ?></style>", "<style>"),
            ("<a href=<?= x ?>>", "quotes"),
            ("<<?= tag ?>>", "tag's name"),
            ("<a <?= attr ?>=\"1\">", "attribute's name"),
            ("<script>var s = \"<?= x ?>\";</script>", "outside quotes"),
            ("<p style=\"color: <?= c ?>\">", "style="),
            ("<!-- <?= x ?> -->", "comment"),
        ] {
            let e = err(src);
            assert!(e.en.contains(says), "{src}: {e}");
            assert_eq!(e.pos.line, 1);
        }
    }

    #[test]
    fn blocks() {
        let n = nodes("<ul>\n<?phs for p in ps { ?>\n<li><?= p ?></li>\n<?phs } ?>\n</ul>");
        assert_eq!(n, vec!["T<ul>\n", "S:for p in ps {", "T<li>", "Text:p", "T</li>\n", "S:}", "T</ul>"]);
        nodes("<?phs if a { ?>x<?phs } else if b { ?>y<?phs } else { ?>z<?phs } ?>");
        nodes("<?phs match s { ?>\n  <?phs Status::Paid => { ?>จ่ายแล้ว<?phs } ?>\n  <?phs _ => { ?>รอ<?phs } ?>\n<?phs } ?>");
        nodes("<input type=\"checkbox\" <?phs if c { ?>checked<?phs } ?>>");
        nodes("<p class=\"a <?phs if on { ?>on<?phs } ?>\">x</p>");
        nodes("<table><?phs for r in rows { ?><tr><td><?= r ?><?phs } ?></table>");
    }

    #[test]
    fn broken_blocks_say_where() {
        let e = err("a\n<?phs if x { ?>\nb");
        assert_eq!(e.pos, Pos::new(2, 12));
        assert!(e.en.contains("never closed"));
        assert_eq!(err("<?phs } ?>").pos, Pos::new(1, 7));
        let e = err("<?phs if x { ?><div><?phs } ?></div>");
        assert!(e.en.contains("<div> is opened in if"), "{e}");
        let e = err("<div><?phs if x { ?></div><?phs } ?>");
        assert!(e.en.contains("opened outside"), "{e}");
        let e = err("<?phs if x { ?><a href=\"<?phs } ?>\">");
        assert!(e.en.contains("cut in two"), "{e}");
        let e = err("<?phs match s { ?>x<?phs } ?>");
        assert!(e.en.contains("between the arms"), "{e}");
        assert!(err("<?phs a.b() ?>").en.contains("to show a value"));
        assert!(err("<?phs let a = 1 ?>").en.contains("ends with ;"));
    }

    #[test]
    fn a_url_started_in_an_if_is_still_checked_after_it() {
        // what the if wrote may stand before it: the value after is a part of the URL,
        // percent-encoded, so it can never make a scheme with what came before (`java` +
        // `script:...`; Fable's review F-16). Each branch of an if/else starts at the URL's start.
        let n = nodes("<a href=\"<?phs if a { ?>/p/<?phs } ?><?= x ?>\">");
        assert!(n.contains(&"UrlPart:x".to_string()), "{n:?}");
        let n = nodes("<a href=\"<?phs if c { ?><?= a ?><?phs } ?><?= b ?>\">");
        assert!(n.contains(&"Url:a".to_string()) && n.contains(&"UrlPart:b".to_string()), "{n:?}");
        let n = nodes("<a href=\"<?phs if c { ?><?= a ?><?phs } else { ?><?= b ?><?phs } ?>\">");
        assert!(n.contains(&"Url:a".to_string()) && n.contains(&"Url:b".to_string()), "else starts afresh: {n:?}");
        let n = nodes("<a href=\"<?phs if c { ?><?= a ?><?phs } else if d { ?><?= b ?><?phs } else { ?><?= e ?><?phs } ?>\">");
        assert!(["Url:a", "Url:b", "Url:e"].iter().all(|w| n.contains(&w.to_string())), "{n:?}");
    }

    /// The rest of Fable's review F-16 and F-17 (2026-12-13).
    #[test]
    fn the_corners_of_the_review() {
        // a Thai letter before -> inside a comment does not end it
        assert!(err("<!-- ก-> <?= v ?> -->").en.contains("comment"), "a value in a comment");
        assert!(parse("<!-- ก-> --><p><?= v ?></p>", FileKind::Page).is_ok());
        assert!(parse("<!--><p><?= v ?></p>", FileKind::Page).is_ok(), "<!--> still ends at once");
        // a / after of, yield, await: no value after it in that script
        assert!(err("<script>let of = 4; let h = of / 2; let v = <?= v ?>;</script>").en.contains("of, yield or await"));
        assert!(parse("<script>let v = <?= v ?>; let h = 4 / 2;</script>", FileKind::Page).is_ok());
        // data: opens a document in a link or a frame; a picture's bytes in <img> are fine
        assert!(err("<a href=\"data:text/html,<?= v ?>\">x</a>").en.contains("javascript: URL"));
        assert!(err("<iframe src=\"data:text/html,<?= v ?>\"></iframe>").en.contains("javascript: URL"));
        assert!(parse("<img src=\"data:image/png;base64,<?= b ?>\">", FileKind::Page).is_ok());
        // SVG animation sets href from its own values
        assert!(err("<svg><a><animate attributeName=\"href\" to=\"<?= v ?>\"/></a></svg>").en.contains("SVG animation"));
        // an attribute given twice: a browser keeps the first
        assert!(err("<form method=\"get\" method=\"post\"><input></form>").en.contains("given twice"));
        // F-17: no panic on a comment tag inside <script /...>
        let _ = parse("<script /<?# x ?>></script>", FileKind::Page);
    }

    #[test]
    fn layout_and_lets() {
        let p = parse("<?phs layout \"main\" ?>\n<?phs let title = \"ร้าน\"; ?>\n<h1><?= title ?></h1>", FileKind::Page).unwrap();
        assert_eq!(p.layout.as_ref().unwrap().0, "main");
        assert_eq!(p.lets_first, 1);
        assert!(err("<p>x</p><?phs layout \"main\" ?>").en.contains("at the top"));
        assert!(err("<?phs layout \"../x\" ?>").en.contains("not allowed"));
        assert!(err("<?slot ?>").en.contains("layouts/ only"));
        let l = parse("<html><body><?slot ?></body></html>", FileKind::Layout).unwrap();
        assert!(matches!(l.nodes[1], Node::Slot(_)));
        assert!(parse("<html></html>", FileKind::Layout).is_err());
        assert!(parse("<title><?slot ?></title>", FileKind::Layout).is_err());
    }

    #[test]
    fn raw_and_parts_only_in_text() {
        nodes("<div><?raw intro ?><?part \"card\" p ?></div>");
        assert!(err("<a title=\"<?raw x ?>\">").en.contains("brings HTML"));
        assert!(err("<title><?part \"x\" ?></title>").en.contains("brings HTML"));
        assert!(err("<script><?raw x ?></script>").en.contains("brings HTML"));
    }

    #[test]
    fn scripts_get_the_nonce() {
        assert_eq!(nodes("<script>let a = 1;</script>"), ["T<script", "Nonce", "T>let a = 1;</script>"]);
        assert_eq!(nodes("<SCRIPT src=\"/a.js\"></SCRIPT>"), ["T<SCRIPT src=\"/a.js\"", "Nonce", "T></SCRIPT>"]);
        // a page that wrote its own nonce keeps it; an end tag gets none
        assert!(!nodes("<script nonce=\"x\"></script>").iter().any(|n| n == "Nonce"));
        // with a value in the tag, the nonce still goes before its >
        let n = nodes("<form method=post><script data-x=\"<?= u ?>\"></script></form>");
        assert_eq!(n.iter().filter(|x| *x == "Nonce").count(), 1, "{n:?}");
        assert_eq!(n.iter().filter(|x| *x == "Csrf").count(), 1, "{n:?}");
        // the audits of 2026-12-12: a <script> carries the nonce, so its address cannot come from a value
        for src in ["<script src=\"<?= u ?>\"></script>", "<script src=\"/js/<?= u ?>.js\"></script>", "<svg><script href=\"<?= u ?>\"></script></svg>"] {
            assert!(err(src).en.contains("<script src>"), "{src}");
        }
        // the one value known when the site is built: a file of its own with its version
        assert!(parse("<script src=\"<?= BUILD.asset(\"/help.js\") ?>\" defer></script>", FileKind::Page).is_ok());
        for src in [
            "<script src=\"<?= BUILD.asset(u) ?>\"></script>",
            "<script src=\"<?= BUILD.asset(\"//evil.example/x.js\") ?>\"></script>",
            "<script src=\"<?= BUILD.asset(\"https://evil.example/x.js\") ?>\"></script>",
            "<script src=\"<?= BUILD.asset(\"/a/../x.js\") ?>\"></script>",
            "<script src=\"<?= BUILD.asset(\"/x.js\") + u ?>\"></script>",
            "<script src=\"/js/<?= BUILD.asset(\"/x.js\") ?>\"></script>",
        ] {
            assert!(err(src).en.contains("<script src>"), "{src}");
        }
    }

    /// Only a post form's own action is remembered for its CSRF field: a get form's action
    /// elsewhere set the runtime flag and left it set, so a later post form whose action value
    /// sat in an `if` that did not run lost its token (403). Both orders, and the `if` case.
    #[test]
    fn only_a_post_forms_action_is_remembered() {
        let get = "<form action=\"<?= away ?>\">g</form>";
        let post = "<form method=post action=\"<?phs if x { ?><?= a ?><?phs } ?>/x\">p</form>";
        for (src, want) in [(format!("{get}{post}"), ["Url:away", "FormAction:a"]), (format!("{post}{get}"), ["FormAction:a", "Url:away"])] {
            let n = nodes(&src);
            let values: Vec<&String> = n.iter().filter(|v| v.starts_with("Url:") || v.starts_with("FormAction:")).collect();
            assert_eq!(values, want, "{src}: {n:?}");
            // the post form's field reads its own action, even one in an `if`
            assert_eq!(n.iter().filter(|v| v.starts_with("Csrf")).cloned().collect::<Vec<_>>(), ["CsrfFor"], "{src}");
        }
        // get in any spelling, a method after the action, a debug value, a dialog: never remembered
        assert_eq!(nodes("<form action=\"<?= a ?>\" method=GET>x</form>")[1], "Url:a");
        assert_eq!(nodes("<form action=\"<?= a ?>\" method=dialog>x</form>")[1], "Url:a");
        assert_eq!(nodes("<form action=\"<?= a ?>\" method=post>x</form>")[1], "FormAction:a");
        assert_eq!(nodes("<form action=\"<?debug a ?>\">x</form>")[1], "DebugUrl:a");
        // each form decided at its own end, many in one text
        let n = nodes("<form action=\"<?= a ?>\"></form><form method=post action=\"<?= b ?>\"></form><form action=\"<?= c ?>\"></form>");
        assert_eq!(n.iter().filter(|v| v.contains(':')).cloned().collect::<Vec<_>>(), ["Url:a", "FormAction:b", "Url:c"]);
    }

    #[test]
    fn post_forms_get_the_csrf_field() {
        assert_eq!(nodes("<form method=\"post\" action=\"?buy\"><input name=q></form>"), ["T<form method=\"post\" action=\"?buy\">", "Csrf", "T<input name=q></form>"]);
        assert_eq!(nodes("<FORM METHOD=POST>x</FORM><form method=post>y</form>"), ["T<FORM METHOD=POST>", "Csrf", "Tx</FORM><form method=post>", "Csrf", "Ty</form>"]);
        // the tag split by a value: the field goes where the tag ends
        assert_eq!(nodes("<form method=\"post\" action=\"<?= a ?>\">x</form>"), ["T<form method=\"post\" action=\"", "FormAction:a", "T\">", "CsrfFor", "Tx</form>"]);
        // v3 HIGH-02: only an action that begins with a value is checked when the page runs; one
        // that begins on this site always takes the field
        assert_eq!(nodes("<form action=\" <?= a ?>\" method=post>x</form>")[3], "CsrfFor");
        assert_eq!(nodes("<form method=post action=\"/product/<?= id ?>?buy\">x</form>")[3], "Csrf");
        assert_eq!(nodes("<form method=post><button formaction=\"<?= b ?>\">x</button></form>")[3], "LocalUrl:b");
        // a method given by a value may be post
        assert_eq!(nodes("<form method=\"<?= m ?>\">x</form>").iter().filter(|n| *n == "Csrf").count(), 1);
        // not: GET, dialog, another site, text that only looks like a form
        for src in [
            "<form>x</form>",
            "<form method=get>x</form>",
            "<form method=dialog>x</form>",
            "<form method=post action=\"https://pay.example/\">x</form>",
            "<form method=post action=\"//pay.example/\">x</form>",
            "<!-- <form method=post> -->",
            "<script>const f = '<form method=post>';</script>",
            "<textarea><form method=post></textarea>",
            "<p>&lt;form method=post&gt;</p>",
        ] {
            assert!(!nodes(src).iter().any(|n| n == "Csrf"), "{src}");
        }
    }

    #[test]
    fn the_signature_goes_before_the_last_body_end() {
        // PHS's signature (crates/phs/src/sign.rs): once, before the file's last </body>
        assert_eq!(nodes("<!doctype html><html><body><p>x</p></body></html>\n"), ["T<!doctype html><html><body><p>x</p>", "Sign", "T</body></html>\n"]);
        assert_eq!(nodes("<html><BODY>a</BODY >b</body></html>"), ["T<html><BODY>a</BODY >b", "Sign", "T</body></html>"]);
        // one in each arm of an if: only the last is kept, the runtime signs the other way
        let n = nodes("<html><?phs if a { ?><body>x</body><?phs } else { ?><body>y</body><?phs } ?></html>");
        assert_eq!(n.iter().filter(|x| *x == "Sign").count(), 1, "{n:?}");
        assert_eq!(n[n.iter().position(|x| x == "Sign").unwrap() + 1], "T</body>");
        assert!(n.iter().position(|x| x == "Sign") > n.iter().position(|x| x.starts_with("S:} else")), "{n:?}");
        // a </body> inside a script or a comment is not the page's
        let n = nodes("<html><body><script>var s = \"</body>\";</script><!-- </body> --><p>z</p></body></html>");
        assert_eq!(n[n.iter().position(|x| x == "Sign").unwrap() - 1], "T>var s = \"</body>\";</script><!-- </body> --><p>z</p>", "{n:?}");
    }

    #[test]
    fn a_document_without_a_body_end_is_signed_at_its_end() {
        let n = nodes("<!DOCTYPE html>\n<title>t</title>\n<p><?= x ?></p>\n");
        assert_eq!(n.last().map(String::as_str), Some("Sign"), "{n:?}");
        let p = parse("<?phs let a = 1; ?>\n<!doctype html><p>x</p>", FileKind::Page).unwrap();
        assert!(p.document && matches!(p.nodes.last(), Some(Node::Sign)));
    }

    #[test]
    fn a_site_puts_the_signature_where_it_wants_with_sign() {
        // in a part (a site's footer): kept where it is
        let p = parse("<footer><p>c</p>\n<?sign ?>\n</footer>", FileKind::Part).unwrap();
        assert_eq!(p.nodes.iter().filter(|n| matches!(n, Node::SignHere(_))).count(), 1);
        // in a page: kept, and the page's own before </body> stays too (phs writes it once)
        let n = nodes("<!doctype html><body><footer><?sign ?></footer></body>");
        assert!(n.contains(&"SignHere".to_string()) && n.contains(&"Sign".to_string()), "{n:?}");
        // nothing inside it, and only where text goes
        assert!(parse("<p><?sign x ?></p>", FileKind::Part).is_err());
        assert!(parse("<a title=\"<?sign ?>\">x</a>", FileKind::Part).is_err());
    }

    #[test]
    fn fragments_and_parts_are_not_signed() {
        for src in ["<div class=card><?= x ?></div>", "<tr><td>1</td></tr>", "<p>&lt;/body&gt; in words</p>", ""] {
            let p = parse(src, FileKind::Page).unwrap();
            assert!(!p.document && !p.nodes.iter().any(|n| matches!(n, Node::Sign)), "{src}");
        }
        // a part is never signed, even one with a </body> (its page or layout is)
        let p = parse("<p>x</p></body>", FileKind::Part).unwrap();
        assert!(!p.document && !p.nodes.iter().any(|n| matches!(n, Node::Sign)));
        // a page in a layout: the layout carries it
        let page = parse("<?phs layout \"main\" ?>\n<p>x</p>", FileKind::Page).unwrap();
        assert!(!page.document && !page.nodes.iter().any(|n| matches!(n, Node::Sign)));
        let l = parse("<!doctype html><html><body><?slot ?></body></html>", FileKind::Layout).unwrap();
        assert!(l.document && l.nodes.iter().filter(|n| matches!(n, Node::Sign)).count() == 1);
    }
}
