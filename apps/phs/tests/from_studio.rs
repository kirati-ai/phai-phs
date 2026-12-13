//! The manual's "เรียน Rust" lessons are Phai Studio's own (phai-studio/docs/help/rust-NN.html), taken
//! as they are (the owner, 2026-12-13: "เรียนรู้ rust จาก phai studio มาไว้ด้วย"): each becomes
//! `website/pages/manual/rust-NN.phs` on the manual's layout, and the menu's group "เรียน Rust" in
//! `website/src/manual.rs` lists them. With phai-studio beside phai-phs this test fails when Studio's
//! lessons have changed and the manual's have not; then
//!
//!     PHS_WRITE_LESSONS=1 cargo test -p phs-cli --test from_studio
//!
//! writes them again (and `cd website && sh build.sh` the HTML). Without phai-studio it says so and passes.

use std::path::{Path, PathBuf};

const MENU_START: &str = "    // เรียน Rust: written by apps/phs/tests/from_studio.rs from Phai Studio's lessons; do not edit here\n";
const MENU_END: &str = "    // end of เรียน Rust\n";

/// `s` as a Rust string literal, its Thai left as it is (`{:?}` writes Thai marks as `\u{e37}`).
fn quoted(s: &str) -> String {
    let mut q = String::from("\"");
    for c in s.chars() {
        match c {
            '"' | '\\' => {
                q.push('\\');
                q.push(c);
            }
            c if c.is_control() => q.push_str(&c.escape_default().to_string()),
            c => q.push(c),
        }
    }
    q.push('"');
    q
}

/// What is between `from` and the first `to` after it.
fn between<'a>(s: &'a str, from: &str, to: &str) -> Option<&'a str> {
    let a = s.find(from)? + from.len();
    let b = s[a..].find(to)? + a;
    Some(&s[a..b])
}

/// `s` without what runs from `from` to the first `to` after it (both included).
fn cut(s: &str, from: &str, to: &str) -> String {
    match s.find(from).and_then(|a| s[a..].find(to).map(|b| (a, a + b + to.len()))) {
        Some((a, b)) => format!("{}{}", &s[..a], s[b..].strip_prefix('\n').unwrap_or(&s[b..])),
        None => s.to_string(),
    }
}

/// One lesson of Studio as a page of the manual: its title (without the number) and the page.
fn lesson(n: usize, html: &str) -> Result<(String, String), String> {
    let main = between(html, "<main>", "</main>").ok_or(format!("rust-{n:02}.html: no <main>"))?;
    // Studio's own button to open the menu and its own previous/next: the manual's layout has both
    let main = cut(main, "<button class=\"nav-open\"", "</button>");
    let main = match main.rfind("<div class=\"pager\">") {
        Some(p) => main[..p].to_string(),
        None => main,
    };
    let h1 = between(&main, "<h1>", "</h1>").ok_or(format!("rust-{n:02}.html: no <h1>"))?.to_string();
    let title = h1.split_once(". ").map(|(_, t)| t.to_string()).unwrap_or_else(|| h1.clone());
    // a lesson's link to another lesson goes to the manual's page; anything else of Studio's would be
    // a link that leads nowhere here
    let mut body = main.trim().to_string();
    for k in 1..=99 {
        body = body.replace(&format!("href=\"rust-{k:02}.html\""), &format!("href=\"/manual/rust-{k:02}\""));
    }
    for (i, _) in body.match_indices("href=\"") {
        let to = &body[i + 6..];
        if !(to.starts_with("http") || to.starts_with('/') || to.starts_with('#')) {
            return Err(format!("rust-{n:02}.html: a link to Studio's own page ({}): give it a place in the manual", &to[..to.find('"').unwrap_or(0)]));
        }
    }
    // `<?` would be read as a tag of PHS: in a lesson it is only text
    let body = body.replace("<?", "&lt;?");
    let page = format!(
        "<?phs layout \"manual\" ?>\n<?phs let title = {}; ?>\n\
         <?# บทเรียนนี้มาจากคู่มือของสตูดิโอไผ่ (phai-studio/docs/help/rust-{n:02}.html): แก้ที่นั่น แล้วรัน PHS_WRITE_LESSONS=1 cargo test -p phs-cli --test from_studio ?>\n\
         {body}\n<p class=\"muted\">บทนี้มาจากบทเรียน Rust ในคู่มือของสตูดิโอไผ่ · Phai Studio</p>\n",
        quoted(&h1)
    );
    Ok((title, page))
}

