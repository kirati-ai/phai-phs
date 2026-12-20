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
   แล้วเปลี่ยนตาม pattern (ข้อ 4) ก่อนตรวจและเขียน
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
- **ลำดับ:** `pure` ก่อน (บัญชีไผ่คือตัวพิสูจน์) แล้ว framework ตามข้อ 9; `Platform::ready()` เป็นจริงเฉพาะแพลตฟอร์มที่ชั้นของมันผ่านเงื่อนไข "เสร็จเมื่อ" แล้ว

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
| Pattern | `crates/phs-convert/src/patterns.rs`, `patterns/php.json` | เปลี่ยนโค้ดตาม pattern ก่อนตรวจและก่อนเขียน (ข้อ 4) |
| ตัวเขียนโค้ด | `crates/phs-convert/src/code.rs` | PHP เป็น Rust บน `phs::php` |
| ตัวเขียนหน้าจอ | `crates/phs-convert/src/view.rs` | view เป็น `.phs` |
| ทั้งเว็บ | `crates/phs-convert/src/out.rs` | โฟลเดอร์ปลายทาง, `CONVERT.md`, `Cargo.toml`, `.phj` |
| ฐานข้อมูล | `crates/phs-convert-db` (`phs convert-db`, CLI) | ย้ายตารางและข้อมูลเข้า `.phdb` |
| runtime ของ PHP (ชั้นเข้ากันได้) | `crates/phs/src/php/` | ฟังก์ชันของ PHP ที่โค้ดที่แปลงแล้วเรียก เปิดเองรายเว็บ (blueprint.md ข้อ 5.3) |
| หน้าต่าง | ฟอร์มเดียวของ Studio `phai-studio/apps/studio/src/php_convert.phf`; `apps/phai-converter` เปิดฟอร์มนั้นเดี่ยว ๆ ไม่มีฟอร์มของตัวเอง | ตั้งค่า แปลง ดูจุด เปิด Studio |
| เทสต์เทียบ PHP | `crates/phs-convert/tests/run_php.rs`, `run_site.rs` | โปรแกรม PHP ต้องพิมพ์เหมือน PHP 8.2 ทุกตัวอักษร |

## 4. Pattern: "PHP เขียนแบบนี้ เราแปลงเป็นแบบนี้"

ความรู้ของการแปลงเก็บเป็นข้อมูล ไม่ใช่กรณีเพิ่มใน `code.rs` ทีละอย่าง: คนอ่านได้ เว็บเพิ่มเองได้ และภาษาอื่น (TypeScript) ใช้รูปเดียวกัน

- **ไฟล์:** `crates/phs-convert/patterns/php.json` (ของภาษา), `patterns/yii.json`, `laravel.json`, `codeigniter.json` (ของ framework
  ที่ตัวแปลงรู้ว่าเว็บใช้ ข้อ 2.1) ฝังในโปรแกรมทั้งหมด และ `phs-patterns.json` ที่หัวของเว็บ (ของเว็บเอง ไม่ต้องแก้ตัวแปลง).
  ลำดับ: ของเว็บ, ของ framework, ของภาษา รายการแรกที่ตรงได้ใช้. WordPress, Drupal, Joomla ไม่มีไฟล์ของมัน: ย้ายเนื้อหา
  ไม่แปลงโค้ด (ข้อ 9). รูป: `{ "language": "php", "about": "...", "patterns": [ ... ] }` รายการละ
  `id`, `when` (สิ่งที่เว็บเขียน: เรียกฟังก์ชัน, `new X()`, `X::m()`, `->m()` หรืออ่าน `->property` ทั้งสายเช่น
  `Yii::$app->request->isPost`), `then` (PHP ที่ phs มี), `why` (ไทยก่อน แล้วอังกฤษ),
  `example` (`php`: คำสั่งใน `function main()`, `out`: สิ่งที่ PHP รุ่นที่ยังมีฟังก์ชันนั้นพิมพ์)
