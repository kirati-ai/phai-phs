# ภาษาไผ่ · PHS: status

สถานะทีละชิ้นและงานถัดไป ย้ายมาจาก blueprint.md ข้อ 5.1 และ 8 คำต่อคำ (2026-12-15) ของล่าสุดอยู่ใน HANDOFF.md
(2026-12-18: แถว keep-alive และอัปโหลดในตาราง ร3 แก้ให้ตรงโค้ด; ตารางอื่นยังเป็นของวันที่เขียน)

## 5.1 งานทีละชิ้น: สถานะ (2026-12-12)

> เจ้านาย 2026-12-10 ให้แบ่งงานเป็นชิ้นเล็ก ("weekly น้อยๆ"); 2026-12-11 "เริ่มไปเรื่อยๆ ทุก ร ไป" งานจึงเดินตามระยะ ร ไม่นับเป็นสัปดาห์
> แต่ละชิ้นจบในตัว มีเทสต์ จดผลใน HANDOFF; ชิ้นไหนติด (รอเจ้านาย รอ repository อื่น) ข้ามไปชิ้นถัดไปแล้วกลับมา

**ร1: หน้าตามไฟล์**

| ชิ้น | สถานะ | เหลือ |
|---|---|---|
| ร1.1 ตัวอ่านแท็กของ `.phs` | เสร็จ | |
| ร1.2 escape ตามที่ (WHATWG tokenizer) | เสร็จ | |
| ร1.3 `.phs` เป็น Rust, error ชี้บรรทัดใน `.phs` | เสร็จ | |
| ร1.4 หาหน้าจาก URL, `public/`, layout, part | เสร็จ (ตัวหาหน้าไม่ช้าลงตามจำนวนหน้า) | |
| ร1.5 แก้แล้วเห็นผล (`phs dev`) | ใช้ได้ วัดได้ 3.4 วินาที (median) | เป้า ≤ 2 วินาทียังไม่ถึง: ทางต่อตามข้อ 6.1 |
| ร1.6 `phs` CLI และ Studio | CLI เสร็จ (`new build check dev bench pack serve`); Studio ให้สีของ `.phs` แล้ว; Studio: New Project > เว็บไซต์ไผ่ (ผ่าน `phs new`), Start รัน `phs dev` เปิดเบราว์เซอร์ (phai-studio 4577932, 2026-12-13) | ไฟล์คำแปลเป็น `.pht` (ร-ข), Publish จากเมนูของ Studio |
| ร1.7 ร้านไผ่ และวัด | ร้านไผ่บน phai-sql รันบนเครื่องนี้, วัดแล้ว (docs/bench.md) | วัดบน Alpine-Phai ตอนเครื่องว่าง, เปิดจากมือถือ |

**ร3: เว็บจริง และติดตั้งบน Linux** (ทำก่อน ร2 เพราะเว็บจริงต้องใช้ก่อน)

| ชิ้น | สถานะ | เหลือ |
|---|---|---|
| FastCGI แบบ php-fpm (หลัง nginx/Apache) | เสร็จ เทสต์ด้วยคำขอแบบที่ nginx ส่ง | ลองหลัง nginx จริง (ต้องลง nginx: รอเจ้านาย) |
| `phs serve` บริการ, `site.phsa`, สลับรุ่นไม่ตัดคนใช้ | เสร็จ (สลับรุ่นในเทสต์: ไม่ได้ตอบ 0) | วัดการสลับบน Linux |
| session, login (SHA-512-crypt), CSRF ทุกฟอร์ม | เสร็จ (session เป็นไฟล์ รีสตาร์ตไม่หลุด) | session ใน phai-sql ถ้าต้องหลายเครื่อง |
| อัปโหลด | เสร็จ (ไฟล์ไหลลงดิสก์ทีละส่วนขณะอ่าน `--max-upload`, ลบเองถ้าไม่เก็บ) | |
| keep-alive, ส่งทีละส่วน, timeout ทุกขั้น | เสร็จ (keep-alive 5 วินาที ไม่เกิน 1,000 คำขอ `--keep-alive`; เทสต์ `keep_alive_*` ใน tests/server.rs; ลองด้วย curl 2026-12-18: สามคำขอบนการเชื่อมต่อเดียว) | ห้องรอแยกสำหรับการเชื่อมต่อที่ค้างไว้เกิน `queue` (ดูหัวข้อ 2026-12-15 ท้ายไฟล์) |
| ติดตั้งทั่วไป | ไฟล์ static musl x86_64, `packaging/` (systemd, OpenRC, install.sh) | aarch64, `.deb` `.apk` `.rpm`, ลองบน Debian, Alpine, Phai Server |
| 24 ชั่วโมงบน Phai Server (VM) หน่วยความจำไม่โต | ยัง | |
| Publish จาก Studio ขึ้น Phai Server | ยัง | |

**เปิดตัว**

| ชิ้น | สถานะ | เหลือ |
|---|---|---|
| เอกสาร ไทยก่อนแล้วอังกฤษ | docs/start.md, docs/bench.md | สเปกภาษาฉบับอ่านง่าย, วิธีติดตั้งฉบับเต็ม, ข้อความ error ครบสองภาษา |
| ตัวเลขพร้อมวิธีวัด | เบื้องต้น (ตัววัดเก่า เครื่องไม่ว่าง ต้องวัดใหม่): DesktopServer PHS 1.5-2.2 เท่าของ Apache + PHP 8.4 | PHP 5.6/7.4/8.2 และฐานข้อมูลเดียวกัน (รอเจ้านาย), Linux |
| เว็บของ PHS ทำด้วย PHS เอง | ยัง | |
| GitHub | เมื่อเจ้านายสั่ง (ร-จ) | |

**ความปลอดภัย** (ข้อ 6.1)

"โค้ดมีแล้ว" ไม่ได้แปลว่าเสร็จ: แต่ละ ป เสร็จเมื่อผ่าน "เสร็จเมื่อ" ของตัวเอง (ข้อ 6.1) ช่อง **ผ่านเกณฑ์** บอกข้อนั้น (Opus ตรวจเอกสาร 2026-12-12)

