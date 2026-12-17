//! Step 1: a `.phs` file read into pieces (docs/phs.md 2 and 8).
//!
//! Text outside tags is kept as it is written. A tag begins with `<?` and the name of one of the
//! seven tags, and ends at the first `?>` (docs/phs.md 8: `>`, `=>` and `->` in code never end it).
//! A `?>` inside a Rust string would end the tag early, so it is refused with the way out
//! (`"?\x3e"`), rather than read wrongly. A line that holds only statements and comments goes
//! away whole, so the HTML has no trail of empty lines.

use crate::{Error, Pos, Result};

/// One piece of a page.
#[derive(Debug, Clone, PartialEq)]
pub enum Piece {
    /// Text sent as written.
    Text(String),
    /// `<?= expr ?>`: a value, escaped by its place.
    Echo(Code),
    /// `<?raw expr ?>`: a value of type `Html`, sent as it is.
    Raw(Code),
    /// `<?phs ... ?>`: a statement.
    Stmt(Code),
    /// `<?part "name" expr ?>`.
    Part { name: String, arg: Option<Code> },
    /// `<?# ... ?>`: never sent.
    Comment,
    /// `<?debug expr ?>`: shown only when run from Studio (`phs dev`).
    Debug(Code),
    /// `<?sign ?>`: PHS's signature here (a site's footer), not at the end of the page; the page's
    /// own before its last `</body>` then writes nothing (phs::Out::sign writes once).
    Sign,
    /// `<?slot ?>`: in a layout, where the page goes.
    Slot,
}

/// The Rust inside a tag, and where it starts in the file.
#[derive(Debug, Clone, PartialEq)]
pub struct Code {
    pub text: String,
    pub pos: Pos,
}

/// A piece and where it starts (`<?` for a tag).
#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub piece: Piece,
    pub pos: Pos,
}

const TAGS: &str = "<?= <?raw <?phs <?part <?# <?debug <?slot <?t <?th <?en <?/lang";

/// The languages a page may be written in, as phs::lang::LANGS: `<?th ?>`, `<?en ?>`.
pub const LANGS: &[&str] = &["th", "en"];