- **ช่อง:** `$ชื่อ` ใน `when` รับโค้ดใดก็ได้ของเว็บตรงนั้น (ชื่อซ้ำต้องเป็นโค้ดเดียวกัน), `...$ชื่อ` คืออาร์กิวเมนต์ที่เหลือ (ตัวสุดท้ายเท่านั้น
  ใน `then` เขียน `...$ชื่อ`) ชื่อฟังก์ชันไม่สนตัวพิมพ์และ `\` นำหน้า; อาร์กิวเมนต์แบบมีชื่อหรือ `...` ของเว็บไม่จับ (ไม่เดาว่าเป็นช่องไหน).
  `$this` และชื่อของ static property (`$app` ใน `Yii::$app`) ใน `when` เป็นอย่างที่เขียน ไม่ใช่ช่อง. ใน `then`: superglobal
  (`$GLOBALS`, `$_SESSION`...) ใช้ได้ตามที่เป็น (mysql_* เก็บการเชื่อมต่อใน `$GLOBALS`), ตัวแปร `$__ชื่อ` เป็นของ `then` เอง
  (พารามิเตอร์หรือตัวแปรของ closure ที่ต้องมีคำสั่ง เช่น `unset`)
- **ทำงานที่ไหน:** `patterns.rs` เปลี่ยนต้นไม้ของโค้ดหลังอ่าน ก่อนตัวตรวจ (`read_site`) และก่อนตัวเขียน (`write_site`) ด้วยรายการเดียวกัน
  ทั้งสองจึงเห็นตรงกัน; เดินจากบนลงล่างครั้งเดียว โค้ดที่ pattern เขียนไม่ถูกจับซ้ำ (ไม่วน) ส่วนโค้ดของเว็บในช่องถูกจับต่อ;
  หา pattern ด้วยชื่อที่เรียก ไม่ลองทีละรายการ
- **ที่ถูกเขียนลงไม่ถูกแทน:** เป้าของ `=`, `isset`, `unset` เป็นที่เก็บ pattern ของ property จึงไม่แทนตัวมัน (ค่าเขียนลงไม่ได้)
  แทนได้เฉพาะสิ่งที่อยู่ข้างใน
- **ปลอดภัย:** ฟังก์ชันที่เว็บประกาศเองชื่อเดียวกัน (ที่ไหนก็ได้ รวมใน `if (!function_exists(...))`) ไม่แทน; ช่องที่ `then` ใช้ซ้ำ ไม่ใช้ หรือสลับลำดับ
  แทนเฉพาะเมื่อโค้ดตรงนั้นไม่มีผลข้างเคียง (ตัวแปร ค่าคงที่ ค่าตรง) ไม่อย่างนั้นโค้ดทำงานซ้ำหรือหาย
- **ไฟล์ผิด** (JSON ผิด, key ไม่รู้จัก, `then` ว่าง, ตัวแปรใน `then` ที่ไม่มีใน `when`, id ซ้ำ): บอกไฟล์และบรรทัด ไม่ใช้ทั้งไฟล์;
  `phs convert` หยุดก่อนเขียน หน้าต่างแสดงเป็นแถวแรก
- **รายงาน:** `phs convert` และ CONVERT.md บอก pattern ที่ใช้และจำนวน; ฟังก์ชันที่ phs ยังไม่มีได้ร่าง pattern ใน CONVERT.md
  (ชื่อ จำนวนอาร์กิวเมนต์ ไฟล์:บรรทัดที่เรียกครั้งแรก) ให้คัดไปใส่ `phs-patterns.json` แล้วเติม `then`
- **เทสต์:** `patterns::tests` (รูปไฟล์ ช่อง ไม่แทนของเว็บ ไฟล์ผิด เว็บใหญ่), `tests/run_patterns.rs` แปลง `example` ทุกรายการ build รัน
  แล้วเทียบกับ `out` ทุกตัวอักษร และต้องเป็นรายการนั้นเองที่จับได้; `when` ต้องเป็นชื่อที่ phs ไม่มี และทุกฟังก์ชันใน `then` phs ต้องมี
- **เพิ่มจากหน้าต่าง:** ฟังก์ชันที่ phs ไม่มีเป็นแถว "ยังไม่มี pattern" ของไฟล์นั้น ปุ่ม **เพิ่ม pattern** ของ Phai Converter
  เขียนร่างลง `phs-patterns.json` ของเว็บ (สร้างถ้าไม่มี, id ไม่ซ้ำ, ของเดิมคงไว้) แล้วเปิดให้เติม `then`
- **ยังไม่มี:** `then` ที่เป็น Rust (ต้องมี `Expr` ชนิดใหม่ใน ast.rs ที่ code.rs และ view.rs รับ); `typescript.json`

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

1. Pattern ส่วนที่เหลือ (ข้อ 4 "ยังไม่มี"): ปุ่มเพิ่ม pattern ในหน้าต่าง, `then` ที่เป็น Rust, รายการเพิ่มจากเว็บจริง.
2. หน้าจอที่ยังไม่เป็น `.phs` (รันได้ผ่านโค้ด Rust) ให้เป็น `.phs` เพื่อให้ Studio แก้หน้าตาได้.
3. PHP framework: แกนร่วม, Yii 2, Laravel, CodeIgniter (ข้อ 9, PHS-ฟ1 ถึง PHS-ฟ4).
4. TypeScript/Node ฝั่ง server: ตัวอ่าน, ตัวเขียน, `phs::js`, Node, Express (ข้อ 10, PHS-ท1 ถึง PHS-ท5).
5. Symfony, Slim, CakePHP, Laminas (PHS-ฟ5), NestJS และ ORM ของ TypeScript (PHS-ท6).
6. WordPress, Drupal, Joomla (PHS-ฟ6) และหน้าจอ React (PHS-ท7).

## 9. PHP framework

### 9.1 หลัก

- **โค้ดของเว็บแปลง ตัว framework ไม่แปลง:** โค้ดที่คนทำเว็บเขียน (`app/`, `controllers/`, `models/`, `views/`, `routes/`) เป็น Rust และ `.phs`
  ด้วยตัวแปลงเดียวกับ PHP ล้วน; ชื่อของ framework ที่โค้ดนั้นเรียก (`Illuminate\...`, `yii\...`, `CI_Controller`) มีของไผ่รับ
  เขียนจากคู่มือของ framework และเทียบผลกับตัวจริง ไม่คัดลอกโค้ดของใคร
- **แกนเดียว ชั้นบาง:** สิ่งที่ทุก framework มีเหมือนกันเขียนครั้งเดียวในแกนร่วม (9.2); ชั้นของแต่ละตัวมีแค่ชื่อ ค่าเริ่ม และกฎที่ต่างกัน
- **package ใน `vendor/` ที่ไม่ใช่ตัว framework:** ตัวที่เว็บเรียกถึงและเป็น PHP ล้วน แปลงด้วยตัวแปลงเดียวกัน (เฉพาะ class ที่เรียกถึง)
  ใบอนุญาตของมันไปอยู่ใน NOTICE ของเว็บ; ตัวที่แปลงไม่ได้บอกชื่อ package พร้อมทุกบรรทัดที่เรียก
- **ไม่รู้จักก็บอก:** class หรือ method ของ framework ที่ชั้นยังไม่มี เป็นจุดแปลงไม่ได้พร้อมบรรทัด ไม่แทนด้วยค่าว่าง
- ชั้นเหล่านี้เป็นส่วนของชั้นเข้ากันได้ (`phs::php`) เปิดรายเว็บ; เว็บ PHS ธรรมดาไม่มีอยู่ในโปรแกรม

### 9.2 แกนร่วม (`crates/phs/src/php/fw/`)

| ส่วน | ทำอะไร |
|---|---|
| route | ตารางที่อยู่ + method + พารามิเตอร์ + ชื่อ (สร้างที่อยู่กลับได้) + กลุ่ม + middleware/filter ตามลำดับ |
| container | สร้าง object จากชนิดของพารามิเตอร์ constructor (ตาราง class ที่ตัวแปลงเขียน), singleton อยู่หนึ่งคำขอ |
| request / response | บน SAPI ของ PHS-ก4.3: input, ไฟล์, header, cookie, redirect, JSON, ดาวน์โหลด, flash |
| query builder | ต่อคำสั่งพร้อมช่องรับค่าเสมอ; ชื่อคอลัมน์ที่มาจากคำขอต้องอยู่ในรายชื่อของตาราง; ลงที่ phs-db |
| ORM | model, ความสัมพันธ์ (has one/many, belongs to, many to many, polymorphic), eager load, event, soft delete, transaction |
| แม่แบบ | ตัวอ่านหนึ่งตัวต่อภาษา (Blade, Twig, PHP ล้วน) ออกเป็น `.phs` ตามกฎ escape ของ PHS-ก3 |
| ตรวจข้อมูล | กฎชื่อเดียวกันใช้โค้ดเดียวกัน; ข้อความเป็นไฟล์ภาษาของเว็บ |
| ผู้ใช้ | session, CSRF, login, รหัสผ่าน bcrypt/argon2 เดิมใช้ได้ต่อ, สิทธิ์ (gate, policy, RBAC) |
| งานเบื้องหลัง | event, คิวในฐานข้อมูล, ตารางเวลา, คำสั่ง console |
| อื่นๆ | cache, log, ภาษา (i18n), migration และ seed (รันกับ phai-sql), ส่งเมล (ค่าตั้งเป็นของคนทำเว็บ) |

### 9.3 ชั้นของแต่ละ framework

| framework | ทางเข้าและ route | แม่แบบ | ฐานข้อมูล | จุดที่ต้องระวัง |
|---|---|---|---|---|
| Yii 2 | `web/index.php`, `controllers/XxxController::actionYyy`, module, `urlManager` | view PHP, layout, widget (`GridView`, `ActiveForm`), asset bundle | ActiveRecord, `yii\db\Query` | behavior และ property จาก getter/setter, ค่าตั้งเป็น array ซ้อน |
| Laravel | `routes/web.php`, `routes/api.php`, middleware, controller แบบ resource | Blade: `@if @foreach @extends @section @component`, `<x-...>` | Eloquent, `DB::`, migration | facade และ helper (`request()`, `route()`), `__call` ของ model, scope, accessor, Livewire บอกว่าแปลงไม่ได้ |
| CodeIgniter 3 | `application/config/routes.php`, `controllers/`, ที่อยู่ตรงกับ class/method | view PHP | Query Builder (`$this->db->`) | `$this->load->model()` ใส่ property ตอนรัน; เว็บเก่าต่อ SQL ด้วยข้อความ |
| CodeIgniter 4 | `app/Config/Routes.php`, filter | view PHP, `extend/section` | `CodeIgniter\Model`, Query Builder | `service()`, entity |
| Symfony | attribute หรือ annotation `#[Route]`, YAML | Twig | Doctrine (entity, DQL, repository) | container ตาม `services.yaml`, form, security |
| Slim | `$app->get(...)`, middleware PSR-15 | Twig หรือ PHP | ของเว็บเอง | PSR-7 เปลี่ยนค่าไม่ได้ คืนตัวใหม่ |
| CakePHP | `config/routes.php`, ตามชื่อ | view PHP, helper, element | Table/Entity | ชื่อเดาจากกฎพหูพจน์ภาษาอังกฤษ |
| Laminas | `module.config.php` | `.phtml` | `Laminas\Db` | service manager, event ของ MVC |
| WordPress, Drupal, Joomla | **ย้ายเนื้อหา ไม่แปลงโค้ด:** หน้า บทความ หมวด เมนู รูป ผู้ใช้ และที่อยู่เดิมทุกหน้า | หน้าตาทำใหม่จากแม่แบบเว็บของ Studio | อ่านตารางของ CMS ผ่าน `phs convert-db` | plugin และ theme เรียกทั้งแกนของ CMS และเป็น GPL: บอกรายชื่อ plugin ที่เว็บใช้ ให้คนเลือกของแทน |

