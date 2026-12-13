//! `phs audit`: the rules of docs/blueprint.md 6.1 (p1) checked on a site's own code.
//!
//! What it looks for, in the `.rs` files a person writes (never what phs writes, never target/):
//! - **error** `unsafe`, `static mut`: memory a page could break (lesson 2);
//! - **warning** `thread_local!`, a `static` holding a lock, cell or atomic: something one
//!   request leaves for the next (lesson 3); SQL made with `format!` instead of parameters;
//!   `Command`: a program started from a page (the "shell" of PHP2Shell); a site's `main.rs`
//!   without `#![forbid(unsafe_code)]`;
//! - **note** each place a safe default is opened on purpose: `CSRF: bool = false`,
//!   `Html::trusted`, `<?raw` in a page, `set_header` of a policy.
//!
//! A finding is accepted by writing `phs-audit: ok` and the reason in a comment on its line or
//! the line above: it is still listed, so the reason stays in sight, but no longer fails.
//! Errors and warnings not accepted end `phs audit` with 1; `phs check` fails on errors only.
//!
//! Test code is not read: it is never in the program a server runs. That is an item under
//! `#[cfg(test)]` (a `mod tests { }`, a function), a file a `#[cfg(test)] mod x;` brings in, a file
//! that starts `#![cfg(test)]`, and the site's own `tests/` and `benches/`. Anything less sure
//! (`cfg(any(test, ...))`, a test module with `#[path]`) is read as before.

use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Note,
    Warning,
    Error,
}

#[derive(Debug)]
pub struct Finding {
    pub file: PathBuf,
    pub line: usize,
    pub level: Level,
    pub th: &'static str,
    pub en: &'static str,
    pub accepted: bool,
}

impl std::fmt::Display for Finding {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let level = match self.level {
            Level::Error => "error",
            Level::Warning => "warning",
            Level::Note => "note",
        };
        let ok = if self.accepted { " (phs-audit: ok)" } else { "" };
        write!(f, "{}:{}: {level}{ok}: {} / {}", self.file.display(), self.line, self.th, self.en)
    }
}

/// The text of Rust code with every comment, string and char literal turned to spaces, lines kept
/// where they were: so a word inside a string or a comment is never taken for code.
pub fn code_only(src: &str) -> String {
    let b: Vec<char> = src.chars().collect();
    let mut out = String::with_capacity(src.len());
    let blank = |c: char| if c == '\n' { '\n' } else { ' ' };
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        let next = b.get(i + 1).copied();
        if c == '/' && next == Some('/') {
            while i < b.len() && b[i] != '\n' {
                out.push(' ');
                i += 1;
            }
        } else if c == '/' && next == Some('*') {
            let mut depth = 0;
            while i < b.len() {
                if b[i] == '/' && b.get(i + 1) == Some(&'*') {
                    depth += 1;
                    out.push_str("  ");
                    i += 2;
                } else if b[i] == '*' && b.get(i + 1) == Some(&'/') {
                    depth -= 1;
                    out.push_str("  ");
                    i += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    out.push(blank(b[i]));
                    i += 1;
                }
            }
        } else if let Some(plen) = (!i.checked_sub(1).and_then(|p| b.get(p)).is_some_and(|p| p.is_alphanumeric() || *p == '_'))
            .then(|| if c == 'r' { 1 } else if matches!(c, 'b' | 'c') && next == Some('r') { 2 } else { 0 })
            .filter(|&n| n > 0 && matches!(b.get(i + n), Some('"' | '#')))
        {
            // a raw string r"...", r#"..."#, br"...", cr#"..."# (br and cr were read as a name and a
            // plain string, whose escapes hid code: the audit of 2026-12-12)
            let mut j = i + plen;
            let mut hashes = 0;
            while b.get(j) == Some(&'#') {
                hashes += 1;
                j += 1;
            }
            if b.get(j) != Some(&'"') {
                out.push(c);
                i += 1;
                continue;
            }
            out.push_str(&" ".repeat(j + 1 - i));
            i = j + 1;
            while i < b.len() {
                if b[i] == '"' && (0..hashes).all(|k| b.get(i + 1 + k) == Some(&'#')) {
                    out.push_str(&" ".repeat(1 + hashes));
                    i += 1 + hashes;
                    break;
                }
                out.push(blank(b[i]));
                i += 1;
            }
        } else if c == '"' {
            out.push(' ');
            i += 1;
            while i < b.len() {
                if b[i] == '\\' {
                    out.push(' ');
                    if let Some(&n) = b.get(i + 1) {
                        out.push(blank(n));
                    }
                    i += 2;
                    continue;
                }
                if b[i] == '"' {
                    out.push(' ');
                    i += 1;
                    break;
                }
                out.push(blank(b[i]));
                i += 1;
            }
        } else if c == '\'' {
            // a char literal ('x', '\n', '\u{..}') or a lifetime ('a): a literal closes soon
            // an escape's own character is never its end: '\'' closes at the third quote (Fable's review F-09)
            let close = if next == Some('\\') { (i + 3..(i + 12).min(b.len())).find(|&k| b[k] == '\'') } else if b.get(i + 2) == Some(&'\'') { Some(i + 2) } else { None };
            match close {
                Some(k) => {
                    out.push_str(&" ".repeat(k + 1 - i));
                    i = k + 1;
                }
                None => {
                    out.push(c);
                    i += 1;
                }
            }
        } else {
            out.push(c);
            i += 1;
        }
    }
    out
}