/// Reads a whole file into pieces, then takes away the lines that hold only statements.
pub fn read(src: &str) -> Result<Vec<Item>> {
    let src = src.strip_prefix('\u{feff}').unwrap_or(src);
    let mut items = Vec::new();
    let mut pos = Pos::new(1, 1);
    let mut rest = src;
    // `<?th ?> ... <?en ?> ... <?/lang ?>` open: where, and the languages it has had
    let mut lang_open: Option<(Pos, Vec<&'static str>)> = None;
    while !rest.is_empty() {
        let Some(at) = rest.find("<?") else {
            push_text(&mut items, rest, pos);
            break;
        };
        if at > 0 {
            push_text(&mut items, &rest[..at], pos);
            pos = pos.after(&rest[..at]);
        }
        rest = &rest[at..];
        let tag_pos = pos;
        let (name, after_name) = tag_name(rest).ok_or_else(|| unknown_tag(rest, tag_pos))?;
        let body_start = &rest[after_name..];
        let body_pos = tag_pos.after(&rest[..after_name]);
        let end = if name == "#" { body_start.find("?>") } else { find_end(body_start, body_pos)? };
        let Some(end) = end else {
            return Err(Error::new(
                tag_pos,
                format!("แท็ก <?{name} ไม่มี ?> ปิด"),
                format!("the tag <?{name} is never closed by ?>"),
            ));
        };
        let body = &body_start[..end];
        let code = Code { text: body.to_string(), pos: body_pos };
        let piece = match name {
            "=" => Piece::Echo(nonempty(code, name)?),
            "raw" => Piece::Raw(nonempty(code, name)?),
            "phs" => Piece::Stmt(nonempty(code, name)?),
            "debug" => Piece::Debug(nonempty(code, name)?),
            "#" => Piece::Comment,
            "slot" => {
                if !body.trim().is_empty() {
                    return Err(Error::new(body_pos, "<?slot ?> ไม่รับอะไรข้างใน", "<?slot ?> takes nothing inside"));
                }
                Piece::Slot
            }
            "sign" => {
                empty_tag(body, body_pos, name)?;
                Piece::Sign
            }
            "part" => part(code)?,
            // `<?t "ไทย" | "English" ?>`: a value, as `<?= req.tr("ไทย", "English") ?>`
            "t" => Piece::Echo(words(code)?),
            "/lang" => {
                empty_tag(body, body_pos, name)?;
                if lang_open.take().is_none() {
                    return Err(Error::new(tag_pos, "<?/lang ?> ไม่มี <?th ?> หรือ <?en ?> เปิดก่อน", "<?/lang ?> has no <?th ?> or <?en ?> open before it"));
                }
                Piece::Stmt(Code { text: "}".into(), pos: body_pos })
            }
            lang => {
                // `<?th ?>`, `<?en ?>`: the part after it is in that language, up to the next one
                // or `<?/lang ?>`
                empty_tag(body, body_pos, name)?;
                let lang = LANGS.iter().copied().find(|l| *l == lang).unwrap();
                let text = match &mut lang_open {
                    None => {
                        lang_open = Some((tag_pos, vec![lang]));
                        format!("if req.lang() == \"{lang}\" {{")
                    }
                    Some((_, seen)) => {
                        if seen.contains(&lang) {
                            return Err(Error::new(tag_pos, format!("<?{lang} ?> ซ้ำในชุดเดียวกัน: ปิดชุดด้วย <?/lang ?> ก่อน"), format!("<?{lang} ?> twice in one set: close the set with <?/lang ?> first")));
                        }
                        seen.push(lang);
                        format!("}} else if req.lang() == \"{lang}\" {{")
                    }
                };
                Piece::Stmt(Code { text, pos: body_pos })
            }
        };
        items.push(Item { piece, pos: tag_pos });
        let whole = after_name + end + 2;
        pos = tag_pos.after(&rest[..whole]);
        rest = &rest[whole..];
    }
    if let Some((at, _)) = lang_open {
        return Err(Error::new(at, "ชุดภาษานี้ไม่มี <?/lang ?> ปิด", "this set of languages is never closed by <?/lang ?>"));
    }
    Ok(trim_statement_lines(items))
}

fn empty_tag(body: &str, pos: Pos, name: &str) -> Result<()> {
    if !body.trim().is_empty() {
        return Err(Error::new(pos, format!("<?{name} ?> ไม่รับอะไรข้างใน"), format!("<?{name} ?> takes nothing inside")));
    }
    Ok(())
}

/// `<?t "ไทย" | "English" ?>`: one value for each language, in the order of [`LANGS`], a `|`
/// between (not inside a string, brackets or `||`), as `req.tr(th, en)`.
fn words(code: Code) -> Result<Code> {
    let b = code.text.as_bytes();
    let (mut depth, mut i, mut cut) = (0i32, 0usize, Vec::new());
    while i < b.len() {
        match b[i] {
            b'"' => {
                i += 1;
                while i < b.len() && b[i] != b'"' {
                    if b[i] == b'\\' {
                        i += 1;
                    }
                    i += 1;
                }
            }
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth -= 1,
            b'|' if depth == 0 => {
                if b.get(i + 1) == Some(&b'|') {
                    i += 1;
                } else {
                    cut.push(i);
                }
            }
            _ => {}
        }
        i += 1;
    }
    let mut parts = Vec::new();
    let mut from = 0;
    for c in cut.iter().copied().chain(std::iter::once(b.len())) {
        parts.push(code.text[from..c].trim().to_string());
        from = c + 1;
    }
    if parts.len() != LANGS.len() || parts.iter().any(|p| p.is_empty()) {
        return Err(Error::new(
            code.pos,
            "<?t ?> ต้องมีทั้งไทยและอังกฤษ คั่นด้วย | เช่น <?t \"ติดตั้ง\" | \"Install\" ?>",
            "<?t ?> needs Thai and English with | between, as <?t \"ติดตั้ง\" | \"Install\" ?>",
        ));
    }
    Ok(Code { text: format!("req.tr({})", parts.join(", ")), pos: code.pos })
}

fn push_text(items: &mut Vec<Item>, text: &str, pos: Pos) {
    items.push(Item { piece: Piece::Text(text.to_string()), pos });
}

/// The tag's name and the length of `<?name`. Word tags need a space, a line break or `?>` after
/// the name, so `<?phsx` is not `<?phs`.
fn tag_name(s: &str) -> Option<(&'static str, usize)> {
    if s.starts_with("<?=") {
        return Some(("=", 3));
    }
    if s.starts_with("<?#") {
        return Some(("#", 3));
    }
    if let Some(after) = s[2..].strip_prefix("/lang") {
        if after.is_empty() || after.starts_with(|c: char| c.is_whitespace()) || after.starts_with("?>") {
            return Some(("/lang", 7));
        }
    }
    for name in ["raw", "phs", "part", "debug", "slot", "sign", "th", "en", "t"] {
        if let Some(after) = s[2..].strip_prefix(name) {
            if after.is_empty() || after.starts_with(|c: char| c.is_whitespace()) || after.starts_with("?>") {
                return Some((name, 2 + name.len()));
            }
        }
    }
    None
}

fn unknown_tag(s: &str, pos: Pos) -> Error {
    let word: String = s[2..].chars().take_while(|c| !c.is_whitespace() && *c != '?' && *c != '>').take(12).collect();
    let hint_th = if word.eq_ignore_ascii_case("php") { " (ภาษาไผ่ใช้ <?phs)" } else { "" };
    let hint_en = if word.eq_ignore_ascii_case("php") { " (PHS pages use <?phs)" } else { "" };
    Error::new(
        pos,
        format!("ไม่รู้จักแท็ก <?{word}{hint_th}: แท็กที่มีคือ {TAGS}; ถ้าจะเขียน <? เป็นข้อความ ใช้ &lt;?"),
        format!("unknown tag <?{word}{hint_en}: the tags are {TAGS}; to write <? as text use &lt;?"),
    )
}

/// Whether `b[i..]` opens a raw string (`r"`, `r#"`, `br#"`, `cr#"`...) that is not the end of a
/// name: how long its prefix is and how many `#` it has.
fn raw_string_open(b: &[u8], i: usize) -> Option<(usize, usize)> {
    if i > 0 && (b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_') {
        return None;
    }
    let rest = &b[i..];
    let plen = if rest.starts_with(b"br") || rest.starts_with(b"cr") {
        2
    } else if rest.starts_with(b"r") {
        1
    } else {
        return None;
    };
    let hashes = rest[plen..].iter().take_while(|&&c| c == b'#').count();
    (rest.get(plen + hashes) == Some(&b'"')).then_some((plen, hashes))
}

/// Where the first `?>` is, refusing one that falls inside a Rust string or character, which
/// would cut the code in two.
fn find_end(s: &str, start: Pos) -> Result<Option<usize>> {
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        // r"...", r#"..."#, br#"..."#, cr#"..."#: no escapes inside, ended by the quote and as many #
        // (`br` was read as a name and a plain string before: the audit of 2026-12-12)
        if let Some((plen, hashes)) = raw_string_open(b, i) {
            let open = i;
            let close: Vec<u8> = std::iter::once(b'"').chain(std::iter::repeat_n(b'#', hashes)).collect();
            i += plen + hashes + 1;
            loop {
                if i >= b.len() {
                    return Ok(None);
                }
                if b[i..].starts_with(&close) {
                    i += close.len();
                    break;
                }
                if b[i] == b'?' && b.get(i + 1) == Some(&b'>') {
                    return Err(Error::new(
                        start.after(&s[..open]),
                        "?> ในข้อความของโค้ดปิดแท็กทันที: เขียน \"?\\x3e\" แทน",
                        "?> inside a string in code ends the tag at once: write \"?\\x3e\" instead",
                    ));
                }
                i += 1;
            }
            continue;
        }
        match b[i] {
            b'?' if b.get(i + 1) == Some(&b'>') => return Ok(Some(i)),
            b'"' => {
                let open = i;
                i += 1;
                loop {
                    match b.get(i) {
                        None => return Ok(None),
                        Some(b'\\') => i += 2,
                        Some(b'"') => break,
                        Some(b'?') if b.get(i + 1) == Some(&b'>') => {
                            return Err(Error::new(
                                start.after(&s[..open]),
                                "?> ในข้อความของโค้ดปิดแท็กทันที: เขียน \"?\\x3e\" แทน",
                                "?> inside a string in code ends the tag at once: write \"?\\x3e\" instead",
                            ));
                        }
                        Some(_) => i += 1,
                    }
                }
            }
            // a char literal ('"', '\'', '\u{3f}'), not a lifetime ('a): its quote is no string
            b'\'' => {
                let rest = &s[i + 1..];
                // after `\` its one character, then the end: '\'' and '\n' were read one too far
                // (Fable's review F-17)
                let len = if rest.starts_with('\\') {
                    rest.get(2..).and_then(|r| r.find('\'')).map(|e| e + 2)
                } else {
                    rest.chars().next().filter(|c| rest[c.len_utf8()..].starts_with('\'')).map(|c| c.len_utf8())
                };
                i += 1 + len.map(|l| l + 1).unwrap_or(0);
                continue;
            }
            // a block comment, nested as Rust nests them: what is in it is not code, but ?> still
            // ends the tag as in a line comment
            b'/' if b.get(i + 1) == Some(&b'*') => {
                let mut depth = 1usize;
                i += 2;
                while i < b.len() && depth > 0 {
                    if b[i] == b'?' && b.get(i + 1) == Some(&b'>') {
                        return Ok(Some(i));
                    } else if b[i] == b'/' && b.get(i + 1) == Some(&b'*') {
                        depth += 1;
                        i += 2;
                    } else if b[i] == b'*' && b.get(i + 1) == Some(&b'/') {
                        depth -= 1;
                        i += 2;
                    } else {
                        i += 1;
                    }
                }
                continue;
            }
            b'/' if b.get(i + 1) == Some(&b'/') => {
                // a line comment reaches the end of the line, or the end of the tag
                while i < b.len() && b[i] != b'\n' && !(b[i] == b'?' && b.get(i + 1) == Some(&b'>')) {
                    i += 1;
                }
                continue;
            }
            _ => {}
        }
        i += 1;
    }
    Ok(None)
}