รุ่นที่รับ: รุ่นหลักล่าสุดของแต่ละตัวก่อน ตัวดูแพลตฟอร์มอ่านรุ่นจาก `composer.lock`; กฎที่เปลี่ยนตามรุ่นเลือกตามรุ่นที่อ่านได้ รุ่นที่ไม่เคยเทียบบอกไว้ในรายงาน

### 9.4 ขั้น

1. **PHS-ฟ1 แกนร่วม:** route, container, request/response, query builder, ตรวจข้อมูล, ผู้ใช้.
   **เสร็จเมื่อ:** เทสต์ของแต่ละส่วนผ่าน และเว็บ PHP ล้วนเดิมแปลงได้เหมือนเดิมทุกไฟล์
2. **PHS-ฟ2 Yii 2**: ใช้ ORM ชุดแรกและ widget ที่เว็บจริงใช้
3. **PHS-ฟ3 Laravel**: Blade เป็น `.phs`, Eloquent, migration, คิวและตารางเวลา
4. **PHS-ฟ4 CodeIgniter 3 และ 4**
5. **PHS-ฟ5 Symfony (Twig, Doctrine), Slim, CakePHP, Laminas**: ทีละตัว แต่ละตัวส่งได้เอง
6. **PHS-ฟ6 ย้ายเนื้อหาจาก WordPress แล้ว Drupal, Joomla**