fn word_at(line: &str, word: &str) -> bool {
    let bytes = line.as_bytes();
    let mut from = 0;
    while let Some(k) = line[from..].find(word) {
        let at = from + k;
        let before = at.checked_sub(1).map(|p| bytes[p]);
        let after = bytes.get(at + word.len()).copied();
        let edge = |c: Option<u8>| !c.is_some_and(|c| c.is_ascii_alphanumeric() || c == b'_');
        if edge(before) && edge(after) {
            return true;
        }
        from = at + word.len();
    }
    false
}

const SQL_WORDS: [&str; 11] = ["select ", "insert ", "update ", "delete ", " where ", " values", "drop ", "alter ", "create ", "pragma ", "attach "];

/// One statement of code: from one `;`, `{` or `}` to the next, its first line (0-based), the
/// lines it covers, and its text with every run of spaces and line breaks made one space and none
/// around `::` or before `(` and `!`. Checked whole, a statement written over several lines
/// (`static\nmut`, `Command::\nnew`, `format!(\n"SELECT ...")`) is seen as if on one (the audit
/// of 2026-12-12: checking line by line let those through).
fn statements(code: &str) -> Vec<(usize, usize, String)> {
    let mut out = Vec::new();
    let (mut line, mut start, mut text) = (0usize, None::<usize>, String::new());
    for c in code.chars() {
        if c == '\n' {
            line += 1;
        }
        if start.is_none() && !c.is_whitespace() {
            start = Some(line);
        }
        text.push(c);
        if matches!(c, ';' | '{' | '}') {
            if let Some(st) = start.take() {
                out.push((st, line, normalize(&text)));
            }
            text.clear();
        }
    }
    if let Some(st) = start {
        out.push((st, line, normalize(&text)));
    }
    out
}

fn normalize(s: &str) -> String {
    let mut t = s.split_whitespace().collect::<Vec<_>>().join(" ");
    for (a, b) in [(" ::", "::"), (":: ", "::"), (" (", "("), (" !", "!"), ("! (", "!(")] {
        while t.contains(a) {
            t = t.replace(a, b);
        }
    }
    t
}

/// `phs-audit: ok` followed by a reason (at least one word): an accepted finding says why.
fn accepted_line(l: &str) -> bool {
    l.find("phs-audit: ok").is_some_and(|k| l[k + "phs-audit: ok".len()..].trim_start_matches([':', '-', ' ', '\t']).chars().any(char::is_alphanumeric))
}

/// `pat` at `b[i..]`, each space in `pat` standing for any run of whitespace (none too); the
/// index after it.
fn match_at(b: &[char], i: usize, pat: &str) -> Option<usize> {
    let mut j = i;
    for p in pat.chars() {
        if p == ' ' {
            while b.get(j).is_some_and(|c| c.is_whitespace()) {
                j += 1;
            }
        } else if b.get(j) == Some(&p) {
            j += 1;
        } else {
            return None;
        }
    }
    Some(j)
}

fn skip_ws(b: &[char], mut j: usize) -> usize {
    while b.get(j).is_some_and(|c| c.is_whitespace()) {
        j += 1;
    }
    j
}

/// After an opening bracket at `b[j]`: the index after its match, or the end.
fn after_group(b: &[char], j: usize) -> usize {
    let mut depth = 0i32;
    for (k, c) in b.iter().enumerate().skip(j) {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => {
                depth -= 1;
                if depth <= 0 {
                    return k + 1;
                }
            }
            _ => {}
        }
    }
    b.len()
}