| ชิ้น | ผ่านเกณฑ์ "เสร็จเมื่อ" | โค้ดมีแล้ว | เหลือ |
|---|---|---|---|
| ป1 ปิดช่องที่รู้แล้ว | **ยัง** (`phs audit` บนร้านไผ่ผ่านแล้ว; เทสต์บน Linux ยังไม่ครบทุกข้อ) | **เกือบครบ (2026-12-12)**: ตรวจหัวก่อน body และไม่เขียนไฟล์อัปโหลดก่อน token, CSP มี nonce + Permissions-Policy + HSTS, cookie `__Host-`, ไฟล์ 0600/0700 และข้อมูลใต้ `public/` ไม่เริ่ม, `phs audit`, ไฟล์นิ่งเปิดด้วย phai-beneath (เทสต์บน Alpine-Phai ผ่าน) | รันเทสต์ทุกข้อบน Alpine-Phai (ป1ช `X-Forwarded-Proto` ทำแล้ว) |
| ป2 fuzz ทุกตัวอ่านหน้าประตู | **ยัง** (เกณฑ์ 2 ชั่วโมงต่อตัว วันนี้ 1 นาที) | **ทำแล้ว 2026-12-12**: `phs-fuzz` 8 ตัวอ่าน ตรวจคำสัญญาของตัวอ่านด้วย; รอบแรก 1 นาทีต่อตัว 47 ล้าน input ไม่เจออะไร; ชุดโจมตีที่รู้จักเป็นเทสต์บนเซิร์ฟเวอร์จริง | รัน 2 ชั่วโมงต่อตัว (เกณฑ์ "เสร็จเมื่อ") ตอนเครื่องว่าง; รันทุกคืน |
| ป3 กำแพงรอบแต่ละเว็บ (phai-box) | **ยัง** (ต่อออกอินเทอร์เน็ตยังไม่ถูกปฏิเสธ; ไม่มี rlimit) | **ทำแล้ว**: Landlock + seccomp + NO_NEW_PRIVS, ไม่มี shell; ทดสอบบน Alpine-Phai (Landlock ABI 7) | rlimit (phai-box ยังไม่มี: ขอ phai-os), ขีดการต่อออก (phai-fw), Windows (AppContainer, อ2) |
| ป4 `.phsa` ที่ลงนาม | **ผ่าน** (เทสต์ของ `phs serve`) | **ทำแล้ว**: `phs key new`, `pack --sign`, `verify`, `phs serve` รับเฉพาะที่ลงนามเมื่อมีกุญแจ, hash ของต้นฉบับและตัว build | ตัว `phs` เองเป็นไฟล์อัปเดตที่ลงนาม (phai-update) |
| ป5 ทนการถล่ม | **ยัง** (ยังไม่ได้วัดบน Alpine) | **ทำแล้ว**: deadline ของหัวและ body (slowloris), ขีดต่อ IP (การเชื่อมต่อ, คำขอต่อวินาที), หน่วงการ login ผิด, ขีด 64 MiB ของ part, `phs firewall` | keep-alive (phai-http), วัดบน Alpine-Phai ตอนเครื่องว่าง |
| ป6 รู้ตัวเมื่อโดน | ดูข้อ 6.1 | **ทำแล้ว**: บรรทัด log ทุกการปฏิเสธ (ไม่มีความลับ, ไม่เกิน 20 บรรทัดต่อวินาที), `phs serve status` | บล็อกอัตโนมัติผ่าน phai-fw: รอเจ้านายตัดสินค่าเริ่มต้น |
| ป7 ตอบเร็วกว่าคนร้าย | **ยัง** (เวลาใน SECURITY.md เป็นร่าง) | **ทำแล้ว**: SECURITY.md (เวลาที่สัญญาเป็นร่าง), docs/release.md | เจ้านายยืนยันเวลาใน SECURITY.md; เปิด private vulnerability reporting ใน GitHub |

**ทุก OS** (ข้อ 3.2)

| ชิ้น | สถานะ | เหลือ |
|---|---|---|
| อ1 แยกชั้น OS (`phs-os`) | `phs` รันบน Windows (พัฒนาและวัด) และ Linux musl แล้ว; `cfg` ของ OS ยังกระจายอยู่สามไฟล์ | ทั้งหมด |
| อ2 Windows เป็นบริการ | ยัง | ทั้งหมด |
| อ3 FreeBSD | ยัง | ทั้งหมด (VM ต้องขอเจ้านาย) |
| อ4 macOS | ยัง | ทั้งหมด (ต้องมีเครื่อง Mac) |
| อ5 `.phsa` หลาย OS | ยัง | ทั้งหมด |

**ห้องสมุดของ PHS** (ข้อ 3.3)

| ชิ้น | สถานะ |
|---|---|
| มีแล้ว | phai-sql, JSON, session, ตรวจฟอร์มแบบมีชนิด, รหัสผ่าน, วันที่ไทย, ตัวเลขไทย, บาท |
| ล1-ล10 | ยัง; ลำดับตามครอบครัว (ข้อ 3.4): ล1 MySQL, ล4 crypto/Decimal, ล9 regex, ล2 fetch, ล7 mail, ล5 zip แล้วที่เหลือ |

**ต่อจากนั้น:** ร2 ฟอร์ม `.phf` บนเซิร์ฟเวอร์, บัญชีไผ่ย้ายมา PHS, ร4 WASM


## 8. งานถัดไป เรียงตามลำดับ

0. Fable review รอบ v2/v3 (ข้อ 6.1 "การตรวจจากภายนอก"), แก้ตามที่เจอ; รัน `Limbs` บน Alpine-Phai เมื่อ VM ว่าง; ส่งการแก้ crates ให้ phai-os
1. เจ้านายตอบ ร-ข ถึง ร-จ (หรือปล่อยไว้ = เดินตามข้อเสนอ)
2. ความปลอดภัย ป1 และ ป2 (ข้อ 6.1) ก่อนงานใหม่อื่น แล้ว อ1 และ อ2 (ข้อ 3.2: แยกชั้น OS, Windows เป็นบริการ)
   แล้วห้องสมุดตามลำดับของครอบครัว (ข้อ 3.4: ล1 MySQL, ล4, ล9, ล2...) สลับกับงานความเร็ว (keep-alive ต้องคุยกับ phai-os)
3. ชิ้นที่ "เหลือ" ในข้อ 5.1 ทีละชิ้น: แพ็กเกจและ aarch64, โปรเจกต์ "เว็บไซต์ไผ่" ใน Studio, วัดบน Linux, 24 ชั่วโมง, เว็บของ PHS
4. บอก session ของ phai-os ว่าภาษาไผ่ใช้ `phai-http` และต้องการ keep-alive / อ่านและส่งทีละส่วนในนั้น (ร-ค)
5. รอเจ้านาย: สลับ PHP ใน Apache ของ DesktopServer เพื่อวัด, เปิด pdo_sqlite, ลง nginx บน Alpine-Phai, image ของ FreeBSD, เครื่อง Mac


## สถานะที่ย้ายมาจาก blueprint.md และ convert-blueprint.md คำต่อคำ (2026-12-15)

blueprint ไม่บอกสถานะ (blueprint-conflicts.md ข้อ 17) ส่วนข้างล่างคือข้อความเดิมของ blueprint ที่เป็นสถานะ ตัวเลข และ commit
รหัสระยะในข้อความเดิมไม่มี `PHS-` นำหน้า (ร1 = PHS-ร1 ในเล่มใหม่)
**จุดที่ต้องตัดสิน:** phai-tls ชุดที่คัดลอกไว้ใน repo นี้ทำ TLS 1.2 ด้วย (ใช้กับ rd.go.th) แต่ phai-tls ของ phai-os และแบบของครอบครัวเป็น TLS 1.3
เมื่อย้ายไปใช้ของ phai-os ต้องถามเจ้านายว่า 1.2 ไปอยู่ที่ไหน (HANDOFF ของ Studio: "TLS 1.2 ไม่ทำ ... เว้นแต่เจอเซิร์ฟเวอร์ที่ต้องใช้จริง")

**เดิมอยู่ที่ blueprint.md ข้อ 0:**

  หน้าออกแบบใน Phai Studio, รันบน Phai Server ไม่มี tokio, hyper, axum, syn: **แกนของ PHS** (`phs`, `phs-compile`, ตัวคำสั่ง `phs`) ไม่มี crate จาก crates.io เลย (Cargo.lock: 0, build `--offline`; 2026-12-12)
  ส่วนตัวต่อฐานข้อมูลยังมี: เว็บที่ใช้ phai-sql (ร้านไผ่, shop-db) ได้ crate ของ phai-sql มาด้วย 124 ตัว และ phai-data ใช้ sha1, rsa, rand, native-tls... กำลังทยอยถอดออก (ล1ค)
- **ทำแล้ว (2026-12-10):** สเปกร่าง docs/phs.md, ผลค้น docs/research.md, repository ว่างที่ build ได้, อยู่ใน Phai.phw

**เดิมอยู่ที่ blueprint.md ข้อ 3 (ตารางชิ้นส่วน คอลัมน์สถานะ):**

