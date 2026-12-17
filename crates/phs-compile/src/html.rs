//! Step 3a: the HTML around the tags, followed with the states of the WHATWG HTML tokenizer
//! (HTML Living Standard 13.2.5), the part a page needs: data, RCDATA (`title`, `textarea`),
//! RAWTEXT (`style`...), script data, tags, attributes in their three quotings, comments and
//! DOCTYPE. It is fed the page's text a piece at a time; at every `<?=` it says where the value
//! falls ([`Tokenizer::place`]), which is all escaping by place needs (docs/phs.md 5).
//!
//! It also keeps the open elements, so a page that opens an element inside an `if` and closes it
//! outside is caught (docs/phs.md 8).

use crate::Pos;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum St {
    Data,
    /// `title`, `textarea`: text, no tags, until the end tag.
    Rcdata,
    /// `style`, `xmp`, `iframe`, `noembed`, `noframes`, `noscript`? no: `plaintext` too.
    Rawtext,
    Script,
    TagOpen,
    EndTagOpen,
    TagName,
    BeforeAttrName,
    AttrName,
    AfterAttrName,
    BeforeAttrValue,
    AttrValueDq,
    AttrValueSq,
    AttrValueUnq,
    AfterAttrValueQuoted,
    SelfClosing,
    /// `<!`: a comment, a DOCTYPE or something bogus.
    MarkupDecl,
    Comment,
    /// `<!DOCTYPE ...>` and other `<!...>` up to `>`.
    Bogus,
}

/// What JavaScript is being read inside `<script>`, enough to know a value would land in a string.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Js {
    Code,
    Str(char),
    LineComment,
    BlockComment,
    /// A `/` just read: a comment, a regular expression or a division, by what comes next and
    /// (`true`) whether a regular expression may start here.
    Slash(bool),
    /// Inside `/.../`; `true` inside a `[...]` class, where `/` does not end it.
    Regex(bool),
}

/// Where a value falls.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Place {
    /// Text of an element (or of `title`/`textarea`): `& < > " '` as entities.
    Text,
    /// An attribute's value inside quotes, as text.
    Attr,
    /// The value of a URL attribute (`href`, `src`...), with nothing but spaces before it: as text,
    /// and a `javascript:`, `data:` or `vbscript:` URL becomes `#`.
    Url,
    /// Inside a URL attribute after something was written (`href="/search?q=`, `href="/p/`):
    /// one part of the address, percent-encoded, so `&`, `=`, `/`, `?` and `#` in a value stay
    /// in the value and cannot add parameters or change the path (Opus's review, 2026-12-12).
    UrlPart,
    /// The whole start of a form's `action`: as [`Place::Url`], and remembered, so a post form
    /// sent to another site leaves out its CSRF field (`out.form_action`; v3 HIGH-02).
    FormAction,
    /// The whole start of `formaction`: only an address on this site (`out.local_url`), since the
    /// button sends its form, CSRF field and all (v3 HIGH-02).
    LocalUrl,
    /// Inside `<script>`, outside any string or comment: as JSON.
    Script,
    /// Somewhere a value may not go: the reason, Thai and English.
    Refused(&'static str, &'static str),
}

/// A problem with the HTML's structure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub pos: Pos,
    pub th: String,
    pub en: String,
}

const URL_ATTRS: [&str; 17] = [
    "href", "src", "action", "formaction", "poster", "cite", "background", "data", "codebase", "longdesc", "manifest", "icon", "usemap",
    "xlink:href", "profile", "lowsrc", "dynsrc",
];
const VOID: [&str; 16] = ["area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source", "track", "wbr", "keygen", "basefont"];
/// Elements whose end tag may be left out (13.1.2.4), so an `if` may leave them open.
pub const OPTIONAL_END: [&str; 16] = ["p", "li", "dt", "dd", "option", "optgroup", "tr", "td", "th", "thead", "tbody", "tfoot", "colgroup", "rp", "rt", "caption"];

/// The tokenizer's place, to compare at the start and end of a block: an `if` or a `for` must end
/// in the same place it began (both in text, or both inside the same attribute of the same tag).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mark {
    st: St,
    tag: String,
    attr: String,
    value: String,
    raw_end: String,
    js: Js,
    js_tpl: Vec<usize>,
    depth: usize,
}

#[derive(Debug, Clone)]
pub struct Tokenizer {
    st: St,
    pos: Pos,
    /// The tag being read, lower case.
    tag: String,
    end_tag: bool,
    attr: String,
    /// The attribute's value so far (to know whether a URL has a scheme before the value).
    value: String,
    /// Attributes of the tag being read, for checks when it ends (`<meta http-equiv=refresh>`).
    attrs: Vec<(String, String)>,
    /// Values placed in this tag: the attributes they went to.
    valued: Vec<String>,
    /// For RCDATA/RAWTEXT/script: the end tag that ends it.
    raw_end: String,
    /// Characters of a possible end tag (`</scr`) seen in raw text.
    raw_seen: String,
    markup: String,
    js: Js,
    js_prev: char,
    /// The last character of code outside spaces, strings and comments (`\0` at the start).
    js_sig: char,
    /// The last word of code (up to 11 characters: enough for `instanceof`), whether it followed
    /// `.` or `#` (`a.return / 2` divides), and whether a space or comment came after `js_sig`.
    js_word: String,
    js_prop: bool,
    js_space: bool,
    /// The word before `js_word` was `for` (`for await (`).
    js_after_for: bool,
    /// Open `(`: `true` for the condition of `if`, `while`, `for`, `with`, after which `/` begins
    /// a regular expression (`if (ok) /"/.test(s)`).
    js_parens: Vec<bool>,
    /// The `)` just read closed such a condition.
    js_cond: bool,
    /// The `++` or `--` just read: a `/` after it divides (`count++ / total`).
    js_incdec: bool,
    /// Nothing but spaces and comments since the line began, and so before the `-` being read:
    /// `-->` there begins a comment (ECMA-262 B.1.1).
    js_line_start: bool,
    js_dash_at_start: bool,
    /// Open `${ ... }` of template literals: each holds how many `{` are open inside it.
    js_tpl: Vec<usize>,
    /// The last characters of the script, to see `<!--` (WHATWG's "script data escaped" states).
    js_tail: [char; 4],
    /// A `/` after `of`, `yield` or `await` in this `<script>`: a regex or a division by a name
    /// spelled so, not known from here; no value goes in after it (Fable's review F-16).
    js_unsure: bool,
    /// Characters read inside the comment so far: `>` and `->` end it only at its very start.
    comment_n: usize,
    /// The mark of the block that ended last: an `else` starts where its `if` did.
    last_left: Option<Mark>,
    /// The raw text being read is inside `<svg>` or `<math>`, where a browser may read it as
    /// markup (entities, tags) rather than raw text; and whether a `<` or `&` came in it so far.
    raw_foreign: bool,
    raw_markup: bool,
    /// Open elements, with where each was opened.
    pub open: Vec<(String, Pos)>,
    /// Closing below this depth is a problem: the elements under it were opened outside the block.
    floor: usize,
    tag_pos: Pos,
    pub problems: Vec<Problem>,
    /// Bytes of the text being fed so far.
    fed: usize,
    /// Where, in the text last fed, each `<form method="post">` start tag ended: the CSRF field
    /// goes there (docs/phs.md 5); and whether its `action` began with a value ([`Place::FormAction`]),
    /// so the field is left out when that led elsewhere. Cleared by each [`Tokenizer::feed`].
    pub post_forms: Vec<(usize, bool)>,
    /// For each `<form>` start tag ended in the text last fed, in order: whether it is one of
    /// [`Tokenizer::post_forms`] (it gets the CSRF field). A form that is not (a get form, or a
    /// post form sent elsewhere by its static text) has its `action` value written as a plain
    /// URL, so only a post form's own action is ever remembered for its token.
    pub forms_ended: Vec<bool>,
    /// Where, in the text last fed, each `<script>` start tag is about to close (just before its
    /// `>`): the page's nonce goes there, so its own scripts run under a strict CSP.
    pub scripts: Vec<usize>,
    /// Where in `open` the last `<form method="post">` went (forms do not nest).
    post_form_at: Option<usize>,
    /// Where, in the text last fed, each `</body>` end tag ended: PHS's signature goes before the
    /// last of the page (crates/phs/src/sign.rs). Cleared by each [`Tokenizer::feed`].
    pub body_ends: Vec<usize>,
    /// A tag of a whole document was read (`<html>`, `<head>`, `<body>` or their end tags).
    pub document: bool,
}