fn ident_at(b: &[char], j: usize) -> (String, usize) {
    let mut k = j;
    while b.get(k).is_some_and(|c| c.is_alphanumeric() || *c == '_') {
        k += 1;
    }
    (b[j..k].iter().collect(), k)
}

/// Test code in `code` (from [`code_only`]): each item under `#[cfg(test)]` turned to spaces (lines
/// kept where they were), and the names of the modules `#[cfg(test)] mod name;` brings in from
/// files of their own. A test module that says `#[path]` is left as code: its file is read.
fn without_tests(code: &str) -> (String, Vec<String>) {
    let mut b: Vec<char> = code.chars().collect();
    let mut mods = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let Some(after) = (b[i] == '#').then(|| match_at(&b, i, "# [ cfg ( test ) ]")).flatten() else {
            i += 1;
            continue;
        };
        // the other attributes of the same item; one #[path] and it stays code
        let mut j = skip_ws(&b, after);
        let mut path = false;
        while b.get(j) == Some(&'#') {
            let Some(open) = match_at(&b, j, "# [") else { break };
            let end = after_group(&b, open - 1);
            path |= b[open..end].iter().collect::<String>().trim_start().starts_with("path");
            j = skip_ws(&b, end);
        }
        if path {
            i = j;
            continue;
        }
        // `pub`, `pub(crate)`... then `mod name;`: a file of its own
        let mut k = j;
        if let Some(e) = match_at(&b, k, "pub") {
            k = skip_ws(&b, e);
            if b.get(k) == Some(&'(') {
                k = skip_ws(&b, after_group(&b, k));
            }
        }
        if let Some(e) = match_at(&b, k, "mod").filter(|&e| b.get(e).is_some_and(|c| c.is_whitespace())) {
            let (name, e) = ident_at(&b, skip_ws(&b, e));
            if !name.is_empty() && b.get(skip_ws(&b, e)) == Some(&';') {
                mods.push(name);
            }
        }
        // the item: to its `;` or to the `}` that closes its first `{` (and a `;` right after)
        let mut end = b.len();
        let mut depth = 0i32;
        let mut k = j;
        while k < b.len() {
            match b[k] {
                '(' | '[' => depth += 1,
                ')' | ']' => depth -= 1,
                ';' if depth == 0 => {
                    end = k + 1;
                    break;
                }
                '{' if depth == 0 => {
                    end = after_group(&b, k);
                    let n = skip_ws(&b, end);
                    if b.get(n) == Some(&';') {
                        end = n + 1;
                    }
                    break;
                }
                _ => {}
            }
            k += 1;
        }
        for c in &mut b[i..end] {
            if *c != '\n' {
                *c = ' ';
            }
        }
        i = end;
    }
    (b.into_iter().collect(), mods)
}

/// The findings in one `.rs` file of a site.
pub fn audit_rs(file: &Path, src: &str) -> Vec<Finding> {
    audit_code(file, src, src)
}

