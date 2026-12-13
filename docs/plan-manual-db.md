# แผน: คู่มือภาษาไผ่ให้เต็ม, เรียน Rust, และการต่อฐานข้อมูล (ร่างให้เจ้านายแก้)

เจ้านาย 2026-12-13: "manual ของภาษาไผ่ มันมีน้อยเกิน ฉันอยากจะได้ เรียนรู้ rust จาก phai studio มาไว้ด้วย และ การติดต่อ database
ยังน้อยๆ อยู่ เราต้องเทสเพิ่ม หรือเขียนเพิ่ม ในเครื่องของเรามีอยู่ และ phai sql ต้องมีการติดต่อแบบ server ด้วยนะ"

## ที่มีวันนี้

- **คู่มือ** (`manual/`, เว็บที่เขียนด้วยภาษาไผ่เอง): 5 หน้า คือ หน้าแรก, ติดตั้ง, เริ่มต้น, ร้านแรกทีละขั้น และต่อฐานข้อมูล รวมราว 270 บรรทัด
  ยังไม่มีหน้าอ้างอิงของ `.phs` ฟอร์ม session และ login อัปโหลด layout และ part ความปลอดภัย `phs serve` `.phsa` การลงนาม หรือ `phs audit`
- **สตูดิโอไผ่มีบทเรียน "เรียน Rust ตั้งแต่ศูนย์" อยู่แล้ว 11 บท** (`phai-studio/docs/help/rust-01..11.html` สร้างจาก
  `docs/help-src/help_pages*.py`) ตั้งแต่ตัวแปรจนถึงเธรด บทละราว 20 KB มีแบบฝึกหัดด้วย
- **ฐานข้อมูล:** ภาษาไผ่ต่อได้อย่างเดียวคือไฟล์ของ phai-sql ที่ฝังในโปรแกรม (ตัวอย่าง `manual/examples/shop-db`) หน้า "ฐานข้อมูลอื่น"
  เขียนไว้ว่า "ยังใช้ไม่ได้"
- **ในเครื่องนี้มีพร้อมให้ทดสอบจริง:** MySQL 8 (`D:\DesktopServer\mysql80`, พอร์ต 3306), phai-sql-server (`D:\PhaiSQL`, 127.0.0.1:3307,
  พูดโปรโตคอลของ MySQL), PostgreSQL 18 (5432) และ SQL Server Express (SQLEXPRESS)
- **ตัวต่อฐานข้อมูลที่ Phai มีอยู่แล้ว:** `phai-data` ของสตูดิโอไผ่ ซึ่งสตูดิโอฐานข้อมูลไผ่ใช้ทุกวัน มีโปรโตคอลของ MySQL (`wire.rs`, 737 บรรทัด),
  PostgreSQL (`pg.rs`, 377), SQL Server TDS 7.4 (`tds.rs`, 2,308) รวมทั้ง Firebird, MongoDB, Redis และทางผ่าน SSH
  ตัวโปรโตคอลเป็นของ Phai เอง แต่ hash, RSA และ TLS ยืม crate จากข้างนอก (sha1, sha2, rsa, native-tls ซึ่งบน Windows คือ SChannel)
  ทั้งยังเปิดและปิดการเชื่อมต่อทุกครั้ง ซึ่งเหมาะกับ Studio แต่ช้าสำหรับเว็บ
- **ของ Phai เองที่จะใช้แทน crate ข้างนอกได้:** phai-crypto (SHA-256/384/512, HMAC, RSA, AES-GCM, ChaCha20, MD5) และ `phai-tls` ของ phai-os
  (TLS 1.3 ฝั่ง client, 2,791 บรรทัด, ใช้ phai-crypto ล้วน) ส่วน SHA-1 ซึ่ง `mysql_native_password` ต้องใช้ มีอยู่ใน phai-os แค่ใน `phai-vpn/totp.rs`

## ข้อเสนอ

### ก. คู่มือ

1. **นำบทเรียน Rust ของสตูดิโอไผ่มาเป็นส่วน "เรียน Rust"** ที่ `/rust/1` ถึง `/rust/11` ยกเนื้อหามาเลย ไม่เขียนใหม่ (กติกา: ยก code มาแก้
   ไม่เขียนใหม่) ทำสคริปต์ `manual/from-studio.sh` ที่แปลง `rust-NN.html` ของ Studio เป็นหน้า `.phs` บน layout ของคู่มือ และเทสต์ที่บอกเมื่อ
   Studio แก้บทเรียน (แบบเดียวกับ `from_phai_os`) ทำให้ทั้งสองที่มีบทเรียนชุดเดียวกันเสมอ
   แล้วเพิ่ม **บทที่ 12 "Rust บนเว็บด้วยภาษาไผ่"** ต่อจากบทของ Studio: `Result` และ `?` ในหน้า, `struct` ที่รับฟอร์ม (`FromForm`), lifetime ใน `load`
   และทำไมหน้า `.phs` มองไม่เห็น `db`