**PHS-ฟ2 ถึง ฟ5 แต่ละตัวเสร็จเมื่อ:** เว็บจริงหนึ่งเว็บของ framework นั้น แปลงแล้ว `phs build` ผ่าน; ทุก route ตอบเหมือน PHP บนข้อมูลชุดเดียวกัน
(สถานะ, header, ตัวหน้า ยกเว้น token และเวลา); login, เพิ่ม แก้ ลบ และส่งฟอร์มที่ผิดได้ผลเหมือนกัน; ค่าที่รับจากคนไม่มีทางไปเป็น SQL หรือ HTML ดิบเพิ่มจากของเดิม.
**PHS-ฟ6 เสร็จเมื่อ:** ทุกที่อยู่เดิมของเว็บจริงหนึ่งเว็บเปิดได้หรือ redirect ถาวร เนื้อหาและรูปครบเมื่อนับเทียบ

## 10. TypeScript และ JavaScript ฝั่ง server

### 10.1 หลักและขอบเขต

- **รับ:** `.ts` `.mts` `.cts` `.js` `.mjs` `.cjs` ที่รันบน Node: Express ก่อน; JavaScript คือ TypeScript ที่ไม่มีชนิด ใช้ตัวแปลงเดียวกัน
- **ได้ Rust** บน runtime `phs::js` ไม่ใช่การฝังเครื่องรัน JavaScript ไว้ในเว็บ; ไม่มี Node หรือ `node_modules` บนเครื่องที่รัน
- **ชนิดข้อมูลเป็นคำบอก ไม่ใช่หลักฐาน:** TypeScript ไม่ตรวจชนิดตอนรัน ค่าจาก JSON, ฐานข้อมูล และ `as` ผิดชนิดได้. ตัวแปลงใช้ชนิดของ Rust
  (`f64`, `bool`, ข้อความ) เฉพาะที่ **พิสูจน์ได้จากโค้ดเอง** ที่เหลือเป็น `phs::js::Value`; ชนิดที่เขียนไว้ไปอยู่ในคอมเมนต์ของโค้ดที่ได้
- **โค้ดที่รันในเบราว์เซอร์ไม่แปลง:** ไฟล์ที่ build แล้ว (`dist/`, `build/`) ส่งจาก `public/` เหมือนเดิม จนถึง PHS-ท7

### 10.2 ชิ้นส่วน

| ส่วน | ที่ | หน้าที่ |
|---|---|---|
| ตัวอ่าน | `crates/phs-convert/src/ts/` + `phai-javascript` | ตัวแปลง TypeScript และ JSX เป็น JavaScript อยู่ใน `phs-convert/src/ts/` (`strip.rs`, `jsx.rs`, `lex.rs`) บรรทัดเดิม แล้วให้ parser ของ `phai-javascript` (ของ `phai-browser` ใช้ตามที่เป็น ไม่แก้) อ่านเป็น AST เดียวกันทั้ง `.ts`, `.tsx`, `.js`, `.jsx` |
| ตัวดูโปรเจกต์ | `crates/phs-convert/src/ts/project.rs` | `package.json` (type, exports, scripts), `tsconfig.json` (paths, target, decorators), framework และไฟล์แรกที่รัน |
| ตัวตรวจ | `ts/look.rs` | จุดที่แปลงไม่ได้ (10.6) รายงานรูปเดียวกับ PHP |
| ตัวเขียน | `ts/code.rs` | TypeScript เป็น Rust |
| แม่แบบ | `ts/view.rs` | EJS, Handlebars, Pug เป็น `.phs` |
| runtime ของภาษา | `crates/phs-js` (ออกชื่อ `phs::js`) | ค่า, ฟังก์ชัน, `Promise`, event loop |
| ของ Node | `phs-js/src/node/` | 10.4 |
| Express และ package ที่แทน | `phs-js/src/npm/` | 10.5 |

- TypeScript ไม่มีสเปกทางการที่เป็นปัจจุบัน ตัวอ่านเขียนจาก ECMA-262 และคู่มือ TypeScript แล้วเทียบกับไฟล์ทดสอบของมัน ซึ่งขออนุญาตก่อนดาวน์โหลด
- `phs-js` เป็น crate แยก มีเฉพาะในเว็บที่แปลงจาก TypeScript; `phs` เองไม่พึ่งมัน

### 10.3 ภาษาเป็น Rust อย่างไร

| TypeScript | ใน Rust |
|---|---|
| ค่า, object, prototype, `Array` `Map` `Set` `Date` `RegExp` `JSON` `Intl` | ของ phai-javascript (ค่า, heap และไลบรารีมาตรฐานที่ผ่าน Test262) ใช้ชุดเดียว ไม่เขียนซ้ำ; ตัวรัน bytecode ของมันไม่ใช้ |
| number, string | `f64` และ UTF-16 ตามสเปก; `+`, `==`, `===`, ค่าจริงเท็จ ใช้กฎของ ECMA-262 |
| ฟังก์ชัน, closure, `this` | ฟังก์ชัน Rust; ตัวแปรที่ closure จับอยู่ในช่องร่วม ตัวอื่นเป็น `let mut`; ตัวแปรของ `for (let ...)` เป็นช่องใหม่ทุกรอบ |
| `throw` / `try` | `Result<Value, Throw>` แบบเดียวกับ PHP |
| `async` / `await`, generator | future ของ Rust บน event loop ของ `phs::js` ลำดับ microtask ตามสเปก |
| class, accessor, `#private`, `static`, mixin | class ของ heap เดียวกัน |
| `enum`, `namespace`, parameter property | object และโค้ดตามที่ TypeScript ปล่อยออกมา |
| decorator | ทั้งแบบมาตรฐานและ `experimentalDecorators` + `emitDecoratorMetadata` ตาม `tsconfig.json` |
| `interface`, `type`, generics, `as`, `satisfies`, `!` | หายไปตอนรันเหมือนของเดิม |
| `import` / `export`, `require` | module ของ Rust หนึ่งไฟล์ต่อหนึ่งไฟล์ ลำดับเริ่มทำงานตามสเปก รวมกรณี import วน |

