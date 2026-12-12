use crate::phs_site::prelude::*;

pub struct Page;

pub fn load(_req: &Request, _db: &Db) -> Result<Page> {
    Ok(Page)
}

pub const PHP: &str = r##"<?php
$items = $pdo->query("SELECT id, name, price FROM product")->fetchAll();
?>
<h1>สินค้า <?= count($items) ?> รายการ</h1>
<?php foreach ($items as $p): ?>
  <a href="/product.php?id=<?= $p['id'] ?>"><?= htmlspecialchars($p['name']) ?></a>
<?php endforeach; ?>"##;

pub const PHS: &str = include_str!("../examples/shop/pages/index.phs");
