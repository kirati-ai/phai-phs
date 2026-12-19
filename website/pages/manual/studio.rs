use crate::phs_site::prelude::*;

pub struct Page;

pub fn load(_req: &Request, _db: &Db) -> Result<Page> {
    Ok(Page)
}

pub const GREET: &str = r##"fn greet_click(&mut self, ui: &mut Ui, db: &Db, _sender: &Control) -> Result<()> {
    let name = ui.text("name").trim().to_string();
    if name.is_empty() {
        ui.set_text("said", "พิมพ์ชื่อก่อนนะ");
        return Ok(());
    }
    db.execute("INSERT INTO visitors (name) VALUES (?)", &[&name])?;
    ui.set_text("said", format!("สวัสดี {name}"));
    Ok(())
}"##;

pub const CLOSED: &str = r##"fn load(&mut self, ui: &mut Ui, _db: &Db) -> Result<()> {
    ui.allow("visitors", phs_form::Edits::NONE);
    Ok(())
}"##;