const JS_REGEX_WORDS: [&str; 14] = ["return", "throw", "case", "else", "typeof", "void", "delete", "in", "of", "instanceof", "yield", "await", "new", "do"];

/// HTML character references (`&#9;`, `&#x3a;`, `&colon;`...) decoded as a browser decodes an
/// attribute's value before it reads a URL or a method. Named ones: those that matter in a URL.
pub fn decode_entities(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(k) = rest.find('&') {
        out.push_str(&rest[..k]);
        rest = &rest[k..];
        let after = &rest[1..];
        let (hex, digits) = if let Some(h) = after.strip_prefix("#x").or_else(|| after.strip_prefix("#X")) {
            (true, h)
        } else if let Some(d) = after.strip_prefix('#') {
            (false, d)
        } else {
            let name: String = after.chars().take_while(|c| c.is_ascii_alphanumeric()).take(10).collect();
            let rep = match name.to_ascii_lowercase().as_str() {
                "colon" => Some(':'),
                "tab" => Some('\t'),
                "newline" => Some('\n'),
                "sol" => Some('/'),
                "bsol" => Some('\\'),
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                "period" => Some('.'),
                "quest" => Some('?'),
                "num" => Some('#'),
                _ => None,
            };
            match rep {
                Some(c) if after[name.len()..].starts_with(';') || matches!(name.as_str(), "amp" | "lt" | "gt" | "quot") => {
                    out.push(c);
                    rest = &after[name.len()..];
                    rest = rest.strip_prefix(';').unwrap_or(rest);
                }
                _ => {
                    out.push('&');
                    rest = after;
                }
            }
            continue;
        };
        let n: String = digits.chars().take_while(|c| if hex { c.is_ascii_hexdigit() } else { c.is_ascii_digit() }).collect();
        if n.is_empty() {
            out.push('&');
            rest = after;
            continue;
        }
        // a number too long for a char is U+FFFD, as is 0
        let c = u32::from_str_radix(&n[..n.len().min(8)], if hex { 16 } else { 10 }).ok().filter(|_| n.len() <= 8).and_then(char::from_u32).filter(|&c| c != '\0').unwrap_or('\u{fffd}');
        out.push(c);
        rest = &digits[n.len()..];
        rest = rest.strip_prefix(';').unwrap_or(rest);
    }
    out.push_str(rest);
    out
}

/// An action that sends the form to another site: it must not carry this site's token. Read as
/// a browser reads it (entities decoded, leading spaces and controls dropped, tabs and line breaks
/// anywhere dropped); a scheme, `//`, or an `&` left before the path counts as elsewhere.
fn goes_elsewhere(action: &str) -> bool {
    let dec = decode_entities(action);
    let a: String = dec.trim_start_matches(|c: char| c <= ' ').chars().filter(|c| !matches!(c, '\t' | '\n' | '\r')).collect::<String>().to_ascii_lowercase();
    if a.starts_with("//") || a.starts_with("\\\\") || a.starts_with("/\\") || a.starts_with("\\/") {
        return true;
    }
    let head = &a[..a.find(['/', '?', '#']).unwrap_or(a.len())];
    head.contains(':') || head.contains('&')
}

/// The scheme of an attribute's value read as a URL (`\u{1}` stands for a value): what comes
/// before the first `:`, when only scheme characters and values come before it.
fn url_scheme(value: &str) -> Option<String> {
    let dec = decode_entities(value);
    let a: String = dec.trim_start_matches(|c: char| c <= ' ' && c != '\u{1}').chars().filter(|c| !matches!(c, '\t' | '\n' | '\r')).collect();
    let colon = a.find(':')?;
    let scheme = &a[..colon];
    scheme.chars().all(|c| c.is_ascii_alphanumeric() || "+-.\u{1}".contains(c)).then(|| scheme.to_ascii_lowercase())
}

impl Default for Tokenizer {
    fn default() -> Self {
        Tokenizer::new()
    }
}

impl Tokenizer {
    pub fn new() -> Tokenizer {
        Tokenizer {
            st: St::Data,
            pos: Pos::new(1, 1),
            tag: String::new(),
            end_tag: false,
            attr: String::new(),
            value: String::new(),
            attrs: Vec::new(),
            valued: Vec::new(),
            raw_end: String::new(),
            raw_seen: String::new(),
            markup: String::new(),
            js: Js::Code,
            js_prev: ' ',
            js_sig: '\0',
            js_word: String::new(),
            js_prop: false,
            js_space: false,
            js_after_for: false,
            js_parens: Vec::new(),
            js_cond: false,
            js_incdec: false,
            js_line_start: true,
            js_dash_at_start: false,
            js_tpl: Vec::new(),
            js_tail: [' '; 4],
            js_unsure: false,
            comment_n: 0,
            last_left: None,
            raw_foreign: false,
            raw_markup: false,
            open: Vec::new(),
            floor: 0,
            tag_pos: Pos::new(1, 1),
            problems: Vec::new(),
            fed: 0,
            post_forms: Vec::new(),
            forms_ended: Vec::new(),
            scripts: Vec::new(),
            post_form_at: None,
            body_ends: Vec::new(),
            document: false,
        }
    }

    /// Reads text that starts at `pos`.
    pub fn feed(&mut self, text: &str, pos: Pos) {
        self.pos = pos;
        self.post_forms.clear();
        self.forms_ended.clear();
        self.scripts.clear();
        self.body_ends.clear();
        self.fed = 0;
        for c in text.chars() {
            self.fed += c.len_utf8();
            self.step(c);
            if c == '\n' {
                self.pos.line += 1;
                self.pos.col = 1;
            } else {
                self.pos.col += 1;
            }
        }
    }

    pub fn mark(&self) -> Mark {
        Mark {
            st: self.st,
            tag: self.tag.clone(),
            attr: self.attr.clone(),
            value: self.value.clone(),
            raw_end: self.raw_end.clone(),
            js: self.js,
            js_tpl: self.js_tpl.clone(),
            depth: self.open.len(),
        }
    }

    /// Where a block began: closing elements opened before it becomes a problem.
    pub fn enter_block(&mut self) -> usize {
        let old = self.floor;
        self.floor = self.open.len();
        old
    }

    /// Ends a block that began at `m`: the place must be the same, and elements opened inside it are
    /// closed (those whose end tag may be left out) or a problem.
    ///
    /// After it the tokenizer stands where the block began, as if the block had not run (an `if`
    /// that was false, a `for` over nothing): so a URL whose start was written inside an `if` is
    /// still checked as a URL after it, and an `else` starts where its `if` did.
    pub fn leave_block(&mut self, m: &Mark, old_floor: usize, at: Pos, what: (&str, &str)) {
        let class = self.st_class();
        let place_same = class == class_of(m.st)
            && (class == 0 || class == 4 || self.tag == m.tag)
            && (class != 2 || self.attr == m.attr)
            && (class != 3 || (self.raw_end == m.raw_end && self.js == m.js && self.js_tpl == m.js_tpl));
        if place_same {
            // something written in the block inside an attribute (text or a value) may stand
            // there or not: after the block the value is no longer "nothing before", so a value
            // after `<?phs if c { ?><?= a ?><?phs } ?>` is a part of the URL, never its start
            // again (`java` + `script:...`; Fable's review F-16)
            let wrote = class == 2 && self.value != m.value;
            self.st = m.st;
            self.attr = m.attr.clone();
            self.value = m.value.clone();
            if wrote {
                self.value.push('\u{1}');
            }
        } else {
            self.problems.push(Problem {
                pos: at,
                th: format!("{} จบคนละที่กับที่เริ่ม: แท็กหรือ attribute ของ HTML ถูกตัดครึ่งด้วย {{ }}", what.0),
                en: format!("{} ends in another place than it began: an HTML tag or attribute is cut in two by {{ }}", what.1),
            });
        }
        while self.open.len() > m.depth {
            let (name, opened) = self.open.pop().unwrap();
            if !OPTIONAL_END.contains(&name.as_str()) {
                self.problems.push(Problem {
                    pos: opened,
                    th: format!("<{name}> เปิดใน {} แต่ไม่ได้ปิดก่อน }} บรรทัด {}: เปิดและปิดในบล็อกเดียวกัน", what.0, at.line),
                    en: format!("<{name}> is opened in {} but not closed before }} on line {}: open and close it in the same block", what.1, at.line),
                });
            }
        }
        self.floor = old_floor;
        self.last_left = Some(m.clone());
    }

