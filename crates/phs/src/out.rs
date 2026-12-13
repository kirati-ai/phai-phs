//! A page on its way out: [`Out`] gathers what the page writes and sends it a piece at a time
//! (docs/phs.md 8: a page of 10,000 rows is never held whole), over any [`Wire`]: HTTP today,
//! FastCGI behind nginx.

use std::fmt::{self, Write as _};
use std::io;

use crate::esc::{self, ToJson};

/// How much is gathered before it is sent. A page smaller than this goes out with its length
/// known (`Content-Length`); a larger one in chunks of about this size.
pub const PIECE: usize = 32 * 1024;
const _: () = assert!(PIECE < KEPT_MOST);

/// Where an answer goes: a status and fields first, then the body.
/// The fields an answer may carry onto the wire: a name that is an HTTP token (RFC 9110 5.6.2;
/// no line break or `:` to start a field of its own), never the framing (`Content-Length`,
/// `Transfer-Encoding`, `Connection`), which only the server writes: a page that set one would
/// give a proxy two ways to read where the answer ends (response smuggling). Values lose `\r`,
/// `\n` and NUL.
pub fn clean_fields(fields: &[(String, String)]) -> Vec<(String, String)> {
    let token = |n: &str| !n.is_empty() && n.bytes().all(|b| b.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&b));
    fields
        .iter()
        .filter(|(n, _)| token(n) && !["content-length", "transfer-encoding", "connection", "status"].contains(&n.to_ascii_lowercase().as_str()))
        .map(|(n, v)| (n.clone(), v.chars().filter(|c| !matches!(c, '\r' | '\n' | '\0')).collect()))
        .collect()
}

pub trait Wire {
    /// Sends the status and fields; `len` is the body's length when it is known before it is sent.
    fn head(&mut self, status: u16, fields: &[(String, String)], len: Option<u64>) -> io::Result<()>;
    fn body(&mut self, bytes: &[u8]) -> io::Result<()>;
    fn end(&mut self) -> io::Result<()>;
    /// Whether the head has gone out (after it, a failure can only cut the answer short).
    fn started(&self) -> bool;
    /// A whole answer whose body is all here: the head, the body and the end. A wire may send it
    /// in one go (HTTP: one `writev` of the head and the page, no copy, one system call).
    fn whole(&mut self, status: u16, fields: &[(String, String)], body: &[u8]) -> io::Result<()> {
        self.head(status, fields, Some(body.len() as u64))?;
        self.body(body)?;
        self.end()
    }
}

/// The `Server-Timing` value of an answer that took `took` (W3C Server Timing): `phs;dur=0.213`,
/// milliseconds with three decimals. Every answer carries it, so a page can show how long it took
/// (the browser gives it to scripts of the same site: `performance.getEntriesByType("navigation")
/// [0].serverTiming`) and anyone can check it in the browser's own tools.
pub fn server_timing(took: std::time::Duration) -> String {
    let us = took.as_micros();
    format!("phs;dur={}.{:03}", us / 1000, us % 1000)
}

/// HTML that is trusted as it is: from `Html::trusted` in a `.rs` (on purpose, and easy to find),
/// or made by a `.phs` ([`render_html`]). `<?raw ?>` takes only this (docs/phs.md 2).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Html(String);