| ชิ้น | ที่อยู่ | หน้าที่ | สถานะ |
|---|---|---|---|
| `phai-http` | phai-os `crates/phai-http` | HTTP/1.1 จาก RFC 9110/9112 มี chunked, ขีดจำกัด, ฝั่งขอ | มีแล้ว (ปิดการเชื่อมต่อทุกคำขอ) |
| `phs` | crates/phs | ตัวรับคำขอ: กระจายงานให้ thread, หาหน้าจาก URL, ไฟล์ใน `public/`, session, CSRF, `Reply` | มีแล้ว (2026-12-12): HTTP และ FastCGI, session เป็นไฟล์ในโฟลเดอร์ข้อมูลของเว็บ, CSRF ทุกฟอร์ม, รหัสผ่าน SHA-512-crypt, อัปโหลด (ทั้ง body อยู่ในหน่วยความจำก่อน: ส่งลงดิสก์ทีละส่วนรอ phai-http, ร-ค) |
| `phs-compile` | crates/phs-compile | ตัวแปลง `.phs` เป็น Rust: อ่านแท็ก, ตรวจ HTML, escape ตามที่, ชี้บรรทัดกลับ | มีแล้ว (2026-12-11) |
| `phs-dev` | apps/phs (`phs dev`) | ตัวดูไฟล์: แก้แล้ว build ใหม่ รีสตาร์ต สั่งเบราว์เซอร์รีเฟรช | มีแล้ว ในโปรแกรม `phs` (ไม่แยก crate) |
| `phs` (โปรแกรม) | apps/phs | engine และ CLI: `serve` `new` `dev` `build` `check`, FastCGI, คุม process ของแต่ละเว็บ (ข้อ 3.1) | มีแล้ว: `new` `build` `check` `dev` `bench` `pack` (`site.phsa`) `serve` (บริการ: เว็บละ process, สลับรุ่นโดยลองก่อน, log หมุนเอง); `packaging/` มี systemd, OpenRC, install.sh |
| โปรเจกต์ "เว็บไซต์ไผ่" | phai-studio (`apps/studio`) | สร้างเว็บใหม่, Run, Publish, ตัวแก้ `.phs` | ยังไม่มี (ทำใน Studio ตามกฎแม่ลูก) |
| phai-sql | phai-sql | ฐานข้อมูลในโปรแกรมเดียวกับเว็บ | มีแล้ว |

**เดิมอยู่ที่ blueprint.md ข้อ 3.2:**

  หรือ `--until-stdin-closes` (`PHS_UNTIL_STDIN_CLOSES=1`): หยุดเมื่อท่อ stdin ปิด ให้โปรแกรมที่เปิดเว็บและถือท่อไว้ (Apache ผ่าน piped log `CustomLog "|เว็บ.exe --until-stdin-closes ..."`) เปิดและปิดเว็บไปพร้อมกับตัวเอง (2026-12-13)
| ค่าสุ่ม | `/dev/urandom` | `BCryptGenRandom` (แทนที่วิธีผสมค่าที่ใช้อยู่วันนี้) | `getentropy` | `getrandom` | เหมือน Linux |
**นักพัฒนา:** `phs new/dev/build/check` ใช้บน Windows ได้แล้ววันนี้ และต้องใช้ได้บน macOS กับ Linux ด้วย
`phs build --target` build ให้ OS อื่นได้เท่าที่ toolchain ยอม: จาก Windows ไป Linux musl ทำได้แล้ว แต่ไป macOS ต้องใช้เครื่อง Mac
| Windows แทนที่ `.exe` ที่กำลังรันไม่ได้ | แต่ละรุ่นอยู่โฟลเดอร์ของตัวเอง (`run/<เว็บ>/<รุ่น>/`, ทำแล้ว) จึงไม่ต้องทับไฟล์เดิม |
| แอนตี้ไวรัสล็อกหรือกักไฟล์ระหว่างสลับรุ่น | ลองซ้ำแบบรอนานขึ้นทีละรอบ; รุ่นที่เปิดไม่ขึ้นถูกจด และรุ่นเดิมทำงานต่อ (ทำแล้ว) |
- **อ3 FreeBSD:** rc.d, Capsicum, `pkg`; ลองใน VM (ขอเจ้านายก่อนดาวน์โหลด image)
- **อ4 macOS:** launchd, seatbelt, `.pkg`; ต้องมีเครื่อง Mac (รอเจ้านาย)

**เดิมอยู่ที่ blueprint.md ข้อ 3.3 (ตารางโปรแกรม คอลัมน์สถานะ):**

| ของ PHP | ทำอะไร | PHS | สถานะ |
|---|---|---|---|
| `php.exe` | CLI รันสคริปต์ | `phs` (new, dev, build, check, bench, pack, serve) + **`phs run file.rs`** รันงานครั้งเดียวหรืองานตามเวลา (cron) ด้วยฟังก์ชันชุดเดียวกับเว็บ | CLI มีแล้ว; `phs run` ยังไม่มี |
| `php-cgi.exe` | CGI/FastCGI ให้ IIS, nginx, Apache | `phs` รับ FastCGI | มีแล้ว |
| `php-win.exe` | รันโดยไม่เปิดหน้าต่าง console | บริการของ Windows (อ2) | ยัง |
| `php8apache2_4.dll` | mod_php: PHP อยู่ใน process ของ Apache | **ไม่ทำ:** โค้ดของเว็บอยู่ใน process ของเว็บเซิร์ฟเวอร์ ทำให้บั๊กหนึ่งตัวยึดได้ทั้งเครื่อง (PHP2Shell หนักที่สุดบน mod_php) PHS ใช้ process ของตัวเองในกำแพงเสมอ | ตัดสินแล้ว |
| `php8ts.dll` | ตัวแปลภาษา (Zend engine) | ไม่มีตัวแปลภาษาตอนรัน: หน้าถูก compile เป็นโปรแกรมตอน build | ตามการออกแบบ |
| `php8embed.lib`, `dev/php8ts.lib` | ฝัง PHP ในโปรแกรมอื่น | crate `phs` ใช้เป็น library ในโปรแกรม Rust ใดก็ได้ (`phs::serve`) | มีแล้ว |
| `phpdbg.exe`, `php8phpdbg.dll` | debugger | หน้า error ของ `phs dev` ชี้บรรทัดใน `.phs`; หยุดทีละบรรทัดผ่าน debugger ของ Studio (`phai-debug`) | ส่วนแรกมีแล้ว |
| `deplister.exe` | ดูว่า DLL พึ่งอะไร | ไม่ต้องมี: `phs` เป็นไฟล์เดียว ไม่พึ่ง DLL ใด; `phs version --parts` บอกทุกชิ้นข้างใน | ยัง (คำสั่งเล็ก) |
| `phar.phar.bat`, `pharcommand.phar` | แพ็กเว็บเป็นไฟล์เดียว | `.phsa` + ลงนาม (ป4) | มีแล้ว ยังไม่ลงนาม |
| `php.ini`, `-development`, `-production` | ตั้งค่า | `phs.toml` + `sites/*.toml`; ค่าเริ่มต้นเป็นแบบ production ที่ปลอดภัยเสมอ ส่วน `phs dev` เปิดสิ่งที่นักพัฒนาต้องใช้ | มีแล้ว |
| `ext/php_opcache.dll` | เก็บโค้ดที่แปลแล้วไว้ในหน่วยความจำ | ไม่ต้องมี: compile ไว้ก่อนแล้ว จึงเร็วตั้งแต่คำขอแรก | ตามการออกแบบ |
| `extras/ssl` | ตั้งค่าของ OpenSSL | phai-tls และ phai-crypto ของไผ่ | phai-tls ฝั่ง client มีแล้ว |
| `extras/sbom` | รายการชิ้นส่วน (SBOM) | `phs sbom`: ทุกชิ้นเป็นของไผ่ ไม่มี crate นอก จึงตอบได้ว่าทุกบรรทัดมาจากไหน | ยัง |
| `lib/enchant` | ตรวจคำสะกด | ตัดคำและตรวจคำไทย ร่วมกับ phai-office | ภายหลัง |
| `license.txt`, `news.txt`, README | เอกสาร | LICENSE (GPL-2.0-or-later พร้อมข้อยกเว้นตัวรัน), NOTICE, CHANGELOG, docs/ | มีบางส่วน |