    /// An `else` begins: it starts where its `if` did, not after what the `if` wrote.
    pub fn start_else(&mut self) {
        if let Some(m) = self.last_left.take() {
            if class_of(self.st) == 2 && class_of(m.st) == 2 && self.attr == m.attr {
                self.value = m.value;
            }
        }
    }

    /// A coarse class of state: 0 text-like, 1 inside a tag, 2 inside an attribute value, 3 raw text.
    fn st_class(&self) -> u8 {
        class_of(self.st)
    }

    /// The problems left at the end of the page: elements never closed are fine (HTML allows it for
    /// `html`, `body`...), a tag or comment cut off is not.
    pub fn finish(&mut self) {
        match self.st {
            St::Data => {}
            St::Rcdata | St::Rawtext | St::Script => {
                if self.raw_end != "plaintext" {
                    self.problems.push(Problem {
                        pos: self.tag_pos,
                        th: format!("<{}> ไม่มี </{}> ปิด", self.raw_end, self.raw_end),
                        en: format!("<{}> has no </{}>", self.raw_end, self.raw_end),
                    })
                }
            }
            St::Comment => self.problems.push(Problem { pos: self.tag_pos, th: "<!-- ไม่มี --> ปิด".into(), en: "a <!-- comment has no -->".into() }),
            _ => self.problems.push(Problem { pos: self.tag_pos, th: "แท็ก HTML ไม่มี > ปิด".into(), en: "an HTML tag has no closing >".into() }),
        }
    }

    /// Where a value put here falls.
    /// Nothing written yet in the attribute value being read (a value would be all of it).
    pub fn value_empty(&self) -> bool {
        self.value.trim().is_empty()
    }

    pub fn place(&mut self) -> Place {
        if self.raw_foreign && self.raw_markup && matches!(self.st, St::Rcdata | St::Rawtext | St::Script) {
            // inside <svg> or <math> a browser may read this text as markup: where a `<` or `&`
            // came before, what it reads may not be what is seen here
            return Place::Refused(
                "ไม่รับค่าหลัง < หรือ & ใน <script>, <style>, <title>... ที่อยู่ใน <svg> หรือ <math>",
                "no values after a < or & inside <script>, <style>, <title>... within <svg> or <math>",
            );
        }
        match self.st {
            St::Data | St::Rcdata => Place::Text,
            St::Rawtext => {
                if self.raw_end == "style" {
                    Place::Refused("ไม่รับค่าใน <style>: เลือก class หรือใช้ตัวแปร CSS ที่ธีมให้", "no values inside <style>: choose a class, or the theme's CSS variables")
                } else {
                    Place::Refused("ไม่รับค่าในข้อความดิบของแท็กนี้ (xmp, iframe, noembed, noframes, plaintext)", "no values in this tag's raw text (xmp, iframe, noembed, noframes, plaintext)")
                }
            }
            St::Script if self.js_unsure => Place::Refused(
                "ไม่รับค่าใน <script> นี้หลัง / ที่ตามหลัง of, yield หรือ await (อ่านได้ทั้ง regex และการหาร): ส่งค่าผ่าน data-* แทน",
                "no values in this <script> after a / that follows of, yield or await (a regex or a division, not known): pass the value in data-*",
            ),
            St::Script => match self.js {
                Js::Code | Js::Slash(false) => Place::Script,
                Js::Str(_) => Place::Refused(
                    "ใน <script> ค่าเป็น JSON: วาง <?= ?> นอกเครื่องหมายคำพูด (const name = <?= name ?>;)",
                    "in <script> a value is JSON: put <?= ?> outside quotes (const name = <?= name ?>;)",
                ),
                Js::Regex(_) | Js::Slash(true) => Place::Refused("ไม่รับค่าใน regular expression ของ JavaScript", "no values inside a JavaScript regular expression"),
                _ => Place::Refused("ไม่รับค่าในหมายเหตุของ JavaScript", "no values inside a JavaScript comment"),
            },
            St::AttrValueDq | St::AttrValueSq => {
                let a = self.attr.as_str();
                self.valued.push(a.to_string());
                if a.starts_with("on") {
                    Place::Refused("ไม่รับค่าใน on...=\"...\": เขียน JavaScript ใน public/ แล้วอ่านค่าจาก data-*", "no values in on...=\"...\": write the JavaScript in public/ and read values from data-*")
                } else if a == "style" {
                    Place::Refused("ไม่รับค่าใน style=\"...\": เลือก class แทน", "no values in style=\"...\": choose a class instead")
                } else if a == "srcset" || a == "imagesrcset" {
                    // a list of URLs with sizes: one value cannot be checked as one URL
                    Place::Refused("ไม่รับค่าใน srcset: ใช้ src หนึ่งที่อยู่", "no values in srcset: use src, one address")
                } else if self.tag == "script" && matches!(a, "src" | "href" | "xlink:href") {
                    // every <script> gets the page's nonce: a src from a value could load code from anywhere
                    Place::Refused("ไม่รับค่าใน <script src>: เขียนที่อยู่ของไฟล์ตรงๆ", "no values in <script src>: write the file's address as it is")
                } else if self.tag == "base" && a == "href" {
                    // <base href> changes where every relative link of the page goes
                    Place::Refused("ไม่รับค่าใน <base href>", "no values in <base href>")
                } else if matches!(self.tag.as_str(), "animate" | "set" | "animatemotion" | "animatetransform") && matches!(a, "to" | "from" | "values" | "by" | "attributename" | "href") {
                    // SVG animation sets another attribute (href among them) to this, unchecked
                    Place::Refused("ไม่รับค่าในการเคลื่อนไหวของ SVG (to, from, values, by, attributeName)", "no values in an SVG animation (to, from, values, by, attributeName)")
                } else if a == "srcdoc" {
                    Place::Refused("ไม่รับค่าใน srcdoc (HTML ในHTML)", "no values in srcdoc (HTML inside HTML)")
                } else if URL_ATTRS.contains(&a) && self.value.trim().is_empty() {
                    match (self.tag.as_str(), a) {
                        ("form", "action") => Place::FormAction,
                        (_, "formaction") => Place::LocalUrl,
                        _ => Place::Url,
                    }
                } else if URL_ATTRS.contains(&a) {
                    Place::UrlPart
                } else {
                    Place::Attr
                }
            }
            St::AttrValueUnq | St::BeforeAttrValue => {
                Place::Refused("ค่าของ attribute ต้องอยู่ใน \"...\": attr=\"<?= x ?>\"", "an attribute value needs quotes: attr=\"<?= x ?>\"")
            }
            St::TagOpen | St::TagName | St::EndTagOpen => Place::Refused("ชื่อแท็กมาจากค่าไม่ได้", "a tag's name cannot come from a value"),
            St::BeforeAttrName | St::AttrName | St::AfterAttrName | St::AfterAttrValueQuoted | St::SelfClosing => {
                Place::Refused("ชื่อ attribute มาจากค่าไม่ได้: ใช้ <?phs if ... { ?>checked<?phs } ?>", "an attribute's name cannot come from a value: use <?phs if ... { ?>checked<?phs } ?>")
            }
            St::Comment | St::MarkupDecl | St::Bogus => Place::Refused("ไม่รับค่าในหมายเหตุของ HTML หรือ <!...>: ใช้ <?# ?>", "no values inside an HTML comment or <!...>: use <?# ?>"),
        }
    }

    /// In the text of an element, where tags may start (not `title` or `textarea`).
    pub fn in_data(&self) -> bool {
        self.st == St::Data
    }

    /// A value was placed: inside an attribute it counts as written (so text after it is not "before").
    /// Inside `<script>` it is a JSON value: a `/` after it divides.
    pub fn placed(&mut self) {
        if matches!(self.st, St::AttrValueDq | St::AttrValueSq) {
            self.value.push('\u{1}');
        } else if self.st == St::Script {
            if self.js == Js::Slash(false) {
                self.js = Js::Code;
            }
            self.js_code_char('0');
        }
    }

