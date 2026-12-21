# หน้าภาษาไผ่ `.phs`: สเปก (ร่าง 2026-12-10)

ภาษาไผ่ · PHS (Phai Hypertext Server) ทำให้ Rust ทำงานบนเว็บแบบที่ PHP ทำ คือหนึ่งไฟล์เป็นหนึ่งหน้า เซิร์ฟเวอร์สร้าง HTML ส่งไป
และแก้ไฟล์แล้วรีเฟรชก็เห็นผล ต่างจาก PHP ตรงที่ทุกหน้าถูก compile เป็น Rust ก่อนขึ้นเว็บ ความผิดจึงเจอตั้งแต่ build
และทำงานเร็วกว่ามาก

ที่มา: เจ้านาย 2026-12-10 ("ฉันอยากเอา rust ไปรันบนเว็บ เหมือน php") และสิ่งที่ตกลงกันวันนั้น:
แท็กต้องบอกชัดว่าเป็นโค้ด ไม่ใช่ `{...}` ลอย ๆ ("มันจะต้องมี tag <?= หรือ <?phs"), ไม่มี echo/print,
ฟังก์ชันเขียนใน `.rs` และหน้าจอแยกจากโค้ดเหมือนฟอร์ม `.phf` กับ `.rs` ของ Studio

> ชื่อ (เจ้านายรับ 2026-12-10): **ภาษาไผ่ · PHS (Phai Hypertext Server)** คำโปรย "ภาษาไผ่ พัฒนาด้วยภาษา Rust" (2026-12-12; เดิม "ภาษาไผ่ โดย รัสต์") แท็ก `<?phs` คือชื่อภาษา
> แบบ `<?php` ไฟล์หน้าเป็น `.phs` แบบ `.php` (ไฟล์คำแปลของฟอร์มใน Studio ที่เคยเป็น `x.en.phs` ย้ายไป `.pht`: blueprint ร-ข)

## 1. โครงของเว็บหนึ่งเว็บ

```
mysite/
  Cargo.toml          [package.metadata.phs]
  mysite.phj          ไฟล์โปรเจกต์ของ Studio
  pages/              ที่อยู่ของไฟล์คือที่อยู่ของหน้า
    index.phs  index.rs            /
    shop.phs   shop.rs             /shop
    product/[id].phs  [id].rs      /product/42      req.param("id")
    สินค้า.phs  สินค้า.rs            /สินค้า
    api/stock.rs                   /api/stock       ไม่มี .phs: คืน Reply::json
  parts/card.phs  card.rs          ส่วนที่ใช้ซ้ำ
  layouts/main.phs                 โครงของทุกหน้า
  public/                          css รูป ไฟล์ที่ส่งตรง
  src/site.rs                      ฟังก์ชันที่ทุกหน้าเห็น
```

`phs build` (ตัว compile `phs-compile` ไม่ต้องมี Studio) เขียน `<หน้า>_page.rs` จาก `.phs` ตอน build และ Studio เรียกตัวเดียวกัน (เหมือน `_ui.rs` ของฟอร์ม: ไม่แก้ในโค้ด)

ค่าตั้งของเว็บอยู่ใน `Cargo.toml` ใต้ `[package.metadata.phs]`: `title` ชื่อเว็บ, `database` ฐานข้อมูลที่ใช้, `signature`
บรรทัดของ PHS ท้ายทุกหน้า (ไม่บอกหรือ `true` คือมี เป็นค่าตั้งต้น, `false` คือไม่มีบนหน้าไหนเลย แล้ว `phs build` ใหม่; ค่าอื่น build ไม่ผ่าน)
และ `[package.metadata.phs.deploy]` ที่ที่เอาขึ้น (ข้อ 10)

```toml
[package.metadata.phs]
title = "ร้านไผ่"
signature = false   # ไม่ใส่บรรทัด "หน้านี้ PHS สร้างใน ..." ท้ายหน้า
```