- **หน่วยความจำ:** ค่าที่โค้ด Rust ถืออยู่ลงทะเบียนกับ heap เป็นชั้นตามฟังก์ชัน; เก็บขยะระหว่างรอบของ event loop และที่ปลาย loop เมื่อ heap โตเกินเกณฑ์
- **หลายคำขอพร้อมกัน:** Node มี thread เดียวและตัวแปรระดับ module อยู่ข้ามคำขอ (cache, ตัวนับ, การเชื่อมต่อ) โค้ดที่แปลงแล้วจึงรันบน thread เดียวต่อเว็บ
  พร้อม event loop ของตัวเอง; HTTP, ไฟล์ และฐานข้อมูลอยู่บน thread อื่นแล้วส่งผลกลับเข้า loop.
  เว็บที่ไม่เก็บอะไรข้ามคำขอเปิดหลายตัวได้ด้วย `[package.metadata.phs] js-agents = N` เหมือน `cluster` ของ Node
- **คำขอหนึ่งค้าง loop:** เกินเวลาที่ phs ให้ต่อหน้า คำขอที่รออยู่ได้ 503 และเริ่ม loop ใหม่ บันทึกบรรทัดที่ค้าง; ตัวแปรข้ามคำขอเริ่มใหม่เหมือน Node ที่ถูกเริ่มใหม่

### 10.4 ของ Node

- **ทำ:** `http` (ฝั่งรับบน phs ฝั่งขอบน phai-http/phai-tls), `https`, `fetch`, `fs` และ `fs/promises` (ในโฟลเดอร์ข้อมูลของเว็บ), `path`, `url`, `querystring`,
  `crypto` (บน phai-crypto), `Buffer`, `stream`, `events`, `util`, `timers`, `zlib`, `process.env`, `AsyncLocalStorage`, `node:sqlite` (บน phai-sql)
- **บอกเป็นจุดที่ต้องดู:** `child_process`, `worker_threads`, `vm`, `net`/`dgram` ที่เปิดพอร์ตเอง, native addon (`.node`)
- `.env` ไม่แปลงและไม่คัดลอก (มีรหัสผ่าน) อ่านตอนรัน

### 10.5 Express และ package

- **Express 4 และ 5:** `app.get/post/use`, `Router`, พารามิเตอร์ในที่อยู่, ลำดับ middleware และ `next(err)`, `req`/`res` ทั้งชุดที่คู่มือบอก, `express.json/urlencoded/static`, `res.render`
- **package ที่ไผ่มีของแทน** (รายชื่อใน `patterns/npm.json` พร้อมรุ่นที่เทียบแล้ว): cookie-parser, express-session, cors, helmet, multer, dotenv, jsonwebtoken,
  bcrypt/bcryptjs, uuid, axios, mysql2, pg, better-sqlite3 แล้ว Knex, Drizzle, TypeORM, Prisma (`schema.prisma`)
- **package อื่นที่เป็น JavaScript ล้วน:** แปลงด้วยตัวแปลงเดียวกัน เฉพาะที่เรียกถึง ใบอนุญาตไปอยู่ใน NOTICE ของเว็บ
- **ที่เหลือ:** บอกชื่อ package และทุกบรรทัดที่เรียก พร้อมร่าง pattern (ข้อ 4)
- **ฐานข้อมูล:** MySQL และ SQLite ย้ายเข้า Phai SQL ได้ หรือใช้ MySQL ต่อ; PostgreSQL ใช้ฐานเดิมต่อผ่าน phs-db; MongoDB และฐานอื่นเป็นจุดที่แปลงไม่ได้

### 10.6 "ถ้า..." ของ TypeScript

| ถ้า | รับอย่างไร |
|---|---|
| `eval`, `new Function`, `with`, `import(ชื่อจากค่า)` นอกไฟล์ของเว็บ | จุดที่แปลงไม่ได้; `import()` และ `require()` ที่ชี้ไฟล์ของเว็บใช้ตารางไฟล์ที่ตัวแปลงเขียน |
| แก้ prototype ของชนิดมาตรฐาน (`Array.prototype.x =`) | ทำงานตามสเปก เพราะใช้ heap เดียวกัน; มีผลเฉพาะใน loop ของเว็บนั้น |
| ชนิดบอก `number` แต่ค่าจริงเป็นข้อความ | ได้ผลเหมือน Node เพราะไม่เชื่อชนิดที่พิสูจน์ไม่ได้ |
| `Promise` ที่ reject แล้วไม่มีใครรับ | บันทึกพร้อมไฟล์และบรรทัดต้นทาง คำขอนั้นได้ 500 เว็บไม่ล้ม (ต่างจาก Node ที่จบโปรแกรม บอกไว้ใน CONVERT.md) |
| คำขอถูกตัดกลางทาง | stream ได้ event `close`/`aborted` และงานที่ค้างยกเลิกได้ |
| JSON ซ้อนลึกหรือใหญ่, key `__proto__` | เพดานขนาดและความลึก; `__proto__` จาก JSON เป็น property ธรรมดาตามสเปก; ตัวอ่าน query/form ไม่รับ |
| regex ที่ย้อนไม่จบจากข้อความของผู้ใช้ | เพดานก้าวของตัว regex หยุดแล้วคำขอนั้นได้ 500 ไม่ค้างทั้งเว็บ |
| ไฟล์ที่ build แล้วหรือย่อแล้ว (`.min.js`, `dist/`) | รู้จากเนื้อไฟล์ ไม่แปลง; ถ้ามีแต่ `dist` บอกให้หาต้นทาง |
| monorepo (workspaces) | ให้เลือก package ที่เป็น server; package พี่น้องที่มันเรียกแปลงไปด้วย |
| import วน, โปรเจกต์หลายพันไฟล์ | อ่านแต่ละไฟล์ครั้งเดียว กราฟ module เดินแบบเส้นตรงตามจำนวน import |
| WebSocket (`ws`, socket.io) | จุดที่แปลงไม่ได้จนกว่า phs มี WebSocket |