    fn step(&mut self, c: char) {
        match self.st {
            St::Data => {
                if c == '<' {
                    self.st = St::TagOpen;
                    self.tag_pos = self.pos;
                }
            }
            St::Rcdata | St::Rawtext | St::Script => self.raw(c),
            St::TagOpen => {
                if c.is_ascii_alphabetic() {
                    self.begin_tag(false);
                    self.tag.push(c.to_ascii_lowercase());
                    self.st = St::TagName;
                } else if c == '/' {
                    self.st = St::EndTagOpen;
                } else if c == '!' {
                    self.st = St::MarkupDecl;
                    self.markup.clear();
                } else if c == '<' {
                    self.tag_pos = self.pos;
                } else {
                    self.st = St::Data;
                }
            }
            St::EndTagOpen => {
                if c.is_ascii_alphabetic() {
                    self.begin_tag(true);
                    self.tag.push(c.to_ascii_lowercase());
                    self.st = St::TagName;
                } else if c == '>' {
                    self.st = St::Data;
                } else {
                    self.st = St::Bogus;
                }
            }
            St::TagName => match c {
                '\t' | '\n' | '\u{c}' | ' ' | '\r' => self.st = St::BeforeAttrName,
                '/' => self.st = St::SelfClosing,
                '>' => self.emit_tag(false),
                _ => self.tag.push(c.to_ascii_lowercase()),
            },
            St::BeforeAttrName => match c {
                '\t' | '\n' | '\u{c}' | ' ' | '\r' => {}
                '/' => self.st = St::SelfClosing,
                '>' => self.emit_tag(false),
                _ => {
                    self.attr.clear();
                    self.value.clear();
                    self.attr.push(c.to_ascii_lowercase());
                    self.st = St::AttrName;
                }
            },
            St::AttrName => match c {
                '\t' | '\n' | '\u{c}' | ' ' | '\r' => self.st = St::AfterAttrName,
                '/' => {
                    self.end_attr();
                    self.st = St::SelfClosing
                }
                '>' => {
                    self.end_attr();
                    self.emit_tag(false)
                }
                '=' => self.st = St::BeforeAttrValue,
                _ => self.attr.push(c.to_ascii_lowercase()),
            },
            St::AfterAttrName => match c {
                '\t' | '\n' | '\u{c}' | ' ' | '\r' => {}
                '/' => {
                    self.end_attr();
                    self.st = St::SelfClosing
                }
                '=' => self.st = St::BeforeAttrValue,
                '>' => {
                    self.end_attr();
                    self.emit_tag(false)
                }
                _ => {
                    self.end_attr();
                    self.attr.clear();
                    self.value.clear();
                    self.attr.push(c.to_ascii_lowercase());
                    self.st = St::AttrName;
                }
            },
            St::BeforeAttrValue => match c {
                '\t' | '\n' | '\u{c}' | ' ' | '\r' => {}
                '"' => self.st = St::AttrValueDq,
                '\'' => self.st = St::AttrValueSq,
                '>' => {
                    self.end_attr();
                    self.emit_tag(false)
                }
                _ => {
                    self.value.push(c);
                    self.st = St::AttrValueUnq;
                }
            },
            St::AttrValueDq => {
                if c == '"' {
                    self.end_attr();
                    self.st = St::AfterAttrValueQuoted;
                } else {
                    self.value.push(c);
                }
            }
            St::AttrValueSq => {
                if c == '\'' {
                    self.end_attr();
                    self.st = St::AfterAttrValueQuoted;
                } else {
                    self.value.push(c);
                }
            }
            St::AttrValueUnq => match c {
                '\t' | '\n' | '\u{c}' | ' ' | '\r' => {
                    self.end_attr();
                    self.st = St::BeforeAttrName
                }
                '>' => {
                    self.end_attr();
                    self.emit_tag(false)
                }
                _ => self.value.push(c),
            },
            St::AfterAttrValueQuoted => match c {
                '\t' | '\n' | '\u{c}' | ' ' | '\r' => self.st = St::BeforeAttrName,
                '/' => self.st = St::SelfClosing,
                '>' => self.emit_tag(false),
                _ => {
                    // a parse error; the tokenizer goes on as a new attribute
                    self.attr.clear();
                    self.value.clear();
                    self.attr.push(c.to_ascii_lowercase());
                    self.st = St::AttrName;
                }
            },
            St::SelfClosing => match c {
                '>' => self.emit_tag(true),
                _ => {
                    self.st = St::BeforeAttrName;
                    self.step(c);
                }
            },
            St::MarkupDecl => {
                self.markup.push(c);
                if self.markup == "--" {
                    self.st = St::Comment;
                    self.comment_n = 0;
                    self.markup.clear();
                } else if !"--".starts_with(self.markup.as_str()) {
                    self.st = if c == '>' { St::Data } else { St::Bogus };
                }
            }
            St::Comment => {
                self.markup.push(c);
                self.comment_n += 1;
                // the last four characters (not bytes: a Thai letter is three, and `ก->` once
                // looked like `->` at the comment's start; Fable's review F-16)
                while self.markup.chars().count() > 4 {
                    self.markup.remove(0);
                }
                // `<!-->` and `<!--->` end at once (13.2.5.43-44), only at the very start; else `-->` or `--!>`
                if (self.comment_n == 1 && c == '>') || (self.comment_n == 2 && self.markup == "->") || self.markup.ends_with("-->") || self.markup.ends_with("--!>") {
                    self.st = St::Data;
                    self.markup.clear();
                }
            }
            St::Bogus => {
                if c == '>' {
                    self.st = St::Data;
                }
            }
        }
    }

    fn begin_tag(&mut self, end: bool) {
        self.tag.clear();
        self.end_tag = end;
        self.attr.clear();
        self.value.clear();
        self.attrs.clear();
        self.valued.clear();
    }

    fn end_attr(&mut self) {
        // a value inside a URL's scheme (`<?= a ?>:x`, `java<?= a ?>script:`), or any value in a
        // javascript: or vbscript: URL: percent-encoding does not keep it from running there
        if URL_ATTRS.contains(&self.attr.as_str()) && self.value.contains('\u{1}') {
            if let Some(scheme) = url_scheme(&self.value) {
                // data: is a picture's own bytes in <img src>, but a whole document (its own
                // scripts) where a page is opened: a link, a frame, an object (Fable's review F-16)
                let picture = matches!(self.tag.as_str(), "img" | "source" | "video" | "audio" | "track" | "input" | "image") && matches!(self.attr.as_str(), "src" | "poster" | "href" | "xlink:href");
                if scheme.contains('\u{1}') || scheme == "javascript" || scheme == "vbscript" || (scheme == "data" && !picture) {
                    self.problems.push(Problem {
                        pos: self.tag_pos,
                        th: format!("ไม่รับค่าใน {} ที่เป็น javascript: หรือในชื่อ scheme: ใช้ data-* แล้วอ่านจาก JavaScript ใน public/", self.attr),
                        en: format!("no values in a javascript: URL or a URL's scheme ({}): use data-* and read it from JavaScript in public/", self.attr),
                    });
                }
            }
        }
        if !self.attr.is_empty() {
            // a browser keeps an attribute's first value and drops the rest; read as the last,
            // <form method=get method=post> was a post form to this page and got the token, which
            // the browser then sent in the URL (Fable's review F-16)
            if self.attrs.iter().any(|(n, _)| *n == self.attr) {
                self.problems.push(Problem {
                    pos: self.tag_pos,
                    th: format!("attribute {} ซ้ำในแท็กเดียวกัน: เบราว์เซอร์ใช้ตัวแรกเท่านั้น", self.attr),
                    en: format!("the attribute {} is given twice in one tag: a browser keeps only the first", self.attr),
                });
            }
            self.attrs.push((self.attr.clone(), self.value.clone()));
        }
        self.attr.clear();
    }

