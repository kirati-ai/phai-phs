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
    /// The last characters of the script, to see `<!--` (WHATWG's "script data escaped" states).
    js_tail: [char; 4],
    /// Open elements, with where each was opened.
    pub open: Vec<(String, Pos)>,
    /// Closing below this depth is a problem: the elements under it were opened outside the block.
    floor: usize,
    tag_pos: Pos,
    pub problems: Vec<Problem>,
    /// Bytes of the text being fed so far.
    fed: usize,
    /// Where, in the text last fed, each `<form method="post">` start tag ended: the CSRF field
    /// goes there (docs/phs.md 5). Cleared by each [`Tokenizer::feed`].
    pub post_forms: Vec<usize>,
    /// Where, in the text last fed, each `<script>` start tag is about to close (just before its
    /// `>`): the page's nonce goes there, so its own scripts run under a strict CSP.
    pub scripts: Vec<usize>,
}

/// An action that sends the form to another site: it must not carry this site's token.
fn goes_elsewhere(action: &str) -> bool {
    let a = action.trim().to_ascii_lowercase();
    a.starts_with("//") || a.starts_with("http:") || a.starts_with("https:") || a.starts_with("\\\\") || a.starts_with("/\\")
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
            js_tail: [' '; 4],
            open: Vec::new(),
            floor: 0,
            tag_pos: Pos::new(1, 1),
            problems: Vec::new(),
            fed: 0,
            post_forms: Vec::new(),
            scripts: Vec::new(),
        }
    }

    /// Reads text that starts at `pos`.
    pub fn feed(&mut self, text: &str, pos: Pos) {
        self.pos = pos;
        self.post_forms.clear();
        self.scripts.clear();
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
            && (class != 3 || (self.raw_end == m.raw_end && self.js == m.js));
        if place_same {
            self.st = m.st;
            self.attr = m.attr.clone();
            self.value = m.value.clone();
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
    pub fn place(&mut self) -> Place {
        match self.st {
            St::Data | St::Rcdata => Place::Text,
            St::Rawtext => {
                if self.raw_end == "style" {
                    Place::Refused("ไม่รับค่าใน <style>: เลือก class หรือใช้ตัวแปร CSS ที่ธีมให้", "no values inside <style>: choose a class, or the theme's CSS variables")
                } else {
                    Place::Refused("ไม่รับค่าในข้อความดิบของแท็กนี้ (xmp, iframe, noembed, noframes, plaintext)", "no values in this tag's raw text (xmp, iframe, noembed, noframes, plaintext)")
                }
            }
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
                } else if self.tag == "base" && a == "href" {
                    // <base href> changes where every relative link of the page goes
                    Place::Refused("ไม่รับค่าใน <base href>", "no values in <base href>")
                } else if a == "srcdoc" {
                    Place::Refused("ไม่รับค่าใน srcdoc (HTML ในHTML)", "no values in srcdoc (HTML inside HTML)")
                } else if URL_ATTRS.contains(&a) && self.value.trim().is_empty() {
                    Place::Url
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
    pub fn placed(&mut self) {
        if matches!(self.st, St::AttrValueDq | St::AttrValueSq) {
            self.value.push('\u{1}');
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
                    self.markup.clear();
                } else if !"--".starts_with(self.markup.as_str()) {
                    self.st = if c == '>' { St::Data } else { St::Bogus };
                }
            }
            St::Comment => {
                self.markup.push(c);
                if self.markup.len() > 3 {
                    self.markup.remove(0);
                }
                if self.markup.ends_with("-->") || self.markup.ends_with("--!>") {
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
        if !self.attr.is_empty() {
            self.attrs.push((self.attr.clone(), self.value.clone()));
        }
        self.attr.clear();
    }

    fn emit_tag(&mut self, self_closing: bool) {
        self.st = St::Data;
        let name = self.tag.clone();
        if self.end_tag {
            self.close(&name);
            return;
        }
        // <meta http-equiv="refresh" content="0;url=..."> sends the browser to a URL with no
        // check of its scheme: no value goes in its content.
        if name == "meta"
            && self.attrs.iter().any(|(n, v)| n == "http-equiv" && v.trim().eq_ignore_ascii_case("refresh"))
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
            && (self.valued.iter().any(|a| a == "method") || self.attrs.iter().any(|(n, v)| n == "method" && v.trim().eq_ignore_ascii_case("post")))
            && !self.attrs.iter().any(|(n, v)| n == "action" && goes_elsewhere(v))
        {
            self.post_forms.push(self.fed);
        }
        if name == "script" && !self.attrs.iter().any(|(n, _)| n == "nonce") {
            self.scripts.push(self.fed - if self_closing { 2 } else { 1 });
        }
        match name.as_str() {
            "script" => self.enter_raw(St::Script, &name),
            "style" | "xmp" | "iframe" | "noembed" | "noframes" | "plaintext" => self.enter_raw(St::Rawtext, &name),
            "title" | "textarea" => self.enter_raw(St::Rcdata, &name),
            _ => {}
        }
        if !self_closing && !VOID.contains(&name.as_str()) {
            self.open.push((name, self.tag_pos));
        }
    }

    fn enter_raw(&mut self, st: St, name: &str) {
        self.st = st;
        self.raw_end = name.to_string();
        self.raw_seen.clear();
        self.js = Js::Code;
        self.js_sig = '\0';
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

    /// Enough of JavaScript's lexical grammar (ECMA-262 12) to know strings, template literals,
    /// regular expressions and comments. Where it can still be wrong (a regular expression after a
    /// keyword such as `return`), a value it takes for code is a JSON string that is inert in every
    /// other place too (`esc::json_string`), so a mistake here refuses a value, never runs one.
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
                    self.js_sig = '/';
                    self.js_prev = '/';
                    self.js_tail[3] = '/';
                    self.js(c);
                }
            },
            Js::Code => match c {
                '"' | '\'' | '`' => self.js = Js::Str(c),
                '/' => self.js = Js::Slash(self.js_sig == '\0' || "(,=:[!&|?{};+-*%<>~^".contains(self.js_sig)),
                c if c.is_whitespace() => {}
                c => self.js_sig = c,
            },
            Js::Str(q) => {
                if c == '\\' && prev == '\\' {
                    self.js_prev = ' ';
                } else if c == q && prev != '\\' {
                    self.js = Js::Code;
                    self.js_sig = q;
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
                    self.js_sig = 'r';
                } else if matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}') {
                    self.js = Js::Code;
                }
            }
            Js::LineComment => {
                if matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}') {
                    self.js = Js::Code;
                }
            }
            Js::BlockComment => {
                if c == '/' && prev == '*' {
                    self.js = Js::Code;
                    self.js_prev = ' ';
                }
            }
        }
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
        assert_eq!(place_after("<form action=\""), Place::Url);
        assert_eq!(place_after("<button formaction=\""), Place::Url);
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
}