## 2. แท็ก (7 แท็ก และแท็กภาษา 4 แท็ก)

| แท็ก | ทำอะไร |
|---|---|
| `<?= expr ?>` | แสดงค่า escape เสมอ ตามที่ที่ค่าไปอยู่ (ข้อ 5) |
| `<?raw expr ?>` | แสดง HTML ดิบ ค่าต้องเป็นชนิด `Html` เท่านั้น |
| `<?phs ... ?>` | คำสั่ง (ข้อ 3) |
| `<?part "card" expr ?>` | ใส่ `parts/card.phs` โดยส่งค่าให้ |
| `<?# ... ?>` | หมายเหตุ ไม่ถูกส่งไปเบราว์เซอร์ |
| `<?debug expr ?>` | แสดงค่าเฉพาะตอนรันจาก Studio; Publish ไม่ผ่านถ้ายังเหลืออยู่ |
| `<?slot ?>` | ใน layout เท่านั้น: ที่ที่เนื้อหาของหน้าลง |
| `<?sign ?>` | บรรทัดของ PHS ลงตรงนี้ (เช่นใน footer ของเว็บ ให้เข้ากับธีม) แทนท้ายหน้า; ไม่ใส่ก็ลงก่อน `</body>` เอง ลงครั้งเดียว; เว็บที่ตั้ง `signature = false` ไม่มีที่ไหนเลย |
| `<?t "ไทย" \| "English" ?>` | คำสั้นในภาษาของคำตอบ (คือ `<?= req.tr("ไทย", "English") ?>`) |
| `<?th ?> ... <?en ?> ... <?/lang ?>` | ส่วนยาวในแต่ละภาษา ซ้อนกันไม่ได้ ภาษาละครั้งต่อชุด |

เว็บสองภาษาอยู่ในไฟล์เดียว (เจ้านาย 2026-12-13: "1 ไฟล์ 1 หน้า"): ที่อยู่เดียวตอบได้ทั้งสองภาษา `req.lang()` เป็น `"en"` เมื่อ
ที่อยู่มี `?lang=en` (แล้วจำไว้ใน cookie `phs_lang` หนึ่งปี ทั้งเว็บเปลี่ยนตาม) หรือ cookie บอก ไม่อย่างนั้นเป็น `"th"`
ค่าอื่นทุกค่าเป็นไทย ไม่ error ปุ่มเปลี่ยนภาษา: `<a href="<?= req.lang_href("en") ?>">EN</a>` (หน้าเดิม query เดิม)

ข้อความนอกแท็กถูกส่งไปตามที่เขียน ไม่มี echo และ print: `<?=` คือทางเดียวที่แสดงค่า

## 3. คำสั่งใน `<?phs ?>`

เขียนแบบ Rust มีปีกกาเปิดปิด:

```html
<?phs layout "main" ?>
<?phs let title = t("ร้านค้า"); ?>

<?phs for p in products { ?> ... <?phs } ?>
<?phs for (i, p) in products.iter().enumerate() { ?> ... <?phs } ?>

<?phs if user.is_admin() { ?> ... <?phs } else if x { ?> ... <?phs } else { ?> ... <?phs } ?>
<?phs if let Some(c) = cart { ?> ... <?phs } ?>

<?phs match order.status { ?>
  <?phs Status::Paid => { ?>จ่ายแล้ว<?phs } ?>
  <?phs _ => { ?>รอจ่าย<?phs } ?>
<?phs } ?>
```

ไม่มีใน `.phs`: `fn`, `mut`, การเปลี่ยนค่า, `?`, `unsafe`, `loop`/`while`, macro (ยกเว้น `t!`), echo/print
และการใช้ `Db` (Studio ไม่ให้ build ผ่าน)

## 4. นิพจน์

ของ Rust: ฟิลด์ `p.name`, เมธอด `p.on_sale()`, ฟังก์ชัน `baht(x)`, ตัวดำเนินการ, ค่าคงที่, index `rows[0]`, `&`

