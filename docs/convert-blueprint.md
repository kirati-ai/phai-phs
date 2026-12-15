# แปลงโค้ดไผ่ · Phai Converter: blueprint

หน้านี้คือแบบของการแปลงภาษาอื่นเป็นภาษาไผ่ (PHS, Rust): ทำงานอย่างไร มีชิ้นอะไร ขั้นไหนเสร็จเมื่อไร วัดอย่างไร และทำอะไรต่อ.
docs/blueprint.md ข้อ 5.3 ชี้มาที่นี่. การตัดสินใจพร้อมวันที่อยู่ใน [decisions.md](decisions.md) ตัวเลขที่วัดได้และสถานะอยู่ใน [status.md](status.md) และ HANDOFF.md.
รหัสขั้นของหน้านี้ขึ้นต้นด้วย `PHS-ก` (ไม่ชนกับรหัสของ phai-os).

## 0. สรุปหน้าเดียว

- **เป้า:** คนที่อยากออกจาก PHP (ต่อไป TypeScript/Node, Python, C#...) ไม่ต้องเขียนเว็บใหม่: แปลงแล้วได้เว็บ phs ที่ขึ้น Phai Server ได้
  และเปิดเป็นโปรเจกต์ในสตูดิโอไผ่ทำต่อ.
- **หลัก:** ตัวแปลงแปลงให้ได้มากที่สุด ไม่ลองรันแทนคน; บรรทัดที่แปลงไม่ได้ถูกบอกและใส่คอมเมนต์ไว้ให้คนแก้เอง;
  ฟังก์ชันที่ runtime ยังไม่มี เราเขียนเพิ่มใน runtime.
- **ขอบเขต:** ตัวแปลงแปลงให้มากที่สุด บอกบรรทัดที่แปลงไม่ได้ เปิดโปรเจกต์ใน Studio; phs มีฟังก์ชันของ PHP ให้โค้ดที่แปลงแล้วรันได้.
  ค่าตั้งของแต่ละเว็บ (SMTP, key ของบริการภายนอก, config) เป็นของคนทำเว็บเอง ตัวแปลงไม่ตั้งให้.
- **ตัวพิสูจน์:** บัญชีไผ่ · Phai ERP ของจริง (PHP ล้วน + MySQL) ย้ายเป็น PHS + phai-sql ทั้งระบบ ตัวที่แปลงแล้วอยู่ใน repository ใหม่ `phai-erp`.

## 1. การตัดสินใจ

อยู่ใน [decisions.md](decisions.md) ส่วน "convert-blueprint" ผลที่เป็นแบบ:

- ตัวแปลงหนึ่งตัวต่อภาษา รายงานรูปเดียวกัน; หน้าแรกของหน้าต่างเลือกภาษาต้นทางได้ ("ให้โปรแกรมดูให้", PHP, TypeScript เมื่อมีตัวแปลง)
- **ฐานข้อมูล:** เลือกได้อย่างเดียวว่าใช้ฐานไหน: ฐานข้อมูลไผ่ (Phai SQL) หรือ MySQL / MariaDB; ไม่มีช่องเครื่อง ผู้ใช้ รหัส;
  เขียนลง `Cargo.toml` `[package.metadata.phs] database`
- **แปลงเสร็จ** เปิด `<ปลายทาง>/<ชื่อ>.phj` ในสตูดิโอไผ่ทันที; ไม่มีหน้าลองรัน; ไม่มี Studio ในเครื่อง บอก และมีปุ่มดาวน์โหลด Studio (phai-studio.monrak.net)
- **ทุกจุดที่แปลงไม่ได้:** บรรทัดในตาราง + คอมเมนต์ `/* ⚠ phs convert: ไฟล์:บรรทัด: เหตุ · โค้ด PHP */` ในโค้ดที่ได้
- **ตัวตรวจบอกเฉพาะที่แปลงไม่ได้จริง;** ทุกจุดที่เหลือคืองานของตัวแปลงหรือ runtime
- **ความรู้ของการแปลงเป็นข้อมูล:** ไฟล์ pattern (ข้อ 4) ใช้ร่วมกับตัวแปลงภาษาอื่น
- **หน้าต่างมีหน้าเดียว:** ฟอร์มของ Studio (`phai-studio/apps/studio/src/php_convert.phf`) ใช้ทั้งในเมนูของ Studio และใน `apps/phai-converter` (ข้อ 3)
- **HTTP และ TLS ของโค้ดที่แปลงแล้ว** อยู่บน phai-http และ phai-tls ของ phai-os (ข้อ 5)
- **ไม่ทำส่วนตั้งค่าของเว็บ** (เช่น SMTP); คำแนะนำการตั้ง SMTP อยู่ในคู่มือ

## 2. การแปลงหนึ่งครั้งเดินอย่างไร

1. **อ่าน** (`phs_convert::read_site`): ทุกไฟล์ PHP นอก `vendor/` (เลือกเอา vendor ได้), รู้ภาษาไทย TIS-620 แล้วอ่านเป็น UTF-8,
   รู้แพลตฟอร์ม (PHP ล้วน, Laravel, Yii, WordPress...), บรรทัด `#!` ของสคริปต์ข้ามอย่างที่ PHP CLI ข้าม (เลขบรรทัดคงเดิม).
2. **ตรวจ** (`lib.rs` `Look`): บอก **เฉพาะ** สิ่งที่ตัวแปลงเขียนไม่ได้ (`eval`, `$$name`, `create_function`, `get_defined_vars`,
   `parse_str` อาร์กิวเมนต์เดียว, `assert` กับสตริง, `compact` ที่ชื่อมาจากค่า, `extract` แบบอื่นนอกจาก OVERWRITE/SKIP).
   สิ่งที่เขียนและรันได้ไม่บอก: `include $file`, `new $class`, `->$p`, `->$m()`, `::$m()`, `global`, `call_user_func`.
   **กฎ:** ตัวตรวจกับตัวเขียนต้องตรงกัน; ตัวเขียนทำอะไรได้เพิ่ม ตัวตรวจเลิกบอกในการแก้ครั้งเดียวกัน (เทสต์ `what_is_hard_is_found`).
3. **เขียน** (`out.rs`, `code.rs`, `view.rs`): หน้าจอ (view) เป็น `.phs` ที่ทำได้; class, function และไฟล์ที่ทำงานเองเป็น Rust ใน
   `src/code/` (PHS-ก4) ลงทะเบียนกับ `phs::php::rt`; ไฟล์ค่าตั้ง (`config.php`) ไม่แปลง (มีรหัสผ่าน) phs อ่านตอนรัน.
4. **บอกจุดที่แปลงไม่ได้** สองที่: ตารางในหน้าต่าง (ไฟล์ บรรทัด เหตุ) และคอมเมนต์ในโค้ด Rust ตรงบรรทัดนั้น; `CONVERT.md` สรุปทั้งหมด
   พร้อมเวลาที่เสร็จและเวลาที่ใช้.
5. **เปิดในสตูดิโอไผ่**: โปรเจกต์ใหม่มี `.phj` เสมอ; ไม่มี Studio บอกที่ดาวน์โหลด.

**เขียนซ้ำได้:** โฟลเดอร์ปลายทางมี `.phs-convert`; view ที่หายไปเอา part ออก, ไฟล์ที่คนเพิ่มเองอยู่ต่อ; โฟลเดอร์ของคนอื่นหรือที่อยู่ในเว็บ PHP ไม่เขียน.

### 2.1 แพลตฟอร์มของ PHP

- `phs convert SRC DEST --platform NAME`; ไม่บอกก็ดูเอง (composer.json/composer.lock: `laravel/framework`,
  `codeigniter4/framework`, `symfony/framework-bundle`, `yiisoft/yii2`, `cakephp/cakephp`, `slim/slim`, `laminas/*`;
  ไฟล์ที่บอกตัว: `wp-config.php` + `wp-includes/` = WordPress, `system/core/CodeIgniter.php` = CodeIgniter 3, `artisan` = Laravel)
  แล้วบอกว่าเห็นเป็นอะไร ไม่แน่ใจก็ใช้ `pure` และบอก; หน้าต่างของตัวแปลงมีช่องเลือกแพลตฟอร์ม
- ส่วนที่ใช้ร่วม: ตัวอ่าน PHP 8, ตัวแปลงภาษา PHP เป็น Rust และฐานข้อมูล MySQL เป็น phai-sql เหมือนกันทุกแพลตฟอร์ม;
  **แต่ละแพลตฟอร์มเป็นชั้นของตัวเอง** (`platform/pure.rs`, `platform/laravel.rs`...): ทางเข้าเว็บ (router, `.htaccess`),
  แม่แบบ (PHP ล้วน, Blade, Twig), การคุยกับฐานข้อมูล (PDO/mysqli, Eloquent, Query Builder, `$wpdb`), request/session ของมัน
  เป็นของ phs; แพลตฟอร์มที่ยังไม่มีชั้นของมัน แปลงแบบ `pure` แล้วรายงานส่วนของ framework เป็นจุดต้องดู ไม่เงียบ
- **ลำดับ:** `pure` (บัญชีไผ่คือตัวพิสูจน์) และ `yii` (Yii 2: controller/action, view, ActiveRecord, `Yii::$app->request`) ก่อน;
  Laravel, CodeIgniter, Symfony, WordPress และตัวอื่น ทำเมื่อมีคนขอ (ตัวดูเองบอกชื่อได้ทุกตัว แล้วบอกว่ายังไม่มีชั้นของมัน)

### 2.2 ขั้น PHS-ก1 ถึง PHS-ก5 (PHP)

1. **PHS-ก1 ตัวอ่าน PHP 8** (`crates/phs-convert`: `lex.rs` คำ, `parse.rs` ไวยากรณ์ตามลำดับ operator ของ PHP, `ast.rs`, `platform.rs` ดูแพลตฟอร์ม)
   และคำสั่ง `phs convert SRC [--platform NAME] [--vendor]` ที่อ่านอย่างเดียวได้ (บอกแพลตฟอร์ม, ไฟล์ที่อ่านไม่ได้พร้อมบรรทัด, จุดที่ต้องให้คนดูพร้อมบรรทัด).
   อ่าน TIS-620 ได้, `$s{0}` ของ PHP 7, เพดานซ้อน 400 ชั้น (ลึกกว่านั้นบอก ไม่ล้ม) บน thread ของตัวเอง stack 64 MB.
   **เสร็จเมื่อ:** อ่านเว็บ PHP จริงได้ทุกไฟล์ (บัญชีไผ่, เว็บ Yii 2 รวม vendor)
2. **PHS-ก2 `phs convert-db SOURCE FILE.phdb [--time-zone +07:00] [--replace]`** (`crates/phs-convert-db`): SOURCE เป็นเซิร์ฟเวอร์
   (`mysql://user@host/db`, รหัสผ่านใน `PHS_DB_PASSWORD` เท่านั้น: ใส่ในที่อยู่ถูกปฏิเสธ) หรือ dump `.sql` (mysqldump, phpMyAdmin, TIS-620 ก็ได้).
   ไม่แปลภาษา SQL เอง: ให้ import ของ phai-sql ทำ (`phai_sql::server::import_mysql` แปลเหมือนเซิร์ฟเวอร์ MySQL ของ phai-sql)
   MySQL กับ phai-sql จึงตรงกันที่เดียว; คำของ MySQL ที่ phai-sql ยังไม่รับ ให้ phai-sql รับเอง ไม่แปลงทีละคำสั่งในตัวแปลง.
   จากเซิร์ฟเวอร์: อ่านใน snapshot เดียว (`START TRANSACTION WITH CONSISTENT SNAPSHOT`), ทีละแถว เขียนเป็นส่วนละ 8 MB ไม่เก็บทั้งตาราง,
   BLOB เป็น hex, BIT เป็นตัวเลข, TIMESTAMP อ่านและเขียนในเขตเวลาของไฟล์ ไม่ขยับ, คอลัมน์ generated ให้ phai-sql คำนวณเอง,
   view ซ้อน view ทำตามลำดับที่ได้, trigger หลังแถว, procedure / function / event (phai-sql ไม่มี) แสดงพร้อม code.
   เขียนข้าง ๆ เป็น `.part` ตั้งชื่อเมื่อครบ: พลาดกลางทางไม่เหลืออะไร; นับแถวทุกตารางในไฟล์เทียบที่อ่านมา ไม่ตรงจบด้วย 1.
   ตั้ง `PHS_DB_KEY` แล้วไฟล์เข้ารหัส (เหมือน db_key ของเว็บ). จากเซิร์ฟเวอร์บอกทุก 5 วินาทีว่าไปแล้วกี่แถวจากราวเท่าไร
   (TABLE_ROWS ของ MySQL) อีกราวเท่าไรและเสร็จราวกี่โมง; จาก dump บอกเมื่อจบ (phai-sql นำเข้าทั้งก้อนในธุรกรรมเดียว).
   **เสร็จเมื่อ:** ทุกค่าของฐานจริงเทียบกับ MySQL ทีละค่า (กรรมการแยก) ต่างกัน 0
3. **PHS-ก3 หน้าจอ (`views/*.php`) เป็น `.phs`:**
   - **ค่าแบบ PHP ใน Rust: `phs::php`** (ชั้นเข้ากันได้, ไม่พึ่งใคร): `Value` (null, bool, int, float, string, bytes, array เรียงตามที่ใส่,
     ฟังก์ชัน, object) ตามกฎของ PHP 8 (`==` กับ `===`, ค่าจริงเท็จ, ต่อข้อความ, เลขทศนิยมเป็นข้อความแบบ precision 14, `round`
     แบบ PHP), ฟังก์ชันของ PHP ที่หน้าใช้เป็น `f::ชื่อ(&[ค่า...])`; ส่งออกในหน้าด้วย `<?= ?>` (Display) และใน `<script>` เป็น JSON (ToJson)
   - **ทุก view เป็น part** `parts/<โฟลเดอร์>__<ชื่อ>.phs` (`views/accounting/bank-book.php` เป็น `accounting__bank-book`)
     รับ `$data` ทั้งก้อน (`Part = Value`) และตัวแปรที่ view อ่านเป็น `let` บนสุด (แบบ `extract`); `views/layouts/*.php` เป็น
     `layouts/*.phs` (`$content` เป็น `<?slot ?>`); `View::partial('x', [...])` เป็น `<?part "x" ... ?>`
   - **escape:** ตัวแปลงใช้ตัวอ่าน HTML ของ phs build เอง (`phs_compile::html::Tokenizer`) ค่าแต่ละตัวจึงเขียนตามที่ build จะรับ;
     `<?= e($x) ?>` เป็น `<?= x ?>` (ภาษาไผ่ escape ตามที่ค่าไปอยู่เอง); `json_encode` ใน `<script>` เป็น `<?= x ?>` (JSON);
     ค่าที่ PHP ส่งออกโดยไม่ escape เป็น `<?raw f::raw(...) ?>` ให้ได้เหมือนเดิมทุกตัวอักษร และบอก "จุดนี้ต้องดู" พร้อม code
     ถ้าไม่รู้ว่าค่านั้นปลอดภัย; ใน attribute ค่าที่ PHP escape แล้วอ่านกลับแล้ว escape ใหม่ (browser ได้ค่าเดียวกัน)
   - ที่ build ไม่รับ (ค่าใน `style=`, `on...=`, ชื่อ attribute จากตัวแปร, `<script src>` จากตัวแปร) view นั้นไม่เป็น `.phs` แต่รันผ่านโค้ด (PHS-ก4.4)
   - view ที่ทำงานเอง (ตั้งค่าซ้ำ, `$a['k'] =`, `.=`, `for`) รันผ่านโค้ด Rust ของ PHS-ก4
   **เสร็จเมื่อ:** `phs convert SRC --out DIR` เขียนเว็บ PHS ที่มี view ที่ทำได้เป็น `.phs` และ `phs build` ผ่าน
4. **PHS-ก4 class และ logic เป็น Rust:**
   1. **PHS-ก4.1 ตัวเขียน PHP เป็น Rust** (`code.rs`): ทุก function และ method เป็นฟังก์ชัน Rust บน `phs::php::Value`
      ที่คืน `Result<Value, Throw>` (`throw` เป็น `Err`, `try/catch/finally` ตามลำดับชั้นของ class); array เป็นค่าแบบ PHP
      (คัดลอกเมื่อเขียน), object เป็นตัวชี้ (`Value::Obj`), พารามิเตอร์ `&` เขียนคืนที่ของผู้เรียกหลังเรียก, ค่า static ของ class
      และ `global`/`static $x` อยู่ได้หนึ่งคำขอ (เหมือน PHP เริ่มใหม่ทุกคำขอ); ตาราง class ที่ตัวแปลงเขียนเอง (แม่ interface method
      ค่าคงที่ ค่าเริ่มของ property) และ Reflection ส่วนที่โปรแกรมใช้ รู้ได้ตั้งแต่ตอนแปลง. ตัวแปรทั้งหมดของฟังก์ชันเป็น `let mut` ข้างบน
      อ่านเป็นสำเนา; ใน `try` ใช้ `match` ที่เก็บ exception แล้วออกจาก block (ไม่ใช้ closure: `return` `break 2` ข้าม try ได้)
      **เสร็จเมื่อ:** `src/` ทั้งหมดเป็น Rust และ `phs build` ผ่าน ที่แปลงไม่ได้เป็นจุดต้องดู; โปรแกรม PHP ทดสอบ (`tests/php`) ที่แปลงแล้วพิมพ์เหมือน PHP 8.2 ทุกตัวอักษร
   2. **PHS-ก4.2 ฟังก์ชันของ PHP** ที่โปรแกรมใช้ ทีละตัว เทียบกับ PHP 8.2 (`crates/phs/src/php/`): regex (`re.rs`: backtracking
      ที่มีเพดานก้าวตามความยาวข้อความ ไม่ค้าง, `\p{Thai}`, lookbehind, group ชื่อ), `preg_*`, วันเวลาตามเขต, hash/bcrypt/`random_bytes`
      ผ่าน phai-crypto, base64, `pack`, iconv TIS-620, ไฟล์ในโฟลเดอร์ข้อมูลของเว็บ. ตัวแปลงถาม phs ว่ามีฟังก์ชันอะไรอยู่ที่ไหน
      (`f::rust_path`) ไม่มีรายชื่อของตัวเอง
   3. **PHS-ก4.3 ชั้น pure:** ทางเข้าของเว็บเองทำงาน (`public/index.php` → router ของมัน → controller → view) และ **phs เป็น PHP ให้มัน**
      ในชั้นเข้ากันได้ (ไม่เขียน router ของเว็บใหม่ด้วยมือ ซึ่งผิดได้):
      - **SAPI:** `$_SERVER` `$_GET` `$_POST` `$_COOKIE` `$_FILES` `$_REQUEST` จากคำขอของ phs, `php://input`, `header()`
        `http_response_code` `headers_sent` `setcookie`, output (`echo`/`ob_*`) เป็น byte ส่งเป็นคำตอบของ phs
      - **session:** `session_*`, `$_SESSION` เก็บเป็นไฟล์ `sess_<id>` แบบที่ PHP เก็บ (`serialize` ของ PHP, เขียนเอง) ในโฟลเดอร์ข้อมูลของเว็บ
      - **`require`/`include` ที่ชื่อมาจากค่า:** ตัวแปลงเขียนตารางไฟล์ PHP ของเว็บ (ที่อยู่เดิม → ฟังก์ชันของมัน); `config.php` ไม่แปลง:
        อ่านตอนรันด้วยตัวอ่านค่าของ PHP (`return` + array แบบ `var_export`)
      - **Reflection** เท่าที่โปรแกรมใช้ จากข้อมูลที่ตัวแปลงเขียนไว้; `RecursiveDirectoryIterator` เห็นไฟล์ PHP ที่แปลงแล้วตามที่อยู่เดิม
      - **PDO บน phs-db:** ไปที่ไฟล์ phai-sql จาก PHS-ก2 ผ่าน MySQL server ของ phai-sql ในโปรแกรมเดียวกัน (หรือ MySQL ตาม dsn)
      - **ทางเข้า:** ตัวแปลงเขียนหน้า `pages/` ที่รับทุกที่อยู่ (route `[...rest]`) แล้วรัน `public/index.php` ที่แปลงแล้ว
      **เสร็จเมื่อ:** login และ API ที่อ่านข้อมูลตอบเหมือน PHP ทุกไบต์บนข้อมูลเดียวกัน
   4. **PHS-ก4.4 view ที่ทำงานเอง:** เว็บที่มี front controller เขียน `views/` เป็นโค้ดด้วย (ส่วน `.phs` ของ PHS-ก3 ยังเขียนอยู่)
      ให้ `View::render` ของเว็บเอง (is_file, extract, require, ob_*) รันได้อย่าง PHP
   **PHS-ก4 เสร็จเมื่อ:** บัญชีไผ่ที่แปลงแล้ว รันด้วย `phs dev` บนไฟล์ phai-sql จาก PHS-ก2: เข้าระบบได้ เปิดหน้าในเมนูได้
5. **PHS-ก5 เทียบหน้าต่อหน้า:** ข้อมูลชุดเดียวกัน ขอหน้าเดียวกันจากของเดิม (PHP+MySQL) และของใหม่ (PHS+phai-sql) เทียบผลทีละหน้า
   ตัวเลขทางบัญชีทุกรายงานต้องตรงทุกสตางค์; tests/e2e เดิมของ ERP รันกับของใหม่; ฟังก์ชันที่หน้าพิมพ์และไฟล์ต้องใช้
   (`proc_open` และ stream ในชั้นเข้ากันได้, `ZipArchive` ตาม APPNOTE บน phai-gzip, `gz*`, openssl_* ของลายเซ็น, DOM + XPath + C14N)
   ได้ผลเท่า PHP 8.2 ทุกไบต์. ผลของบัญชีไผ่ที่แปลงแล้วอยู่ใน repository ใหม่ `phai-erp` (`D:\Project.Rust\phai-erp`) ไม่เขียนลงที่เก็บโค้ด PHP เดิมของบัญชีไผ่

## 3. ส่วนต่างๆ และที่อยู่

| ส่วน | ที่ | หน้าที่ |
|---|---|---|
| ตัวอ่าน PHP | `crates/phs-convert/src/lex.rs`, `parse.rs`, `ast.rs` | PHP 8.x ทั้งภาษา เขียนจากคู่มือ PHP |
| ตัวตรวจ | `crates/phs-convert/src/lib.rs` (`Look`, `HARD_CALLS`) | จุดที่แปลงไม่ได้ |
| ตัวเขียนโค้ด | `crates/phs-convert/src/code.rs` | PHP เป็น Rust บน `phs::php` |
| ตัวเขียนหน้าจอ | `crates/phs-convert/src/view.rs` | view เป็น `.phs` |
| ทั้งเว็บ | `crates/phs-convert/src/out.rs` | โฟลเดอร์ปลายทาง, `CONVERT.md`, `Cargo.toml`, `.phj` |
| ฐานข้อมูล | `crates/phs-convert-db` (`phs convert-db`, CLI) | ย้ายตารางและข้อมูลเข้า `.phdb` |
| runtime ของ PHP (ชั้นเข้ากันได้) | `crates/phs/src/php/` | ฟังก์ชันของ PHP ที่โค้ดที่แปลงแล้วเรียก เปิดเองรายเว็บ (blueprint.md ข้อ 5.3) |
| หน้าต่าง | ฟอร์มเดียวของ Studio `phai-studio/apps/studio/src/php_convert.phf`; `apps/phai-converter` เปิดฟอร์มนั้นเดี่ยว ๆ ไม่มีฟอร์มของตัวเอง | ตั้งค่า แปลง ดูจุด เปิด Studio |
| เทสต์เทียบ PHP | `crates/phs-convert/tests/run_php.rs`, `run_site.rs` | โปรแกรม PHP ต้องพิมพ์เหมือน PHP 8.2 ทุกตัวอักษร |

## 4. Pattern: "PHP เขียนแบบนี้ เราแปลงเป็นแบบนี้"

ทำไม: ทุกครั้งที่เจอรูปแบบใหม่ เราแก้ใน `code.rs` ซึ่งคนอื่นอ่านยาก; TypeScript จะมาอีก. เก็บความรู้เป็นข้อมูลที่ทุกภาษาใช้รูปเดียวกัน:

- `crates/phs-convert/patterns/php.json` (ต่อไป `typescript.json`), รายการละ:
  `id`, `when` (โค้ดต้นทางมีช่อง เช่น `curl_init($url)`), `then` (แปลงเป็น: โค้ดต้นทางที่ตัวแปลงรู้แล้ว หรือ Rust บน runtime),
  `why` (ไทยก่อน แล้วอังกฤษ), `example` (ต้นทาง + ผลที่ต้องได้).
- เทสต์แปลง `example` ของทุกรายการแล้วเทียบ; รายการที่ผิดทำให้เทสต์ไม่ผ่าน.
- เว็บแต่ละเว็บมี `phs-patterns.json` ของตัวเองข้างโค้ดได้ (ไม่ต้องแก้ตัวแปลง).
- จุดที่แปลงไม่ได้บอก "ยังไม่มี pattern" พร้อมร่างรายการให้; ในหน้าต่างมีปุ่มเพิ่ม pattern จากบรรทัดนั้น.

## 5. HTTP, TLS และ socket ของโค้ดที่แปลงแล้ว

Rust ไม่มี HTTP หรือ TLS ในไลบรารีมาตรฐาน และ crate ข้างนอก (libcurl ของ C, reqwest/ureq) ขัดกฎเขียนเองจากสเปก
ชั้นเข้ากันได้จึงทำ `curl_*`, `stream_socket_*` และ http stream บนชั้นล่างของไผ่ ซึ่งมีชุดเดียวที่ phai-os:

| ชิ้น | ที่อยู่ | ทำอะไร |
|---|---|---|
| **phai-tls** | phai-os `crates/phai-tls` | TLS 1.3 (RFC 8446) ฝั่งเรียก และ TLS 1.2 (RFC 5246) ฝั่งเรียกสำหรับเซิร์ฟเวอร์ที่ยังไม่มี 1.3: ECDHE กับ AEAD เท่านั้น, extended master secret (RFC 7627), กันการบังคับลดรุ่น (RFC 8446 4.1.3); ใบรับรอง X.509 (RFC 5280/6125: สาย, เวลา, CA, ลายเซ็น, ชื่อ); รากของเครื่อง (Windows ROOT store, Linux bundle, `PHAI_TLS_CA_FILE`); ตรวจการเพิกถอน: OCSP แนบมา → ถาม OCSP (RFC 6960) → CRL จำไว้ถึง nextUpdate, ถูกเพิกถอน = ปฏิเสธ, ถามไม่ได้ = ผ่าน (Soft, ตั้ง Hard ได้); ไม่มี TLS 1.1/1.0 (RFC 8996), ไม่มี RSA key transport และ CBC. ใบรองรับตาม phai-os `docs/cert/phai-tls.md` |
| **phai-http** | phai-os `crates/phai-http` | ฝั่งขอของ HTTP/1.1 ที่ curl ใช้ |
| curl | `crates/phs/src/php/net.rs` | `curl_init/setopt/setopt_array/exec/getinfo/error/errno/close/reset/version`: POST, header, chunked, gzip, redirect, timeout, multipart |
| socket | net.rs + proc.rs | `stream_socket_client` (tcp://, ssl://), `stream_socket_enable_crypto` (STARTTLS), `stream_set_timeout`; ใช้ fgets/fwrite/fclose ได้ |
| http stream | net.rs + file.rs | `stream_context_create`, `file_get_contents('http(s)://…', false, $ctx)`, `http_get_last_response_headers`, `opcache_invalidate` (false) |
| extension_loaded | text.rs | `curl`, `openssl` ตอบ true (โปรแกรมที่แปลงแล้วตรวจก่อนเรียก HTTP ภายนอก) |

ใบที่ถูกปฏิเสธ (หมดอายุ, ชื่อไม่ตรง, ออกเอง, รากไม่รู้จัก, ถูกเพิกถอน) บอกเหตุผลภาษาไทย และเป็น curl error 60 ให้โค้ดเดิม

## 6. "ถ้า..." ของการแปลง

| ถ้า | รับอย่างไร |
|---|---|
| เว็บใหญ่หลายหมื่นไฟล์ | อ่านทีละไฟล์ ไม่มีงานยกกำลังสองของจำนวนไฟล์; หน้าต่างวาดเฉพาะแถวที่เห็น; หยุดกลางทางได้ |
| ไฟล์ภาษาไทยแบบเก่า (TIS-620) | รู้และอ่านเป็น UTF-8 บอกในตาราง |
| ไฟล์อ่านไม่ได้ (PHP ผิด) | บอกบรรทัดและเหตุ ไฟล์อื่นแปลงต่อ |
| ไฟล์ขึ้นต้น `#!` หรือ `declare` ก่อน `use` | ข้าม `#!` อย่าง PHP CLI; ชื่อ `use` ใช้ได้ทั้ง namespace |
| หลาย namespace ในไฟล์เดียว | ใช้ชื่อของ namespace แรก และบอกเป็นจุดต้องดู |
| ไฟล์ค่าตั้งมีรหัสผ่าน | ไม่แปลง ไม่คัดลอก บอกใน CONVERT.md |
| ปลายทางมีไฟล์อยู่แล้ว | เขียนเฉพาะไฟล์ที่ phs เขียน ไฟล์อื่นอยู่เหมือนเดิม |
| ไม่มี phs หรือ Studio | บอกที่ที่ต้องวาง / ที่ดาวน์โหลด |
| PHP ผสม JavaScript ที่มี `<?php` ข้างใน | แปลงเป็น `<?= ?>` ที่ escape แบบ JS |
| ฐานข้อมูลใหญ่หลายล้านแถว | อ่านและเขียนทีละส่วน บอกเวลาที่เหลือ (PHS-ก2) |

## 7. วัดอย่างไร

- **เทสต์ของตัวแปลง:** `cargo test -p phs-convert` (lib; run_php และ run_site แปลงโปรแกรม PHP แล้วรันเทียบกับผลของ PHP 8.2).
- **เว็บจริง:** แปลงบัญชีไผ่ทั้งเว็บ นับจุดที่แปลงไม่ได้ และ e2e ของ ERP เทียบกับ PHP.
- **ตัวเลข** มาจากการรันบนโค้ดสุดท้าย พร้อมวันที่ จดใน status.md และ HANDOFF.md.

## 8. งานถัดไป เรียงตามลำดับ

1. Pattern JSON (ข้อ 4).
2. หน้าจอที่ยังไม่เป็น `.phs` (รันได้ผ่านโค้ด Rust) ให้เป็น `.phs` เพื่อให้ Studio แก้หน้าตาได้.
3. TypeScript/Node (blueprint.md 5.3): ตัวอ่าน TS จากสเปกของภาษา, runtime `phs::js`, ใช้รายงานและ pattern รูปเดียวกัน.