    fn emit_tag(&mut self, self_closing: bool) {
        self.st = St::Data;
        let name = self.tag.clone();
        if matches!(name.as_str(), "html" | "head" | "body") {
            self.document = true;
        }
        if self.end_tag {
            if name == "body" {
                self.body_ends.push(self.fed);
            }
            self.close(&name);
            return;
        }
        // <meta http-equiv="refresh" content="0;url=..."> sends the browser to a URL with no
        // check of its scheme: no value goes in its content.
        if name == "meta"
            && self.attrs.iter().any(|(n, v)| n == "http-equiv" && decode_entities(v).trim().eq_ignore_ascii_case("refresh"))
            && self.valued.iter().any(|a| a == "content")
        {
            self.problems.push(Problem {
                pos: self.tag_pos,
                th: "ไม่รับค่าใน content ของ <meta http-equiv=\"refresh\">: ใช้ Reply::redirect ใน .rs".into(),
                en: "no values in the content of <meta http-equiv=\"refresh\">: use Reply::redirect in the .rs".into(),
            });
        }
        // a form that posts: method="post" in any case, or a method given by a value (it may be)
        if name == "form"
            && (self.valued.iter().any(|a| a == "method") || self.attrs.iter().any(|(n, v)| n == "method" && decode_entities(v).trim().eq_ignore_ascii_case("post")))
            && !self.attrs.iter().any(|(n, v)| n == "action" && goes_elsewhere(v))
        {
            let from_value = self.attrs.iter().any(|(n, v)| n == "action" && v.trim_start().starts_with('\u{1}'));
            self.post_forms.push((self.fed, from_value));
            self.post_form_at = Some(self.open.len());
            self.forms_ended.push(true);
        } else if name == "form" {
            self.forms_ended.push(false);
        }
        // a button of a post form that sends it, token and all, to another site (v3 HIGH-02)
        if self.post_form_at.is_some_and(|i| i < self.open.len() && self.open[i].0 == "form")
            && self.attrs.iter().any(|(n, v)| n == "formaction" && !v.contains('\u{1}') && goes_elsewhere(v))
        {
            self.problems.push(Problem {
                pos: self.tag_pos,
                th: "formaction ในฟอร์ม post ส่งไปเว็บอื่นไม่ได้: CSRF ของผู้ใช้จะติดไปด้วย ใช้ฟอร์มแยกที่ action ชี้ไปที่นั่น".into(),
                en: "a formaction in a post form cannot lead to another site: the visitor's CSRF token would go too; use a form of its own whose action leads there".into(),
            });
        }
        if name == "script" && !self.attrs.iter().any(|(n, _)| n == "nonce") {
            self.scripts.push(self.fed.saturating_sub(if self_closing { 2 } else { 1 }));
        }
        // `/>` closes only void elements and those of SVG and MathML: a browser leaves <div/> open
        // (looked for only where it matters: a page may hold many open elements and many tags)
        let raw = matches!(name.as_str(), "script" | "style" | "xmp" | "iframe" | "noembed" | "noframes" | "plaintext" | "title" | "textarea");
        let foreign = (raw || (self_closing && !VOID.contains(&name.as_str()))) && self.open.iter().any(|(n, _)| n == "svg" || n == "math");
        let closes = VOID.contains(&name.as_str()) || foreign || name == "svg" || name == "math";
        if self_closing && !closes {
            self.problems.push(Problem {
                pos: self.tag_pos,
                th: format!("<{name}/> ไม่ปิดตัวเองใน HTML: เขียน <{name}></{name}>"),
                en: format!("<{name}/> does not close itself in HTML: write <{name}></{name}>"),
            });
        }
        match name.as_str() {
            "script" => self.enter_raw(St::Script, &name, foreign),
            "style" | "xmp" | "iframe" | "noembed" | "noframes" | "plaintext" => self.enter_raw(St::Rawtext, &name, foreign),
            "title" | "textarea" => self.enter_raw(St::Rcdata, &name, foreign),
            _ => {}
        }
        if !(self_closing && closes) && !VOID.contains(&name.as_str()) {
            self.open.push((name, self.tag_pos));
        }
    }

    fn enter_raw(&mut self, st: St, name: &str, foreign: bool) {
        self.st = st;
        self.raw_end = name.to_string();
        self.raw_seen.clear();
        self.raw_foreign = foreign;
        self.raw_markup = false;
        self.js_unsure = false;
        self.js = Js::Code;
        self.js_sig = '\0';
        self.js_word.clear();
        self.js_prop = false;
        self.js_space = false;
        self.js_after_for = false;
        self.js_parens.clear();
        self.js_cond = false;
        self.js_incdec = false;
        self.js_line_start = true;
        self.js_dash_at_start = false;
        self.js_tpl.clear();
        self.js_tail = [' '; 4];
    }

    /// An end tag: closes the nearest open element of that name, and those inside it.
    fn close(&mut self, name: &str) {
        let Some(at) = self.open.iter().rposition(|(n, _)| n == name) else { return };
        if at < self.floor {
            self.problems.push(Problem {
                pos: self.tag_pos,
                th: format!("</{name}> ปิด <{name}> ที่เปิดนอกบล็อกนี้ (บรรทัด {}): เปิดและปิดในบล็อกเดียวกัน", self.open[at].1.line),
                en: format!("</{name}> closes a <{name}> opened outside this block (line {}): open and close it in the same block", self.open[at].1.line),
            });
            return;
        }
        self.open.truncate(at);
    }

    /// Raw text, until `</name` followed by a space, `/` or `>`.
    fn raw(&mut self, c: char) {
        if c == '<' || c == '&' {
            self.raw_markup = true;
        }
        if self.raw_end == "plaintext" {
            return;
        }
        if !self.raw_seen.is_empty() || c == '<' {
            self.raw_seen.push(c.to_ascii_lowercase());
            let want = format!("</{}", self.raw_end);
            if self.raw_seen.len() <= want.len() {
                if want.starts_with(self.raw_seen.as_str()) {
                    return;
                }
            } else if self.raw_seen.starts_with(&want) && matches!(c, '\t' | '\n' | '\u{c}' | ' ' | '\r' | '/' | '>') {
                // the end tag: read it as one
                self.raw_seen.clear();
                self.begin_tag(true);
                self.tag = self.raw_end.clone();
                self.tag_pos = self.pos;
                self.st = St::TagName;
                self.step(c);
                return;
            }
            let seen = std::mem::take(&mut self.raw_seen);
            if self.st == St::Script {
                for d in seen.chars() {
                    self.js(d);
                }
            }
            return;
        }
        if self.st == St::Script {
            self.js(c);
        }
    }