/// The findings in `src`, Rust; `notes` is the text whose comments accept them, line for line
/// (the page itself, for the Rust of a `.phs`).
fn audit_code(file: &Path, src: &str, notes: &str) -> Vec<Finding> {
    let code = without_tests(&code_only(src)).0;
    let raw: Vec<&str> = src.lines().collect();
    let note_lines: Vec<&str> = notes.lines().collect();
    let code_lines: Vec<&str> = code.lines().collect();
    let mut found = Vec::new();
    for (first, last, stmt) in statements(&code) {
        // the line above counts only when it holds nothing but the comment: the one at the end of
        // the statement before belongs to that statement (v3 PHS-MED-04)
        let above = first.checked_sub(1).filter(|&k| code_lines.get(k).is_some_and(|l| l.trim().is_empty()));
        let accepted = above.into_iter().chain(first..=last).any(|k| note_lines.get(k).is_some_and(|l| accepted_line(l)));
        let mut add = |level, th, en| found.push(Finding { file: file.to_path_buf(), line: first + 1, level, th, en, accepted });
        let t = stmt.as_str();
        let line = t;
        if word_at(line, "unsafe") {
            add(Level::Error, "unsafe ในโค้ดของเว็บ", "unsafe in a site's code");
        }
        if t.contains("static mut ") {
            add(Level::Error, "static mut: ค่าที่ทุกคำขอเขียนพร้อมกันได้", "static mut: a value every request may write at once");
        }
        if word_at(line, "thread_local") {
            add(Level::Warning, "thread_local!: ค่าที่คำขอหนึ่งทิ้งไว้ให้คำขอถัดไปบน thread เดียวกัน", "thread_local!: what one request leaves for the next on its thread");
        }
        if (t.starts_with("static ") || t.starts_with("pub static ") || t.starts_with("pub(crate) static "))
            && ["Mutex", "RwLock", "RefCell", "Cell<", "OnceLock", "LazyLock", "OnceCell", "Atomic"].iter().any(|k| line.contains(k))
        {
            add(Level::Warning, "static ที่เปลี่ยนค่าได้: ของที่ทุกคำขอใช้ร่วมกัน", "a static that changes: shared by every request");
        }
        // every Command, however it came in: `use std::process as pr; use pr::Command as K;
        // K::new("sh")` named it only once, in a use (Fable's review F-09); and a use of
        // std::process that renames it
        if word_at(line, "Command") || (line.contains("process") && line.contains(" as ") && line.starts_with("use ")) {
            add(Level::Warning, "เริ่มโปรแกรมอื่นจากเว็บ (Command)", "a program started from the site (Command)");
        }
        // code from elsewhere the audit does not see: include!, #[path]
        if line.contains("include!(") || line.contains("include_str!(") || line.contains("#[path") {
            add(Level::Warning, "โค้ดหรือไฟล์จากที่อื่น (include!, #[path]): ตรวจไฟล์นั้นด้วย", "code or a file from elsewhere (include!, #[path]): audit that file too");
        }
        if line.contains("file_anywhere") {
            add(Level::Warning, "Reply::file_anywhere: ส่งไฟล์ที่ไหนก็ได้ในเครื่อง อย่าให้ชื่อมาจากผู้ใช้", "Reply::file_anywhere: any file on the machine; never a name from a visitor");
        }
        if line.contains("Html::trusted") {
            // straight from the visitor (Fable's review F-16): a warning, not a note
            if ["req.", "query(", "form(", "param(", "header(", "cookie("].iter().any(|k| line.contains(k)) {
                add(Level::Warning, "Html::trusted กับค่าจากผู้ใช้: XSS", "Html::trusted on a value from the visitor: XSS");
            } else {
                add(Level::Note, "Html::trusted: HTML ที่ไม่ถูก escape", "Html::trusted: HTML not escaped");
            }
        }
        if t.contains("CSRF") && t.contains("bool") && t.contains("false") {
            add(Level::Note, "หน้านี้รับคำขอจากเว็บอื่น (CSRF = false)", "this route takes changes from other sites (CSRF = false)");
        }
        // the literals are in the raw lines the statement covers
        let raw_stmt = || normalize(&raw.get(first..=last.min(raw.len().saturating_sub(1))).map(|ls| ls.join("\n")).unwrap_or_default()).to_lowercase();
        if line.contains("set_header") {
            let r = raw_stmt();
            if r.contains("content-security-policy") || r.contains("permissions-policy") {
                add(Level::Note, "เปลี่ยนนโยบายความปลอดภัยของหน้า", "a page's security policy changed");
            }
        }
        // SQL put together with format! (or write!, writeln!), or with +, push_str, concat, join
        // (v2 MEDIUM-03; write! and join: Fable's review F-09)
        if let Some(m) = ["format!", "write!", "writeln!", "format_args!"].into_iter().find(|m| line.contains(m)) {
            let r = raw_stmt();
            if let Some(q) = r.find(m) {
                let lit = &r[q..];
                if SQL_WORDS.iter().any(|w| lit.contains(w)) && lit.contains('{') {
                    add(Level::Warning, "SQL สร้างด้วย format!: ส่งค่าเป็น parameter แทน", "SQL made with format!: send the values as parameters");
                }
            }
        } else if line.contains('+') || line.contains("push_str(") || line.contains(".concat(") || line.contains(".join(") {
            let r = raw_stmt();
            // the words inside "...", not in a comment
            if r.split('"').skip(1).step_by(2).any(|lit| SQL_WORDS.iter().any(|w| lit.contains(w))) {
                add(Level::Warning, "SQL ต่อข้อความเอง: ส่งค่าเป็น parameter แทน", "SQL put together by joining text: send the values as parameters");
            }
        }
    }
    found
}

/// The Rust in a `.phs` page's tags, each on the line it is written on, the rest spaces; each tag
/// ends its statement.
fn phs_rust(src: &str) -> String {
    let mut lines: Vec<String> = src.split('\n').map(|l| " ".repeat(l.chars().count())).collect();
    let Ok(items) = phs_compile::tags::read(src) else { return lines.join("\n") };
    use phs_compile::tags::Piece;
    for item in &items {
        let code = match &item.piece {
            Piece::Echo(c) | Piece::Raw(c) | Piece::Stmt(c) | Piece::Debug(c) | Piece::Part { arg: Some(c), .. } => c,
            _ => continue,
        };
        let mut row = (code.pos.line as usize).saturating_sub(1);
        for piece in code.text.split('\n') {
            if let Some(l) = lines.get_mut(row) {
                l.push(' ');
                l.push_str(piece.trim_end_matches('\r'));
            }
            row += 1;
        }
        if let Some(l) = lines.get_mut(row.saturating_sub(1)) {
            l.push(';');
        }
    }
    lines.join("\n")
}

