//! Files sent with a form: `multipart/form-data` (RFC 7578, its parts as RFC 2046 5.1 frames them).
//!
//! The text fields join the form (`req.form`, `FromForm`, the CSRF field), the files are written to
//! disk at once, each under a random name in the site's uploads folder, and given to the page as
//! [`Upload`]s. A file the page does not keep ([`Upload::save_to`]) is deleted when the request ends,
//! so nothing piles up. Today the body is read whole first (up to the site's `--max-body`); writing
//! it to disk as it arrives is phai-http's to do (docs/blueprint.md ร-ค).
//!
//! What a sender may try, and what it gets: a name with a path (`../../etc/passwd`, `C:\x`) keeps
//! only its last part; control characters, `/` `\` `:` and leading dots go; a name past 255 bytes is
//! cut at a character; more than [`MAX_PARTS`] parts, a part head past 8 KiB, a missing or wrong
//! boundary, a body cut short: the form is refused (an empty form; the page sees no fields).

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

pub const MAX_PARTS: usize = 1000;
const MAX_PART_HEAD: usize = 8 * 1024;

/// A file sent with a form, already on disk.
#[derive(Debug)]
pub struct Upload {
    /// The form field it came in (`<input type="file" name="...">`).
    pub field: String,
    /// The name it had on the sender's machine, made safe to show and to save under.
    pub filename: String,
    /// What the sender said it is (not to be trusted: check the bytes if it matters).
    pub content_type: String,
    pub size: u64,
    path: PathBuf,
    kept: bool,
}

impl Upload {
    /// Where it is now (deleted at the end of the request unless kept).
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Moves it to `to` (a folder is made if needed) and keeps it.
    pub fn save_to(&mut self, to: impl AsRef<Path>) -> std::io::Result<()> {
        let to = to.as_ref();
        if let Some(dir) = to.parent() {
            fs::create_dir_all(dir)?;
        }
        if fs::rename(&self.path, to).is_err() {
            // another disk: copy, then delete
            fs::copy(&self.path, to)?;
            let _ = fs::remove_file(&self.path);
        }
        self.path = to.to_path_buf();
        self.kept = true;
        Ok(())
    }

    pub fn bytes(&self) -> std::io::Result<Vec<u8>> {
        fs::read(&self.path)
    }
}

impl Drop for Upload {
    fn drop(&mut self) {
        if !self.kept {
            let _ = fs::remove_file(&self.path);
        }
    }
}

/// The folder uploads wait in: `$PHS_DATA/.uploads`, or, without it, one of this process's own in
/// the system's temporary folder under a random name: a shared `/tmp/phs-uploads` could be made
/// first by another user of the machine (theirs, or a link to elsewhere), and uploads would stop or
/// go there (the audit of 2026-12-12). `private_dir` refuses a link and leaves it 0700.
pub fn folder() -> PathBuf {
    static OWN: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    match std::env::var_os("PHS_DATA") {
        Some(d) => PathBuf::from(d).join(".uploads"),
        None => OWN.get_or_init(|| std::env::temp_dir().join(format!("phs-uploads-{}-{}", std::process::id(), &crate::secure::token()[..16]))).clone(),
    }
}

/// The boundary of a `multipart/form-data` body, from its Content-Type.
pub fn boundary(content_type: &str) -> Option<String> {
    let mut parts = content_type.split(';');
    if !parts.next()?.trim().eq_ignore_ascii_case("multipart/form-data") {
        return None;
    }
    for p in parts {
        let (k, v) = p.split_once('=')?;
        if k.trim().eq_ignore_ascii_case("boundary") {
            let b = v.trim().trim_matches('"');
            // RFC 2046 5.1.1: 1 to 70 characters
            if !b.is_empty() && b.len() <= 70 {
                return Some(b.to_string());
            }
        }
    }
    None
}