2. **หน้าอ้างอิงที่ยังขาด** (แต่ละหน้ามีตัวอย่างที่ build และเทสต์จริงใน `manual/examples/`):
   `.phs` ทั้งไวยากรณ์ (ค่าแต่ละที่ escape ต่างกันอย่างไร, block, layout, part, slot) · ที่อยู่และ `[id]` · ฟอร์มกับการตรวจค่า ·
   session และ `req.login` · อัปโหลดไฟล์ · ไฟล์ใน `public/` · ความปลอดภัยที่ได้ฟรี (CSRF, CSP nonce, กำแพง Landlock และ seccomp) และสิ่งที่ผู้เขียนต้องทำเอง ·
   `phs serve` กับ systemd/OpenRC, `.phsa`, การลงนาม · `phs audit` · ข้อความ error ที่พบบ่อย
3. หน้า "ต่อฐานข้อมูล" แยกเป็นหน้าย่อยของฐานแต่ละแบบ ตามข้อ ข

### ข. ฐานข้อมูล

1. **เทสต์ phai-sql แบบฝังเพิ่ม** ทั้งในเว็บตัวอย่างและในเทสต์ของ `phs`: หลาย thread เขียนพร้อมกัน, transaction ที่ล้ม, ไฟล์เข้ารหัส, `backup_to` ขณะมีคนเขียน,
   `query_each` กับตารางใหญ่, ข้อความภาษาไทย, ไฟล์ที่เสียหรือดิสก์เต็ม, ค่า NULL และ BLOB
2. **`phai_sql` แบบ server:** เว็บต่อ phai-sql-server ผ่านเครือข่าย ด้วยโปรโตคอลของ MySQL ตัวเดียวกับที่ต่อ MySQL และ MariaDB จึงได้สามอย่างจากงานเดียว
   รวมทั้ง prepared statement (`COM_STMT_PREPARE`/`EXECUTE`) เพื่อให้ค่าทุกตัวไปเป็น parameter และ TLS ด้วย `phai-tls`