### 10.7 ขั้น

1. **PHS-ท1 ตัวอ่าน:** โหมด TypeScript + JSX, ตัวดูโปรเจกต์ และ `phs convert SRC` อ่านอย่างเดียว.
   **เสร็จเมื่อ:** ไฟล์ทดสอบไวยากรณ์ของ TypeScript อ่านได้หรือปฏิเสธตรงกับที่ควร รายการที่ต่างมีเหตุผลทุกข้อ; ผล Test262 เดิมไม่เปลี่ยน; รันกับไฟล์สุ่มไม่ล้ม
2. **PHS-ท2 ภาษา:** ตัวเขียนและ `phs::js` (ยังไม่มี async).
   **เสร็จเมื่อ:** โปรแกรมใน `tests/ts` ที่แปลงแล้วพิมพ์เหมือน Node ทุกตัวอักษร
3. **PHS-ท3 async:** `Promise`, event loop, timer, generator, stream.
   **เสร็จเมื่อ:** โปรแกรมทดสอบลำดับ (microtask, timer, I/O) ได้ลำดับเดียวกับ Node; ทดสอบยาวหน่วยความจำไม่โตไปเรื่อยๆ
4. **PHS-ท4 Node และฐานข้อมูล:** `http`, `fs`, `crypto`, mysql2, pg, better-sqlite3.
   **เสร็จเมื่อ:** `bench/ts/server.ts` แปลงแล้วตอบเหมือน Node ทุกไบต์ (ยกเว้น Date) และมีตัวเลขความเร็วเทียบบนเครื่องเดียวกัน
5. **PHS-ท5 Express และแม่แบบ:** ร้านไผ่ฉบับ Express + TypeScript (login, สินค้า, ตะกร้า, อัปโหลด, API) เป็นตัวทดสอบ แล้วเว็บจริงหนึ่งเว็บ.
   **เสร็จเมื่อ:** ทุก route ของทั้งสองเว็บตอบเหมือน Node บนข้อมูลชุดเดียวกัน; หน้าต่างแปลงโค้ดไผ่รับ TypeScript และเอาคำว่า "กำลังมา" ออก
6. **PHS-ท6 NestJS, Fastify และ ORM:** decorator + container, TypeORM, Prisma, Drizzle, Knex. **เสร็จเมื่อ:** เว็บจริงตัวละหนึ่งเว็บผ่านแบบ ท5
7. **PHS-ท7 หน้าจอ React (`.tsx`):** component ที่เป็นหน้าจอเป็นฟอร์มของ Studio ออกเป็น PWA; ส่วนที่แปลงไม่ได้บอกเป็นราย component.
   **เสร็จเมื่อ:** หน้าจอของเว็บจริงหนึ่งเว็บเปิดแก้ใน Studio ได้ และทำงานครบตามรายการที่เทียบกับของเดิม

### 10.8 วัดอย่างไร

- ตัวตัดสินคือ Node บนเครื่องทดสอบ: โปรแกรมเดียวกันรันสองฝั่ง เทียบผลทุกตัวอักษร; ผลของ Node เก็บเป็นไฟล์ `.out` ข้างโปรแกรม เทสต์จึงรันได้โดยไม่ต้องมี Node
- นับจุดที่แปลงไม่ได้และ package ที่ไม่มีของแทน ของเว็บจริงทุกเว็บ
- ความเร็วและหน่วยความจำเทียบ Node เก็บใน bench.md

### 10.9 แปลงเว็บ 3D (Three.js / WebGL) เป็น `.phs`

- **หน้าเว็บฝั่งเบราว์เซอร์:** ย้ายไฟล์ `.html` ทั้งหมดเข้า `pages/` เป็น `.phs` (เช่น `pages/index.phs` → `/`, `pages/play/index.phs` → `/play`) และไม่เหลือ `.html` ใน `public/`
- **asset ที่ build แล้ว:** วางไฟล์จริง (`css/`, `js/`, `img/`, `data/`, `play/` ที่ไม่มี `.html`) ใน `public/` เท่านั้น; ห้ามใช้ symlink หรือ NTFS junction เพราะ `phs` ปฏิเสธการเดินตามลิงก์ออกนอก `public/`
- **เมื่อชื่อหน้าชนกัน:** เช่น `play.html` กับ `play/index.html` ทั้งคู่ได้ที่อยู่ `/play` ให้เก็บหน้าหลักไว้ที่ `pages/play/index.phs` และเปลี่ยนชื่ออีกหน้า (เช่น `pages/play-info.phs`)
- **ข้อควรระวังเรื่องความเร็ว 3D:**
  - `phs dev` ไม่ได้ตั้ง cache/compression ระดับ production ทำให้การโหลด bundle ใหญ่ครั้งแรก (เช่น `game.js`, `.wasm`, เสียง, แผนที่ JSON) ช้ากว่าปกติ
  - ฝั่งเบราว์เซอร์ตรวจ `chrome://gpu` ว่า WebGL เป็น Hardware accelerated และใช้ `F12` → Performance/Console ตรวจจังหวะ compile shader หรือ GC
  - แกน `phai-3d` ขั้น 3D-1 ยังเป็น CPU rasterizer; การเร่งความเร็วด้วย GPU จะต่อ `scene.wgsl` เข้า `phai-gpu` (`wgpu`) ในขั้น 3D-2