    /// Enough of JavaScript's lexical grammar (ECMA-262 12) to know strings, template literals
    /// (and the code in their `${ }`), regular expressions and comments. A `/` begins a regular
    /// expression after an operator, a keyword such as `return`, or the `)` of an `if`, `while`,
    /// `for` or `with`; it divides after a name, a number, `)`, `]`, `++` or a value. Being wrong
    /// here is not harmless: a quote taken for the end of a string puts a value's JSON inside one
    /// in the browser, where its quotes end it (the audits of 2026-12-12), so what cannot be read
    /// for sure (a line break in a string, `-->` at a line's start) is a problem.
    fn js(&mut self, c: char) {
        self.js_tail = [self.js_tail[1], self.js_tail[2], self.js_tail[3], c];
        if self.js_tail == ['<', '!', '-', '-'] {
            // `<!--` sends a browser into "script data escaped", where a later `<script>` makes
            // the next `</script>` not end this one: what follows would be read as one thing here
            // and run as another there
            self.problems.push(Problem {
                pos: self.pos,
                th: "ไม่รับ <!-- ใน <script>: เบราว์เซอร์อ่าน </script> หลังจากนั้นต่างไปจากที่ตาเห็น".into(),
                en: "no <!-- inside <script>: a browser reads the </script> after it differently from how it looks".into(),
            });
        }
        let prev = self.js_prev;
        self.js_prev = c;
        let line_end = matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}');
        match self.js {
            Js::Slash(regex) => match c {
                '/' => self.js = Js::LineComment,
                '*' => {
                    self.js = Js::BlockComment;
                    self.js_prev = ' ';
                }
                _ if regex => {
                    self.js = Js::Regex(false);
                    self.js_prev = '/';
                    self.js_tail[3] = '/';
                    self.js(c);
                }
                _ => {
                    self.js = Js::Code;
                    self.js_code_char('/');
                    self.js_prev = '/';
                    self.js_tail[3] = '/';
                    self.js(c);
                }
            },
            Js::Code => match c {
                '"' | '\'' | '`' => {
                    self.js_code_char(c);
                    self.js = Js::Str(c);
                    self.js_prev = ' ';
                }
                '/' => {
                    let word = !self.js_prop && JS_REGEX_WORDS.contains(&self.js_word.as_str());
                    if word && matches!(self.js_word.as_str(), "of" | "yield" | "await") {
                        self.js_unsure = true;
                    }
                    let op = match self.js_sig {
                        '\0' => true,
                        ')' => self.js_cond,
                        '+' | '-' => !self.js_incdec,
                        s => "(,=:[!&|?{};*%<>~^".contains(s),
                    };
                    // the words and signs stay as they are until the next character says whether
                    // this `/` begins a comment
                    self.js = Js::Slash(word || op);
                }
                '{' => {
                    if let Some(d) = self.js_tpl.last_mut() {
                        *d += 1;
                    }
                    self.js_code_char(c);
                }
                '}' => {
                    if self.js_tpl.last() == Some(&0) {
                        // the end of a template literal's `${ }`: back in its text
                        self.js_tpl.pop();
                        self.js_code_char(c);
                        self.js = Js::Str('`');
                        self.js_prev = ' ';
                        return;
                    }
                    if let Some(d) = self.js_tpl.last_mut() {
                        *d -= 1;
                    }
                    self.js_code_char(c);
                }
                '(' => {
                    let cond = !self.js_prop && (matches!(self.js_word.as_str(), "if" | "while" | "for" | "with") || (self.js_word == "await" && self.js_after_for));
                    self.js_parens.push(cond);
                    self.js_code_char(c);
                }
                ')' => {
                    let cond = self.js_parens.pop().unwrap_or(false);
                    self.js_code_char(c);
                    self.js_cond = cond;
                }
                '+' | '-' => {
                    let incdec = self.js_sig == c && !self.js_space && !self.js_incdec;
                    let at_start = c == '-' && (self.js_line_start || (self.js_dash_at_start && incdec));
                    self.js_code_char(c);
                    self.js_incdec = incdec;
                    self.js_dash_at_start = at_start;
                }
                '>' if self.js_dash_at_start && self.js_incdec && !self.js_space => {
                    // `-->` with nothing before it on its line is a comment to a browser (B.1.1)
                    self.problems.push(Problem {
                        pos: self.pos,
                        th: "ไม่รับ --> ต้นบรรทัดใน <script>: เบราว์เซอร์อ่านเป็นหมายเหตุ".into(),
                        en: "no --> at the start of a line inside <script>: a browser reads it as a comment".into(),
                    });
                    self.js_code_char(c);
                }
                c if c.is_whitespace() => {
                    self.js_space = true;
                    if line_end {
                        self.js_line_start = true;
                    }
                }
                c if c.is_alphanumeric() || c == '_' || c == '$' => {
                    if self.js_space || self.js_word.is_empty() {
                        // a new word: `for await (`, and `a.b` or `this.#b` is a property, never a keyword
                        let after_for = self.js_space && !self.js_prop && self.js_word == "for";
                        let prop = matches!(self.js_sig, '.' | '#');
                        self.js_code_char(c);
                        self.js_after_for = after_for;
                        self.js_prop = prop;
                    } else {
                        self.js_sig = c;
                    }
                    if self.js_word.chars().count() < 11 {
                        self.js_word.push(c);
                    }
                }
                c => self.js_code_char(c),
            },
            Js::Str(q) => {
                if c == '\\' && prev == '\\' {
                    self.js_prev = ' ';
                } else if q == '`' && c == '$' && prev == '\\' {
                    self.js_prev = ' ';
                } else if q == '`' && c == '{' && prev == '$' {
                    self.js_tpl.push(0);
                    self.js = Js::Code;
                    self.js_code_char('{');
                } else if q != '`' && matches!(c, '\n' | '\r') {
                    if c == '\r' && prev == '\\' {
                        // a line continuation, which may go on with \n
                        self.js_prev = '\u{2}';
                    } else if prev != '\\' && !(c == '\n' && prev == '\u{2}') {
                        // a string cannot hold a line break: a browser refuses the whole script,
                        // and where the string ends is no longer sure
                        self.problems.push(Problem {
                            pos: self.pos,
                            th: "ข้อความใน JavaScript ขึ้นบรรทัดใหม่โดยไม่ปิดเครื่องหมายคำพูด".into(),
                            en: "a JavaScript string runs past the end of its line without its closing quote".into(),
                        });
                        self.js = Js::Code;
                        self.js_code_char(q);
                    }
                } else if c == q && prev != '\\' {
                    self.js = Js::Code;
                    self.js_code_char(q);
                }
            }
            Js::Regex(class) => {
                if c == '\\' && prev == '\\' {
                    self.js_prev = ' ';
                } else if prev == '\\' {
                    // an escaped character: nothing ends here
                } else if c == '[' {
                    self.js = Js::Regex(true);
                } else if c == ']' && class {
                    self.js = Js::Regex(false);
                } else if c == '/' && !class {
                    self.js = Js::Code;
                    self.js_code_char('r');
                } else if line_end {
                    self.js = Js::Code;
                    self.js_code_char('r');
                    self.js_line_start = true;
                }
            }
            Js::LineComment => {
                if line_end {
                    self.js = Js::Code;
                    self.js_space = true;
                    self.js_line_start = true;
                }
            }
            Js::BlockComment => {
                if line_end {
                    self.js_line_start = true;
                }
                if c == '/' && prev == '*' {
                    self.js = Js::Code;
                    self.js_space = true;
                    self.js_prev = ' ';
                }
            }
        }
    }

    /// A character of code that is not a space: what came before it is forgotten.
    fn js_code_char(&mut self, c: char) {
        self.js_sig = c;
        self.js_word.clear();
        self.js_prop = false;
        self.js_space = false;
        self.js_after_for = false;
        self.js_cond = false;
        self.js_incdec = false;
        self.js_line_start = false;
        self.js_dash_at_start = false;
    }
}

fn class_of(st: St) -> u8 {
    match st {
        St::Data | St::Rcdata => 0,
        St::AttrValueDq | St::AttrValueSq | St::AttrValueUnq => 2,
        St::Rawtext | St::Script => 3,
        St::Comment | St::MarkupDecl | St::Bogus => 4,
        _ => 1,
    }
}