/// The findings in one `.phs` page: `<?raw`, and the Rust in its tags as in a `.rs` (v2 MEDIUM-03).
pub fn audit_phs(file: &Path, src: &str) -> Vec<Finding> {
    let raw: Vec<&str> = src.lines().collect();
    let mut found: Vec<Finding> = raw
        .iter()
        .enumerate()
        .filter(|(_, l)| l.contains("<?raw"))
        .map(|(n, l)| Finding {
            file: file.to_path_buf(),
            line: n + 1,
            level: Level::Note,
            th: "<?raw: HTML ที่ไม่ถูก escape (ค่าต้องเป็น Html)",
            en: "<?raw: HTML not escaped (the value must be Html)",
            accepted: accepted_line(l) || (n > 0 && accepted_line(raw[n - 1])),
        })
        .collect();
    found.extend(audit_code(file, &phs_rust(src), src));
    found.sort_by_key(|f| f.line);
    found
}

/// A file phs writes from a `.phs` (its own Rust is audited there): by its name, the `.phs` beside
/// it, and phs's first line. By the name alone, a hand-written `x_page.rs` went unread (Fable's
/// review F-09).
fn written_by_phs(p: &Path, name: &str) -> bool {
    let first = std::fs::read_to_string(p).ok().and_then(|t| t.lines().next().map(str::to_string)).unwrap_or_default();
    if !first.starts_with("// Written by phs from ") {
        return false;
    }
    if name == "phs_site.rs" {
        return true;
    }
    let Some(stem) = name.strip_suffix("_page.rs").or_else(|| name.strip_suffix("_part.rs")) else { return false };
    p.with_file_name(format!("{stem}.phs")).is_file()
}