fn nonempty(code: Code, name: &str) -> Result<Code> {
    if code.text.trim().is_empty() {
        return Err(Error::new(code.pos, format!("แท็ก <?{name} ว่าง"), format!("the tag <?{name} is empty")));
    }
    Ok(code)
}

/// `<?part "card" expr ?>`: the name is a file of `parts/`, never a path (docs/phs.md 8).
fn part(code: Code) -> Result<Piece> {
    let text = code.text.trim_start();
    let lead = code.text.len() - text.len();
    let name_pos = code.pos.after(&code.text[..lead]);
    let bad = || Error::new(name_pos, "<?part ต้องตามด้วยชื่อใน \"...\" เช่น <?part \"card\" p ?>", "<?part needs a name in \"...\", as <?part \"card\" p ?>");
    let inner = text.strip_prefix('"').ok_or_else(bad)?;
    let close = inner.find('"').ok_or_else(bad)?;
    let name = &inner[..close];
    if !part_name_ok(name) {
        return Err(Error::new(
            name_pos,
            format!("ชื่อ part \"{name}\" ใช้ไม่ได้: เป็นชื่อไฟล์ใน parts/ เท่านั้น (ตัวอักษร ตัวเลข _ -) ไม่มี / \\ . หรือ .."),
            format!("the part name \"{name}\" is not allowed: only a file of parts/ (letters, digits, _ -), no / \\ . or .."),
        ));
    }
    let after = &inner[close + 1..];
    let arg_pos = name_pos.after(&text[..close + 2]);
    let arg = if after.trim().is_empty() { None } else { Some(Code { text: after.to_string(), pos: arg_pos }) };
    Ok(Piece::Part { name: name.to_string(), arg })
}