## 11. ทุกภาษาเข้าโครงเดียว

เป้าคือเว็บที่เขียนกันอยู่ทุกวันนี้ทุกภาษา ฝั่ง server เป็น phs ได้ทั้งหมด. ฝั่งหน้าจอ (HTML, CSS, JavaScript, React, Vue ที่ทำงานใน
browser) ไม่ต้องแปลง phs ส่งไฟล์เหล่านั้นตามเดิม; หน้าจอที่สร้างบน server (Next.js, Nuxt) เป็นของฝั่ง server

**ขอบเขต: เฉพาะเว็บ.** ตัวแปลงแปลงเฉพาะโค้ดฝั่ง server ของเว็บ (ทางเข้า route หน้า API ฐานข้อมูล session) ที่จะรันบน phs. งานอื่นของ
ภาษาเหล่านั้นไม่อยู่ในตัวแปลง: งานข้อมูลและ AI ของ Python, แอป Android และ batch ของ Java, โปรแกรม Windows และเกมของ C#, เครื่องมือ
ของระบบและบรรทัดคำสั่งของ Go, โปรแกรมบนเครื่องของ JavaScript. โค้ดเว็บที่เรียกส่วนเหล่านั้น (เช่น เว็บ Python ที่เรียก numpy) เป็น
จุดต้องดูพร้อมไฟล์และบรรทัด

### 11.1 โครงเดียว
- **ของแต่ละภาษา:** ตัวอ่าน (เขียนจากสเปกของภาษา อ่านได้ทุกไฟล์), runtime (ฟังก์ชันมาตรฐานของภาษาใน phs ผลตรงกับตัวจริง อย่าง
  `phs::php`), `patterns/<ภาษา>.json`
- **ของแต่ละ framework:** `patterns/<framework>.json` ก่อน (API ที่บอกได้ด้วยสิ่งที่ภาษาและ phs มี) แล้วชั้นบางของมัน (ทางเข้า route
  แม่แบบ ORM) ตามข้อ 9; ความรู้อยู่ในไฟล์ให้มากที่สุด ชั้นใน Rust ให้น้อยที่สุด คนเพิ่มความรู้ของ framework ได้โดยไม่แก้ Rust
- **ใช้ร่วมกันทุกภาษา:** ตัวเขียน Rust และ `.phs`, รายงานรูปเดียว, หน้าต่าง Phai Converter (เลือกภาษาต้นทางได้), ปุ่มเพิ่ม pattern,
  การเปิดต่อใน Studio, `run_patterns` ที่เทียบกับตัวแปลภาษาจริง
- **แปลงไม่ได้ทั้งหมดก็บอก:** โค้ดที่สร้างตัวเองตอนรัน (`eval`, ชื่อที่ประกอบตอนรัน), การแก้ class ของคนอื่นตอนรัน, library ที่ข้างในเป็น
  C เป็นจุดต้องดูพร้อมไฟล์และบรรทัด ไม่เงียบ

### 11.2 อะไรที่รันผ่านเว็บ แปลงได้แค่ไหน
**หลัก: พยายามแปลงให้ได้ทั้งหมด ถึงที่สุดแล้วแปลงไม่ได้ บอกทุกจุดให้คนแก้เอง.** ตัวแปลงลองทุกทาง (pattern ของเว็บ ของ framework
ของภาษา แล้วตัวเขียนเอง) ก่อนยอมว่าแปลงไม่ได้. แปลงเสร็จทุกครั้งได้ **`CONVERT.md`** คู่กับเว็บที่แปลง: ภาระของตัวแปลงจบที่ไฟล์นี้
ครบและถูก คนเปิดไฟล์เดียวก็รู้ว่าต้องแก้อะไร ไม่ต้องไปหาที่อื่น. ส่วนแรกของไฟล์คือ "แก้เองตรงไหน" นับทุกจุด แล้วแต่ละจุดบอก
ไฟล์:บรรทัด, โค้ด PHP บรรทัดนั้น, เหตุผลที่แปลงไม่ได้ และทางแก้ (แก้ PHP แล้วแปลงใหม่ หรือเพิ่ม pattern ตัวเดียวแก้ได้ทุกที่ที่เรียก;
แก้ใน Rust ก็ได้แต่แปลงใหม่เขียนทับ). ฟังก์ชันที่ phs ยังไม่มี บอกทุกที่ที่เรียก ไม่ใช่ที่แรกที่เดียว. ไม่มีจุดไหนแปลงไม่ได้แล้วเงียบ
หรือแทนด้วยค่าว่าง