/// Every finding in the site at `root`, by file and line.
pub fn audit(root: &Path) -> Vec<Finding> {
    fn walk(dir: &Path, files: &mut Vec<PathBuf>) {
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        for e in rd.flatten() {
            let p = e.path();
            let name = e.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') || name == "target" || name == "public" || name == "data" {
                continue;
            }
            if p.is_dir() {
                walk(&p, files);
            } else if (name.ends_with(".rs") && !written_by_phs(&p, &name)) || name.ends_with(".phs") {
                files.push(p);
            }
        }
    }
    let mut files = Vec::new();
    walk(root, &mut files);
    files.sort();
    // test code, never in the program a server runs: the site's tests/ and benches/, files that
    // start #![cfg(test)], and the files of #[cfg(test)] mod x; (with what is below them)
    let mut tests: Vec<PathBuf> = vec![root.join("tests"), root.join("benches")];
    let mut sources = Vec::new();
    for f in &files {
        let Ok(src) = std::fs::read_to_string(f) else { continue };
        if f.extension().is_some_and(|e| e == "rs") {
            let code = code_only(&src);
            if match_at(&code.chars().collect::<Vec<_>>(), skip_ws(&code.chars().collect::<Vec<_>>(), 0), "# ! [ cfg ( test ) ]").is_some() {
                tests.push(f.clone());
            }
            let dir = match f.file_name().and_then(|n| n.to_str()) {
                Some("main.rs" | "lib.rs" | "mod.rs") => f.parent().map(Path::to_path_buf),
                _ => f.parent().zip(f.file_stem()).map(|(p, s)| p.join(s)),
            };
            if let Some(dir) = dir {
                for m in without_tests(&code).1 {
                    tests.push(dir.join(format!("{m}.rs")));
                    tests.push(dir.join(&m));
                }
            }
        }
        sources.push((f, src));
    }
    let mut found = Vec::new();
    for (f, src) in sources {
        if tests.iter().any(|t| f.starts_with(t)) {
            continue;
        }
        let rel = f.strip_prefix(root).unwrap_or(f);
        if f.extension().is_some_and(|e| e == "phs") {
            found.extend(audit_phs(rel, &src));
        } else {
            found.extend(audit_rs(rel, &src));
        }
    }
    let main = root.join("src").join("main.rs");
    if let Ok(src) = std::fs::read_to_string(&main) {
        // in code, not in a comment or a string (v3 PHS-MED-04)
        if !normalize(&code_only(&src)).contains("#![forbid(unsafe_code)]") {
            found.push(Finding {
                file: PathBuf::from("src").join("main.rs"),
                line: 1,
                level: Level::Warning,
                th: "ไม่มี #![forbid(unsafe_code)] บนสุดของ main.rs",
                en: "no #![forbid(unsafe_code)] at the top of main.rs",
                accepted: src.lines().any(accepted_line),
            });
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(src: &str) -> Vec<(usize, Level, bool)> {
        audit_rs(Path::new("x.rs"), src).iter().map(|f| (f.line, f.level, f.accepted)).collect()
    }

    #[test]
    fn strings_and_comments_are_not_code() {
        let c = code_only("let a = \"unsafe\"; // unsafe\n/* static mut */ let b = r#\"unsafe\"#; let c = 'u'; fn f<'a>() {}");
        assert!(!c.contains("unsafe") && !c.contains("static mut"), "{c}");
        assert!(c.contains("fn f<'a>()"), "a lifetime stays: {c}");
        assert_eq!(c.lines().count(), 2, "lines kept");
    }

    /// Fable's review F-09 (2026-12-13): each of these went unseen.
    #[test]
    fn what_it_was_blind_to() {
        let found = |src: &str| audit_rs(Path::new("x.rs"), src).iter().map(|f| f.level).collect::<Vec<_>>();
        assert!(found("fn f(c: char) -> bool { matches!(c, '\\''|'\"') } fn g() { unsafe { evil() } } const S: &str = \"\";").contains(&Level::Error), "an escaped quote hid unsafe");
        assert!(!found("use std::process as pr;\nuse pr::Command as K;\nfn f() { K::new(\"sh\"); }").is_empty(), "Command renamed");
        assert!(!found("let q = [\"SELECT * FROM t WHERE id = \", id].join(\"\");").is_empty(), "SQL joined");
        assert!(!found("write!(q, \"DELETE FROM t WHERE id = {}\", id)?;").is_empty(), "SQL written with write!");
        assert!(!found("include!(\"../elsewhere.rs\");").is_empty(), "include!");
        assert!(found("let h = Html::trusted(req.query(\"q\"));").contains(&Level::Warning), "trusted visitor's HTML");
        assert!(!found("#[path = \"/tmp/x.rs\"]\nmod x;").is_empty(), "#[path]");
        // a hand-written x_page.rs is read; one phs wrote, beside its .phs, is not
        let dir = std::env::temp_dir().join(format!("phs-audit-names-{}", std::process::id()));
        let _ = std::fs::create_dir_all(dir.join("pages"));
        std::fs::write(dir.join("pages").join("evil_page.rs"), "fn f() { unsafe { x() } }\n").unwrap();
        std::fs::write(dir.join("pages").join("good.phs"), "<p>hi</p>\n").unwrap();
        std::fs::write(dir.join("pages").join("good_page.rs"), "// Written by phs from pages/good.phs: do not edit\nfn f() { unsafe { x() } }\n").unwrap();
        let files: Vec<String> = audit(&dir).iter().filter(|f| f.level == Level::Error).map(|f| f.file.to_string_lossy().replace('\\', "/")).collect();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(files, ["pages/evil_page.rs"], "{files:?}");
    }

    #[test]
    fn what_it_finds() {
        assert_eq!(kinds("fn f() { unsafe { x() } }"), [(1, Level::Error, false)]);
        assert_eq!(kinds("static mut N: u32 = 0;"), [(1, Level::Error, false)]);
        assert_eq!(kinds("thread_local! { static A: u8 = 0; }"), [(1, Level::Warning, false)]);
        assert_eq!(kinds("static HITS: AtomicU64 = AtomicU64::new(0);"), [(1, Level::Warning, false)]);
        assert_eq!(kinds("static NAME: &str = \"ไผ่\";"), [], "a constant is fine");
        assert_eq!(kinds("let q = format!(\"SELECT * FROM t WHERE id = {id}\");"), [(1, Level::Warning, false)]);
        assert_eq!(kinds("let m = format!(\"{n} items selected\");"), [], "not SQL");
        assert_eq!(kinds("std::process::Command::new(\"sh\")"), [(1, Level::Warning, false)]);
        assert_eq!(kinds("pub const CSRF: bool = false;"), [(1, Level::Note, false)]);
        assert_eq!(kinds("let h = Html::trusted(x);"), [(1, Level::Note, false)]);
        assert_eq!(kinds("let s = \"unsafe static mut thread_local\"; // unsafe"), [], "only words in strings and comments");
        assert_eq!(kinds("fn unsafe_name() {}"), [], "part of a name");
    }

    #[test]
    fn statements_over_several_lines_are_seen_whole() {
        // the audit of 2026-12-12: one line at a time let these through
        assert_eq!(kinds("static\nmut N: u32 = 0;"), [(1, Level::Error, false)]);
        assert_eq!(kinds("let c = std::process::Command::\n    new(\"sh\");"), [(1, Level::Warning, false)]);
        assert_eq!(kinds("let q = format!(\n    \"SELECT * FROM u WHERE id = {x}\"\n);"), [(1, Level::Warning, false)]);
        assert_eq!(kinds("fn a() {\n    let x = 1;\n    unsafe {\n        y()\n    }\n}"), [(3, Level::Error, false)]);
    }

    #[test]
    fn an_acceptance_without_a_reason_is_none() {
        assert_eq!(kinds("static HITS: AtomicU64 = AtomicU64::new(0); // phs-audit: ok"), [(1, Level::Warning, false)]);
        assert_eq!(kinds("static HITS: AtomicU64 = AtomicU64::new(0); // phs-audit: ok -"), [(1, Level::Warning, false)]);
    }

    #[test]
    fn accepted_with_a_reason() {
        assert_eq!(kinds("// phs-audit: ok counter of visits, read only for the footer\nstatic HITS: AtomicU64 = AtomicU64::new(0);"), [(2, Level::Warning, true)]);
        assert_eq!(kinds("static HITS: AtomicU64 = AtomicU64::new(0); // phs-audit: ok visits"), [(1, Level::Warning, true)]);
    }

    #[test]
    fn pages_with_raw() {
        let f = audit_phs(Path::new("p.phs"), "<p>\n<?raw body ?>\n</p>");
        assert_eq!((f.len(), f[0].line, f[0].level), (1, 2, Level::Note));
    }

    #[test]
    fn the_rust_of_a_page_is_audited_and_its_acceptance_needs_a_reason() {
        // the audits of 2026-12-12 (v2 MEDIUM-03): `phs-audit: ok` alone accepted a <?raw, and the
        // Rust in a page's tags was not looked at
        assert!(!audit_phs(Path::new("p.phs"), "<?raw body ?> <!-- phs-audit: ok -->")[0].accepted);
        assert!(audit_phs(Path::new("p.phs"), "<?raw body ?> <!-- phs-audit: ok trusted markdown -->")[0].accepted);
        let f = audit_phs(Path::new("p.phs"), "<p><?= Html::trusted(x) ?></p>\n<p>\n<?phs if req.set_header(\"Content-Security-Policy\",\n \"default-src *\") { ?>x<?phs } ?></p>");
        let got: Vec<(usize, Level)> = f.iter().map(|f| (f.line, f.level)).collect();
        assert_eq!(got, [(1, Level::Note), (3, Level::Note)], "{f:?}");
        let f = audit_phs(Path::new("p.phs"), "<!-- phs-audit: ok shown as written by the editor -->\n<p><?= Html::trusted(x) ?></p>");
        assert!(f[0].accepted);
    }

    #[test]
    fn what_slipped_past_before() {
        // v3 PHS-MED-04: a reason at the end of one statement does not accept the next
        assert_eq!(kinds("static A: AtomicU64 = AtomicU64::new(0); // phs-audit: ok visits\nstatic B: Mutex<u8> = Mutex::new(0);"), [(1, Level::Warning, true), (2, Level::Warning, false)]);
        assert_eq!(kinds("let a = 1;\n// phs-audit: ok visits\nstatic B: Mutex<u8> = Mutex::new(0);"), [(3, Level::Warning, true)]);
        // br"..." and cr"..." have no escapes: what follows is code (v2 MEDIUM-03)
        assert_eq!(kinds("let x = br\"\\\"; unsafe { f() } let y = \"\";"), [(1, Level::Error, false)]);
        assert_eq!(kinds("let x = cr#\"\\\"#; static mut N: u8 = 0; let y = \"\";"), [(1, Level::Error, false)]);
        assert!(!code_only("let s = br#\"unsafe\"#; let c = cr\"static mut\"; let b = b\"unsafe\";").contains("unsafe"));
        // Command under another name; SQL that drops, or joined with +
        assert_eq!(kinds("use std::process::{Stdio, Command as Run};\nfn f() { Run::new(\"sh\"); }"), [(1, Level::Warning, false)]);
        assert_eq!(kinds("let q = format!(\"DROP TABLE {t}\");"), [(1, Level::Warning, false)]);
        assert_eq!(kinds("let q = \"SELECT * FROM u WHERE id = \".to_string() + &id;"), [(1, Level::Warning, false)]);
        assert_eq!(kinds("let mut q = String::new();\nq.push_str(\"delete from u where id = \");"), [(2, Level::Warning, false)]);
        assert_eq!(kinds("let n = a + b; // update the total\nlet s = \"items: \".to_string() + &n;"), [], "words in a comment, text that is not SQL");
    }

    /// Test code is never in the program a server runs: not read (shop-db's tests, 2026-12-13, were
    /// warned of SQL joined with `+` in an assert). What is less sure stays read.
    #[test]
    fn test_code_is_not_read() {
        assert_eq!(kinds("#[cfg(test)]\nmod tests {\n    fn f() { unsafe { x() } }\n}\nfn g() { unsafe { y() } }"), [(5, Level::Error, false)]);
        assert_eq!(kinds("#[cfg(test)]\n#[allow(dead_code)]\npub(crate) fn helper() { unsafe { x() } }"), []);
        assert_eq!(kinds("#[ cfg( test ) ] static M: Mutex<u8> = Mutex::new(0);\nstatic N: Mutex<u8> = Mutex::new(0);"), [(2, Level::Warning, false)]);
        assert_eq!(kinds("#[cfg(test)] const A: S = S { a: [1; 2] };\nfn g() { unsafe { y() } }"), [(2, Level::Error, false)]);
        assert_eq!(kinds("#[cfg(not(test))]\nfn f() { unsafe { x() } }"), [(2, Level::Error, false)], "not(test) runs");
        assert_eq!(kinds("#[cfg(any(test, feature = \"x\"))]\nfn f() { unsafe { x() } }"), [(2, Level::Error, false)], "any(test, ..) may run");
        assert_eq!(kinds("let s = \"#[cfg(test)]\"; unsafe { x() }"), [(1, Level::Error, false)], "in a string it is no attribute");
        assert_eq!(kinds("#[cfg(test)]\n#[path = \"t.rs\"]\nmod t;"), [(1, Level::Warning, false)], "#[path] is still seen");
        assert_eq!(without_tests("#[cfg(test)]\npub mod site_tests ;\n#[cfg(test)] mod inline { }").1, ["site_tests"]);

        let dir = std::env::temp_dir().join(format!("phs-audit-tests-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for d in ["src/site_tests", "src/more", "tests", "benches"] {
            std::fs::create_dir_all(dir.join(d)).unwrap();
        }
        let bad = "fn f() { unsafe { x() } }\n";
        let write = |f: &str, src: &str| std::fs::write(dir.join(f), src).unwrap();
        write("src/main.rs", "#![forbid(unsafe_code)]\nmod more;\n#[cfg(test)]\nmod site_tests;\nfn main() {}\n");
        write("src/site_tests.rs", bad);
        write("src/site_tests/deep.rs", bad);
        write("src/more.rs", "#[cfg(test)]\nmod t;\nmod u;\n");
        write("src/more/t.rs", bad);
        write("src/more/u.rs", bad);
        write("src/only_tests.rs", &format!("// tests\n#![cfg(test)]\n{bad}"));
        write("tests/x.rs", bad);
        write("benches/y.rs", bad);
        write("src/other.rs", bad);
        let mut files: Vec<String> = audit(&dir).iter().filter(|f| f.level == Level::Error).map(|f| f.file.to_string_lossy().replace('\\', "/")).collect();
        files.sort();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(files, ["src/more/u.rs", "src/other.rs"], "{files:?}");
    }

    #[test]
    fn forbid_unsafe_in_a_comment_is_none() {
        let dir = std::env::temp_dir().join(format!("phs-audit-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("src")).unwrap();
        let main = |src: &str| {
            std::fs::write(dir.join("src").join("main.rs"), src).unwrap();
            audit(&dir).into_iter().find(|f| f.en.contains("forbid")).map(|f| f.accepted)
        };
        assert_eq!(main("#![forbid(unsafe_code)]\nfn main() {}"), None);
        assert_eq!(main("// #![forbid(unsafe_code)]\nfn main() {}"), Some(false));
        assert_eq!(main("fn main() { let s = \"#![forbid(unsafe_code)]\"; }"), Some(false));
        assert_eq!(main("// phs-audit: ok\nfn main() {}"), Some(false), "no reason");
        assert_eq!(main("// phs-audit: ok built with a C library\nfn main() {}"), Some(true));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