มองเห็น: ฟิลด์ของ struct ที่ `load()` คืน, ฟังก์ชันใน `.rs` ของหน้า, ใน `src/site.rs`, และของที่มีมาให้
(`req`, `t`, `thai_date`, `baht`, เลขไทย)

เงิน: `baht(x)` (`1,234.50 บาท`) และ `money(x)` (`1,234.50`) เป็นแค่ค่าเริ่มต้นที่ใช้ได้ทันที ไม่ใช่กฎ
(เจ้านาย 2026-12-13: "เรื่องเงินบาท หรือเงินสกุลอื่นๆ เราแค่ estimate ให้เท่านั้น แล้วแต่ user จะแก้ไขเอง"): สกุลอื่นหรือรูปแบบอื่น
เขียนฟังก์ชันเองใน `src/site.rs` หรือ `.rs` ของหน้า ถ้าคืน `String` หรือ `&str` ก็เร็วเท่ากัน (`phs_put!` เขียนสตริงทางลัด).
ทั้งสองคืน `MoneyText` ที่ทำบน stack ใช้ได้อย่างสตริง (`<?= ?>`, `format!`, `.to_string()`, `==`, เมธอดของ `&str`;
`String::from(m)` เมื่อต้องการ `String`)

`BUILD` คือรุ่นของเว็บ (`phs::Build`) ที่ `phs build` เขียนลง `src/phs_site.rs`: `BUILD.id` คือ 12 ตัวแรกของ SHA-256
ของทุกไฟล์ที่เว็บทำจาก (pages, parts, layouts, src, public, Cargo.toml, Cargo.lock และรุ่นของ phs เอง ไม่รวมไฟล์ที่ phs
เขียน) ไฟล์เหมือนกันได้รหัสเดียวกันทุกเครื่อง แก้อะไรก็ได้รหัสใหม่; `BUILD.thai()` คือเวลาที่รหัสนี้ build ครั้งแรก
(`13 ธ.ค. 69 16:05` เวลาไทย), `BUILD.utc()` แบบ UTC เว็บเลือกเองว่าจะแสดงที่ไหน (`<?= BUILD.id ?>`) phs ไม่ใส่ลงในคำตอบเอง

## 5. escape ตามที่ที่ค่าไปอยู่

| ที่ | `<?=` ทำอะไร |
|---|---|
| ข้อความ | `& < > " '` เป็น entity |
| ค่าของ attribute | เหมือนข้อความ; attribute ไม่มีเครื่องหมายคำพูดไม่ยอม build |
| ต้น `href` `src` `action` `formaction` (ทั้งที่อยู่: `href="<?= url ?>"`) | เหมือนข้อความ และไม่ยอม `javascript:` `data:` `vbscript:` (ตอบเป็น `#`) |
| กลางที่อยู่ (`href="/search?q=<?= q ?>"`, `href="/p/<?= id ?>"`) | percent-encode ทุกตัวยกเว้น `A-Z a-z 0-9 - . _ ~` ค่าจึงเพิ่ม parameter หรือเปลี่ยน path ไม่ได้ (`a&admin=1` เป็น `a%26admin%3D1`); ที่อยู่ที่ประกอบเสร็จแล้วใน `.rs` วางไว้ต้น attribute |
| `on...="..."` | ไม่ยอม build |
| ใน `<script>` | เป็น JSON (`<` `>` `&` `'` backtick `$` `/` และ U+2028/2029 เป็น `\uXXXX`) เฉพาะในโค้ด: ในข้อความ, template, comment หรือ regex ของ JavaScript ไม่ยอม build; `<!--` ใน `<script>` ไม่ยอม build |
| `srcset` `imagesrcset`, `href` ของ `<base>` | ไม่ยอม build |
| ใน `<style>` | ไม่ยอม build |
| ชื่อแท็กหรือชื่อ attribute | ไม่ยอม build |