impl PartialEq<Mark> for Tokenizer {
    fn eq(&self, m: &Mark) -> bool {
        &self.mark() == m
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place_after(html: &str) -> Place {
        let mut t = Tokenizer::new();
        t.feed(html, Pos::new(1, 1));
        t.place()
    }

    #[test]
    fn places() {
        assert_eq!(place_after("<p>"), Place::Text);
        assert_eq!(place_after("<title>"), Place::Text);
        assert_eq!(place_after("<textarea>a <b>"), Place::Text);
        assert_eq!(place_after("<a class=\"x "), Place::Attr);
        assert_eq!(place_after("<a title='"), Place::Attr);
        assert_eq!(place_after("<a href=\""), Place::Url);
        assert_eq!(place_after("<a href=\"  "), Place::Url);
        assert_eq!(place_after("<a href=\"/p/"), Place::UrlPart);
        assert_eq!(place_after("<a href=\"/search?q="), Place::UrlPart);
        assert_eq!(place_after("<form action=\"/x?a=1&amp;b="), Place::UrlPart);
        assert_eq!(place_after("<form action=\""), Place::FormAction);
        assert_eq!(place_after("<button formaction=\""), Place::LocalUrl);
        assert_eq!(place_after("<input formaction=\" "), Place::LocalUrl);
        assert_eq!(place_after("<a action=\""), Place::Url);
        assert_eq!(place_after("<img SRC=\""), Place::Url);
        assert_eq!(place_after("<svg><a xlink:href=\""), Place::Url);
        assert_eq!(place_after("<script>var a = "), Place::Script);
        assert_eq!(place_after("<script>var a = 1; </scr"), Place::Script);
        assert_eq!(place_after("<script>a</script><p>"), Place::Text);
        assert_eq!(place_after("<script>a</SCRIPT ><p>"), Place::Text);
        assert_eq!(place_after("<!-- -- > --><p>"), Place::Text);
        assert_eq!(place_after("<!DOCTYPE html><html lang=\"th\">"), Place::Text);
        assert_eq!(place_after("a < b "), Place::Text);
    }

    #[test]
    fn refused_places() {
        for html in [
            "<a onclick=\"",
            "<a ONMOUSEOVER='",
            "<p style=\"color:",
            "<style>",
            "<style>p{}</styl",
            "<a href=",
            "<a href=x",
            "<",
            "<a ",
            "<a b",
            "<a b=\"1\" ",
            "<!-- ",
            "<!DOCTYPE ",
            "<script>var a = \"",
            "<script>var a = 'x",
            "<script>var a = `",
            "<script>// ",
            "<script>/* ",
            "<iframe srcdoc=\"",
            "<xmp>",
        ] {
            assert!(matches!(place_after(html), Place::Refused(..)), "{html} should be refused");
        }
        // an escaped quote stays inside the string; a string that closed lets values back in
        assert!(matches!(place_after("<script>var a = \"\\\""), Place::Refused(..)));
        assert_eq!(place_after("<script>var a = \"\\\\\"; var b = "), Place::Script);
        assert_eq!(place_after("<script>/* x */ var b = "), Place::Script);
        // the audit of 2026-12-12: a backtick inside a regular expression is not a template literal
        assert_eq!(place_after("<script>const re = /`/; const a = "), Place::Script);
        assert!(matches!(place_after("<script>const re = /`/; const msg = `hi "), Place::Refused(..)), "inside the template literal that follows");
        assert!(matches!(place_after("<script>const re = /[/`]/; const msg = `hi "), Place::Refused(..)), "a / inside [...] does not end it");
        assert_eq!(place_after("<script>const half = a / 2; const b = "), Place::Script, "a division is not a regular expression");
        // a line comment ends at \r and at U+2028 and U+2029 too (ECMA-262 12.3)
        assert_eq!(place_after("<script>// note\rconst a = "), Place::Script);
        assert_eq!(place_after("<script>// note\u{2028}const a = "), Place::Script);
        assert!(matches!(place_after("<img srcset=\""), Place::Refused(..)));
        assert!(matches!(place_after("<base href=\""), Place::Refused(..)));
        assert_eq!(place_after("<a href=\""), Place::Url);
    }

    #[test]
    fn a_value_written_makes_later_text_not_the_start() {
        let mut t = Tokenizer::new();
        t.feed("<a href=\"", Pos::new(1, 1));
        assert_eq!(t.place(), Place::Url);
        t.placed();
        t.feed("", Pos::new(1, 1));
        assert_eq!(t.place(), Place::UrlPart, "a second value in the same address is a part of it");
    }

    #[test]
    fn no_html_comment_opener_in_a_script() {
        // WHATWG "script data double escaped": after <!--<script> the first </script> does not end it
        let mut t = Tokenizer::new();
        t.feed("<script><!--<script></script>", Pos::new(1, 1));
        assert_eq!(t.problems.len(), 1, "{:?}", t.problems);
        let mut t = Tokenizer::new();
        t.feed("<script>if (a<!b-1) {}</script><!-- a comment outside -->", Pos::new(1, 1));
        assert!(t.problems.is_empty(), "{:?}", t.problems);
    }

    #[test]
    fn meta_refresh() {
        let mut t = Tokenizer::new();
        t.feed("<meta http-equiv=\"refresh\" content=\"0;url=", Pos::new(1, 1));
        assert_eq!(t.place(), Place::Attr);
        t.feed("\">", Pos::new(1, 1));
        assert_eq!(t.problems.len(), 1);
    }

    #[test]
    fn blocks_open_and_close_inside() {
        let mut t = Tokenizer::new();
        t.feed("<div>", Pos::new(1, 1));
        let m = t.mark();
        let f = t.enter_block();
        t.feed("<ul><li>a<li>b</ul>", Pos::new(2, 1));
        t.leave_block(&m, f, Pos::new(3, 1), ("if", "if"));
        assert!(t.problems.is_empty(), "{:?}", t.problems);
        // opened inside, closed outside
        let m = t.mark();
        let f = t.enter_block();
        t.feed("<section>", Pos::new(4, 1));
        t.leave_block(&m, f, Pos::new(5, 1), ("if", "if"));
        assert_eq!(t.problems.len(), 1);
        assert_eq!(t.problems[0].pos, Pos::new(4, 1));
        // opened outside, closed inside
        let mut t = Tokenizer::new();
        t.feed("<div>", Pos::new(1, 1));
        let m = t.mark();
        let f = t.enter_block();
        t.feed("</div>", Pos::new(2, 1));
        t.leave_block(&m, f, Pos::new(3, 1), ("if", "if"));
        assert_eq!(t.problems.len(), 1);
        // a tag cut in two
        let mut t = Tokenizer::new();
        let m = t.mark();
        let f = t.enter_block();
        t.feed("<a href=\"x", Pos::new(1, 1));
        t.leave_block(&m, f, Pos::new(1, 9), ("if", "if"));
        assert_eq!(t.problems.len(), 1);
        // a value inside one attribute, both sides
        let mut t = Tokenizer::new();
        t.feed("<a class=\"a ", Pos::new(1, 1));
        let m = t.mark();
        let f = t.enter_block();
        t.feed("b c", Pos::new(1, 1));
        t.leave_block(&m, f, Pos::new(1, 9), ("if", "if"));
        assert!(t.problems.is_empty());
        // an attribute named in a block, between attributes
        let mut t = Tokenizer::new();
        t.feed("<input type=\"checkbox\" ", Pos::new(1, 1));
        let m = t.mark();
        let f = t.enter_block();
        t.feed("checked ", Pos::new(1, 1));
        t.leave_block(&m, f, Pos::new(1, 9), ("if", "if"));
        assert!(t.problems.is_empty(), "{:?}", t.problems);
    }

    #[test]
    fn unfinished_pages() {
        for (html, n) in [("<p>ok", 0), ("<a href=\"x", 1), ("<script>x", 1), ("<!-- x", 1), ("<plaintext>x", 0)] {
            let mut t = Tokenizer::new();
            t.feed(html, Pos::new(1, 1));
            t.finish();
            assert_eq!(t.problems.len(), n, "{html}");
        }
    }

    fn problems(html: &str) -> usize {
        let mut t = Tokenizer::new();
        t.feed(html, Pos::new(1, 1));
        t.problems.len()
    }

    #[test]
    fn a_quote_in_a_regular_expression_or_template_never_turns_strings_inside_out() {
        // the audits of 2026-12-12 (v2 CRITICAL-01, v3 PHS-CRIT-01): each of these left the value
        // inside a string in the browser while it was read here as code, so its JSON's quotes ran it
        for inside in [
            "<script>function f(s) { return /\"/.test(s); } const label = \"",
            "<script>function f(s) { throw /'/.test(s); } const label = '",
            "<script>const t = typeof /\"/; const label = \"",
            "<script>function f(s) { return /* why */ /\"/.test(s); } const label = \"",
            "<script>const x = `${fmt(\"`\")}`; const label = \"",
            "<script>const x = `${a ? { k: \"`\" } : `ok`}`; const label = \"",
            "<script>let avg = count++ / total;\nconst unit = \"km/h\";\nconst msg = \"สวัสดี ",
            "<script>let avg = count-- / total; const unit = \"km/h\"; const msg = \"",
            "<script>if (ok) /\"/.test(s);\nconst msg = \"",
            "<script>while (f(a, (b))) /\"/.exec(s); const msg = \"",
            "<script>async function g() { for await (const x of y) /\"/.test(x); } const msg = \"",
            "<script>const n = a + +/\"/.lastIndex; const msg = \"",
            "<script>const n = obj.return / 2; const s = \"a/b\"; const bad = \"",
            "<script>class A { #return = 1; f() { return this.#return / 2 + \"/\"; } } const bad = \"",
        ] {
            assert!(matches!(place_after(inside), Place::Refused(..)), "{inside} must refuse a value inside quotes");
        }
        for code in [
            "<script>const h = (a + b) / 2; const s = \"a/b\"; const ok = ",
            "<script>const h = a[1] / 2; const s = \"a/b\"; const ok = ",
            "<script>const n = obj.return / 2; const ok = ",
            "<script>const s = `\\${\"unclosed`; const ok = ",
            "<script>const s = `a ${ {b: 1}.b } c`; const ok = ",
            "<script>const s = `${`${x}`}`; const ok = ",
        ] {
            assert_eq!(place_after(code), Place::Script, "{code}");
        }
        // after a value, a `/` divides
        let mut t = Tokenizer::new();
        t.feed("<script>const a = ", Pos::new(1, 1));
        assert_eq!(t.place(), Place::Script);
        t.placed();
        t.feed(" / 2; const s = \"a/b\"; const bad = \"", Pos::new(1, 1));
        assert!(matches!(t.place(), Place::Refused(..)), "a division after a value is no regular expression");
        // inside ${ } of a template a value is code; in its text it is not
        assert_eq!(place_after("<script>const s = `a ${ "), Place::Script);
        assert!(matches!(place_after("<script>const s = `a ${ b } "), Place::Refused(..)));
    }

    #[test]
    fn what_a_script_cannot_be_read_for_sure_is_a_problem() {
        // a line break in a string (v3 PHS-CRIT-01 3), and `-->` that begins a line (ECMA-262 B.1.1)
        assert_eq!(problems("<script>var a = \"x\nvar b = \"</script>"), 1);
        assert_eq!(problems("<script>var a = 'x\rvar b = 1;</script>"), 1);
        assert_eq!(problems("<script>var a = \"x\\\ny\"; var b = 'x\\\r\ny';</script>"), 0, "a line continuation");
        assert_eq!(problems("<script>var a = `x\ny`;</script>"), 0, "a template may hold lines");
        assert_eq!(problems("<script>x = 1;\n  --> note\n</script>"), 1);
        assert_eq!(problems("<script>--> note\n</script>"), 1);
        assert_eq!(problems("<script>x = 1;\n/*\n*/ --> note\n</script>"), 1);
        assert_eq!(problems("<script>while (n-->0) {}\nx = n - -> 0;</script>"), 0);
        // what is fine stays fine
        assert_eq!(problems("<script>const re = /a\\/b/g; if (a) { b(); } /x/.test(s); x = a++ + b--;</script>"), 0);
    }

    #[test]
    fn script_addresses_take_no_values() {
        // every <script> gets the nonce (v2 CRITICAL-01 2): its address cannot come from a value
        for html in ["<script src=\"", "<script SRC=\"/js/", "<script type=\"module\" src='", "<svg><script href=\"", "<svg><script xlink:href=\""] {
            assert!(matches!(place_after(html), Place::Refused(..)), "{html}");
        }
        assert_eq!(place_after("<script data-x=\""), Place::Attr);
        assert_eq!(place_after("<img src=\""), Place::Url);
    }

    #[test]
    fn raw_text_inside_svg_with_markup_takes_no_values() {
        // in <svg> and <math> a browser reads <script> and <title> as markup: `&quot;` is a quote there
        assert!(matches!(place_after("<svg><script>var a = &quot;"), Place::Refused(..)));
        assert!(matches!(place_after("<svg><title><b>"), Place::Refused(..)));
        assert!(matches!(place_after("<math><style>"), Place::Refused(..)));
        assert_eq!(place_after("<svg><title>"), Place::Text);
        assert_eq!(place_after("<svg><script>var a = "), Place::Script);
        assert_eq!(place_after("<svg></svg><script>var a = &quot;"), Place::Script, "out of the svg, as before");
    }

    #[test]
    fn values_in_a_scheme_or_a_javascript_url_are_a_problem() {
        let value_in = |before: &str, after: &str| {
            let mut t = Tokenizer::new();
            t.feed(before, Pos::new(1, 1));
            assert!(!matches!(t.place(), Place::Refused(..)), "{before}");
            t.placed();
            t.feed(after, Pos::new(1, 1));
            t.problems.len()
        };
        // percent-encoding keeps a value from adding parameters, but a javascript: URL decodes it and runs it
        assert_eq!(value_in("<a href=\"javascript:show(", ")\">"), 1);
        assert_eq!(value_in("<a href=\" JavaScript:show(", ")\">"), 1);
        assert_eq!(value_in("<a href=\"java&#115;cript&colon;show(", ")\">"), 1);
        assert_eq!(value_in("<a href=\"vbscript:", "\">"), 1);
        assert_eq!(value_in("<a href=\"", ":alert(1)\">"), 1, "a value as the scheme");
        assert_eq!(value_in("<a href=\"java", "script:x\">"), 1, "a value inside the scheme");
        for (before, after) in [("<a href=\"/p/", "\">"), ("<a href=\"https://x.example/?q=", "\">"), ("<img src=\"data:image/png;base64,", "\">"), ("<a href=\"", "\">"), ("<a title=\"javascript:", "\">")] {
            assert_eq!(value_in(before, after), 0, "{before}");
        }
    }

    #[test]
    fn entities_are_read_as_a_browser_reads_them() {
        assert_eq!(decode_entities("&#9;&#x3A;&#X3a;&colon;&amp;x&sol;&#99999999999;&#0;&unknown;&#;&"), "\t:::&x/\u{fffd}\u{fffd}&unknown;&#;&");
        assert_eq!(decode_entities("ไผ่&amp;ไผ่"), "ไผ่&ไผ่");
        // v2 HIGH-03: an action elsewhere written with entities takes no token there
        for action in ["https&#58;//pay.example/", "&#x2F;&#x2F;evil.example", "https&colon;//x", "ht&#x09;tps://x", " //x", "/\\x", "\\/x", "&unknown;//x"] {
            let mut t = Tokenizer::new();
            t.feed(&format!("<form method=\"post\" action=\"{action}\">"), Pos::new(1, 1));
            assert!(t.post_forms.is_empty(), "{action}");
        }
        for action in ["/x?a=1&amp;b=2", "?buy", "cart/add", ""] {
            let mut t = Tokenizer::new();
            t.feed(&format!("<form method=\"post\" action=\"{action}\">"), Pos::new(1, 1));
            assert_eq!(t.post_forms.len(), 1, "{action}");
        }
        let mut t = Tokenizer::new();
        t.feed("<form method=\"&#x70;ost\">", Pos::new(1, 1));
        assert_eq!(t.post_forms.len(), 1);
        let mut t = Tokenizer::new();
        t.feed("<meta http-equiv=\"&#x72;efresh\" content=\"0;url=", Pos::new(1, 1));
        let _ = t.place();
        t.placed();
        t.feed("\">", Pos::new(1, 1));
        assert_eq!(t.problems.len(), 1);
    }

    #[test]
    fn comments_end_where_a_browser_ends_them() {
        // `<!-->` and `<!--->` end at once; `--!>` ends one too
        assert_eq!(place_after("<!--><p>"), Place::Text);
        assert_eq!(place_after("<!---><p>"), Place::Text);
        assert!(matches!(place_after("<!-- x --!><a onclick=\""), Place::Refused(..)));
        assert_eq!(place_after("<!-- x --!><a title=\""), Place::Attr);
        assert!(matches!(place_after("<!-- -> --"), Place::Refused(..)), "still a comment");
    }

    #[test]
    fn a_post_form_sends_its_token_only_here() {
        // v3 HIGH-02: a static formaction elsewhere inside a post form is a problem
        assert_eq!(problems("<form method=\"post\"><button formaction=\"https://pay.example/\">x</button></form>"), 1);
        assert_eq!(problems("<form method=post><p><input type=submit formaction=\"&#x2F;/evil\"></p></form>"), 1);
        assert_eq!(problems("<form method=post><button formaction=\"/other\">x</button></form>"), 0);
        assert_eq!(problems("<form method=get><button formaction=\"https://x.example/\">x</button></form>"), 0);
        assert_eq!(problems("<form method=post></form><button formaction=\"https://x.example/\">x</button>"), 0);
    }

    #[test]
    fn only_void_and_foreign_elements_close_themselves() {
        assert_eq!(problems("<div class=\"x\"/>"), 1);
        assert_eq!(problems("<span />"), 1);
        assert_eq!(problems("<br/><img src=\"a\" /><input/>"), 0);
        assert_eq!(problems("<svg><path d=\"M0 0\"/><g/></svg><math><mi/></math><svg/>"), 0);
        let mut t = Tokenizer::new();
        t.feed("<svg><path/></svg>", Pos::new(1, 1));
        assert!(t.open.is_empty(), "{:?}", t.open);
    }
}