**เดิมอยู่ที่ blueprint.md ข้อ 3.3 (ฐานข้อมูล):**

| ★ mysqli, ★ pdo_mysql, mysqlnd, pgsql, pdo_pgsql, pdo_odbc, pdo_firebird, sqlsrv | ฐานข้อมูลทุกชนิด | **`phai-data` ของ Phai Database Studio** ต่อได้ทั้ง MySQL/MariaDB, PostgreSQL, SQL Server (TDS), Firebird, MongoDB, Redis และไฟล์ phai-sql, ผ่าน SSH ได้ (phai-ssh) | `phs::db` เป็นชั้นบาง ๆ บน `phai_data::Connection` (ล1) | ส่งค่าเป็น parameter เสมอ (`execute(db, sql, params)`); ต้องเพิ่มการค้างการเชื่อมต่อต่อ thread |
| ★ openssl, sodium, hash, random | เข้ารหัส, hash, ลงนาม, ค่าสุ่ม | `phai-crypto`: SHA-2, HMAC, HKDF, AES-GCM, ChaCha20-Poly1305, X25519, Ed25519, ECDSA P-256, RSA, SHA-512-crypt | `phs::crypto` ชุดเล็กที่ใช้ผิดยาก (seal/open, sign/verify, hash, password) | ไม่มีโหมดที่อ่อน (ECB, MD5 สำหรับรหัสผ่าน) ให้เลือกเลย; รหัสผ่าน SHA-512-crypt ใช้ได้แต่ไม่ใช่ตัวที่แนะนำวันนี้: ล4 ย้ายไป **argon2id** (RFC 9106, ใน phai-crypto) ตรวจรหัสแบบเดิมได้และเปลี่ยนเป็นแบบใหม่ตอน login สำเร็จ |
| ล1ข | **ค้างการเชื่อมต่อไว้ต่อ thread** วันนี้ phai-data เปิดและปิดการเชื่อมต่อทุกครั้งที่เรียก ซึ่งเหมาะกับ Studio (ไม่ค้างอะไรไว้ลับหลังคน) แต่เว็บจะเสีย TCP, การ login และ TLS ทุกคำสั่ง จึงเพิ่มแบบที่ถือการเชื่อมต่อไว้ ตรวจว่ายังใช้ได้ก่อนใช้ ต่อใหม่เองเมื่อหลุด และแบบเดิมของ Studio ไม่เปลี่ยน | phai-studio (บ้านแม่ ทำเองตามกฎข้อ 5 พร้อมเทสต์ของ Studio) |
| ล1ค | **ไม่พึ่ง crate นอก:** phai-data วันนี้ใช้ sha1, sha2, rsa, rand, hmac, pbkdf2, base64, md5 และ native-tls (TLS ของ OS ซึ่งบน Linux คือ OpenSSL ทำให้ PHS เป็นไฟล์ static ไฟล์เดียวไม่ได้) จึงเปลี่ยนเป็น phai-crypto และ phai-tls ทีละตัว | phai-studio + phai-os (phai-crypto ยังขาด SHA-1 และ PBKDF2: บอก session ของ phai-os หรือเจ้านาย) |