3. **ตามด้วย PostgreSQL** (extended protocol กับ `$1`, SCRAM-SHA-256) แล้วจึง **SQL Server** (TDS, `sp_executesql`)
4. **ที่อยู่ของโค้ด: ใน `phai-data` ของสตูดิโอไผ่ ไม่เขียนตัวต่อชุดที่สอง** (ลูกแก้แม่ได้: phai-phs's session ลงมือแก้ Studio เอง)
   - ให้ `phai-data` เลือกได้ว่าจะใช้ hash, RSA และ TLS จาก crate ข้างนอกอย่างวันนี้ หรือจาก phai-crypto และ phai-tls ของ Phai เอง (feature `phai-own`)
   - เพิ่มการถือการเชื่อมต่อไว้ ซึ่งต่อใหม่เองเมื่อหลุด
   - Studio ได้ตัวต่อที่ไม่ผูกกับ Windows ไปด้วย ส่วน phai-phs คัดลอก phai-data แบบ feature นั้นมาไว้ใน `crates/` แบบเดียวกับ crate ของ phai-os
     มีสคริปต์ดึงและเทสต์ที่บอกเมื่อ Studio เปลี่ยน เพื่อให้ `phs` ยัง build ได้จาก clone เดียว แบบ offline และเป็นไฟล์เดียว
   - SHA-1 และ RSA-OAEP (สำหรับ `caching_sha2_password` ที่ไม่มี TLS) เพิ่มใน phai-crypto พร้อมเวกเตอร์ทดสอบของ FIPS และ RFC แล้วส่งกลับ phai-os
5. **API ในเว็บ:** `src/site.rs` ยังเหมือนเดิม คือ `pub struct Db` กับ `open_db()` ต่อ thread และเพิ่มแค่การเลือกว่าจะต่ออะไร ตัวอย่าง:
   ```rust
   pub fn open_db() -> Result<Db> {
       Ok(Db(phs::db::connect(&phs::db::from_settings("shop")?)?)) // ไฟล์ phai-sql, phai-sql-server, MySQL, PostgreSQL, SQL Server
   }
   ```
   ที่อยู่และชื่อผู้ใช้อยู่ใน `/etc/phs/sites/ชื่อ.toml` หมวด `[database]` ส่วนรหัสผ่านอยู่ในไฟล์ของมันเอง (`password_file`, 0600 ของผู้ใช้เว็บ) ไม่อยู่ในโค้ด
   `phs audit` เตือนเมื่อเห็นรหัสผ่านในโค้ด ส่วนกำแพงของเว็บ (seccomp) ต้องยอมให้ `connect` ไปเฉพาะที่อยู่ที่ตั้งไว้
6. **ทดสอบกับฐานจริงในเครื่องนี้:** เทสต์รวมที่รันเมื่อตั้ง `PHS_TEST_MYSQL`, `PHS_TEST_PHAISQL`, `PHS_TEST_PG`, `PHS_TEST_MSSQL`
   (เช่น `mysql://phs_test@127.0.0.1:3306/phs_test`) รหัสผ่านอ่านจาก environment ไม่อ่านจาก `passwords.txt` ไม่ลงไฟล์ และไม่ลง commit
   ทุกฐานรันชุดเดียวกัน คือ สร้างตาราง, parameter ทุกชนิด, ภาษาไทย, NULL, transaction, การต่อใหม่หลังเซิร์ฟเวอร์ตัด, เวลาเกิน, และ SQL injection ที่ต้องไม่ผ่าน
   แล้ววัดความเร็วของร้านตัวอย่าง (หน้าต่อวินาที) บนแต่ละฐาน จดใน docs/bench.md

## ลำดับที่เสนอ

| ขั้น | งาน | ได้อะไร |
|---|---|---|
| 1 | บทเรียน Rust 11 บทเข้าคู่มือ และสคริปต์กับเทสต์ที่ตามบทเรียนของ Studio | **ทำแล้ว 2026-12-13**: `/rust-01` ถึง `/rust-11`, เมนู "เรียน Rust", `apps/phs/tests/from_studio.rs` |
| 2 | เทสต์ phai-sql แบบฝังเพิ่ม (ข้อ ข1) | **ทำแล้ว 2026-12-13**: 12 เทสต์ใน `manual/examples/shop-db/src/site_tests.rs`; พบและแก้ใน phai-sql: commit ที่ไม่มี journal บนดิสก์แล้วดิสก์เต็ม ไฟล์เคยค้างครึ่งทาง |
| 3 | phai-data ใช้ phai-crypto และ phai-tls ได้ ถือการเชื่อมต่อไว้ได้ แล้วคัดลอกเข้า phai-phs | ฐานรากของข้อ 4-6 |
| 4 | โปรโตคอลของ MySQL ในเว็บ: phai-sql-server, MySQL 8 และ MariaDB พร้อมเทสต์กับของในเครื่อง | **phai-sql แบบ server** |
| 5 | PostgreSQL 18, แล้ว SQL Server Express | ฐานที่องค์กรมีอยู่แล้ว |
| 6 | หน้าอ้างอิงที่ขาด (ข้อ ก2) และบทที่ 12 | คู่มือครบ |

## ที่ต้องให้เจ้านายตัดสินหรือช่วย

- **ผู้ใช้และฐานข้อมูลไว้ทดสอบ** บน MySQL, phai-sql-server, PostgreSQL และ SQL Server ในเครื่องนี้: ผมสร้าง `phs_test` ให้เองไม่ได้
  ถ้าไม่ได้รับรหัสผ่านของ root (และจะไม่อ่าน `passwords.txt`) เจ้านายสร้างให้ หรือบอกให้ผมรันคำสั่งที่จะเขียนไว้ก็ได้
- **ข้อ ข4 ตัดสินแล้ว** (คำตัดสินที่ 14, 2026-12-12, HANDOFF): ฐานข้อมูลของ PHS คือ phai-data ("เรื่อง database เรามี phai database studio
  อยู่แล้ว ใช้ได้เลย connect ได้ทุกอย่าง") จึงทำในบ้านแม่แล้วคัดลอกมาตามข้อ ข4

## คู่มือการต่อฐานข้อมูลทีละตัว (เจ้านาย 2026-12-13: "ส่วน phai-data << ฉันให้แกมาทำ manual ในการต่อ database แต่ละตัว")

แบ่งงาน: session ของ Studio ทำตัวต่อ (phai-data: `Connection::from_url`, `Session` ที่ถือการเชื่อมต่อไว้ต่อ thread, และ `phs::db`)
session นี้เขียนคู่มือ อ่าน phai-data อย่างเดียว ไม่แก้ หน้าในหมวด "ฐานข้อมูล" ของคู่มือ (ร่างให้เจ้านายแก้):

| หน้า | เนื้อหา | ทดสอบตัวอย่างกับ |
|---|---|---|
| `/database` ฐานข้อมูลไผ่ในตัวเว็บ | หน้าที่มีอยู่ + "ทดสอบอะไรไว้แล้ว" (12 เทสต์ของ shop-db) | ไฟล์ .phdb (มีแล้ว) |
| `/db` เลือกฐานและต่อ | ตารางเลือก, ที่อยู่แบบ URL (`mysql://`, `postgres://`, `sqlserver://`, `firebird://`, `phai-sql:`), `Session` ต่อ thread, รหัสผ่านไม่อยู่ในโค้ด, parameter `?`, transaction, ผลเป็นข้อความหรือ NULL | ไฟล์ .phdb ผ่าน `Session` |
| `/db-phai-sql-server` ฐานข้อมูลไผ่แบบเซิร์ฟเวอร์ | ตั้ง phai-sql-server, ผู้ใช้ของเว็บ, `mysql://` ที่พอร์ต 3307, เมื่อไรควรใช้แทนไฟล์ | phai-sql-server ในโปรเซสเดียวกับเทสต์ (ไม่ต้องใช้รหัสของเครื่อง) |
| `/db-mysql` MySQL, MariaDB, Percona, TiDB | สร้างผู้ใช้ที่มีสิทธิ์เท่าที่เว็บต้องใช้, `AUTO_INCREMENT` และ `last_insert_id`, utf8mb4 สำหรับภาษาไทย, `wait_timeout` (Session ต่อใหม่เอง), TLS | MySQL 8 ของเครื่องนี้ (รอผู้ใช้ `phs_test`) |
| `/db-postgresql` PostgreSQL, CockroachDB, YugabyteDB, TimescaleDB | `$1` แทน `?`, `INSERT ... RETURNING id`, ผู้ใช้และ schema ของเว็บ, SSL | PostgreSQL 18 ของเครื่องนี้ (รอผู้ใช้) |
| `/db-sql-server` SQL Server | `sqlserver://`, `SCOPE_IDENTITY`, trust_cert กับใบรับรองของเซิร์ฟเวอร์เอง, ผู้ใช้แบบ SQL login | SQL Server Express ของเครื่องนี้ (รอผู้ใช้) |
| `/db-firebird` Firebird | ที่อยู่ไฟล์หรือ alias ในเซิร์ฟเวอร์ | ไม่มีในเครื่อง: เขียนจากเทสต์ของ phai-data แล้วบอกว่ายังไม่ได้ลองกับเว็บ |
| `/db-ssh` ผ่าน SSH | ฐานข้อมูลที่เปิดแค่ในเครื่องของมัน, จำกุญแจเซิร์ฟเวอร์, กุญแจ ed25519 | Alpine-Phai หรือ Phai Server ใน QEMU |

Redis และ MongoDB: `from_url` ของ phai-data ยังไม่รับ (`Session` ใช้ SQL) จึงยังไม่มีหน้า จนกว่า Studio จะเพิ่ม

**ทำแล้ว 2026-12-13:** หน้า `/db` และ 5 หน้าของแต่ละฐาน มีแถบให้คลิกเลือกฐานที่หัวทุกหน้า (part `dbpick`) บนตัวต่อ `phs-db`
ของ session ของ Studio (`PHS_DB`) ตัวอย่างคือ `manual/examples/shop-any` ชุดเทสต์เดียวรันกับทุกฐาน ผลวันนี้: ไฟล์ .phdb, phai-sql-server
(ในโปรเซสของเทสต์), MySQL 8.0.27, SQL Server 2025 Express และ PostgreSQL 18.3 ผ่าน; Firebird ไม่มีในเครื่อง
ผู้ใช้ `phs_test` บน MySQL และ SQL Server ผมสร้างแล้ว รหัสผ่านอยู่ใน environment ของผู้ใช้ Windows `PHS_TEST_PASSWORD` เท่านั้น
`/db-ssh` เขียนจากผลที่ session ของ Studio ลองกับ MariaDB ใน Alpine-Phai (phai-phs 893f2d7) ยังเหลือ: Firebird (ไม่มีในเครื่อง) และความช้าของ SSH (32-43 ms ต่อคำสั่ง)