/// The group of the menu for `titles`.
fn menu(titles: &[String]) -> String {
    let mut m = String::from(MENU_START);
    m.push_str("    Group {\n        name: \"เรียน Rust\",\n        items: &[\n");
    for (i, t) in titles.iter().enumerate() {
        m.push_str(&format!("            Item {{ href: \"/manual/rust-{:02}\", title: {}, icon: \"\", num: \"{}\" }},\n", i + 1, quoted(t), i + 1));
    }
    m.push_str("        ],\n    },\n");
    m.push_str(MENU_END);
    m
}

/// The lessons Studio has, in order: rust-01.html, rust-02.html... up to the first missing.
fn studio_lessons(help: &Path) -> Vec<String> {
    (1..=99).map_while(|n| std::fs::read_to_string(help.join(format!("rust-{n:02}.html"))).ok()).collect()
}

#[test]
fn the_rust_lessons_are_studio_s() {
    let here = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let help = here.join("../phai-studio/docs/help");
    let lessons = studio_lessons(&help);
    if lessons.is_empty() {
        eprintln!("phai-studio is not beside phai-phs: the manual's Rust lessons are not compared");
        return;
    }
    let manual = here.join("website");
    let write = std::env::var_os("PHS_WRITE_LESSONS").is_some();
    let mut titles = Vec::new();
    let mut behind = Vec::new();
    for (i, html) in lessons.iter().enumerate() {
        let n = i + 1;
        let (title, page) = lesson(n, html).unwrap();
        titles.push(title);
        let file = manual.join("pages/manual").join(format!("rust-{n:02}.phs"));
        if std::fs::read_to_string(&file).ok().as_deref().map(|s| s.replace("\r\n", "\n")) != Some(page.clone()) {
            if write {
                std::fs::write(&file, &page).unwrap();
            }
            behind.push(format!("rust-{n:02}.phs"));
        }
    }
    // a lesson Studio no longer has
    for n in lessons.len() + 1..=99 {
        let file = manual.join("pages/manual").join(format!("rust-{n:02}.phs"));
        if file.exists() {
            if write {
                std::fs::remove_file(&file).unwrap();
            }
            behind.push(format!("rust-{n:02}.phs (gone from Studio)"));
        }
    }
    let site = manual.join("src/manual.rs");
    let text = std::fs::read_to_string(&site).unwrap().replace("\r\n", "\n");
    let want = menu(&titles);
    let (a, b) = (text.find(MENU_START), text.find(MENU_END));
    let now = match (a, b) {
        (Some(a), Some(b)) if a < b => &text[a..b + MENU_END.len()],
        _ => panic!("website/src/manual.rs: the menu has no place for the lessons ({MENU_START:?} ... {MENU_END:?})"),
    };
    if now != want {
        if write {
            std::fs::write(&site, text.replacen(now, &want, 1)).unwrap();
        }
        behind.push("the menu in src/site.rs".into());
    }
    assert!(
        write || behind.is_empty(),
        "Phai Studio's Rust lessons have changed: {}\nwrite them again with `PHS_WRITE_LESSONS=1 cargo test -p phs-cli --test from_studio`, then `cd website && sh build.sh`",
        behind.join(", ")
    );
}

#[test]
fn a_lesson_becomes_a_page() {
    let html = "<nav>x</nav><main>\n<button class=\"nav-open\" type=\"button\"><svg></svg></button>\n<h1>3. เงื่อนไข</h1>\n<p>ดู <a href=\"rust-04.html\">บท 4</a> และ <a href=\"https://doc.rust-lang.org/\">หนังสือ</a> <code>&lt;?</code> <?x</p>\n<div class=\"pager\"><a href=\"rust-02.html\">←</a></div>\n</main>";
    let (title, page) = lesson(3, html).unwrap();
    assert_eq!(title, "เงื่อนไข");
    assert!(page.starts_with("<?phs layout \"manual\" ?>\n<?phs let title = \"3. เงื่อนไข\"; ?>\n"), "{page}");
    assert!(page.contains("href=\"/manual/rust-04\"") && !page.contains("nav-open") && !page.contains("pager"), "{page}");
    assert!(page.contains("&lt;?x") && !page.contains("<?x"), "a <? in a lesson is text: {page}");
    // a link to another page of Studio's is not carried over silently
    assert!(lesson(1, "<main><h1>1. ก</h1><a href=\"ctl-button.html\">x</a></main>").unwrap_err().contains("ctl-button.html"));
    assert_eq!(quoted("ก\"\\\nื่"), "\"ก\\\"\\\\\\nื่\"");
    assert!(menu(&["ก".into()]).contains("Item { href: \"/manual/rust-01\", title: \"ก\", icon: \"\", num: \"1\" }"));
}