`Html` มาได้จาก `Html::trusted(...)` ใน `.rs` เท่านั้น (ตั้งใจ และค้นเจอง่าย) หรือจากส่วนที่ `.phs` สร้าง

`<?= ?>` ในข้อความและใน attribute ถูกเขียนเป็น `phs_put!(out, (ค่า))`: จำนวนเต็มและสตริงไปทางสั้นที่ไม่ผ่าน `core::fmt` ค่าชนิดอื่นผ่าน
`Display` ทางเลือกถูกกำหนดตอน compile จากชนิดของค่า ไบต์ที่ออกเหมือนกันทุกทาง (หน้าที่ build ด้วย phs รุ่นก่อนเขียน `out.value(&(ค่า))` ยังใช้ได้)

## 6. `.rs` ของหน้า

```rust
pub struct Page { pub user: User, pub products: Vec<Product> }

pub fn load(req: &Request, db: &Db) -> Result<Page> { ... }

// <form method="post" action="?buy">
pub fn post_buy(req: &Request, db: &Db, f: BuyForm) -> Result<Reply> {
    ...
    Ok(Reply::redirect("/cart"))
}
```

- ทุก `<form method="post">` ได้ token กัน CSRF ใส่ให้และตรวจให้
- `BuyForm` แปลงชนิดให้; กรอกผิดชนิดกลับมาหน้าเดิมพร้อมบอกช่องที่ผิด
- `Reply::html`, `json`, `file`, `csv`, `redirect`, `not_found`, `status`
- `Reply::file("rel/path")` ส่งไฟล์ใต้โฟลเดอร์ของเว็บเท่านั้น (`..`, path เต็ม, link ออกนอก, ส่วนที่ขึ้นต้นด้วยจุด: 404); `Reply::data_file` ใต้ `$PHS_DATA`; `Reply::file_anywhere` ที่ไหนก็ได้ ตั้งใจเท่านั้น (`phs audit` เตือน)
- หน้าเรียก `open_db` ไม่ได้ (เหมือน `Db`): ดึงข้อมูลใน `load()`

## 7. layout และ part

```html
<!-- layouts/main.phs -->
<!DOCTYPE html>
<html lang="th"><head><title><?= title ?> · ร้านไผ่</title></head>
<body><nav>...</nav><?slot ?><footer>...</footer></body></html>
```

`let` ที่อยู่บนสุดของหน้า (ก่อนเนื้อหาอื่น ไม่อยู่ใน `if` หรือ `for`) layout เห็นด้วย: `<?phs let title = "สินค้า"; ?>` ในหน้า
คือ `<?= title ?>` ใน `<title>` ของ layout; หน้าที่ไม่ได้ตั้งชื่อที่ layout ใช้ build ไม่ผ่าน: error ชี้บรรทัดใน layout และบอกไฟล์ของหน้า (`layouts/main.phs:6:12 (phs: pages/index_page.rs ...)`)

part รับค่าเป็น struct ของตัวเอง ประกาศใน `parts/card.rs`

## 8. "ถ้า..." ที่สเปกนี้ต้องรับ