| ของที่เว็บมี | phs ทำอย่างไร |
|---|---|
| HTML, CSS, JavaScript ฝั่ง browser, รูป, ฟอนต์, WebAssembly, เว็บนิ่งทั้งเว็บ | ส่งตามเดิม ไม่แปลง (ทำงานในเครื่องของคนดู) |
| โค้ดฝั่ง server ที่มีซอร์ส: PHP, TypeScript/Node, Python, C#, Java, Ruby, Go, CGI ของ Perl | แปลงเป็น Rust และ `.phs` ด้วยตัวอ่าน runtime และ pattern ของภาษานั้น (11.1) |
| ค่าตั้งของ server: `.htaccess`, กฎของ nginx, `web.config` ของ IIS | แปลงเป็นกฎ route ของ phs (ที่อยู่, redirect, ห้ามเข้า, หน้าผิดพลาด) |
| ฐานข้อมูล: ตาราง ข้อมูล view | ย้ายไป phai-sql |
| stored procedure และ trigger (T-SQL, PL/pgSQL, ของ MySQL) | แปลงเมื่อ phai-sql รับภาษานั้น; ก่อนนั้นเป็นจุดต้องดู |
| งานเบื้องหลัง: cron, คิวงาน, worker, WebSocket | แปลงเป็นงานของ phs ที่รันนอกคำขอ (phs ต้องมีที่ให้มันรันก่อน) |
| การเรียกบริการของคนอื่น: รับชำระเงิน, API ของ Google, S3, Firebase | แปลงโค้ดที่เรียก บริการยังเป็นของเขา เรียกต่อได้หรือเปลี่ยนไปใช้ของไผ่ |
| โปรแกรมบนเครื่องที่เว็บสั่งรัน: ImageMagick, ffmpeg, โปรแกรมทำ PDF | แปลงคำสั่งที่เรียก; Phai Server ต้องมีโปรแกรมนั้น หรือมีของไผ่ทำแทน |

**ที่แปลงไม่ได้ และเพราะอะไร** (ขึ้นเป็นจุดต้องดูพร้อมเหตุผลนี้):
- **โปรแกรมที่ไม่มีซอร์ส** (`.jar` `.war` ของ Java, DLL ของ .NET, ไฟล์ที่ compile แล้วของ Go หรือ C, extension ของ PHP ที่เป็น `.so`/`.dll`):
  ตัวแปลงอ่านซอร์ส; การถอดของคนอื่นกลับเป็นซอร์สมักขัดใบอนุญาตของเจ้าของ และได้โค้ดที่คนดูแลต่อไม่ได้. ทางออก: ขอซอร์สจากเจ้าของ หรือ
  ใช้ของไผ่ที่ทำหน้าที่เดียวกัน
- **โค้ดที่สร้างตัวเองตอนรัน** (`eval`, `create_function`, ชื่อฟังก์ชัน/class/ตัวแปรที่ประกอบจากข้อมูลตอนรัน, การแก้ class ของคนอื่นตอนรัน
  ของ Ruby และ Python): ตอนแปลงยังไม่รู้ว่าโค้ดจะเป็นอะไร. แปลงส่วนที่รู้ได้ (ข้อความตายตัวใน `eval`, ชื่อที่มาจากรายการที่เห็นในโค้ด)
  ที่เหลือเป็นจุดต้องดู
- **library ที่ข้างในเป็น C/C++** (numpy ของ Python, native addon ของ Node, gem ที่มี C): ส่วนที่เป็น C ไม่ใช่ภาษาที่ตัวแปลงอ่าน และ
  มักผูกกับระบบ. ทางออก: ของไผ่ที่ทำหน้าที่เดียวกัน เขียนจากสเปก
- **WordPress, Drupal, Joomla:** ย้ายเนื้อหา ไม่แปลงโค้ด (ข้อ 9): plugin เรียกทั้งแกนของ CMS และโค้ดเป็น GPL
- **ระบบที่ผูกกับเครื่องหรือผู้ขายรายเดียว** (COM และ ActiveX ของ Windows, Windows Authentication ของ IIS, บริการเฉพาะของคลาวด์ที่ไม่มี
  API เปิด): ไม่มีสเปกเปิดให้เขียนตาม หรือผูกกับ OS ของคนอื่น. ทางออก: เปลี่ยนเป็นมาตรฐานเปิด (เช่น การเข้าระบบของ phs, LDAP)
- **สิ่งที่ซ่อนอยู่นอกซอร์ส** (ค่าตั้งของ server ที่ไม่ได้อยู่ในเว็บ, รหัสผ่านและกุญแจในเครื่องเดิม): ตัวแปลงไม่เห็น; เจ้าของเว็บใส่ให้ใน
  Phai Server เอง ไม่ถูกคัดลอกลงในโค้ดที่แปลง

### 11.3 ภาษาและลำดับ
ลำดับหลัง PHP ยังรอเจ้านายเลือก: ตามจำนวนเว็บที่รันอยู่ (C#, Java, Ruby, TypeScript, Python, Go) หรือตามงานใหม่ที่เขียนกันวันนี้
(TypeScript, Python, C#, Java, Ruby, Go ตามตารางข้างล่าง)

| ภาษา | framework | ขั้น |
|---|---|---|
| PHP | PHP ล้วน, Yii 2, Laravel, CodeIgniter, Symfony (WordPress, Drupal, Joomla ย้ายเนื้อหา) | ข้อ 2.2 และ 9 |
| TypeScript / JavaScript (Node) | Express, NestJS, Next.js | ข้อ 10 |
| Python | Django, Flask, FastAPI | หลัง TypeScript |
| C# | ASP.NET | หลัง Python |
| Java | Spring | หลัง C# |
| Ruby, Go | Rails, Gin | ท้ายสุด |

แต่ละภาษาเสร็จเมื่อ: อ่านเว็บจริงของภาษานั้นได้ทุกไฟล์, ฟังก์ชันมาตรฐานที่เว็บจริงเรียกผ่านการเทียบกับตัวจริง, เว็บตัวอย่างของ framework
แรกแปลงแล้วขึ้น Phai Server ได้