pub fn part_name_ok(name: &str) -> bool {
    !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '-' || is_thai_mark(c))
}

/// Thai vowels and tone marks above and below are marks, not alphanumerics; they belong in names.
fn is_thai_mark(c: char) -> bool {
    ('\u{0e31}'..='\u{0e3a}').contains(&c) || ('\u{0e47}'..='\u{0e4e}').contains(&c)
}

/// Takes away every line that holds only statements, comments or a layout's slot (and spaces): its
/// spaces and its line break go with it (docs/phs.md 8).
fn trim_statement_lines(items: Vec<Item>) -> Vec<Item> {
    // text split so that each piece ends at a line break at the latest
    let mut parts: Vec<Item> = Vec::new();
    for it in items {
        match it.piece {
            Piece::Text(t) => {
                let mut pos = it.pos;
                let mut rest = t.as_str();
                while !rest.is_empty() {
                    let n = rest.find('\n').map(|i| i + 1).unwrap_or(rest.len());
                    parts.push(Item { piece: Piece::Text(rest[..n].to_string()), pos });
                    pos = pos.after(&rest[..n]);
                    rest = &rest[n..];
                }
            }
            _ => parts.push(it),
        }
    }
    let mut keep = vec![true; parts.len()];
    let mut start = 0;
    for i in 0..=parts.len() {
        let ends_line = i == parts.len() || matches!(&parts[i].piece, Piece::Text(t) if t.ends_with('\n'));
        if !ends_line {
            continue;
        }
        let end = if i == parts.len() { i } else { i + 1 };
        let line = &parts[start..end];
        let has_stmt = line.iter().any(|p| matches!(p.piece, Piece::Stmt(_) | Piece::Comment | Piece::Slot));
        let only = line.iter().all(|p| match &p.piece {
            Piece::Stmt(_) | Piece::Comment | Piece::Slot => true,
            Piece::Text(t) => t.chars().all(|c| c == ' ' || c == '\t' || c == '\r' || c == '\n'),
            _ => false,
        });
        if has_stmt && only {
            for (k, p) in line.iter().enumerate() {
                if matches!(p.piece, Piece::Text(_)) {
                    keep[start + k] = false;
                }
            }
        }
        start = end;
    }
    let mut out: Vec<Item> = Vec::new();
    for (it, k) in parts.into_iter().zip(keep) {
        if !k {
            continue;
        }
        if let (Piece::Text(t), Some(Item { piece: Piece::Text(prev), .. })) = (&it.piece, out.last_mut()) {
            prev.push_str(t);
            continue;
        }
        out.push(it);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(items: &[Item]) -> Vec<String> {
        items
            .iter()
            .map(|i| match &i.piece {
                Piece::Text(t) => format!("T{t:?}"),
                Piece::Echo(c) => format!("E{}", c.text.trim()),
                Piece::Raw(c) => format!("R{}", c.text.trim()),
                Piece::Stmt(c) => format!("S{}", c.text.trim()),
                Piece::Part { name, arg } => format!("P{name}:{}", arg.as_ref().map(|a| a.text.trim()).unwrap_or("")),
                Piece::Comment => "C".into(),
                Piece::Debug(c) => format!("D{}", c.text.trim()),
                Piece::Slot => "slot".into(),
                Piece::Sign => "sign".into(),
            })
            .collect()
    }

    #[test]
    fn every_tag_is_read() {
        let src = "<h1><?= user.name ?></h1><?raw intro ?><?phs let a = 1; ?><?part \"card\" p ?><?part \"footer\" ?><?# note ?><?debug a ?><?slot ?>";
        let items = read(src).unwrap();
        assert_eq!(
            kinds(&items),
            vec!["T\"<h1>\"", "Euser.name", "T\"</h1>\"", "Rintro", "Slet a = 1;", "Pcard:p", "Pfooter:", "C", "Da", "slot"]
        );
    }

    #[test]
    fn a_page_in_two_languages() {
        let src = "<h1><?t \"ติดตั้ง\" | \"Install\" ?></h1>\n<?th ?>\n<p>ไทย</p>\n<?en ?>\n<p>English</p>\n<?/lang ?>\n";
        let items = read(src).unwrap();
        assert_eq!(
            kinds(&items),
            vec!["T\"<h1>\"", "Ereq.tr(\"ติดตั้ง\", \"Install\")", "T\"</h1>\\n\"", "Sif req.lang() == \"th\" {", "T\"<p>ไทย</p>\\n\"", "S} else if req.lang() == \"en\" {", "T\"<p>English</p>\\n\"", "S}"]
        );
        // a | inside a string, brackets or || is not between languages
        let items = read("<?t \"a|b\" | f(x | y) ?><?t a || b | c ?>").unwrap();
        assert_eq!(kinds(&items), vec!["Ereq.tr(\"a|b\", f(x | y))", "Ereq.tr(a || b, c)"]);
        // English first is as good; one language alone in a set is too
        assert!(read("<?en ?>a<?th ?>b<?/lang ?>").is_ok() && read("<?en ?>a<?/lang ?>").is_ok());
        for (bad, says) in [
            ("<?t \"ไทย\" ?>", "needs Thai and English"),
            ("<?t \"a\" | \"b\" | \"c\" ?>", "needs Thai and English"),
            ("<?t \"a\" | ?>", "needs Thai and English"),
            ("<?th ?>a", "never closed by <?/lang ?>"),
            ("a<?/lang ?>", "has no <?th ?> or <?en ?> open"),
            ("<?th ?>a<?th ?>b<?/lang ?>", "twice in one set"),
            ("<?th x ?>a<?/lang ?>", "takes nothing inside"),
            ("<?thai ?>", "unknown tag"),
        ] {
            let e = read(bad).unwrap_err().to_string();
            assert!(e.contains(says), "{bad}: {e}");
        }
    }

    #[test]
    fn arrows_and_greater_than_do_not_end_a_tag() {
        let items = read("<?phs match x { ?><?phs A => { ?>a<?phs } ?><?phs } ?><?= a > b && f(|x| -> u8 { x }) ?>").unwrap();
        assert_eq!(kinds(&items)[1], "SA => {");
        assert_eq!(kinds(&items).last().unwrap(), "Ea > b && f(|x| -> u8 { x })");
    }

    #[test]
    fn positions_are_lines_and_characters() {
        let items = read("ไผ่\n  <?= ชื่อ ?>").unwrap();
        assert_eq!(items[1].pos, Pos::new(2, 3));
        match &items[1].piece {
            Piece::Echo(c) => assert_eq!(c.pos, Pos::new(2, 6)),
            _ => panic!(),
        }
    }

    #[test]
    fn statement_lines_go_away_whole() {
        let src = "<ul>\n  <?phs for p in ps { ?>\n  <li><?= p ?></li>\n  <?phs } ?>\n</ul>\n";
        let items = read(src).unwrap();
        assert_eq!(kinds(&items), vec!["T\"<ul>\\n\"", "Sfor p in ps {", "T\"  <li>\"", "Ep", "T\"</li>\\n\"", "S}", "T\"</ul>\\n\""]);
        // two statements on one line, CRLF, and a comment line
        let items = read("a\r\n<?phs } ?> <?phs else { ?>\r\n<?# x ?>\r\nb").unwrap();
        assert_eq!(kinds(&items), vec!["T\"a\\r\\n\"", "S}", "Selse {", "C", "T\"b\""]);
        // a slot alone on its line: the page's own lines take its place
        let items = read("<main>\n  <?slot ?>\n</main>").unwrap();
        assert_eq!(kinds(&items), vec!["T\"<main>\\n\"", "slot", "T\"</main>\""]);
        // a line with a value keeps its spaces
        let items = read("<?phs if a { ?> <?= b ?>\n").unwrap();
        assert_eq!(kinds(&items), vec!["Sif a {", "T\" \"", "Eb", "T\"\\n\""]);
    }

    #[test]
    fn a_bom_is_dropped() {
        assert_eq!(kinds(&read("\u{feff}<?= a ?>").unwrap()), vec!["Ea"]);
    }

    #[test]
    fn wrong_files_say_where() {
        let e = read("<p>\n <?= a </p>").unwrap_err();
        assert_eq!((e.pos, e.en.contains("never closed")), (Pos::new(2, 2), true));
        let e = read("x <?php echo 1; ?>").unwrap_err();
        assert!(e.en.contains("PHS pages use <?phs"), "{e}");
        assert_eq!(e.pos, Pos::new(1, 3));
        let e = read("<?phsx a ?>").unwrap_err();
        assert!(e.en.contains("unknown tag"));
        let e = read("<?= \"a?>b\" ?>").unwrap_err();
        assert!(e.en.contains("\\x3e"), "{e}");
        assert_eq!(e.pos, Pos::new(1, 5));
        assert!(read("<?=  ?>").unwrap_err().en.contains("empty"));
        assert!(read("<?slot x ?>").is_err());
    }

    #[test]
    fn part_names_stay_in_parts() {
        for bad in ["../secret", "a/b", "a\\b", "", ".", "c:x", "a.phs"] {
            let src = format!("<?part \"{bad}\" ?>");
            assert!(read(&src).is_err(), "{bad} should be refused");
        }
        assert!(read("<?part card ?>").is_err());
        assert_eq!(kinds(&read("<?part \"การ์ด_สินค้า-1\" p ?>").unwrap()), vec!["Pการ์ด_สินค้า-1:p"]);
    }

    #[test]
    fn an_escaped_char_is_read_to_its_own_end() {
        // Fable's review F-17: after '\n' one character more was skipped, here the `?` of `?>`
        let items = read("<?= '\\n'?> <p>x</p>").unwrap();
        assert!(items.len() >= 2, "{items:?}");
        let items = read("<?= ['\\'', '\\u{3f}'].len()?>").unwrap();
        assert_eq!(items.len(), 1, "{items:?}");
    }

    #[test]
    fn quotes_in_chars_comments_and_raw_strings_open_nothing() {
        // the audit of 2026-12-12: these read as an unclosed string
        assert_eq!(kinds(&read(r#"<?= s.trim_matches('"') ?>b"#).unwrap()), vec![r#"Es.trim_matches('"')"#, "T\"b\""]);
        assert_eq!(kinds(&read(r#"<?= c == '\'' ?>b"#).unwrap()), vec![r#"Ec == '\''"#, "T\"b\""]);
        assert_eq!(kinds(&read(r#"<?phs /* " */ let a = 1; ?>b"#).unwrap()), vec![r#"S/* " */ let a = 1;"#, "T\"b\""]);
        assert_eq!(kinds(&read(r##"<?= r#"say "hi""# ?>b"##).unwrap()), vec![r##"Er#"say "hi""#"##, "T\"b\""]);
        assert_eq!(kinds(&read("<?= f::<'a>(x) ?>b").unwrap()), vec!["Ef::<'a>(x)", "T\"b\""], "a lifetime is not a char");
    }

    #[test]
    fn byte_and_c_raw_strings_and_nested_comments() {
        // the audit of 2026-12-12 (v2 MEDIUM-03): br"..." and cr"..." have no escapes, comments nest
        assert_eq!(kinds(&read(r##"<?= br#"say "hi""# ?>b"##).unwrap()), vec![r##"Ebr#"say "hi""#"##, "T\"b\""]);
        assert_eq!(kinds(&read(r#"<?= f(br"\", 1) ?>b"#).unwrap()), vec![r#"Ef(br"\", 1)"#, "T\"b\""]);
        assert!(read(r#"<?= f(cr"\", "?>") ?>"#).is_err(), "?> inside the string after a raw C string");
        assert_eq!(kinds(&read(r#"<?= b"\"" ?>b"#).unwrap()), vec![r#"Eb"\"""#, "T\"b\""], "a byte string keeps its escapes");
        assert_eq!(kinds(&read(r#"<?phs /* a /* b */ " */ let a = 1; ?>b"#).unwrap()), vec![r#"S/* a /* b */ " */ let a = 1;"#, "T\"b\""]);
        assert!(read(r##"<?= r#"?>"# ?>"##).is_err(), "?> inside a raw string");
    }

    #[test]
    fn comments_may_hold_anything_but_the_end() {
        assert_eq!(kinds(&read("<?# \"unclosed ' ?><?= x ?>").unwrap()), vec!["C", "Ex"]);
        // a line comment in code ends at the tag's end
        assert_eq!(kinds(&read("<?= a // a note ?>b").unwrap()), vec!["Ea // a note", "T\"b\""]);
    }

    #[test]
    fn a_large_page_reads_in_one_pass() {
        let row = "<tr><td><?= r.a ?></td><td><?= r.b ?></td></tr>\n";
        let src = format!("<?phs for r in rows {{ ?>\n{}<?phs }} ?>\n", row.repeat(20_000));
        let t = std::time::Instant::now();
        let items = read(&src).unwrap();
        assert_eq!(items.len(), 1 + 1 + 20_000 * 4 + 1);
        assert!(t.elapsed().as_secs() < 5);
    }
}