- บรรทัดที่มีแต่ `<?phs ... ?>`: ตัดทั้งบรรทัด HTML ที่ได้ไม่มีบรรทัดว่างเกลื่อน
- `>` `=>` `->` ในโค้ด: อ่านจนเจอ `?>` จึงไม่หลุด; `?>` ในข้อความของโค้ดเขียน `"?\x3e"`
- ปีกกาไม่ครบคู่ หรือแท็ก HTML เปิดใน `if` ปิดนอก `if`: บอกไฟล์และบรรทัดใน `.phs`
- error ของ compiler ชี้กลับมาบรรทัดใน `.phs` / `.rs` ที่คนเขียน ไม่ใช่ไฟล์ที่ Studio เขียน
- หน้า 10,000 แถว: ส่งออกทีละส่วน ไม่สร้างทั้งหน้าในหน่วยความจำก่อน
- ฟังก์ชันที่ `.phs` เรียก panic: หน้านั้นตอบ 500 หน้าอื่นทำงานต่อ; รันจาก Studio บอกฟังก์ชันและบรรทัด
- ลูปที่เรียก SQL ทีละแถว: ทำไม่ได้ เพราะ `.phs` ไม่เห็น `Db`
- URL ภาษาไทย, `%E0%B8...`, `../`, `//`, `\`: ถอดรหัสครั้งเดียว และไม่ออกนอก `pages/` `public/`
- ชื่อไฟล์ซ้ำที่ต่างแค่ตัวใหญ่เล็ก (Windows ไม่แยก Linux แยก): Studio เตือนตอน build
- `[id].phs` กับ `new.phs` ในโฟลเดอร์เดียวกัน: ชื่อตรงชนะเสมอ
- `<?part` ใส่ได้แค่ชื่อของไฟล์ใน `parts/` ไม่รับ path เต็ม `..` หรือ `/` (บทเรียนจาก include ของ sailfish ที่เดินออกนอกโฟลเดอร์ได้)

## 9. ระยะ

| ระยะ | อะไร |
|---|---|
| ร1 | เซิร์ฟเวอร์ HTTP/1.1 คือ `phai-http` ของ phai-os (blueprint ร-ค), แปลง `.phs` เป็น Rust, หน้าตามไฟล์, layout, part, escape ข้อ 5, Studio: โปรเจกต์ "เว็บไซต์ไผ่" Run แล้วรีเฟรชเอง |
| ร2 | ฟอร์ม `.phf` บนเซิร์ฟเวอร์: ส่งเป็น HTML ใช้ CSS ของธีม event กลับมาที่ `.rs` เดิม |
| ร3 | session, login, CSRF, อัปโหลด, phai-sql ในโปรแกรมเดียว, Publish ขึ้น Phai Server เป็น service |
| ร4 | หลายเว็บบนเซิร์ฟเวอร์เดียว แต่ละเว็บเป็น WASM ที่วางแล้วใช้ได้เลย ตัวรัน WASM เขียนจากสเปกเอง |

## 10. เอาขึ้นเซิร์ฟเวอร์ในคำสั่งเดียว: `phs deploy`

ใน `Cargo.toml` ของเว็บ (กุญแจอยู่ในโฟลเดอร์บ้าน ไม่อยู่ในที่เก็บโค้ด):

```toml
[package.metadata.phs.deploy]
to = "ubuntu@203.0.113.7"          # เซิร์ฟเวอร์ แบบที่ ssh รับ (ต้องมี)
identity = "~/.ssh/server_key"     # กุญแจ ssh (ไม่มีก็ได้)
sign = "~/.phs/shop.key"           # กุญแจลงนาม (phs key new)
site = "shop"                      # ชื่อเว็บบนเซิร์ฟเวอร์ (/etc/phs/sites/shop.toml) ไม่ใส่ = ชื่อ package
# port = 22, target = "x86_64-unknown-linux-musl", sudo = true
```

`phs deploy` build, ห่อ, ลงนาม แล้วส่งไฟล์ทาง ssh ให้ `phs put SITE -` บนเซิร์ฟเวอร์ (ไม่มีไฟล์พักใน /tmp, ssh ไม่ถามรหัสผ่าน:
ใช้กุญแจเท่านั้น, sudo ใช้ `-n`) `phs put` ตรวจไฟล์แบบเดียวกับ `phs serve` (เป็นของเว็บนี้ ลงนามเมื่อเครื่องมีกุญแจ ไม่เกิน 4 GiB)
วางแทนในครั้งเดียว (rename) แล้วรอจน phs serve ตรวจทุกหน้าแล้วสลับ (ออก 0) หรือปฏิเสธ (ออก 1 พร้อมเหตุผล เช่นหน้าที่ตอบ 500)
นานสุด 180 วินาที `phs deploy --dry-run` ห่อแล้วบอกคำสั่ง ssh ที่จะใช้ ไม่ส่ง

เครื่องที่เขียนเองก็มี phs serve ได้ (Windows ด้วย): `[package.metadata.phs.deploy.local]` กับ `config = "โฟลเดอร์ตั้งค่าของ phs serve"`
แทน `to` แล้ว `phs deploy --to local` (ไม่ผ่าน ssh, ห่อสำหรับเครื่องนี้) ใต้ Apache: `CustomLog "|phs.exe serve --config DIR --until-stdin-closes" "%h"`
เว็บเริ่มและหยุดพร้อม Apache รุ่นใหม่สลับเองโดยไม่ต้อง restart Apache (เจ้านาย 2026-12-13: "restart Apache นี่แหละปัญหา")
phs serve หนึ่งตัวต่อโฟลเดอร์ state (ล็อก `run/.engine`): ตัวที่สองถูกปฏิเสธ หรือถ้า `--until-stdin-closes` (Apache บน Windows เปิดสองครั้ง)
รอจนตัวแรกหยุดหรือท่อปิด

`phs deploy --to local --watch` เฝ้าเว็บ: บันทึกแล้วรุ่นใหม่ขึ้นเอง (เจ้านาย 2026-12-13: "แบบที่เปลี่ยน version แล้วมัน restart ตัวเอง")
ดูรหัสรุ่นเว็บทุกวินาที เมื่อเปลี่ยนแล้วนิ่ง 1.5 วินาทีก็ build ลงนาม วาง และรอผล รุ่นที่ build ไม่ผ่านหรือมีหน้าพังไม่ขึ้น บอกไฟล์และบรรทัด
รุ่นเดิมรันต่อ ใช้ได้กับเครื่องนี้เท่านั้น (`config`) เว็บจริงขึ้นเมื่อคนสั่ง `phs deploy`

รหัสรุ่นเว็บ (BUILD) นับทุกอย่างที่โปรแกรมทำมาจาก: ไฟล์ในโฟลเดอร์ ไฟล์ที่โค้ดของเว็บ `include_str!` / `include_bytes!` จากนอกโฟลเดอร์
และ crate ที่ใช้ผ่าน `path =` (กับ crate ที่มันใช้ต่อ ไม่นับ dev-dependencies) ชื่อตามที่เขียน รหัสจึงเหมือนกันทุกเครื่อง

## 11. ทุกคำตอบบอกเวลาของตัวเอง: `Server-Timing`

ทุกคำตอบของ phs (หน้า ไฟล์ใน public/ หน้าที่ไม่พบ ทั้ง HTTP ของ phs เองและ FastCGI) มี header
`Server-Timing: phs;dur=0.213` คือมิลลิวินาทีทศนิยมสามตำแหน่ง นับจากที่คำขออ่านครบ (หัวและเนื้อ) ถึงตอนเขียนหัวคำตอบ
(W3C Server Timing) หน้าที่สร้างเสร็จก่อนส่ง (ไม่เกิน 32 KB) จึงได้เวลาทั้งหน้า หน้าที่ยาวกว่านั้นได้เวลาถึงชิ้นแรก

- ดูได้ในเครื่องมือของเบราว์เซอร์ (Network > Timing) ทุกคนตรวจเองได้
- script ของเว็บเดียวกันอ่านได้: `performance.getEntriesByType("navigation")[0].serverTiming` หรือ
  `response.headers.get("server-timing")` ของ `fetch` (เว็บนี้: `website/public/speed.js` ท้ายทุกหน้า และหน้า /speed)
- บอกแค่เวลา ไม่บอกอะไรของหน้าเลย (เวลาก็วัดจากภายนอกได้อยู่แล้ว); หน้าที่ใส่ `Server-Timing` ของตัวเองเพิ่มได้ ส่งไปทั้งสองตัว

