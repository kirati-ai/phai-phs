use super::*;

fn c(kind: Kind, id: &'static str, text: &'static str, class: &'static str, y: i32, on_click: &'static str) -> Control<'static> {
    Control { kind, id, text, bounds: [10, y, 200, 30], anchor: 0, class, image: "", font_size: 0, bold: false, on_click }
}

fn form() -> &'static Form<'static> {
    static CONTROLS: std::sync::OnceLock<Vec<Control<'static>>> = std::sync::OnceLock::new();
    static FORM: std::sync::OnceLock<Form<'static>> = std::sync::OnceLock::new();
    FORM.get_or_init(|| {
        let controls = CONTROLS.get_or_init(|| {
            vec![
                c(Kind::Label, "said", "", "", 0, ""),
                c(Kind::Edit, "name", "ชื่อ", "", 40, ""),
                c(Kind::Edit, "pin", "", "password", 80, ""),
                c(Kind::Check, "vip", "ลูกค้าประจำ", "", 120, ""),
                c(Kind::Combo, "kind", "ปลีก\nส่ง", "", 160, ""),
                c(Kind::Button, "save", "บันทึก", "primary", 200, "save_click"),
                c(Kind::Button, "secret", "ลับ", "", 240, "secret_click"),
                c(Kind::List, "grid", "", "", 280, ""),
            ]
        });
        Form { name: "Customer", title: "ลูกค้า", size: [400, 400], controls }
    })
}

fn post_req(target: &str, body: &str) -> Request {
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    let http = phai_http::Request {
        method: "POST".into(),
        target: target.into(),
        path: path.into(),
        query: query.into(),
        minor: 1,
        headers: vec![("host".into(), "localhost".into()), ("content-type".into(), "application/x-www-form-urlencoded".into())],
        body: body.as_bytes().to_vec(),
    };
    Request::new(http, path.to_string(), false)
}

#[derive(Default)]
struct Me {
    loads: usize,
    clicks: Vec<String>,
}

fn load(me: &mut Me, ui: &mut Ui) -> Result<()> {
    me.loads += 1;
    ui.show("secret", false);
    ui.table("grid", vec!["รหัส".into(), "ชื่อ".into()], vec![vec!["1".into(), "<ไผ่>".into()]]);
    Ok(())
}

/// The page on GET: the form as plain HTML, the token, the action keeping the query, the table.
#[test]
fn a_form_is_a_page() {
    let req = Request::get("/customer?id=5");
    let mut me = Me::default();
    let html = show(&req, form(), &mut me, load).unwrap();
    let h = html.as_str();
    assert!(h.contains("action=\"/customer?id=5&amp;form\""), "{h}");
    assert!(h.contains(&format!("name=\"_csrf\" value=\"{}\"", req.csrf())));
    assert!(h.contains("<table id=\"grid\"") && h.contains("&lt;ไผ่&gt;") && h.contains("<th scope=\"col\" dir=\"auto\">รหัส</th>"), "{h}");
    assert!(!h.contains("secret"), "hidden by load: not on the page");
    assert!(h.contains("value=\"save\""));
    assert_eq!(me.loads, 1);
    let thai = Request::get("/%E0%B8%A5%E0%B8%B9%E0%B8%81%E0%B8%84%E0%B9%89%E0%B8%B2");
    assert_eq!(action(&thai), "/%E0%B8%A5%E0%B8%B9%E0%B8%81%E0%B8%84%E0%B9%89%E0%B8%B2?form", "Thai in the address encoded");
    assert_eq!(here(&Request::get("/x?a=1&form&b=%26")), "/x?a=1&b=%26", "the action left out, the rest whole");
}

/// A button: typed words read, the method called once, back to the page (303) with its query;
/// a hidden button cannot be pressed; `go` sends elsewhere.
#[test]
fn a_button_posts_back() {
    let mut me = Me::default();
    let req = post_req("/customer?id=5&form", "_csrf=x&name=%E0%B9%84%E0%B8%9C%E0%B9%88&vip=on&kind=1&button=save");
    let mut seen = String::new();
    let r = post(&req, form(), &mut me, load, |me, ui, c| {
        me.clicks.push(c.on_click.to_string());
        seen = format!("{}|{}|{}", ui.text("name"), ui.checked("vip"), ui.chosen_text("kind").unwrap_or_default());
        ui.set_text("said", "บันทึกแล้ว");
        Ok(())
    })
    .unwrap();
    assert_eq!(seen, "ไผ่|true|ส่ง");
    assert_eq!(me.clicks, ["save_click"]);
    assert_eq!(r.status, 303);
    assert!(r.fields.iter().any(|(k, v)| k == "Location" && v == "/customer?id=5"), "{:?}", r.fields);
    let mut me = Me::default();
    post(&post_req("/customer?form", "button=secret"), form(), &mut me, load, |me, _, c| {
        me.clicks.push(c.id.into());
        Ok(())
    })
    .unwrap();
    assert!(me.clicks.is_empty(), "hidden: cannot be pressed");
    let r = post(&post_req("/customer?form", "button=save"), form(), &mut Me::default(), load, |_, ui, _| {
        ui.go("/รายการ");
        Ok(())
    })
    .unwrap();
    assert!(r.fields.iter().any(|(k, v)| k == "Location" && v == "/%E0%B8%A3%E0%B8%B2%E0%B8%A2%E0%B8%81%E0%B8%B2%E0%B8%A3"), "{:?}", r.fields);
    let e = post(&post_req("/customer?form", "button=save"), form(), &mut Me::default(), load, |_, _, _| Err("ผิด".into()));
    assert!(e.is_err(), "the method's error comes back");
}

