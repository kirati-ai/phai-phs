use crate::phs_site::prelude::*;

pub struct Page;

pub fn load(_req: &Request, _db: &Db) -> Result<Page> {
    Ok(Page)
}

pub const HELLO: &str = r##"<?phs layout "main" ?>
<h1>สินค้าทั้งหมด <?= thai_digits(items.len()) ?> รายการ</h1>
<ul>
<?phs for p in items { ?>
  <li><a href="/product/<?= p.id ?>"><?= p.name ?></a> <?= baht(p.price) ?></li>
<?phs } ?>
</ul>"##;