/// A sender's file name made safe: its last part, no control characters, no `/ \ :`, no leading
/// dots, at most 255 bytes; `file` when nothing is left.
pub fn safe_filename(raw: &str) -> String {
    let last = raw.rsplit(['/', '\\']).next().unwrap_or("");
    let mut s: String = last.chars().filter(|c| !c.is_control() && !matches!(c, ':' | '/' | '\\' | '<' | '>' | '"' | '|' | '?' | '*')).collect();
    s = s.trim().trim_start_matches('.').to_string();
    while s.len() > 255 {
        s.pop();
    }
    if s.is_empty() {
        "file".into()
    } else {
        s
    }
}

fn find(hay: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    if needle.is_empty() || hay.len() < needle.len() {
        return None;
    }
    (from..=hay.len() - needle.len()).find(|&i| &hay[i..i + needle.len()] == needle)
}

/// A parameter of Content-Disposition: `name="x"`, with `\"` inside quotes.
fn param(head: &str, key: &str) -> Option<String> {
    let lower = head.to_ascii_lowercase();
    let mut at = 0;
    while let Some(i) = lower[at..].find(key) {
        let i = at + i;
        let before = lower[..i].chars().last();
        let rest = &head[i + key.len()..];
        if matches!(before, Some(';') | Some(' ') | Some('\t')) && rest.trim_start().starts_with('=') {
            let v = rest.trim_start()[1..].trim_start();
            if let Some(q) = v.strip_prefix('"') {
                let mut out = String::new();
                let mut chars = q.chars();
                while let Some(c) = chars.next() {
                    match c {
                        '\\' => out.extend(chars.next()),
                        '"' => return Some(out),
                        c => out.push(c),
                    }
                }
                return None;
            }
            return Some(v.split(';').next().unwrap_or("").trim().to_string());
        }
        at = i + key.len();
    }
    None
}

/// Reads a whole `multipart/form-data` body: its text fields, and its files written into `dir`.
/// `None` when the body is not one, or breaks a rule above.
pub fn parse(body: &[u8], boundary: &str, dir: &Path) -> Option<(Vec<(String, String)>, Vec<Upload>)> {
    parse_gated(body, boundary, dir, None)
}