- **ทำแล้ว 2026-12-13 (session ของ Studio, phs_blueprint พ2):** ล1ข ใน phai-data (`Session`), crate `crates/phs-db`
  (workspace ของตัวเอง: phai-data อยู่ใน phai-studio) ใช้ `phai-data` แบบไม่มี SSH; ร้านไผ่ใช้ phs-db แล้ว ล1ค ยังไม่ทำ:
  Cargo.lock ของร้านไผ่จึงมี native-tls, rsa และอื่นๆ เพิ่ม SSH: phai-ssh คัดลอกจาก phai-os มาไว้ที่ `crates/phai-ssh`
  (บน phai-crypto ของ phai-phs) และ phs-db ให้ phai-data ใช้ผ่าน `net::set_ssh` (`?ssh=user@host&ssh_key_file=...`)
  ลองจริงกับ OpenSSH และ MariaDB 11.8.9 ใน Alpine-Phai แล้ว: ใช้ได้ทั้งหมด ความช้าเพราะ phai-data เขียนคำขอเป็นหลายท่อน แก้แล้ว
  (Studio): หลังแก้ 9-11 ms ต่อคำสั่ง เร็วกว่า `ssh -L` ของ OpenSSH ในเส้นทางเดียวกัน (12-15 ms) ดู Studio docs/phs_blueprint.md พ2
  ล1ก ครบ: `db` / `db_key` ใน `sites/*.toml` (ไฟล์ที่มีรหัสผ่านต้อง `chmod 600`, ไฟล์ที่เว็บเปิดเองต้องอยู่ในโฟลเดอร์ข้อมูล),
  `phs new` ให้เว็บใหม่มี phs-db (`--no-db` ไม่เอา), `Db::each` อ่านทีละแถว
  เว็บฟอร์มไผ่ (Studio's phs_blueprint พ3, 2026-12-13): `crates/phs-form`, `phs new --form`: หน้าเป็นฟอร์มที่ Studio ออกแบบ
- **ระหว่างรอ ล1ค:** บน Linux ให้ต่อฐานข้อมูลในเครื่องเดียวกัน หรือผ่าน SSH ด้วย phai-ssh ซึ่งเป็นของไผ่ทั้งเส้น ส่วนบน Windows ใช้ได้ทันที

**เดิมอยู่ที่ blueprint.md ข้อ 3.3 (ความเร็ว):**

**ตัวเลขเบื้องต้น ยังอ้างเป็นตัวเลขหลักไม่ได้:** รอบเดียวที่วัดได้ PHS ราว 1.5-2.2 เท่าของ Apache + PHP 8.4 โดยทั้งสองฝั่งปิดการเชื่อมต่อทุกคำขอ แต่วัดด้วยตัววัดรุ่นเก่าที่รอให้ปิดการเชื่อมต่อ และเครื่องมีงาน build อื่นอยู่ (docs/bench.md: "ต้องวัดใหม่ทั้งหมด")
ราว 2,000 คำขอต่อวินาทีต่ำสำหรับ Rust ที่ compile แล้ว: ที่ช้าตอนนี้คือการเปิดปิด TCP ทุกคำขอบน Windows ไม่ใช่หน้าเว็บ keep-alive จึงมาก่อนและน่าจะได้มากกว่า 2 เท่า ตามลำดับผลที่คาด:

1. **keep-alive ใน phai-http (ร-ค):** ตัดเวลาต่อ TCP ทุกคำขอ น่าจะได้มากที่สุด
2. **ไฟล์นิ่ง:**
   - บีบด้วย gzip ไว้ก่อนตอน pack
   - มี ETag และตอบ 304 (phai-web ทำไว้แล้ว ยกมาใช้)
   - ใส่ `Cache-Control` ยาวสำหรับไฟล์ที่ชื่อมี hash
3. **หน้า:**
   - เขียนส่วน HTML ที่คงที่เป็นไบต์ที่เตรียมไว้แล้ว (ทำแล้ว)
   - ลดการจองหน่วยความจำต่อคำขอ และวัดด้วย `phs bench --alloc`
4. **ฐานข้อมูล:** การเชื่อมต่อค้างไว้ต่อ thread (ทำแล้ว), คำสั่ง SQL เตรียมไว้ครั้งเดียว และ cache ผลที่หน้าประกาศไว้เอง

**เดิมอยู่ที่ blueprint.md ข้อ 3.4:**

| **เว็บของครอบครัว** | `site/` ของ phai-sql, phai-database-studio, phai-studio และ `publish/` ของ phai-desk: หน้านิ่งที่มี `router.php` ไว้ดูในเครื่อง | `parse_url`, ส่งไฟล์, กันโฟลเดอร์ `storage/` | ไฟล์นิ่ง + กันเส้นทาง (มีแล้ว); `release.json` และหน้าดาวน์โหลด |
| **ชุมชนคนรัก Rust** (phai-studio `site/board.php`) | กระดานถามตอบ ไม่ต้องสมัคร มีหลังบ้าน `/board/admin` จำกัด login ห้าครั้งต่อสิบห้านาที | SQLite, session, login | phai-sql, session, login (มีแล้ว) + ขีด login ต่อ IP (ป5) **เป็นเว็บจริงตัวแรกที่ย้ายได้เลย** |
PHS เตรียมห้องสมุดให้พร้อม และบอกเจ้านายเมื่อพร้อม

**เดิมอยู่ที่ blueprint.md ข้อ 3.5 (เลขรุ่น):**

| **v0.1.0-preview.1** | **ตอนนี้** (tag ในเครื่อง ยังไม่ push) | ร1 กับ ร3 ส่วนใหญ่ที่มีแล้ว (79 เทสต์ผ่าน, ตัวเลขใน docs/bench.md) ให้ครอบครัวเริ่มลองย้ายกระดานชุมชนได้ ยังไม่สัญญาว่ารูปแบบจะไม่เปลี่ยน |

**เดิมอยู่ที่ blueprint.md ข้อ 5:**

### ร1: หน้าตามไฟล์ (เริ่ม 2026-12-11; สถานะในข้อ 5.1)
   **เกณฑ์: แก้ `.phs` หนึ่งบรรทัดถึงเห็นในเบราว์เซอร์ ≤ 2 วินาทีบนเครื่องของเจ้านาย** (วัดและจด)
7. **ร1.7 วัด:** หน้า 100 แถวจาก phai-sql, คำขอต่อวินาทีบนเครื่องของเจ้านายและบน Alpine-Phai (VM), หน่วยความจำ จดตัวเลข
### ร3: เว็บจริง และติดตั้งบน Linux ทั่วไป (ทำอยู่; สถานะในข้อ 5.1)

**เดิมอยู่ที่ blueprint.md ข้อ 6.1 (บทเรียน: วันนี้ / ช่องที่ยังเหลือ):**

| บทเรียน | PHS วันนี้ | ช่องที่ยังเหลือ |
|---|---|---|
| 1. บั๊กในโค้ดที่ทำงาน **ก่อน** โค้ดของเว็บ โดนทุกเว็บพร้อมกัน | ตัวอ่าน HTTP, FastCGI, multipart, cookie, ฟอร์ม และ URL มีขีดจำกัดทุกตัว | ยังไม่เคย fuzz; ฟอร์ม multipart ถูกอ่านและเขียนลงดิสก์ **ก่อน** ตรวจ CSRF |
| 2. หน่วยความจำไม่ปลอดภัยพาไปถึงการรันโค้ด | `#![forbid(unsafe_code)]` ใน phs, phs-compile, phs-convert, phs-db, phs-form, phs CLI, phai-http, phai-tar, phai-gzip (ของ Studio); phai-crypto เป็น `deny` ที่ยอมให้มี `unsafe` ไฟล์เดียว (`aes_ni.rs`, 2026-12-18); ไม่มี crate จากนอก | `tests/no_unsafe.rs` ล้มเมื่อ crate ใดเอาออก (2026-12-16, docs/cert/phs.md) |
| 3. ของของคำขอหนึ่งไปถึงอีกคำขอ | `Request` ถูกทิ้งทั้งก้อนเมื่อจบคำขอ ที่ใช้ร่วมกันมีแค่ session (ด้วย id) และตารางหน้า (คงที่) | `.rs` ของเว็บยังเขียน `static` หรือ `thread_local!` ที่ถือของของคำขอได้ |
| 4. ทางออกตอนผิดพลาดที่ทำไม่จบ | panic ถูกคืนทุกอย่างตามลำดับ (unwind) แล้วตอบ 500; งบหน่วยความจำต่อคำขอ `--max-memory` (256 MB, 2026-12-16): เกินแล้วหน้าหยุดที่การเขียนครั้งถัดไป ตอบ 500 thread ทำงานต่อ, จะจองเกิน 1.5 เท่าโดยไม่เขียน thread นั้นหยุดค้าง ตอบ 500 และมี thread ใหม่แทน; หน่วยความจำของเครื่องหมดจริงจะปิด process (ล่ม แต่ไม่ถูกยึด) แล้ว `phs serve` เปิดให้ใหม่ | thread ที่หน้าเว็บเริ่มเองไม่ถูกนับ (docs/cert/phs.md "งบหน่วยความจำ") |
| 5. จากตัวแก้ถึงการโจมตีใช้เวลาเป็นชั่วโมง และคนร้ายใช้ AI อ่าน diff แล้วเขียน exploit | `phs serve` สลับรุ่นได้โดยไม่ตัดคนใช้ (ทดสอบแล้ว: ไม่ได้ตอบ 0) | ยังไม่มีการลงนามรุ่น ยังไม่มีทางออกตัวแก้ที่เร็วและเชื่อได้ |

**เดิมอยู่ที่ blueprint.md ข้อ 6.1 (เครื่องมือของ phai-os):**

### เครื่องมือของ phai-os ที่ใช้ได้ (อ่านแล้ว 2026-12-12; ใช้ผ่าน path dependency ไม่แก้ในนั้น)
| `phai-beneath` | เปิดไฟล์ใต้โฟลเดอร์ด้วย openat2 RESOLVE_BENEATH, ไม่ตาม link ใด ๆ ไม่มีช่วงระหว่างตรวจกับเปิด | ไฟล์ใน `public/` (วันนี้ใช้ canonicalize แล้วเปิดทีหลัง ซึ่งมีช่วงให้สลับเป็น link ได้) (ป1) |
| `phai-tls` | TLS 1.3 ของไผ่ (ตอนนี้เป็นฝั่ง client มี `server.rs` เริ่มแล้ว) | HTTPS ในตัว ไม่ต้องพึ่ง Apache หรือ nginx ข้างหน้า (ต่อจากนั้น; ไม่แนะนำจนกว่าใบรับรองครบ) |

**เดิมอยู่ที่ blueprint.md ข้อ 6.1 ป1:**

- **ทำแล้ว 2026-12-12** (commit ป1ก-ป1ฉ):
  - คำขอที่เปลี่ยนข้อมูลถูกตรวจ `Sec-Fetch-Site`, `Origin` และ cookie ก่อนแกะ body; multipart ไม่เขียนไฟล์จนกว่า `_csrf` (ซึ่ง compiler ใส่เป็นช่องแรกของฟอร์ม) มาก่อนและถูก
  - CSP: script ได้จากเว็บเองหรือที่มี nonce ของคำตอบนั้น compiler ใส่ nonce ในทุก `<script>` ของหน้าเอง ค่าที่หลุดที่ก็ยังรันไม่ได้;
    `object-src 'none'`, `base-uri 'self'`, `frame-ancestors 'self'`; หน้าเปลี่ยนเองได้ด้วย `req.set_header` ซึ่ง `phs audit` เห็น
  - cookie เป็น `__Host-` เมื่อเป็น HTTPS และอ่านเฉพาะชื่อนั้น
  - `phs audit`: error `unsafe`, `static mut` (`phs check` ไม่ผ่าน); warning `thread_local!`, `static` ที่เปลี่ยนค่าได้, SQL ด้วย `format!`, `Command`,
    `main.rs` ไม่มี `forbid(unsafe_code)`; note ทุกที่ที่เปิดค่าปลอดภัยเอง; ยอมรับด้วย `phs-audit: ok เหตุผล` ซึ่งยังแสดงอยู่ (ร้านไผ่มี 1 ที่: lock ตอนสร้างฐานข้อมูล); ไม่อ่านโค้ดเทสต์ซึ่งไม่อยู่ในโปรแกรมที่ขึ้นเซิร์ฟเวอร์ (`#[cfg(test)]`, ไฟล์ของ `#[cfg(test)] mod x;`, `#![cfg(test)]`, `tests/`, `benches/`; 2026-12-13)
  - ไฟล์นิ่งเปิดครั้งเดียวแล้วส่ง handle นั้น บน Linux ด้วย openat2 ใต้ `public/` ไม่ตาม `..` และ link ใด ๆ (เข้มกว่าเดิม: link ที่ชี้ในโฟลเดอร์ก็ไม่ตาม)
  - **ข้อยกเว้นของ forbid(unsafe):** `phai-beneath` ของ phai-os มี `unsafe` ที่เรียก syscall (openat2) อยู่ในตัวเล็ก ๆ ที่เดียว; crate ของ PHS เองยัง forbid ทั้งหมด
  - **ยังเหลือ:** `is_https` เชื่อ `X-Forwarded-Proto` จากใครก็ได้ (ผลวันนี้: คนส่งเองได้แค่ cookie Secure และ HSTS ที่เบราว์เซอร์ของเขาเองทิ้ง)
    ควรเชื่อเฉพาะเมื่อมาจาก proxy ที่ตั้งไว้ (`trust_proxy` ใน `phs.toml`) และ FastCGI ใช้ param `HTTPS`

**เดิมอยู่ที่ blueprint.md ข้อ 6.1 ป2:**

**ป2 fuzz ทุกตัวอ่านที่อยู่หน้าประตู** (ใช้ `phai-fuzz` เป็น library) **ทำแล้ว 2026-12-12**
- `apps/phs-fuzz` (ไม่อยู่ใน `phs` ที่ติดตั้ง): http, fastcgi, multipart, path (และไฟล์ใน public/), escape, compile, toml, phsa;
  แต่ละตัวตรวจคำสัญญาด้วย (path ที่แกะแล้วไม่มี `..`, ไฟล์ที่ส่งอยู่ใน public/, `.phsa` ไม่เขียนนอกโฟลเดอร์, ข้อความที่ escape ไม่มี `<`)
- รอบแรก 1 นาทีต่อตัว: http 11.8 ล้าน, fastcgi 9.8 ล้าน, toml 9.7 ล้าน, escape 7.6 ล้าน, path 5 ล้าน, compile 3 ล้าน, multipart 280,000,
  phsa 20,000 (เขียนดิสก์) ไม่เจออะไรเลย
- `known_attacks` บนเซิร์ฟเวอร์จริง: smuggling (CL+TE, CL สองค่า, TE แปลก), header พับบรรทัด, CR ใน header, path ออกนอก public/ 15 แบบ, path 100 KB
- ระหว่างทำพบและแก้: ชื่อ header จากโค้ดหน้าไม่ถูกตรวจ และหน้าตั้ง `Content-Length`/`Transfer-Encoding` เองได้ (`out::clean_fields`);
  `Reply::redirect("/\t/evil")` เบราว์เซอร์อ่านเป็น `//evil` (open redirect) ตอนนี้ปฏิเสธตัวควบคุมและ `\` ทุกตัว

**เดิมอยู่ที่ blueprint.md ข้อ 6.1 ป3:**

**ป3 กำแพงรอบแต่ละเว็บ** (`phai-box` บน Linux; Windows, macOS, FreeBSD ใช้กำแพงของตัวเองตามตารางข้อ 3.2)
**ทำแล้ว 2026-12-12** (`crates/phs/src/wall.rs`): เว็บตั้งกำแพงเองก่อน thread แรกเมื่อ `phs serve` ขอ (`PHS_WALL=1`; `wall = "strict"` ไม่เริ่มถ้าไม่ครบ,
`"0"` ปิด) บน Alpine-Phai: `/bin/sh`, busybox, `/etc/shadow`, เขียน `/etc/passwd`, เขียนทับโปรแกรมตัวเอง, เพิ่มไฟล์ในรุ่นของตัวเอง, อ่านไฟล์เว็บอื่น,
เขียน `/tmp` ถูกปฏิเสธทั้งหมด; ข้อมูลของตัวเอง ไฟล์ของตัวเอง และพอร์ตใช้ได้; ร้านไผ่รันครบใน strict
ยังเหลือ: rlimit (phai-box ไม่มี ต้องขอ phai-os), การต่อออกได้เฉพาะที่ตั้งไว้ (Landlock เปิด/ปิด TCP ได้ทั้งหมดเท่านั้น: ทางคือ phai-fw ตามผู้ใช้ของเว็บ)

**เดิมอยู่ที่ blueprint.md ข้อ 6.1 ป4:**

**ป4 รันได้แค่โค้ดของเจ้าของ** **ทำแล้ว 2026-12-12** (`apps/phs/src/sign.rs`): ลายเซ็นเป็นสมาชิกแรก `phsa.sig` ของ ustar
(Ed25519 ทับ SHA-512 ของทุกไบต์หลังมัน) ยังเป็นไฟล์เดียว; `phs serve` คัดลอกไฟล์มาที่โฟลเดอร์ของตัวเองก่อน แล้วตรวจและแกะสำเนานั้น (สลับไฟล์หลังตรวจไม่ได้);
ไม่มีกุญแจใน `/etc/phs/keys/`: รับที่ไม่ลงนามแต่จด log ทุกครั้ง (ข้อเสนอ: เจ้านายแก้ได้ให้เข้มเสมอ); ยังเหลือ: ตัว `phs` ลงนามผ่าน phai-update

**เดิมอยู่ที่ blueprint.md ข้อ 6.1 ป5:**

**ป5 ทนการถล่ม** **ทำแล้ว 2026-12-12** (`crates/phs/src/guard.rs`; ค่าเริ่มต้น: หัว 10 วินาที, body ≥ 16 KB/s, 32 การเชื่อมต่อและ 100 คำขอต่อวินาที
(ทีละ 200) ต่อที่อยู่, login ผิดเกิน 3 ครั้งรอ 1, 2, 4 ... สูงสุด 15 นาที ไม่ล็อก) และ 503 ตอนคิวเต็มไม่หายเป็น reset แล้ว;
`phs firewall` พิมพ์บรรทัดให้ phai-fw (phs ไม่แตะ nf_tables เอง: เครื่องหนึ่งมีเจ้าของกฎเดียว)

**เดิมอยู่ที่ blueprint.md ข้อ 6.1 ป6, ป7:**

**ป6 รู้ตัวเมื่อโดน** **ทำแล้ว 2026-12-12** (`crates/phs/src/log.rs`, `apps/phs/src/status.rs`) ยกเว้นบล็อกอัตโนมัติ (รอเจ้านาย)
**ป7 ตอบเร็วกว่าคนร้าย** **ทำแล้ว 2026-12-12**: `SECURITY.md`, `docs/release.md`

**เดิมอยู่ที่ blueprint.md ข้อ 6.1 (การตรวจจากภายนอก รอบที่ 2 และ 3 ทั้งส่วน):**

### การตรวจจากภายนอก รอบที่ 2 และ 3 (Gemini, 2026-12-12)

เจ้านายให้ Gemini ตรวจในสำเนา `phai-phs-v2` (รายงาน `code_security_audit_v2.md`, `_v3.md` อยู่ที่นั่น ไม่ commit ที่ไหน) แล้วให้ session นี้
"อ่าน v2 และ v3 แก้ไข แล้วแก้ไขไปในชั้นเดียวกันเลย" ทุกข้อตรวจกับโค้ดของ main ก่อน ข้อจริงแก้ด้วยเทสต์ที่ล้มก่อนแก้ (commit ace8510,
c050b48, 0f80a7e และการเปลี่ยน `Limbs` ถัดไป; รายละเอียดใน HANDOFF)

| ชั้น | สิ่งที่ปิด | ตรวจบน |
|---|---|---|
| ตัว compile | JS ใน `<script>` (regex หลัง return/if, template ซ้อน, comment, สตริงขึ้นบรรทัด), ค่าใน `<script src>` และ `javascript:`, comment จบตามเบราว์เซอร์, svg/math, entity, `<div/>`, ฟอร์ม post ที่ action เป็นค่าไม่ส่ง token ไปเว็บอื่น, address ชนกัน | Windows |
| `phs audit` | forbid(unsafe) ในโค้ดจริง, การยอมรับต้องมีเหตุผล, `br"`, `Command as`, SQL ต่อสาย, Rust ในแท็กของ `.phs` | Windows |
| runtime | IP จริงหลัง proxy (X-Forwarded-For จาก proxy ที่เชื่อเท่านั้น, FastCGI ด้วย), ผู้เขียนเดียวต่อการเชื่อมต่อ, IPv6 ต่อ /64, ขีดจำกัดแยกกัน, รหัสผ่าน ≤ 4096, `Reply::file` ไม่ส่งไฟล์ภายใน, db หลัง panic, thread ค้างมีเพดาน, session/CSRF/CSV, อัปโหลดแบบไหลลงดิสก์ (`--max-upload`) | Windows + Alpine-Phai |
| `phs serve` | `.phsa` ชื่อซ้ำ, แพ็กเกจผูกกับเว็บ, ห้ามย้อนรุ่นข้าม restart, โฟลเดอร์เหนือ data ของ root, log 0600 | Windows (+ ส่วน root บน Alpine-Phai) |
| phai-http | ไม่จองหน่วยความจำก่อนข้อมูลมา, ฉีดหัวข้อ, framing ซ้ำ, ตัวควบคุม, `#`, สถานะนอกช่วง | Windows + Alpine-Phai |
| phai-crypto | RSA e, ECDSA DER เข้ม, x25519 ศูนย์ทั้งหมด, AES ขนาดคีย์และเพดาน GCM, ล้างความลับ (`wipe` ฟังก์ชันเดียวที่ unsafe, `wipe_stack`, W ของ SHA, `Limbs` ล้างตัวเอง) | Windows + Alpine-Phai (ยกเว้น `Limbs`: Windows และ build musl ผ่าน รอ VM) |
| phai-box | seccomp กรอง socket เสมอ (netlink EPERM, getaddrinfo ยังได้), landlock เปิดครั้งเดียว, handle บน Windows | Alpine-Phai (`phai-box-try` ปฏิเสธ 11/11) |
| phai-beneath | นอก Linux: symlink/junction, สลับระหว่างตรวจ (Windows ถามที่อยู่จริง), hard link (EMLINK), truncate หลังตรวจ | Windows + Alpine-Phai |

ข้อที่ Gemini เขียนผิด: 403 จาก `last_url_external` และ X-Forwarded-For หลายบรรทัดเป็นบั๊กในโค้ดของ Gemini เอง (main ไม่มี); tags.rs
จริงแต่ไม่ใช่ช่องโหว่ ข้อที่ไม่มีใครเอื้อมถึง: ค่าใน register ของ CPU, สำเนาที่ผู้เรียกเก็บไว้เอง, ระบบนอก Linux และ Windows ใน phai-beneath

**ยังต้องทำ:** (1) ~~Fable review~~ ตรวจแล้ว 2026-12-13: 6.3/10 (`docs/review-fable-2026-12-13.md`), แก้แล้ว F-01, F-02 (ห้องรอ: thread ได้ connection เมื่อหัวครบ, body ต่อที่อยู่ไม่เกินหนึ่งในสี่ของ thread), F-03 ถึง F-24 ทั้งหมด (รอเจ้านายเฉพาะส่วนของ F-21: ช่องทางใน SECURITY.md, การลงนามตัว phs และ install.sh, ผู้ใช้แยกต่อเว็บ); (2) รันการเปลี่ยน `Limbs` บน Alpine-Phai เมื่อ VM ว่าง (ทางนั้นกำลังแก้โค้ด);
(3) ส่งการแก้ใน crates ของ phai-os (รายการใน crates/FROM-PHAI-OS.md) ให้ session ของ phai-os; (4) ป1-ป7 ยังต้องผ่าน "เสร็จเมื่อ" ของตัวเอง

**เดิมอยู่ที่ convert-blueprint.md ข้อ 0:**

- **ตอนนี้ (2026-12-14, บัญชีไผ่ · Phai ERP):** 570 ไฟล์ 52,793 บรรทัด อ่านได้ทุกไฟล์; โค้ดเป็น Rust 569 ไฟล์ (class 210, method 1325);
  จุดที่แปลงไม่ได้ในโค้ด **0**; หน้าจอเป็น `.phs` 243 จาก 288 (อีก 45 รันผ่านโค้ด Rust); e2e เทียบกับ PHP ผ่าน 763 จาก 765 (99.7%);
  ฟังก์ชัน PHP ที่ ERP เรียกแต่ phs ยังไม่มี: **0** (ครบเมื่อ 2026-12-14 ค่ำ: curl, socket, TLS ของไผ่เอง, http stream; ข้อ 5).

**เดิมอยู่ที่ convert-blueprint.md ข้อ 5 (ทั้งส่วน):**

## 5. runtime ที่เคยขาด และทางที่ปิดแล้ว (2026-12-14)

ที่ ERP เรียกแต่ phs::php ไม่มี (12 ตัว): `curl_*` (src/Core/Ai/Provider.php), `stream_socket_client`, `stream_socket_enable_crypto`,
`stream_set_timeout` (src/Core/Mail.php, SMTP), `stream_context_create`, `http_get_last_response_headers` (Esign/EnvelopeRemote.php),
`opcache_invalidate` (Core/App.php). **ครบทั้ง 12 แล้ว.** Rust ไม่มี HTTP หรือ TLS ในไลบรารีมาตรฐาน และ crate ข้างนอก (libcurl ของ C,
reqwest/ureq) ขัดกฎเขียนเองจากสเปก จึงเขียนเอง:

| ชิ้น | ที่อยู่ | ทำอะไร | commit |
|---|---|---|---|
| **phai-tls** TLS 1.3 | `crates/phai-tls` (client.rs) | RFC 8446 ฝั่งเรียก: X25519, P-256/P-384 (HelloRetryRequest), AES-128/256-GCM, ChaCha20-Poly1305, ECDSA/RSA-PSS | e8377a8 |
| ใบรับรอง X.509 | x509.rs, roots.rs | RFC 5280/6125: สาย, เวลา, CA, ลายเซ็น, ชื่อ; รากของเครื่อง (Windows ROOT store, Linux bundle, `PHAI_TLS_CA_FILE`) | e8377a8 |
| TLS 1.2 | client.rs `tls12` | RFC 5246: ECDHE + AEAD เท่านั้น, extended master secret (RFC 7627), กันถูกบังคับลดรุ่น (DOWNGRD) | bfeb7c6 |
| ใบที่ถูกเพิกถอน | revoke.rs | OCSP แนบมา (status_request) → ถาม OCSP (RFC 6960) → CRL (RFC 5280) จำไว้ถึง nextUpdate; `Config.revocation` Off/Soft/Hard | 1ee01e1 |
| curl | `crates/phs/src/php/net.rs` | `curl_init/setopt/setopt_array/exec/getinfo/error/errno/close/reset/version`: POST, header, chunked, gzip, redirect, timeout, multipart | 8cbcaa9 |
| socket | net.rs + proc.rs | `stream_socket_client` (tcp://, ssl://), `stream_socket_enable_crypto` (STARTTLS), `stream_set_timeout`; ใช้ fgets/fwrite/fclose ได้ | 8cbcaa9 |
| http stream | net.rs + file.rs | `stream_context_create`, `file_get_contents('http(s)://…', false, $ctx)`, `http_get_last_response_headers`, `opcache_invalidate` (false) | 356ddd8 |
| extension_loaded | text.rs | `curl`, `openssl` ตอบ true (โปรแกรมที่แปลงแล้วตรวจก่อนเรียก HTTP ภายนอก) | bb2a6c4 |

**วัดแล้ว (2026-12-14):**
- **phai-tls กับเครื่องจริง:** TLS 1.3 กับ google, cloudflare, github, mozilla, scb, kasikornbank, bot.or.th, phai-studio.monrak.net
  (handshake 57-470 ms); TLS 1.2 กับ rd.go.th (กรมสรรพากร) 335 ms; ใบหมดอายุ, ชื่อไม่ตรง, ออกเอง, รากไม่รู้จัก, ถูกเพิกถอน
  ถูกปฏิเสธพร้อมเหตุผลภาษาไทย (curl error 60).
- **ผ่านหน้า ERP ที่แปลงแล้ว** (สำเนา erp4, ฐานข้อมูลไผ่ของสำเนา): อีเมลทดสอบและคำขอ HTTPS ภายนอก ไปเซิร์ฟเวอร์จำลองได้ 200 (0.64 s, 1.14 s)
  เนื้อความไทยถูก; ของจริงไม่ใช้บัญชี: Gmail STARTTLS ตอบ 530 และบริการภายนอกตอบ 401 กลับมาในหน้า.

**ที่ยังไม่ทำ (รู้อยู่):** ตรวจการเพิกถอนเฉพาะใบของเซิร์ฟเวอร์ ไม่ตรวจ CA ชั้นกลาง; ไม่มี TLS 1.1/1.0 (ตั้งใจ); ไม่มี RSA key transport
และ CBC; ยังไม่มีกุญแจทนควอนตัม (X25519MLKEM768) และ ECH; การเชื่อมต่อครั้งแรกกับแต่ละเว็บช้าลง 0.3-0.8 s จากการถามการเพิกถอน.

**เดิมอยู่ที่ convert-blueprint.md ข้อ 7, 8:**

- **เทสต์ของตัวแปลง:** `cargo test -p phs-convert` (lib 28; run_php และ run_site แปลงโปรแกรม PHP แล้วรันเทียบกับผลของ PHP 8.2).
- **เว็บจริง:** แปลงบัญชีไผ่ทั้งเว็บ นับจุดที่แปลงไม่ได้ (0 เมื่อ 2026-12-14) และ e2e เทียบ PHP (99.7%).
- **กฎ:** ตัวเลขที่บอกเจ้านายมาจากการรันบนโค้ดสุดท้าย พร้อมวันที่.
1. ~~`phai-tls` + `curl_*` + `stream_socket_*` + ฟังก์ชันที่เหลือ (ข้อ 5)~~ เสร็จ 2026-12-14.

## 2026-12-15: load on PHS's own HTTP server (Studio's session, at the owner's word)

`crates/phs/examples/load.rs` (`cargo run -p phs --example load -- 2 --levels 10,200,10000`): the server in
the same process on 127.0.0.1, `Config::default()` (44 threads, queue 2,816 on this PC), per-address limits
off (all load is one address; `--door` keeps them), K keep-alive connections held by at most 250 client
threads (K/250 each), each round one `GET /` per connection. Every run appends to `docs/load-history.csv`.
This PC: Windows 11, MONRAK-NOTEBOOK, 22 threads, **debug build**, 2 s per level, second run:

| K | req/s | 200 | 503/429 | refused at connect | p50 / p99 / max ms | stayed up |
|---|---|---|---|---|---|---|
| 10 | 26,145 | 52,406 | 0 | 0 | 0.2 / 1.2 / 5.1 | yes |
| 200 | 37,756 | 101,773 | 0 | 0 | 0.3 / 36.7 / 368 | yes |
| 10,000 | 748 | 16,355 | 0 counted | 245 (os error 10061) | 171 / 20,175 / 21,749 | yes |

At 10,000 the server logged "refused 503 the lobby is full" many times (first run) yet the client counted
no 503. Looked into 2026-12-15 (HANDOFF, same date): those 503s went to kept connections the client had not
asked on again (one round outlasted the 2 s: 9,940 connections, 9,940 answers in a rerun at 0e4d86d, 0 503, 60
refused, p99 8.3 s), and the closer, one blocking thread with a queue of 256, dropped the rest unanswered under a
flood; the refused connects came from std's listen backlog (128), the long p99 partly from load.rs counting
later connects in a request's time. Peak
open at once was 4,846 of 10,000 (connections the server closed were opened again next round). Nothing
hung: every client thread ended, a fresh `GET /` answered 200 after each level. Not run (stopped at the
owner's word): 50,000 and 100,000 (they need client sockets on several 127.x source addresses, which std
cannot bind; Windows' ~16,000 ephemeral ports per address), `--close`, `--door`, a release build.

### 2026-12-15 (later): the fix, and the numbers after (Studio's session, at the owner's word)

Fixed: the closer holds turned-away connections without blocking (the 503/429 with Retry-After written at once,
the sending side closed, the request read off until the visitor closes, at most 4,096 for at most 1 s each); a
full lobby closes a quiet kept connection gently instead of an unasked 503; the listener's backlog is 4,096
(`--backlog`, `phai_sys::listen`; Windows takes 200-65,535, Linux caps at `net.core.somaxconn`, said at start);
load.rs connects and asks once on every connection before the clock starts. Same PC, debug, 2 s:

| K | run | req/s | 200 | 503 | refused at connect | reset | p50 / p99 / max ms |
|---|---|---|---|---|---|---|---|
| 200 | before (15:46) | 37,756 | 101,773 | 0 | 0 | 0 | 0.3 / 36.7 / 368 |
| 200 | after (16:01) | 51,835 | 106,821 | 0 | 0 | 1 | 0.2 / 7.9 / 959 |
| 10,000 | before (15:46) | 748 | 16,355 | 0 | 245 | 0 | 171 / 20,175 / 21,749 |
| 10,000 | after (16:01) | 4,199 | 8,436 | 6,246 | 0 | 348 | 1,114 / 1,867 / 1,906 |

The 10,000 rows are not measured alike (before: a request's time held its thread's later connects). What is
left at 10,000: the lobby holds `queue` connections (2,816 here), so of 10,000 kept visitors only about 3,200
stay kept after their first answer; the rest are closed gently (the 348 resets: a request written on one the
server had closed) or, asking, get 503. A larger room for quiet kept connections, apart from the threads' queue,
is the next step if the owner wants 10,000 kept at once.
