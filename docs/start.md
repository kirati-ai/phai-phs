# เริ่มต้นใช้ภาษาไผ่ · PHS

ภาษาไผ่ (PHS) คือภาษาฝั่งเซิร์ฟเวอร์ที่เขียนง่ายแบบที่คุ้นเคย: หนึ่งไฟล์เป็นหนึ่งหน้า แต่ทุกหน้า compile เป็น Rust ก่อนขึ้นเว็บ
ความผิดจึงเจอตั้งแต่ build ค่าที่แสดงถูก escape ให้เสมอ และทุกฟอร์มมีตัวกัน CSRF ให้เอง

## 1. เว็บแรก

ต้องมี Rust (`cargo`) บนเครื่องที่เขียน เครื่องที่รันเว็บไม่ต้องมี

```
phs new ร้านของฉัน
cd ร้านของฉัน
phs dev
```

เปิด http://127.0.0.1:8080 แก้ `pages/index.phs` แล้วบันทึก เบราว์เซอร์รีเฟรชเอง

## 2. หน้า

`pages/shop.phs` คือ `/shop`, `pages/product/[id].phs` คือ `/product/42` (`req.param("id")`)

```html
<?phs layout "main" ?>
<?phs let title = "สินค้า"; ?>   <!-- let บนสุดของหน้า layout เห็นด้วย: <title><?= title ?></title> ใน layouts/main.phs -->
<h1><?= p.name ?></h1>
<p><?= baht(p.price) ?></p>
<?phs if p.stock > 0 { ?>
  <p>เหลือ <?= thai_digits(p.stock) ?> ชิ้น</p>
<?phs } else { ?>
  <p>หมด</p>
<?phs } ?>
<form method="post" action="?buy">
  <input name="qty" value="1"> <button>สั่ง</button>
</form>
```

| แท็ก | ทำอะไร |
|---|---|
| `<?= ค่า ?>` | แสดงค่า escape ตามที่ที่มันอยู่ (ข้อความ, attribute, URL, `<script>`) |
| `<?phs ... ?>` | `if`, `for`, `match`, `let` |
| `<?part "card" p ?>` | ใส่ `parts/card.phs` |
| `<?raw html ?>` | HTML ที่เชื่อได้ (ค่าที่เป็น `Html` เท่านั้น) |
| `<?# ... ?>` | หมายเหตุ ไม่ไปถึงเบราว์เซอร์ |

หน้าเขียน `fn`, `mut`, loop หรือ `?` ไม่ได้: งานคิดอยู่ใน `.rs` ของหน้า

## 3. โค้ดของหน้า (`pages/product/[id].rs`)

```rust
use crate::phs_site::prelude::*;

pub struct Page { pub p: Product }

pub fn load(req: &Request, db: &Db) -> Result<Page> {
    let id: i64 = req.param("id").parse().map_err(|_| not_found())?;
    Ok(Page { p: db.product(id)?.ok_or_else(not_found)? })
}

form! { pub struct Buy { qty: u32 } }

pub fn post_buy(req: &Request, db: &Db, f: Buy) -> Result<Reply> {
    // ฟอร์มผิด (qty ไม่ใช่ตัวเลข) หน้าเดิมกลับไปพร้อมข้อความ 422 เอง: req.form_error("qty")
    Ok(Reply::redirect("?ok"))
}
```

- `src/site.rs` มี `Db` และ `open_db()`: ฐานข้อมูลของเว็บ (phai-sql) หนึ่งตัวต่อ thread
- `pages/api/stock.rs` ที่มี `pub fn get` คือ API: `Reply::json(...)`
- session: `req.set_session("user", ...)`, `req.session("user")`, เข้าระบบแล้วเรียก `req.renew_session()`, ออก `req.end_session()`
- รหัสผ่าน: `phs::secure::hash_password` และ `verify_password`
- ไฟล์ที่ส่งมากับฟอร์ม (`enctype="multipart/form-data"`): `req.uploads()`, เก็บด้วย `save_to`

## 4. ขึ้นเว็บบน Linux

บนเครื่องที่เขียน:

```
phs pack --target x86_64-unknown-linux-musl
```

ได้ `target/ร้านของฉัน.phsa` ไฟล์เดียว (โปรแกรมของเว็บและ `public/`)

บนเครื่องที่รัน (Debian, Ubuntu, RHEL, Alpine, Phai Server):

```
sh install.sh                        # ครั้งแรก: phs, ผู้ใช้ phs, บริการ systemd หรือ OpenRC
cp ร้านของฉัน.phsa /var/lib/phs/sites/shop.phsa
cat > /etc/phs/sites/shop.toml <<EOF
listen = "127.0.0.1:9001"
fastcgi = true
EOF
```

`phs serve` เห็นแล้วเริ่มเว็บให้ คัดลอก `.phsa` ใหม่ทับเมื่อไรก็ได้: รุ่นใหม่ถูกลองก่อน ใช้ได้จึงสลับ คนที่ใช้อยู่ไม่หลุด
อัปเกรดตัว phs: `sh install.sh` ของชุดใหม่ `phs serve` ที่รันอยู่กลายเป็นตัวใหม่โดยเว็บไม่หยุด
หน้า nginx หรือ Apache ดู `packaging/nginx-phs.conf` และ `packaging/apache-phs.conf`

## 5. ปลอดภัยโดยไม่ต้องจำ

- ค่าทุกตัว escape ตามที่ ค่าที่วางในที่อันตราย (`onclick`, `style`, ชื่อแท็ก) build ไม่ผ่าน
- ทุก `<form method="post">` มี token กัน CSRF ใส่ให้และตรวจให้; API ที่ให้โปรแกรมอื่นส่งมาเขียน `pub const CSRF: bool = false;`
- cookie ของ session เป็น `HttpOnly` `SameSite=Lax`, `Secure` เมื่อมาทาง HTTPS
- URL ที่มี `..`, `\`, ตัวควบคุม ไม่ผ่าน; ไฟล์ใน `public/` ที่ขึ้นต้นด้วยจุดไม่ส่ง
- หน้าที่ panic ได้ 500 หน้าที่ค้างเกินเวลาถูกตัด เซิร์ฟเวอร์ไม่ล้ม

---

# Getting started (English)

`phs new my-shop`, `cd my-shop`, `phs dev`, open http://127.0.0.1:8080 and edit `pages/index.phs`.
Pages are `pages/*.phs` (HTML with `<?= value ?>` and `<?phs if/for/let ?>`), their code `pages/*.rs`
(`load`, `post_<action>`), the database in `src/site.rs`. `phs pack --target x86_64-unknown-linux-musl`
makes one `.phsa`; on the server `install.sh` sets up `phs serve`, and a `.phsa` in `/var/lib/phs/sites`
with a `/etc/phs/sites/<name>.toml` is served, swapped in without dropping anyone when replaced.
Values are escaped by place, every POST form carries a CSRF token, sessions are HttpOnly.