/// [`parse`], but with `gate` (the visitor's CSRF token) no file reaches the disk unless a field
/// `_csrf` holding that token came before it. Pages put the field first in every post form (the
/// compiler does), so a forged form is refused before anything is written: the whole body then
/// gives `None`.
pub fn parse_gated(body: &[u8], boundary: &str, dir: &Path, gate: Option<&str>) -> Option<(Vec<(String, String)>, Vec<Upload>)> {
    let mut open = gate.is_none();
    let delim = format!("--{boundary}").into_bytes();
    let mut fields = Vec::new();
    let mut files = Vec::new();
    // the first delimiter: at the start, or after a preamble's line break
    let mut at = if body.starts_with(&delim) { 0 } else { find(body, &[b"\r\n".as_slice(), &delim].concat(), 0)? + 2 };
    let next_delim = [b"\r\n".as_slice(), &delim].concat();
    for _ in 0..=MAX_PARTS {
        at += delim.len();
        if body.get(at..at + 2) == Some(b"--") {
            return Some((fields, files)); // the close delimiter
        }
        // transport padding, then CRLF
        while matches!(body.get(at), Some(b' ' | b'\t')) {
            at += 1;
        }
        if body.get(at..at + 2) != Some(b"\r\n") {
            return None;
        }
        at += 2;
        let head_end = find(body, b"\r\n\r\n", at).filter(|&e| e - at <= MAX_PART_HEAD)?;
        let head = String::from_utf8_lossy(&body[at..head_end]).into_owned();
        let data_start = head_end + 4;
        let data_end = find(body, &next_delim, data_start)?;
        let data = &body[data_start..data_end];
        at = data_end + 2;

        let mut disposition = None;
        let mut content_type = "application/octet-stream".to_string();
        for line in head.split("\r\n") {
            if let Some((k, v)) = line.split_once(':') {
                if k.trim().eq_ignore_ascii_case("content-disposition") {
                    disposition = Some(v.trim().to_string());
                } else if k.trim().eq_ignore_ascii_case("content-type") {
                    content_type = v.trim().chars().filter(|c| !c.is_control()).collect();
                }
            }
        }
        let d = disposition?;
        if !d.to_ascii_lowercase().starts_with("form-data") {
            return None;
        }
        let name = param(&d, "name")?;
        match param(&d, "filename") {
            None => {
                let value = String::from_utf8_lossy(data).into_owned();
                if let Some(g) = gate {
                    if name == crate::secure::CSRF_FIELD && crate::secure::same(value.trim(), g) {
                        open = true;
                    }
                }
                fields.push((name, value))
            }
            Some(raw) => {
                // an empty file input sends a part with no name and no bytes: nothing was chosen
                if raw.is_empty() && data.is_empty() {
                    continue;
                }
                if !open {
                    return None; // a file before the token: nothing is written
                }
                crate::secure::private_dir(dir).ok()?;
                let path = dir.join(crate::secure::token());
                let mut f = crate::secure::private_file(&path).ok()?;
                let mut up = Upload { field: name, filename: safe_filename(&raw), content_type, size: data.len() as u64, path, kept: false };
                if f.write_all(data).and_then(|_| f.flush()).is_err() {
                    return None; // `up` is dropped: its file goes
                }
                drop(f);
                up.kept = false;
                files.push(up);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gate_writes_no_file_before_the_token() {
        let d = dir("gate");
        let t = crate::secure::token();
        let file = ("Content-Disposition: form-data; name=\"f\"; filename=\"x.txt\"", b"hi".as_slice());
        let tok = format!("Content-Disposition: form-data; name=\"_csrf\"");
        // token first: the file is written
        let good = body(&[(&tok, t.as_bytes()), file]);
        let (_, files) = parse_gated(&good, "XyZ", &d, Some(&t)).unwrap();
        assert_eq!(files.len(), 1);
        drop(files);
        // file first, or a wrong token, or none: refused, nothing on disk
        for b in [body(&[file, (&tok, t.as_bytes())]), body(&[(&tok, b"0000".as_slice()), file]), body(&[file])] {
            assert!(parse_gated(&b, "XyZ", &d, Some(&t)).is_none());
        }
        assert_eq!(fs::read_dir(&d).map(|r| r.count()).unwrap_or(0), 0, "no file left");
        // fields alone still parse (the token check comes after)
        assert!(parse_gated(&body(&[(&tok, b"x".as_slice())]), "XyZ", &d, Some(&t)).is_some());
        let _ = fs::remove_dir_all(&d);
    }

    fn dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("phs-up-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        d
    }

    fn body(parts: &[(&str, &[u8])]) -> Vec<u8> {
        let mut b = Vec::new();
        for (head, data) in parts {
            b.extend_from_slice(b"--XyZ\r\n");
            b.extend_from_slice(head.as_bytes());
            b.extend_from_slice(b"\r\n\r\n");
            b.extend_from_slice(data);
            b.extend_from_slice(b"\r\n");
        }
        b.extend_from_slice(b"--XyZ--\r\n");
        b
    }

    #[test]
    fn the_temporary_folder_is_this_process_s_own() {
        if std::env::var_os("PHS_DATA").is_some() {
            return;
        }
        let f = folder();
        assert_eq!(f, folder(), "the same for the whole run");
        let name = f.file_name().unwrap().to_string_lossy().into_owned();
        assert!(name.starts_with(&format!("phs-uploads-{}-", std::process::id())) && name.len() > 30, "{name}");
    }

    #[test]
    fn fields_and_files() {
        assert_eq!(boundary("multipart/form-data; boundary=\"XyZ\"").as_deref(), Some("XyZ"));
        assert_eq!(boundary("application/x-www-form-urlencoded"), None);
        let d = dir("ok");
        let png = [0x89u8, b'P', b'N', b'G', 0, 1, 2, b'\r', b'\n', b'-', b'-'];
        let b = body(&[
            ("Content-Disposition: form-data; name=\"_csrf\"", b"abc"),
            ("Content-Disposition: form-data; name=\"note\"", "ไผ่\r\nสองบรรทัด".as_bytes()),
            ("Content-Disposition: form-data; name=\"pic\"; filename=\"../../รูป ไผ่.png\"\r\nContent-Type: image/png", &png),
            ("Content-Disposition: form-data; name=\"empty\"; filename=\"\"\r\nContent-Type: application/octet-stream", b""),
        ]);
        let (fields, mut files) = parse(&b, "XyZ", &d).unwrap();
        assert_eq!(fields, vec![("_csrf".into(), "abc".into()), ("note".into(), "ไผ่\r\nสองบรรทัด".into())]);
        assert_eq!(files.len(), 1);
        assert_eq!((files[0].field.as_str(), files[0].filename.as_str(), files[0].content_type.as_str(), files[0].size), ("pic", "รูป ไผ่.png", "image/png", png.len() as u64));
        assert_eq!(files[0].bytes().unwrap(), png);
        let temp = files[0].path().to_path_buf();
        assert!(temp.starts_with(&d));
        // kept: moved; the rest: gone with the request
        let keep = d.join("kept/a.png");
        files[0].save_to(&keep).unwrap();
        drop(files);
        assert!(keep.exists() && !temp.exists());
        let (_, files) = parse(&body(&[("Content-Disposition: form-data; name=\"f\"; filename=\"x.txt\"", b"hi")]), "XyZ", &d).unwrap();
        let p = files[0].path().to_path_buf();
        assert!(p.exists());
        drop(files);
        assert!(!p.exists(), "not kept: deleted at the end of the request");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn what_a_sender_may_try() {
        for (raw, safe) in [("../../etc/passwd", "passwd"), ("C:\\Users\\x\\a.doc", "a.doc"), (".htaccess", "htaccess"), ("a\u{0}b\nc.txt", "abc.txt"), ("..", "file"), ("", "file"), ("x:y*z?.txt", "xyz.txt")] {
            assert_eq!(safe_filename(raw), safe, "{raw:?}");
        }
        assert!(safe_filename(&"ไ".repeat(200)).len() <= 255);
        let d = dir("bad");
        let good = body(&[("Content-Disposition: form-data; name=\"a\"", b"1")]);
        assert!(parse(&good, "XyZ", &d).is_some());
        assert!(parse(&good[..good.len() - 12], "XyZ", &d).is_none(), "cut short");
        assert!(parse(&good, "Other", &d).is_none(), "wrong boundary");
        assert!(parse(&body(&[("Content-Type: text/plain", b"1")]), "XyZ", &d).is_none(), "no disposition");
        assert!(parse(&body(&[(&format!("Content-Disposition: form-data; name=\"a\"\r\nX: {}", "y".repeat(9000)), b"1")]), "XyZ", &d).is_none(), "head too long");
        let many: Vec<(&str, &[u8])> = (0..MAX_PARTS + 1).map(|_| ("Content-Disposition: form-data; name=\"a\"", b"1".as_slice())).collect();
        assert!(parse(&body(&many), "XyZ", &d).is_none(), "too many parts");
        // a file part that breaks after its file was written leaves no file behind
        let mut half = body(&[("Content-Disposition: form-data; name=\"f\"; filename=\"a\"", b"data")]);
        half.extend_from_slice(b"garbage");
        let before = fs::read_dir(&d).map(|r| r.count()).unwrap_or(0);
        let mut broken = body(&[("Content-Disposition: form-data; name=\"f\"; filename=\"a\"", b"data"), ("Content-Type: x", b"")]);
        broken.truncate(broken.len() - 9);
        assert!(parse(&broken, "XyZ", &d).is_none());
        assert_eq!(fs::read_dir(&d).map(|r| r.count()).unwrap_or(0), before, "files of a refused form are deleted");
        let _ = fs::remove_dir_all(&d);
    }
}