impl Html {
    pub fn trusted(html: impl Into<String>) -> Html {
        Html(html.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Html {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// What `<?raw ?>` takes: `Html`, or a reference to it.
pub trait IsHtml {
    fn html(&self) -> &str;
}
impl IsHtml for Html {
    fn html(&self) -> &str {
        &self.0
    }
}
impl<T: IsHtml + ?Sized> IsHtml for &T {
    fn html(&self) -> &str {
        (**self).html()
    }
}

/// What a page writes into.
/// The most an `Out` without a wire keeps.
const KEPT_MOST: usize = 64 << 20;

pub struct Out<'a> {
    buf: Vec<u8>,
    wire: Option<&'a mut dyn Wire>,
    status: u16,
    fields: Vec<(String, String)>,
    dev: bool,
    scratch: String,
    /// The last [`Out::form_action`] led away from the site: the CSRF field after it is left out.
    form_action_external: bool,
}

impl<'a> Out<'a> {
    pub fn new(wire: &'a mut dyn Wire, status: u16, fields: Vec<(String, String)>, dev: bool) -> Out<'a> {
        Out { buf: Vec::with_capacity(PIECE), wire: Some(wire), status, fields, dev, scratch: String::new(), form_action_external: false }
    }

    /// An `Out` that keeps everything, for tests and [`render_html`].
    pub fn memory() -> Out<'static> {
        Out { buf: Vec::new(), wire: None, status: 200, fields: Vec::new(), dev: false, scratch: String::new(), form_action_external: false }
    }

    pub fn is_dev(&self) -> bool {
        self.dev
    }

    /// What was written, when there is no wire.
    pub fn into_string(self) -> String {
        String::from_utf8(self.buf).unwrap_or_default()
    }

    /// Text of the page itself, as written in the `.phs`. Inlined: the text's length is then known
    /// where the page calls it, and a short one is copied by a few moves, not a call to `memcpy`
    /// (musl's starts slowly on small copies: 10 % of a page of 100 rows, perf 2026-12-13).
    #[inline]
    pub fn text(&mut self, s: &str) -> io::Result<()> {
        self.buf.extend_from_slice(s.as_bytes());
        self.check()
    }

    /// `<?= ?>` in text or in a quoted attribute.
    pub fn value(&mut self, v: &(impl fmt::Display + ?Sized)) -> io::Result<()> {
        let _ = write!(esc::Text(&mut self.buf), "{v}");
        self.check()
    }

    /// `<?= ?>` at the start of a URL attribute: `javascript:` and friends become `#`.
    pub fn url(&mut self, v: &(impl fmt::Display + ?Sized)) -> io::Result<()> {
        self.scratch.clear();
        let _ = write!(self.scratch, "{v}");
        if esc::url_allowed(&self.scratch) {
            let s = std::mem::take(&mut self.scratch);
            let _ = esc::Text(&mut self.buf).write_str(&s);
            self.scratch = s;
        } else {
            self.buf.push(b'#');
        }
        self.check()
    }

    /// `<?= ?>` that is the whole start of a post form's `action`: as [`Out::url`], and remembered
    /// for [`Out::csrf_for_action`], so a form sent to another site never carries this visitor's
    /// token there (the audit of 2026-12-12, v3 HIGH-02). Only this sets it: a link elsewhere
    /// before the form changes nothing.
    pub fn form_action(&mut self, v: &(impl fmt::Display + ?Sized)) -> io::Result<()> {
        self.scratch.clear();
        let _ = write!(self.scratch, "{v}");
        // gathered, never overwritten: an action built of two leading values, the first leading
        // elsewhere, still sends the form elsewhere (Fable's review F-08); only the form's field clears it
        self.form_action_external |= esc::url_allowed(&self.scratch) && esc::url_goes_elsewhere(&self.scratch);
        self.url(v)
    }

    /// The CSRF field of a post form whose `action` was [`Out::form_action`]: left out when that
    /// led away from the site. Read once: the next form starts clean.
    pub fn csrf_for_action(&mut self, req: &crate::Request) -> io::Result<()> {
        if std::mem::take(&mut self.form_action_external) {
            return self.check();
        }
        self.text(&req.csrf_field())
    }

    /// `<?= ?>` at the start of `formaction` (`<button formaction="...">`): only a place on this
    /// site; one elsewhere becomes `#`, since the button would send its form, CSRF field and all,
    /// there (the audit of 2026-12-12, v3 HIGH-02).
    pub fn local_url(&mut self, v: &(impl fmt::Display + ?Sized)) -> io::Result<()> {
        self.scratch.clear();
        let _ = write!(self.scratch, "{v}");
        if esc::url_goes_elsewhere(&self.scratch) {
            self.buf.push(b'#');
            return self.check();
        }
        self.url(v)
    }

    /// `<?= ?>` inside a URL attribute after its start (`href="/search?q=<?= q ?>"`): one part of
    /// the address, percent-encoded (`esc::url_part`), so a value never adds parameters.
    pub fn url_part(&mut self, v: &(impl fmt::Display + ?Sized)) -> io::Result<()> {
        self.scratch.clear();
        let _ = write!(self.scratch, "{v}");
        esc::url_part(&self.scratch, &mut self.buf);
        self.check()
    }

    /// `<?= ?>` inside `<script>`: JSON.
    pub fn script(&mut self, v: &(impl ToJson + ?Sized)) -> io::Result<()> {
        self.scratch.clear();
        v.to_json(&mut self.scratch);
        self.buf.extend_from_slice(self.scratch.as_bytes());
        self.check()
    }

    /// `<?raw ?>`.
    pub fn raw(&mut self, v: &(impl IsHtml + ?Sized)) -> io::Result<()> {
        self.buf.extend_from_slice(v.html().as_bytes());
        self.check()
    }

    /// `<?debug ?>`: the value's `Debug` form, only when run with `phs dev`.
    pub fn debug(&mut self, v: &(impl fmt::Debug + ?Sized)) -> io::Result<()> {
        if self.dev {
            let s = format!("{v:?}");
            let _ = esc::Text(&mut self.buf).write_str(&s);
        }
        self.check()
    }

    /// Sends what has gathered once it is a piece's worth. Kept in memory (a part made into
    /// `Html`), at most 64 MiB: a page that writes without end is stopped, not the machine (p5).
    #[inline]
    fn check(&mut self) -> io::Result<()> {
        // PIECE is far below KEPT_MOST: under it there is nothing to do
        if self.buf.len() < PIECE {
            return Ok(());
        }
        self.check_full()
    }

    #[cold]
    fn check_full(&mut self) -> io::Result<()> {
        if self.wire.is_none() && self.buf.len() > KEPT_MOST {
            self.buf = Vec::new();
            return Err(io::Error::new(io::ErrorKind::OutOfMemory, "a part wrote over 64 MiB"));
        }
        if self.buf.len() >= PIECE {
            if let Some(w) = self.wire.as_deref_mut() {
                if !w.started() {
                    w.head(self.status, &self.fields, None)?;
                }
                w.body(&self.buf)?;
                self.buf.clear();
            }
        }
        Ok(())
    }

    /// The page is done: the rest goes out, with its length if all of it is still here.
    pub fn finish(mut self) -> io::Result<()> {
        if self.dev {
            self.buf.extend_from_slice(b"<script src=\"/__phs/dev.js\"></script>\n");
        }
        let Some(w) = self.wire.take() else { return Ok(()) };
        if !w.started() {
            return w.whole(self.status, &self.fields, &self.buf);
        }
        w.body(&self.buf)?;
        w.end()
    }
}

/// A part or page made into `Html`, for `<?raw ?>` elsewhere.
pub fn render_html(f: impl FnOnce(&mut Out<'static>) -> io::Result<()>) -> io::Result<Html> {
    let mut out = Out::memory();
    f(&mut out)?;
    Ok(Html(out.into_string()))
}

/// A wire that keeps what it is sent, for tests.
#[derive(Debug, Default)]
pub struct MemoryWire {
    pub status: u16,
    pub fields: Vec<(String, String)>,
    pub len: Option<u64>,
    pub body: Vec<u8>,
    /// How many times `body` was called with bytes.
    pub pieces: usize,
    pub ended: bool,
    started: bool,
}

impl Wire for MemoryWire {
    fn head(&mut self, status: u16, fields: &[(String, String)], len: Option<u64>) -> io::Result<()> {
        self.status = status;
        self.fields = fields.to_vec();
        self.len = len;
        self.started = true;
        Ok(())
    }
    fn body(&mut self, bytes: &[u8]) -> io::Result<()> {
        if !bytes.is_empty() {
            self.pieces += 1;
        }
        self.body.extend_from_slice(bytes);
        Ok(())
    }
    fn end(&mut self) -> io::Result<()> {
        self.ended = true;
        Ok(())
    }
    fn started(&self) -> bool {
        self.started
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_that_never_ends_is_stopped() {
        let mut o = Out::memory();
        let line = "x".repeat(1 << 20);
        let mut written = 0;
        while o.text(&line).is_ok() {
            written += 1;
            assert!(written < 200, "never stopped");
        }
        assert!(written <= 65, "{written} MiB kept");
    }

    #[test]
    fn only_clean_fields_reach_the_wire() {
        let f = |v: &[(&str, &str)]| v.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect::<Vec<_>>();
        let got = clean_fields(&f(&[
            ("X-Ok", "a\r\nSet-Cookie: x=1"),
            ("Bad\r\nSet-Cookie", "x"),
            ("Bad: name", "x"),
            ("Content-Length", "0"),
            ("transfer-encoding", "chunked"),
            ("Connection", "keep-alive"),
            ("", "x"),
            ("ชื่อ", "x"),
        ]));
        assert_eq!(got, f(&[("X-Ok", "aSet-Cookie: x=1")]));
    }

    #[test]
    fn small_pages_have_a_length_large_ones_go_in_pieces() {
        let mut w = MemoryWire::default();
        let mut out = Out::new(&mut w, 200, vec![], false);
        out.text("<p>").unwrap();
        out.value("ไผ่ <b>").unwrap();
        out.finish().unwrap();
        assert_eq!(w.len, Some(w.body.len() as u64));
        assert_eq!(String::from_utf8(w.body.clone()).unwrap(), "<p>ไผ่ &lt;b&gt;");

        let mut w = MemoryWire::default();
        let mut out = Out::new(&mut w, 200, vec![], false);
        for i in 0..10_000 {
            out.text("<tr><td>").unwrap();
            out.value(&i).unwrap();
            out.text("</td></tr>\n").unwrap();
        }
        out.finish().unwrap();
        assert_eq!(w.len, None);
        assert!(w.pieces > 5, "{}", w.pieces); // about 230 KB in pieces of PIECE (32 KB)
        assert!(w.ended);
        assert!(String::from_utf8(w.body).unwrap().ends_with("<tr><td>9999</td></tr>\n"));
    }

    #[test]
    fn how_long_an_answer_took() {
        use std::time::Duration;
        assert_eq!(server_timing(Duration::ZERO), "phs;dur=0.000");
        assert_eq!(server_timing(Duration::from_micros(213)), "phs;dur=0.213");
        assert_eq!(server_timing(Duration::from_micros(12_005)), "phs;dur=12.005");
        assert_eq!(server_timing(Duration::from_nanos(999)), "phs;dur=0.000");
        assert_eq!(server_timing(Duration::from_secs(90)), "phs;dur=90000.000");
    }

    #[test]
    fn a_form_sent_elsewhere_carries_no_token() {
        // the audit of 2026-12-12 (v3 HIGH-02): `<form method="post" action="<?= a ?>">` sent the
        // visitor's CSRF token to wherever `a` led; `<button formaction="<?= b ?>">` the same
        let req = crate::Request::get("/");
        let field = |out: Out<'_>| out.into_string().contains("name=\"_csrf\"");
        for here in ["/cart?buy", "?buy", "cart", "", "javascript:alert(1)"] {
            let mut out = Out::memory();
            out.form_action(here).unwrap();
            out.csrf_for_action(&req).unwrap();
            assert!(field(out), "{here} is this site");
        }
        for away in ["https://pay.example/x", "//evil.example", "/\\evil.example", "\\\\evil", " \t//evil", "HTTP://x", "mailto:a@b"] {
            let mut out = Out::memory();
            out.form_action(away).unwrap();
            out.csrf_for_action(&req).unwrap();
            assert!(!field(out), "{away:?} took the token away");
        }
        // only the form's own action counts: a link elsewhere before it, a form after it
        let mut out = Out::memory();
        out.url("https://elsewhere.example").unwrap();
        out.form_action("/here").unwrap();
        out.csrf_for_action(&req).unwrap();
        out.form_action("https://elsewhere.example").unwrap();
        out.csrf_for_action(&req).unwrap();
        out.csrf_for_action(&req).unwrap();
        assert_eq!(out.into_string().matches("name=\"_csrf\"").count(), 2);
        // what the compiler writes now: a get form's action is a plain URL (out.url), only a post
        // form's is remembered, and its field reads it. Get then post (whose action value sat in
        // an `if` that did not run), and post then get: each post form keeps its own token.
        let mut out = Out::memory();
        out.url("https://search.example/").unwrap(); // <form action="<?= away ?>"> (get)
        out.csrf_for_action(&req).unwrap(); // <form method=post action="<?phs if x { ?><?= a ?><?phs } ?>/x">
        out.form_action("/mine").unwrap(); // <form method=post action="<?= a ?>">
        out.csrf_for_action(&req).unwrap();
        out.url("https://search.example/").unwrap(); // a get form after
        out.csrf_for_action(&req).unwrap(); // and a post form again, its action value not run
        assert_eq!(out.into_string().matches("name=\"_csrf\"").count(), 3);
        // Fable's review F-08: `action="<?phs if c { ?><?= base ?><?phs } ?><?= path ?>"`, base
        // elsewhere and path on this site: the second value must not clear what the first said
        let mut out = Out::memory();
        out.form_action("https://pay.example").unwrap();
        out.form_action("/x").unwrap();
        out.csrf_for_action(&req).unwrap();
        assert!(!field(out), "the token went to pay.example");
        let mut out = Out::memory();
        for v in ["https://evil.example/x", "//evil", "/\\evil", "/ok?a=1&b=2", "javascript:x"] {
            out.local_url(v).unwrap();
            out.text("|").unwrap();
        }
        assert_eq!(out.into_string(), "#|#|#|/ok?a=1&amp;b=2|#|");
    }

    #[test]
    fn urls_and_scripts() {
        let mut out = Out::memory();
        out.url("javascript:alert(1)").unwrap();
        out.text("|").unwrap();
        out.url("/p?a=1&b=\"x\"").unwrap();
        out.text("|").unwrap();
        out.script("</script>").unwrap();
        out.text("|").unwrap();
        out.raw(&Html::trusted("<b>ok</b>")).unwrap();
        out.debug(&1).unwrap();
        assert_eq!(out.into_string(), "#|/p?a=1&amp;b=&quot;x&quot;|\"\\u003c\\u002fscript\\u003e\"|<b>ok</b>");
    }

    #[test]
    fn dev_pages_reload_themselves() {
        let mut w = MemoryWire::default();
        let mut out = Out::new(&mut w, 200, vec![], true);
        out.debug(&Some(1)).unwrap();
        out.finish().unwrap();
        let body = String::from_utf8(w.body).unwrap();
        assert!(body.starts_with("Some(1)") && body.contains("/__phs/dev.js"));
    }
}