/// What a button leaves for its page, read back: typed words, ticks (off too), the choice, words
/// the method set, what it hid; a password never; Thai, tabs and new lines whole.
#[test]
fn the_state_between_a_button_and_its_page() {
    let mut ui = Ui::new(form());
    load(&mut Me::default(), &mut ui).unwrap();
    ui.set_text("name", "ไผ่\tบ้าน\nสวน \\ ท่า");
    ui.set_text("pin", "1234");
    ui.set_checked("vip", false);
    ui.choose("kind", Some(1));
    ui.set_text("said", "บันทึกแล้ว");
    ui.show("save", false);
    ui.keep("grid.page", "3");
    let s = save(&ui);
    assert!(!s.contains("1234"), "a password is never kept");
    let saved = read_saved(&s).unwrap();
    let mut back = Ui::new(form());
    saved.kept_into(&mut back);
    assert_eq!(back.kept("grid.page"), Some("3"));
    load(&mut Me::default(), &mut back).unwrap();
    back.set_checked("vip", true);
    saved.over(&mut back);
    assert_eq!(back.text("name"), "ไผ่\tบ้าน\nสวน \\ ท่า");
    assert_eq!(back.text("pin"), "");
    assert!(!back.checked("vip"), "unticked stays unticked");
    assert_eq!(back.chosen("kind"), Some(1));
    assert_eq!(back.text("said"), "บันทึกแล้ว");
    assert!(!back.visible("save") && !back.visible("secret"));
    assert!(!back.enabled("grid"), "a table stays shown, not chosen in");
    assert!(read_saved("something else").is_none() && read_saved("").is_none());
    // too much typed: the long words are left, the rest kept
    let mut big = Ui::new(form());
    big.set_text("name", "ก".repeat(MAX_STATE));
    big.set_text("said", "เหลือ");
    let s = save(&big);
    assert!(s.len() < 4096 && s.contains("เหลือ"), "{}", s.len());
}

/// A table bound to the site's database, a page at a time; ‹ ก่อนหน้า and ถัดไป › under it, never
/// past either end; names quoted.
#[test]
fn a_table_bound_a_page_at_a_time() {
    let dir = std::env::temp_dir().join(format!("phs-form-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let db = phs_db::open_at(&format!("phai-sql:{}", dir.join("t.phdb").display())).unwrap();
    db.execute("CREATE TABLE \"ลูกค้า\" (id INTEGER PRIMARY KEY, name TEXT)", &[]).unwrap();
    db.transaction(|| {
        for i in 1..=45 {
            db.execute("INSERT INTO \"ลูกค้า\" VALUES (?, ?)", &[&i, &format!("คน {i}")])?;
        }
        Ok(())
    })
    .unwrap();
    let bind = |me: &mut Me, ui: &mut Ui| -> Result<()> {
        me.loads += 1;
        ui.bind_table("grid", &db, "ลูกค้า", &["id", "name"], &["id"], PER_PAGE)
    };
    let req = Request::get("/c");
    let h = show(&req, form(), &mut Me::default(), bind).unwrap();
    let h = h.as_str();
    assert!(h.contains("คน 1<") && h.contains("คน 20<") && !h.contains("คน 21<"), "{h}");
    assert!(h.contains("หน้า 1 จาก 3") && h.contains("value=\"grid:prev\" class=\"phai-button flat\" disabled"), "{h}");
    assert!(h.contains("name=\"k:grid.page\" value=\"1\""));
    let at = h.find("</table>").unwrap();
    assert!(h[at..].starts_with("</table>\n<nav class=\"phai-pager\""), "the pages right under the table");
    // ถัดไป: page 2; past the end: the last page
    let mut ui = Ui::new(form());
    ui.keep("grid.page", "2");
    bind(&mut Me::default(), &mut ui).unwrap();
    assert_eq!(ui.live.lists["grid"].rows[0].words, "21");
    ui.set_headings("grid", &["รหัส"]);
    let cols: Vec<&str> = ui.live.lists["grid"].columns.iter().map(|c| c.words.as_str()).collect();
    assert_eq!(cols, ["รหัส", "name"]);
    let r = post(&post_req("/c?form", "k:grid.page=2&button=grid:next"), form(), &mut Me::default(), bind, |_, _, _| Ok(())).unwrap();
    assert_eq!(r.status, 303);
    let mut ui = Ui::new(form());
    ui.keep("grid.page", "99");
    bind(&mut Me::default(), &mut ui).unwrap();
    assert_eq!((ui.kept("grid.page"), ui.live.lists["grid"].rows.len()), (Some("3"), 5));
    ui.keep("grid.page", "-1");
    bind(&mut Me::default(), &mut ui).unwrap();
    assert_eq!(ui.kept("grid.page"), Some("1"));
    assert_eq!(quote("MySQL", "a`b"), "`a``b`");
    assert_eq!(quote("SQL Server", "a]b"), "[a]]b]");
    assert_eq!(quote("PostgreSQL", "a\"b"), "\"a\"\"b\"");
    assert!(page_sql("SQL Server", "a", "[t]", "a", 20, 40).ends_with("OFFSET 40 ROWS FETCH NEXT 20 ROWS ONLY"));
    drop(db);
    let _ = std::fs::remove_dir_all(dir);
}

/// Fields kept on the page: at most MAX_KEPT, names short.
#[test]
fn kept_fields_bounded() {
    let mut ui = Ui::new(form());
    for i in 0..1000 {
        ui.keep(&format!("f{i}"), "x");
    }
    ui.keep(&"n".repeat(65), "x");
    ui.keep("", "x");
    assert_eq!(ui.kept.len(), MAX_KEPT);
    ui.keep("f0", "y");
    assert_eq!(ui.kept("f0"), Some("y"));
}
