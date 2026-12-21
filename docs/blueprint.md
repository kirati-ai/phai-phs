# ภาษาไผ่ · PHS (Phai Hypertext Server): blueprint

> เล่มนี้คือแบบของภาษาไผ่ การตัดสินใจพร้อมวันที่อยู่ใน [decisions.md](decisions.md) สถานะอยู่ใน [status.md](status.md) และ HANDOFF.md
> สเปกของภาษาอยู่ใน docs/phs.md แผนของตัวแปลงอยู่ใน [convert-blueprint.md](convert-blueprint.md)
> แบบของทั้งตระกูล: `D:\Project.Rust\phai-studio\docs\blueprints.md` ส่วนที่เป็นของ Studio (โปรเจกต์เว็บใน Studio, F5, เว็บฟอร์มไผ่): `phai-studio/docs/phs_blueprint.md`
>
> **หลักของแบบ:**
> - **ตัวหลักของ PHS เข้มงวด:** คอมไพล์เป็น Rust ไม่มีตัวแปลภาษาตอนรัน ไม่มี eval, unserialize หรือ include ที่คำนวณตอนรัน
>   รันโปรแกรมอื่นไม่ได้ regex ไม่ backtrack ของที่ PHP เดิมต้องมีเพื่อย้ายโปรแกรมเก่า (include ที่คำนวณ, serialize,
>   Reflection, regex แบบ backtrack ที่จำกัดก้าว, proc_open) อยู่ใน **ชั้นเข้ากันได้ (compat)** ที่เปิดเองรายเว็บเท่านั้น (ข้อ 5.3)
> - **หน้า .phs มีสองแบบ:** แบบที่คนเขียนเองด้วย editor ไหนก็ได้ กับแบบที่ Studio เขียนจากฟอร์ม (หัวไฟล์บอกไว้ ห้ามแก้เอง)
>   เหมือน `.rs` กับ `_ui.rs`
> - **ชั้นล่างใช้ของ phai-os:** phai-http, phai-tls (TLS 1.3 ทั้งสองฝั่ง และ TLS 1.2 เฉพาะฝั่งขอ), phai-ssh, phai-crypto มีชุดเดียวที่ phai-os
>   repo นี้ไม่มีสำเนาของมัน ส่วนที่ PHS ต้องการแต่ยังไม่มี เพิ่มที่ phai-os พร้อมเทสต์
> - **ประตูต้องมีใบรองรับ:** ส่วนที่หันออกเน็ตหรือถือความลับ (phai-http, phai-tls, phai-crypto, phai-ssh และตัวรับคำขอของ PHS เอง) เป็นทางหลักของเว็บได้
>   เมื่อใบรองรับครบตามมาตรฐานของ phai-os `docs/cert/README.md`: ทุกข้อของสเปกมีเทสต์, เวลาคงที่ในส่วนที่ถือความลับ, เพดานทุกตัวอ่าน, fuzz แล้วไม่ล้ม
> - **ไม่มี AI ใน PHS:** เว็บที่อยากเรียกบริการ AI ทำเองผ่าน HTTP ธรรมดา (`phs::fetch`, curl ของชั้นเข้ากันได้) เป็นของเว็บนั้น คนเลือกเปิดเอง ไม่ติดมากับ PHS
> - **รหัสระยะของเล่มนี้ขึ้นต้นด้วย `PHS-`** (PHS-ร, PHS-อ, PHS-ล, PHS-ป, PHS-ก) ไม่ชนกับรหัสของ phai-os และเล่มอื่น

## 0. สรุปหน้าเดียว

- **ภาษาไผ่ คือ Rust บนเว็บแบบที่ PHP ทำ และเป็น engine ที่ใครก็ติดตั้งได้แบบ PHP: Linux ก่อน (ข้อ 3.1) และทุก OS (Windows, macOS, BSD, Phai OS: ข้อ 3.2):** หนึ่งไฟล์เป็นหนึ่งหน้า (`shop.phs` คือ `/shop`) HTML ปนแท็ก
  `<?= ?>` และ `<?phs ?>` เซิร์ฟเวอร์สร้าง HTML ส่งไป แก้ไฟล์แล้วรีเฟรชก็เห็นผล
- **ต่างจาก PHP:** ทุกหน้า compile เป็น Rust ก่อนขึ้นเว็บ ความผิดเจอตั้งแต่ build; ค่าที่แสดงถูก escape ตามที่ที่มันไปอยู่เสมอ;
  หน้า (`.phs`) แสดงค่า ส่วนโค้ด (`.rs` ข้างหน้า) ดึงข้อมูลและตอบ event เหมือนฟอร์ม `.phf` กับ `.rs` ของ Studio
- **ทุกชิ้นเป็นของไผ่:** เซิร์ฟเวอร์ HTTP คือ `phai-http` ของ phai-os (RFC 9110/9112), ฐานข้อมูลคือ phai-sql,
  หน้าออกแบบใน Phai Studio, รันบน Phai Server ไม่มี tokio, hyper, axum, syn: **แกนของ PHS** (`phs`, `phs-compile`, ตัวคำสั่ง `phs`) ไม่มี crate จาก crates.io เลย (Cargo.lock ไม่มี crate นอก, build `--offline` ได้)
  ตัวต่อฐานข้อมูล (phai-data) ถอด crate นอกออกจนเหลือของไผ่ทั้งหมด (PHS-ล1ค)
- **ไม่ fork ใคร:** ดู GitHub ครบ 14 เจ้าแล้ว (docs/research.md) ตัวที่หยุดเล็กเกินจะต่อ ตัวที่เดินอยู่มีเจ้าของและพึ่ง crate นอก
  ส่วนที่ยากของเราไม่มีใครทำ เขียนเองตามสเปก อ่านของเขาเป็นความคิดเท่านั้น
- **ทำได้ทุกอย่างที่ PHP ทำ (ข้อ 3.3) โดยความปลอดภัยและความเร็วมาก่อน:** ไม่มี DLL ไม่มี mod_php ไม่มี eval/unserialize/FFI ในตัวหลัก
- **ปลอดภัยกว่า PHP ตั้งแต่การออกแบบ (ข้อ 6.1):** ไม่มีตัวแปลภาษาตอนรัน ไม่มี unsafe กำแพงรอบแต่ละเว็บ รับแค่รุ่นที่ลงนาม fuzz ทุกตัวอ่านหน้าประตู
- **ชื่อ:** ภาษาไผ่ · PHS (Phai Hypertext Server), คำโปรย "ภาษาไผ่ พัฒนาด้วยภาษา Rust" (ข้อ 3.5)

## 1. การตัดสินใจ

อยู่ใน [decisions.md](decisions.md) แบบที่ตัดสินแล้วอยู่ในหัวของเล่มนี้และในข้อ 3 ถึง 6

## 3. ชิ้นส่วน

| ชิ้น | ที่อยู่ | หน้าที่ |
|---|---|---|
| `phai-http` | phai-os `crates/phai-http` | HTTP/1.1 จาก RFC 9110/9112 มี chunked, keep-alive, ขีดจำกัด, ฝั่งขอ |
| `phs` | crates/phs | ตัวรับคำขอ: กระจายงานให้ thread, หาหน้าจาก URL, ไฟล์ใน `public/`, session (ไฟล์ในโฟลเดอร์ข้อมูลของเว็บ), CSRF ทุกฟอร์ม, รหัสผ่าน, อัปโหลดลงดิสก์ทีละส่วน, `Reply`; ตอบ HTTP เองและรับ FastCGI |
| `phs-compile` | crates/phs-compile | ตัวแปลง `.phs` เป็น Rust: อ่านแท็ก, ตรวจ HTML, escape ตามที่, ชี้บรรทัดกลับ |
| `phs-dev` | apps/phs (`phs dev`) | ตัวดูไฟล์: แก้แล้ว build ใหม่ รีสตาร์ต สั่งเบราว์เซอร์รีเฟรช (อยู่ในโปรแกรม `phs` ไม่แยก crate) |
| `phs` (โปรแกรม) | apps/phs | engine และ CLI: `new` `dev` `build` `check` `bench` `pack` (`site.phsa`) `serve` (บริการ: เว็บละ process, สลับรุ่นโดยลองก่อน, log หมุนเอง), FastCGI, คุม process ของแต่ละเว็บ (ข้อ 3.1); `packaging/` มี systemd, OpenRC, install.sh |
| `phs-db` | crates/phs-db | ฐานข้อมูลของเว็บบน `phai-data` (PHS-ล1) |
| `phs-form` | crates/phs-form | ฟอร์ม `.phf` ของ Studio เป็นหน้าบนเซิร์ฟเวอร์ (PHS-ร2) |
| `phs-convert`, `phs-convert-db` | crates/ | ตัวแปลง PHP และฐานข้อมูล MySQL (convert-blueprint.md) |
| โปรเจกต์ "เว็บไซต์ไผ่" | phai-studio (`apps/studio`) | สร้างเว็บใหม่, Run, Publish, ตัวแก้ `.phs` (แบบอยู่ใน phai-studio `docs/phs_blueprint.md`) |
| phai-sql | phai-sql | ฐานข้อมูลในโปรแกรมเดียวกับเว็บ |

ไม่มีชิ้นไหนอยู่ใน "หน้า" ของเว็บ: หน้าตาเป็นของ Studio (ธีม CSS ชุดเดียวกับฟอร์ม) ตามกฎ "ทุกอย่างออกจาก Phai Studio"

## 3.1 PHS บน Linux: engine ที่ใครก็ติดตั้งได้

PHP คือโปรแกรมหนึ่งตัวที่ลงบน Linux เครื่องไหนก็ได้ แล้วเว็บที่เป็นไฟล์ `.php` ก็รันได้ PHS เป็นอย่างนั้น:

| เรื่อง | PHP ทำอย่างไร | PHS |
|---|---|---|
| ติดตั้ง | `apt install php-fpm` | `phs` ไฟล์เดียว static (musl) ไม่พึ่ง library ของเครื่อง x86_64 และ aarch64; แพ็กเกจ `.deb` `.rpm` `.apk` และสคริปต์ลงทีเดียว |
| รันเป็นบริการ | php-fpm (systemd) | `phs serve` เป็นบริการของ systemd และ OpenRC, ตั้งค่าที่ `/etc/phs/phs.toml`, เว็บละไฟล์ที่ `/etc/phs/sites/*.toml` |
| อยู่หลังเว็บเซิร์ฟเวอร์ | nginx/Apache ส่ง FastCGI ให้ php-fpm | ได้ทั้งสองแบบ: ตอบ HTTP เอง (`phai-http`) หรือรับ FastCGI จาก nginx/Apache เหมือน php-fpm คนที่มี nginx อยู่แล้วเพิ่มสองบรรทัดก็ใช้ได้ |
| เครื่องมือของคนเขียน | `php` CLI, editor อะไรก็ได้ | `phs new` `phs dev` `phs build` `phs check` ใช้กับ editor อะไรก็ได้; **Phai Studio เป็นทางที่ดีที่สุด และเรียกตัวเดียวกันนี้** (โปรเจกต์ของไผ่เองทำผ่าน Studio ตามกฎ) |
| ขึ้นเว็บ | คัดลอกไฟล์ `.php` | `phs build` ได้ไฟล์เดียว `site.phsa` (หน้าที่ compile แล้ว + `public/`) คัดลอกไปวางใน `/var/lib/phs/sites/` engine เห็นแล้วเปลี่ยนให้เองโดยไม่ตัดคนที่ใช้อยู่ |
| ไม่ต้องมี compiler บนเครื่องที่รันเว็บ | ไม่ต้อง (PHP แปลเอง) | ไม่ต้อง: compile บนเครื่องของคนเขียน (หรือเครื่อง build) เครื่องที่รันมีแค่ `phs` |
| หลายเว็บในเครื่องเดียว (hosting) | pool ละผู้ใช้ | เว็บละ process ภายใต้ผู้ใช้ของมันเอง engine คุม เริ่มใหม่เมื่อล่ม จำกัดหน่วยความจำและเวลา; ต่อไปเป็น WASM (PHS-ร4) วางได้หนาแน่นกว่า |
| ภาษาไทยและอังกฤษ | เอกสาร php.net | เอกสาร ข้อความ error และ `phs --help` ไทยและอังกฤษ (คอนโซล Linux เป็นอังกฤษตามกฎ) |

**ชุดซอร์สที่ build ได้เอง:** repository อ่าน crate ของ phai-os (phai-http, phai-tls, phai-crypto, phai-ssh, phai-sys, phai-beneath,
phai-box, phai-tar, phai-fw) ด้วย path ที่ `../phai-os` เพราะประตูมีชุดเดียวในตระกูล ชุดซอร์สของแต่ละรุ่น (`tools/package.sh`) พา crate เหล่านั้น
มาด้วยใน `vendor/phai-os/` พร้อม LICENSE และ NOTICE ของมัน และเขียน path ใน Cargo.toml ของชุดนั้นใหม่ คนที่ได้ชุดซอร์สอย่างเดียว
บน Linux หรือ Windows ใดก็ตาม `cargo build --offline --release` ได้โดยไม่มี phai-os ข้าง ๆ และไม่ต้องโหลดอะไร ตัว `phs` ที่ติดตั้งเป็นไฟล์เดียว
(Linux: musl static, Windows: CRT static ไม่มี DLL นอกจากของ Windows) crate ทั้งหมดอยู่ข้างในแล้ว

**`site.phsa` ของ PHS-ร1 ถึง PHS-ร3 เป็นโปรแกรม Linux ของเว็บนั้น** (compile สำหรับ x86_64 หรือ aarch64) engine รันเป็น process ลูกแล้วส่งคำขอให้
ข้อดี: ง่าย เร็วเต็มที่ แยกกันด้วย process; ข้อจำกัด: ต้อง build ให้ตรงชนิดเครื่อง **PHS-ร4 เปลี่ยนเป็น WASM** ไฟล์เดียววางได้ทุกเครื่อง
และวางได้หลายร้อยเว็บต่อเครื่อง เมื่อนั้น `site.phsa` มีได้ทั้งสองแบบ

**"ถ้า..." ของการใช้ทั่วไป:** Linux หลายค่าย (Debian, Ubuntu, RHEL, Alpine, Arch: ไฟล์ static ตัวเดียวจึงไม่พึ่ง glibc รุ่นใด),
เครื่องเก่า RAM น้อย (engine ว่างใช้ไม่กี่ MiB วัดและจด), ไม่มีสิทธิ์ root (`phs serve --user` ในโฟลเดอร์ของตัวเอง),
ผู้ให้บริการ hosting (เว็บของลูกค้าแยกผู้ใช้ แยกโฟลเดอร์ จำกัดทรัพยากร), engine รุ่นใหม่กับ `site.phsa` รุ่นเก่า (มีเลขรุ่นของรูปแบบ อ่านรุ่นเก่าได้เสมอ),
เครื่องปิดกะทันหันระหว่างวางเว็บใหม่ (เขียนไฟล์ชั่วคราวแล้วเปลี่ยนชื่อ ไม่มีเว็บครึ่ง ๆ)

## 3.2 PHS บนทุก OS: Linux, Windows, macOS, BSD และ Phai OS

Linux เป็นที่หลักของเซิร์ฟเวอร์ (ข้อ 3.1) และ engine ลงได้ทุก OS ที่คนใช้รันเว็บจริง ตามหลัก "ทุกอย่างเป็น universal" ของครอบครัว
คำสั่ง `phs` ชุดเดียวกัน ไฟล์ตั้งค่า TOML แบบเดียวกัน `.phsa` แบบเดียวกัน และเทสต์ชุดเดียวกันผ่านบนทุก OS

### หลัก: ส่วนที่ผูกกับ OS อยู่ชั้นเดียว

- **crate `phs-os`** เป็นที่เดียวที่คุยกับ OS
  - ทำหน้าที่: บริการ, เปลี่ยนผู้ใช้, กำแพงรอบ process, เปิดไฟล์ใต้โฟลเดอร์, ค่าสุ่ม, ที่อยู่ของไฟล์ตั้งค่า, การหยุด process
  - ทุก crate อื่นใช้ `phs-os` และคง `forbid(unsafe_code)`
  - `phs-os` เรียก API ของ OS (Windows, macOS, BSD) จึงมี `unsafe` ได้ที่นี่ที่เดียว โดยแต่ละจุดมีคำอธิบายและเทสต์ และ `phs audit` นับจำนวนให้เห็น
  - บน Linux ใช้ของ phai-os (phai-box, phai-beneath)
- **ไม่ใช้ crate นอก:** API ของแต่ละ OS ประกาศเองจากเอกสารของผู้ทำ OS (Microsoft Learn, Apple Developer, FreeBSD man pages) ไม่ใช้ windows-sys หรือ libc crate
- **การหยุด process:** ใช้ stop file (`--stop-file`) บนทุก OS ไม่พึ่ง signal ของ Unix (Windows ไม่มี SIGTERM)
  หรือ `--until-stdin-closes` (`PHS_UNTIL_STDIN_CLOSES=1`): หยุดเมื่อท่อ stdin ปิด ให้โปรแกรมที่เปิดเว็บและถือท่อไว้ (Apache ผ่าน piped log `CustomLog "|เว็บ.exe --until-stdin-closes ..."`) เปิดและปิดเว็บไปพร้อมกับตัวเอง

### แต่ละ OS

| เรื่อง | Linux | Windows | macOS | FreeBSD | Phai OS |
|---|---|---|---|---|---|
| build | `x86_64`/`aarch64-unknown-linux-musl` static | `x86_64`/`aarch64-pc-windows-msvc`, `+crt-static` | `x86_64`/`aarch64-apple-darwin` (ต้อง build บน Mac เพราะใช้ linker และ SDK ของ Apple) | `x86_64`/`aarch64-unknown-freebsd` | เหมือน Linux |
| ติดตั้ง | `install.sh`, `.deb` `.rpm` `.apk` | zip ไฟล์เดียว + `phs install` ลงบริการเอง; `.msi` ภายหลัง | tarball + `phs install`; `.pkg` ภายหลัง | `pkg` + rc.d | มากับ Phai Server, จัดการใน Phai Web (`phai-roles web`) |
| บริการ | systemd, OpenRC | Windows Service (Service Control Manager) | launchd (`/Library/LaunchDaemons`) | rc.d | phai-rc / phai-init |
| ตั้งค่า / ข้อมูล | `/etc/phs`, `/var/lib/phs` | `%ProgramData%\phs\` | `/usr/local/etc/phs`, `/usr/local/var/phs` | `/usr/local/etc/phs`, `/var/db/phs` | เหมือน Linux |
| รันในนามใคร | ผู้ใช้ `phs` หรือของแต่ละเว็บ | virtual account `NT SERVICE\phs-<เว็บ>` ต่อเว็บ | ผู้ใช้ `_phs` | ผู้ใช้ `phs` | เหมือน Linux |
| กำแพง (PHS-ป3) | phai-box: Landlock, seccomp, namespaces, NO_NEW_PRIVS | AppContainer + Job Object (จำกัดหน่วยความจำ, ห้ามสร้าง process ลูก) + restricted token | ผู้ใช้แยก + rlimit + seatbelt profile (เครื่องมือที่ Apple เลิกแนะนำแล้ว แต่ยังใช้ได้: อ่อนกว่า และ log บอกตรง ๆ) | Capsicum (`cap_enter` หลังเปิดโฟลเดอร์ที่ต้องใช้แล้ว) ใส่ jail ได้ | phai-box |
| เปิดไฟล์ใต้โฟลเดอร์ | openat2 RESOLVE_BENEATH (phai-beneath) | เปิดด้วย handle ห้ามตาม reparse point แล้วตรวจที่อยู่จริงของ handle ที่เปิดแล้ว | openat ทีละส่วนพร้อม `O_NOFOLLOW` (macOS 11 ขึ้นไปมี `O_NOFOLLOW_ANY`) | `O_RESOLVE_BENEATH` (FreeBSD 13 ขึ้นไป) | phai-beneath |
| ค่าสุ่ม | `/dev/urandom` | `BCryptGenRandom` | `getentropy` | `getrandom` | เหมือน Linux |
| อยู่หลังเว็บเซิร์ฟเวอร์ | nginx, Apache (FastCGI) | IIS (FastCGI module), Apache for Windows | nginx, Apache | nginx, Apache | Phai Web (phai-web) |
| firewall (PHS-ป5) | nf_tables (phai-fw) | Windows Firewall | pf | pf / ipfw | phai-fw |

**นักพัฒนา:** `phs new/dev/build/check` ใช้ได้บน Windows, macOS และ Linux
`phs build --target` build ให้ OS อื่นได้เท่าที่ toolchain ยอม: จาก Windows ไป Linux musl ได้ แต่ไป macOS ต้องใช้เครื่อง Mac

**`.phsa` หลาย OS:** ใน `.phsa` ไฟล์เดียวมีโปรแกรมได้หลายชุด เช่น `site/x86_64-linux`, `site/x86_64-windows.exe`, `site/aarch64-macos`
engine เลือกชุดที่ตรงกับเครื่อง ถ้าไม่มีชุดที่ตรงจะปฏิเสธพร้อมบอกว่ามีชุดไหนบ้าง เมื่อถึง PHS-ร4 (WASM) ใช้ไฟล์เดียวได้ทุกเครื่อง

### "ถ้า..." ที่ต่างกันตาม OS

| ถ้า | รับอย่างไร |
|---|---|
| ระบบไฟล์ไม่แยกตัวใหญ่ตัวเล็ก (Windows, macOS) | `phs check` ปฏิเสธหน้าสองหน้าหรือไฟล์ใน `public/` ที่ต่างกันแค่ตัวใหญ่ตัวเล็ก; URL เทียบแบบเดียวกันทุก OS |
| macOS เก็บชื่อไฟล์ไทยเป็น NFD | ชื่อหน้าและไฟล์ทำเป็น NFC ทั้งตอน build และตอนหาจาก URL |
| `.phs` ขึ้นบรรทัดด้วย CRLF (แก้บน Windows) | ตัวแปลงอ่านได้ทั้งสองแบบ บรรทัดที่ชี้ใน error ตรงกัน |
| Windows แทนที่ `.exe` ที่กำลังรันไม่ได้ | แต่ละรุ่นอยู่โฟลเดอร์ของตัวเอง (`run/<เว็บ>/<รุ่น>/`) จึงไม่ต้องทับไฟล์เดิม |
| แอนตี้ไวรัสล็อกหรือกักไฟล์ระหว่างสลับรุ่น | ลองซ้ำแบบรอนานขึ้นทีละรอบ; รุ่นที่เปิดไม่ขึ้นถูกจด และรุ่นเดิมทำงานต่อ |
| path ยาวเกิน 260 ตัวอักษร (Windows) | ใช้ path แบบ `\\?\` ใน `phs-os` |
| พอร์ตต่ำกว่า 1024 (Unix) | engine เปิด socket ด้วย root แล้วส่งให้เว็บที่เป็นผู้ใช้ธรรมดา หรือใช้ socket activation ของ systemd/launchd |
| OS ขาดกำแพงบางชั้น (เคอร์เนลเก่า, macOS) | ชั้นที่เหลือยังยืน `phs serve` จดใน log ว่าอะไรยืนอยู่ และ `phs serve status` แสดงให้เห็น ไม่เงียบ |
| เวลาและเขตเวลาต่างกัน | ใช้ UTC ภายในทั้งหมด วันที่ไทยแปลงตอนแสดง (`thai_date`) |

### ระยะ PHS-อ (ทุก OS): ทีละชิ้น แต่ละชิ้นจบด้วยเทสต์ `serve` ทั้งเส้นบน OS นั้น

- **PHS-อ1 แยกชั้น OS:**
  - ย้าย `#[cfg(unix)]` และ `#[cfg(windows)]` ที่กระจายอยู่ (secure.rs, phsa.rs, serve.rs) เข้า `phs-os`
  - ค่าสุ่มบน Windows ใช้ `BCryptGenRandom`
  - เสร็จเมื่อ: เทสต์ทั้งหมดผ่านบน Windows และ Linux (Alpine-Phai) และไม่มี `cfg` ของ OS อยู่นอก `phs-os`
- **PHS-อ2 Windows เป็นบริการ:**
  - `phs install` / `phs uninstall` ลงและถอน Windows Service
  - แต่ละเว็บใช้ virtual account ของตัวเอง และอยู่ใน AppContainer + Job Object
  - เสร็จเมื่อ: ลงบนเครื่อง Windows แล้วร้านไผ่ขึ้นเองหลัง restart เครื่อง, สลับรุ่นไม่ตัดคนใช้, หน้าทดสอบที่พยายามรัน `cmd.exe` ถูกปฏิเสธ, และวัดเทียบกับ DesktopServer ซ้ำ
- **PHS-อ3 FreeBSD:** rc.d, Capsicum, `pkg`; ลองใน VM
- **PHS-อ4 macOS:** launchd, seatbelt, `.pkg`; ลองบนเครื่อง Mac
- **PHS-อ5 `.phsa` หลาย OS:** `phs pack --target a,b,c`
- **ลำดับ:** PHS-อ1 แล้ว PHS-อ2 (คนไทยจำนวนมากมีเซิร์ฟเวอร์ Windows อยู่แล้ว ทาง Windows จึงเป็นทางย้ายออกจาก PHP ที่ง่ายที่สุด) ตามด้วย PHS-อ3 และ PHS-อ4

## 3.3 ทุกอย่างที่ PHP มี และ PHS ต้องมี (ตรวจจาก D:\DesktopServer\php84)

PHS ทำได้ทุกอย่างที่ PHP ทำ และมากกว่า โดยความปลอดภัยและความเร็วมาเป็นอันดับหนึ่ง
PHP 8.4 ของ DesktopServer มีขนาด 92 MB ประกอบด้วยโปรแกรม 5 ตัว, DLL 20 ตัว (ส่วนใหญ่เป็น library ภาษา C ของคนอื่น),
ส่วนขยาย 37 ตัวใน `ext/` (เปิดใช้ 11 ตัว) และโมดูลที่มากับตัว 40 ตัว
PHS ทำงานเดียวกันได้ครบ ด้วยโค้ด Rust ของไผ่เอง และ**ทุกข้อมีสองคำถามก่อนเสมอ: ปลอดภัยไหม เร็วไหม**

### กฎสองข้อที่มาก่อนทุกฟังก์ชัน

1. **ความปลอดภัยเป็นอันดับหนึ่ง:** ทุกตัวที่อ่านข้อมูลจากนอกอยู่ในชุด fuzz (PHS-ป2)
   - ค่าเริ่มต้นปลอดภัย จะปิดต้องเขียนชัดในโค้ด
   - ของที่ PHP มีแล้วเป็นช่องให้โจมตี **ไม่อยู่ในตัวหลัก** แต่ทำทางที่ปลอดภัยแทน เช่น `eval`, `unserialize`, FFI, `include` ไฟล์ตอนรัน, mod_php
     (include ที่คำนวณจากตารางไฟล์ที่แปลงแล้ว และ serialize มีเฉพาะในชั้นเข้ากันได้รายเว็บ ข้อ 5.3; `eval` และ FFI ไม่มีที่ไหนเลย)
2. **ความเร็วเป็นอันดับหนึ่งเท่ากัน:** ทุกตัวมีตัวเลขวัดใน docs/bench.md เทียบกับของ PHP ที่ทำงานเดียวกัน
   - รุ่นใหม่ช้ากว่ารุ่นก่อนไม่ได้: `phs bench` เป็นด่านก่อนออกรุ่น
   - เป้าคือเร็วกว่า PHP 8.4 + OPcache อย่างน้อย 2 เท่าทุกงาน วัดแบบ keep-alive ทั้งสองฝั่ง

### โปรแกรมและไฟล์ในโฟลเดอร์

| ของ PHP | ทำอะไร | PHS |
|---|---|---|
| `php.exe` | CLI รันสคริปต์ | `phs` (new, dev, build, check, bench, pack, serve) + **`phs run file.rs`** รันงานครั้งเดียวหรืองานตามเวลา (cron) ด้วยฟังก์ชันชุดเดียวกับเว็บ |
| `php-cgi.exe` | CGI/FastCGI ให้ IIS, nginx, Apache | `phs` รับ FastCGI |
| `php-win.exe` | รันโดยไม่เปิดหน้าต่าง console | บริการของ Windows (PHS-อ2) |
| `php8apache2_4.dll` | mod_php: PHP อยู่ใน process ของ Apache | **ไม่ทำ:** โค้ดของเว็บอยู่ใน process ของเว็บเซิร์ฟเวอร์ ทำให้บั๊กหนึ่งตัวยึดได้ทั้งเครื่อง (PHP2Shell หนักที่สุดบน mod_php) PHS ใช้ process ของตัวเองในกำแพงเสมอ |
| `php8ts.dll` | ตัวแปลภาษา (Zend engine) | ไม่มีตัวแปลภาษาตอนรัน: หน้าถูก compile เป็นโปรแกรมตอน build |
| `php8embed.lib`, `dev/php8ts.lib` | ฝัง PHP ในโปรแกรมอื่น | crate `phs` ใช้เป็น library ในโปรแกรม Rust ใดก็ได้ (`phs::serve`) |
| `phpdbg.exe`, `php8phpdbg.dll` | debugger | หน้า error ของ `phs dev` ชี้บรรทัดใน `.phs`; หยุดทีละบรรทัดผ่าน debugger ของ Studio (`phai-debug`) |
| `deplister.exe` | ดูว่า DLL พึ่งอะไร | ไม่ต้องมี: `phs` เป็นไฟล์เดียว ไม่พึ่ง DLL ใด; `phs version --parts` บอกทุกชิ้นข้างใน |
| `phar.phar.bat`, `pharcommand.phar` | แพ็กเว็บเป็นไฟล์เดียว | `.phsa` + ลงนาม (PHS-ป4) |
| `php.ini`, `-development`, `-production` | ตั้งค่า | `phs.toml` + `sites/*.toml`; ค่าเริ่มต้นเป็นแบบ production ที่ปลอดภัยเสมอ ส่วน `phs dev` เปิดสิ่งที่นักพัฒนาต้องใช้ |
| `ext/php_opcache.dll` | เก็บโค้ดที่แปลแล้วไว้ในหน่วยความจำ | ไม่ต้องมี: compile ไว้ก่อนแล้ว จึงเร็วตั้งแต่คำขอแรก |
| `extras/ssl` | ตั้งค่าของ OpenSSL | phai-tls และ phai-crypto ของ phai-os |
| `extras/sbom` | รายการชิ้นส่วน (SBOM) | `phs sbom`: ทุกชิ้นเป็นของไผ่ ไม่มี crate นอก จึงตอบได้ว่าทุกบรรทัดมาจากไหน |
| `lib/enchant` | ตรวจคำสะกด | ตัดคำและตรวจคำไทย ร่วมกับ phai-office (ภายหลัง) |
| `license.txt`, `news.txt`, README | เอกสาร | LICENSE (GPL-2.0-or-later พร้อมข้อยกเว้นตัวรัน, ข้อ 3.5), NOTICE, CHANGELOG, docs/ |

**DLL 20 ตัวของ PHP** คือ library ภาษา C ของคนอื่น ได้แก่ OpenSSL (`libcrypto`, `libssl`), ICU (`icu*`, 36 MB), GLib, libpq, libsasl,
libsodium, SQLite, libssh2, nghttp2, brotli และ enchant ทุกตัวต้องอัปเดตตามข่าวช่องโหว่ของเจ้าของ PHS ไม่มี DLL เลย
ของแต่ละตัวมีของไผ่ที่เขียนจากสเปกอยู่ในตารางข้างล่าง

### ส่วนขยายและโมดูล (★ = DesktopServer เปิดใช้อยู่ = เว็บที่มีอยู่ใช้จริง)

| PHP | งาน | ของไผ่ที่ใช้ | PHS | ความปลอดภัย / ความเร็ว |
|---|---|---|---|---|
| ★ mysqli, ★ pdo_mysql, mysqlnd, pgsql, pdo_pgsql, pdo_odbc, pdo_firebird, sqlsrv | ฐานข้อมูลทุกชนิด | **`phai-data` ของ Phai Database Studio** ต่อได้ทั้ง MySQL/MariaDB, PostgreSQL, SQL Server (TDS), Firebird, MongoDB, Redis และไฟล์ phai-sql, ผ่าน SSH ได้ (phai-ssh ของ phai-os) | `phs::db` เป็นชั้นบาง ๆ บน `phai_data::Connection` (PHS-ล1) | ส่งค่าเป็น parameter เสมอ (`execute(db, sql, params)`); การเชื่อมต่อค้างไว้ต่อ thread (PHS-ล1ข) |
| sqlite3, pdo_sqlite | SQLite | **phai-sql** (`.phdb` เป็นไฟล์ SQLite 3 อยู่แล้ว) | ใช้ phai-sql ตรง ๆ | ไม่มีช่องเปิดผ่านเครือข่าย |
| ★ curl | ขอข้อมูลจากเว็บอื่น | `phai-http` (ฝั่งขอ) + `phai-tls` | `phs::fetch` | **กัน SSRF:** ค่าเริ่มต้นห้ามขอไปที่อยู่ภายใน (127.x, 10.x, 192.168.x, 169.254.x และ metadata ของ cloud) จะเปิดต้องเขียนชัด; มี timeout ทุกขั้น |
| ★ openssl, sodium, hash, random | เข้ารหัส, hash, ลงนาม, ค่าสุ่ม | `phai-crypto`: SHA-2, HMAC, HKDF, AES-GCM, ChaCha20-Poly1305, X25519, Ed25519, ECDSA P-256, RSA, SHA-512-crypt, argon2id | `phs::crypto` ชุดเล็กที่ใช้ผิดยาก (seal/open, sign/verify, hash, password) | ไม่มีโหมดที่อ่อน (ECB, MD5 สำหรับรหัสผ่าน) ให้เลือกเลย; รหัสผ่านใหม่เก็บแบบ **argon2id** (RFC 9106) รหัสแบบ SHA-512-crypt เดิมตรวจได้และเปลี่ยนเป็นแบบใหม่ตอน login สำเร็จ (PHS-ล4) |
| ★ mbstring, iconv, ctype, intl (ICU) | ข้อความหลายภาษา, ตัวเลข, วันที่, การเรียง | String ของ Rust เป็น UTF-8 อยู่แล้ว; `thai_digits`, `baht`, `thai_date` | การเรียงลำดับแบบไทย (ก-ฮ, สระหน้า), ตัดคำไทย, ตัวเลขและเงินหลายภาษา, แปลง TIS-620/Windows-874 | ICU 36 MB ไม่ต้องใช้: ทำเฉพาะที่เว็บไทยต้องใช้ เล็กและเร็ว |
| ★ gd, ★ exif | สร้างและย่อรูป, อ่าน EXIF | `phai-image` (อ่าน PNG, JPEG), `phai-qr` | เขียน PNG/JPEG, ย่อรูป, ตัดรูป, QR พร้อมเพย์ | **รูปที่อัปโหลดถูกลบ EXIF (พิกัด GPS) ก่อนเก็บโดยค่าเริ่มต้น**; ตัวอ่านรูปอยู่ในชุด fuzz |
| ★ fileinfo | ดูชนิดไฟล์จากเนื้อไฟล์ | - | ใช้กับอัปโหลด: ตรวจชนิดจากไบต์ต้นไฟล์ ไม่เชื่อ Content-Type หรือนามสกุล | กันไฟล์ปลอมชนิด |
| ★ zip, zlib, bz2, phar | บีบอัดและแพ็กไฟล์ | `phai-zip` (phai-office), `phai-gzip`, `phai-tar` | `phs::zip`; บีบหน้าและไฟล์นิ่งด้วย gzip | **กัน zip bomb:** จำกัดขนาดหลังแตกและอัตราส่วน; ไม่แตกไฟล์ที่ path ออกนอกโฟลเดอร์ |
| (nghttp2, brotli) | HTTP/2, brotli | - | ไฟล์นิ่งบีบไว้ก่อนตอน `phs pack` (gzip; brotli ภายหลัง); HTTP/2 หลัง keep-alive | ไม่ต้องบีบใหม่ทุกคำขอ |
| ★ soap, xml, dom, SimpleXML, xmlreader, xmlwriter, xsl, libxml | XML และ SOAP | `phai-xml` | `phs::xml`; SOAP client เมื่อมีงานต้องใช้ (เช่น e-Tax ของกรมสรรพากร) | **ไม่อ่าน external entity เลย (กัน XXE)**; จำกัดความลึกและขนาด |
| json | JSON | `phai-json`, `ToJson` ของ phs | ใช้ตามนั้น | escape ใน `<script>` แล้ว |
| session | session | `phs::secure::Sessions` เป็นไฟล์ | ใช้ตามนั้น | ไม่มี upload progress (ต้นเหตุของ PHP2Shell) |
| filter | ตรวจค่าจากฟอร์ม | `FromForm` แบบมีชนิด | ใช้ตามนั้น | ตรวจตอน build |
| date, calendar | วันที่, ปฏิทิน | `thai_date` (พ.ศ.) | เขตเวลา, ปฏิทินครบ | - |
| pcre | regex | - | `phs::regex` ที่ใช้เวลาเป็นเส้นตรงตามความยาวข้อความเสมอ (regex แบบ backtrack ที่จำกัดก้าวมีเฉพาะในชั้นเข้ากันได้) | **กัน ReDoS:** ไม่ย้อนรอย (backtracking) |
| mail (standard) | ส่งอีเมล | `phai-mail` (phai-office) + `phai-tls` (STARTTLS) | `phs::mail` ส่งผ่าน SMTP | กัน header injection (CRLF ในชื่อและหัวเรื่อง) |
| gettext | แปลภาษา | `t!` ของ phs, ไฟล์คำแปล `.pht` | ใช้ตามนั้น | - |
| tidy | จัด HTML | ตัวอ่าน HTML (WHATWG) ของ phs-compile ตรวจ HTML ตอน build | ใช้ตามนั้น | - |
| gmp, bcmath | ตัวเลขใหญ่, ทศนิยมแม่น | `phai-crypto` bignum | **`phs::Decimal`** เงินบาทไม่ผิดแม้แต่สตางค์ (บัญชีไผ่ต้องมี) | - |
| ldap | ไดเรกทอรี | `phai-directory` | login ด้วยบัญชีของสำนักงาน (Phai Server) | - |
| ftp, sockets, snmp | เครือข่ายอื่น | `phai-ssh` (SFTP) | SFTP แทน FTP; socket ด้วย std; SNMP เมื่อมีงาน | FTP ส่งรหัสผ่านไม่เข้ารหัส: ไม่ทำ |
| shmop, sysvshm, dba | หน่วยความจำร่วม, key-value | phai-sql | ไม่ทำแยก | - |
| tokenizer, Reflection, readline | อ่านโค้ด PHP เอง | phs-compile | ไม่ต้องมีตอนรันในตัวหลัก (Reflection ส่วนที่โปรแกรมที่แปลงแล้วใช้ อยู่ในชั้นเข้ากันได้) | - |
| **ffi**, **com_dotnet**, `eval`, `unserialize`, `include` ตอนรัน | เรียก C / COM / รันโค้ดจากข้อความ | - | **ไม่อยู่ในตัวหลัก** (ชั้นเข้ากันได้มี include จากตารางไฟล์ที่แปลงแล้ว และ serialize ของ session; ไม่มี eval, FFI, COM ที่ไหนเลย) | ทั้งหมดนี้เป็นทางที่ PHP ถูกยึดบ่อย PHS เป็นโปรแกรมที่ compile แล้ว ไม่มีทางรันโค้ดจากข้อความ |
| zend_test, dl_test | ทดสอบ PHP เอง | ชุดเทสต์ของ phs | ใช้ตามนั้น | - |

### ฐานข้อมูล: ใช้ phai-data (PHS-ล1)

phai-data คือตัวต่อฐานข้อมูลที่ Phai Database Studio ใช้อยู่ทุกวัน อยู่ใน phai-studio `crates/phai-data` (MIT)
PHS ใช้ตัวนี้ตัวเดียว ทุกฐานข้อมูลที่ Studio ต่อได้ เว็บของ PHS ก็ต่อได้ และแก้ที่เดียวได้ทั้งสองทาง ตามกฎ "แม่ลูกช่วยกัน"
crate `phs-db` เป็น workspace ของตัวเอง (phai-data อยู่ใน phai-studio) phai-phs จึง build ได้โดยไม่มี Studio

| ขั้น | ทำอะไร | ที่ไหน |
|---|---|---|
| PHS-ล1ก | `phs-db`: เปิดการเชื่อมต่อจาก `db` / `db_key` ใน `sites/*.toml` (ไฟล์ที่มีรหัสผ่านต้อง `chmod 600` ไม่อย่างนั้นไม่เริ่มเว็บ; ไฟล์ `.phdb` หรือกุญแจ SSH ที่เว็บเปิดเองต้องอยู่ในโฟลเดอร์ข้อมูลของเว็บ), `query` และ `execute` ส่งค่าเป็น parameter, ผลเป็นแถวที่แปลงเป็นชนิดของ Rust ได้, `Db::each` อ่านทีละแถว; `phs new` ให้เว็บใหม่มีฐานข้อมูล `data/site.phdb` (`--no-db` ไม่เอา) | phai-phs |
| PHS-ล1ข | **ค้างการเชื่อมต่อไว้ต่อ thread** (`Session` ของ phai-data): แบบเดิมของ phai-data เปิดและปิดการเชื่อมต่อทุกครั้งที่เรียก ซึ่งเหมาะกับ Studio (ไม่ค้างอะไรไว้ลับหลังคน) แต่เว็บจะเสีย TCP, การ login และ TLS ทุกคำสั่ง จึงมีแบบที่ถือการเชื่อมต่อไว้ ตรวจว่ายังใช้ได้ก่อนใช้ ต่อใหม่เองเมื่อหลุด และแบบเดิมของ Studio ไม่เปลี่ยน | phai-studio (บ้านแม่ ทำเองตามกฎข้อ 5 พร้อมเทสต์ของ Studio) |
| PHS-ล1ค | **ไม่พึ่ง crate นอก:** phai-data เปลี่ยนจาก sha1, sha2, rsa, rand, hmac, pbkdf2, base64, md5 และ native-tls (TLS ของ OS ซึ่งบน Linux คือ OpenSSL ทำให้ PHS เป็นไฟล์ static ไฟล์เดียวไม่ได้) เป็น phai-crypto และ phai-tls ของ phai-os ทีละตัว (phai-crypto เพิ่ม SHA-1 และ PBKDF2) | phai-studio + phai-os |

- **SSH:** phai-data ต่อผ่าน SSH ด้วย phai-ssh ของ phai-os ผ่าน `net::set_ssh` ที่อยู่รับ `?ssh=user@host&ssh_key_file=...`
  หนึ่งคำขอเขียนลงสายครั้งเดียว (ไม่แยกเป็นหลายท่อนที่ไปรอ ACK ของ Nagle บนทาง SSH)
- **ก่อน PHS-ล1ค ครบ:** บน Linux ต่อฐานข้อมูลในเครื่องเดียวกัน หรือผ่าน SSH ด้วย phai-ssh ซึ่งเป็นของไผ่ทั้งเส้น ส่วนบน Windows ใช้ได้ทันที
- **เสร็จเมื่อ:**
  - คำสั่ง SQL ของ API ของ Phai Desk รันผ่าน `phs::db` ได้ผลตรงกับเทสต์ PDO เดิม
  - มีตัวเลขเทียบเวลาต่อคำสั่งกับ PDO ใน docs/bench.md
  - phai-sql server ในเครื่อง (`127.0.0.1:3307`) ใช้ทดสอบฝั่ง MySQL ได้โดยไม่แตะ MySQL ของใคร

### ความเร็ว: แผนให้เป็นอันดับหนึ่งจริง

ที่ช้าในเว็บที่ compile แล้วคือการเปิดปิด TCP ทุกคำขอ ไม่ใช่หน้าเว็บ keep-alive จึงมาก่อน ตามลำดับผลที่คาด (ตัวเลขที่วัดได้อยู่ใน docs/bench.md):

1. **keep-alive ใน phai-http ของ phai-os:** ตัดเวลาต่อ TCP ทุกคำขอ น่าจะได้มากที่สุด
2. **ไฟล์นิ่ง:**
   - บีบด้วย gzip ไว้ก่อนตอน pack
   - มี ETag และตอบ 304 (ยกจาก phai-web)
   - ใส่ `Cache-Control` ยาวสำหรับไฟล์ที่ชื่อมี hash
3. **หน้า:**
   - เขียนส่วน HTML ที่คงที่เป็นไบต์ที่เตรียมไว้แล้ว
   - ลดการจองหน่วยความจำต่อคำขอ และวัดด้วย `phs bench --alloc`
4. **ฐานข้อมูล:** การเชื่อมต่อค้างไว้ต่อ thread, คำสั่ง SQL เตรียมไว้ครั้งเดียว และ cache ผลที่หน้าประกาศไว้เอง
5. **HTTP/2** หลังข้อ 1 (มัก multiplex ไฟล์นิ่งได้ดีกว่า)
6. **ด่านก่อนออกรุ่น:** `phs bench` ของร้านไผ่ต้องไม่ช้ากว่ารุ่นก่อนเกิน 5% และตัวเลขจดใน docs/bench.md ทุกรุ่น

### ระยะ PHS-ล (ห้องสมุดของ PHS): เรียงตามที่เว็บที่มีอยู่ใช้จริง (★ ก่อน)

| ชิ้น | ได้อะไร | ยกมาจาก |
|---|---|---|
| PHS-ล1 `phs::db` บน phai-data (ทุกฐานข้อมูลที่ Phai Database Studio ต่อได้) | ย้ายเว็บที่ใช้ MySQL (Phai Desk, บัญชีไผ่) มาได้ | ใช้ `phai-data` ตรง ๆ (path dependency แบบที่ phai-database-studio ใช้) ไม่เขียนตัวต่อที่สอง |
| PHS-ล2 `phs::fetch` | ขอข้อมูลจากเว็บอื่นพร้อมกัน SSRF | phai-http ฝั่งขอ + phai-tls |
| PHS-ล3 รูป: ชนิดไฟล์, ย่อรูป, ตัดรูป, เขียน PNG/JPEG, ลบ EXIF, QR | อัปโหลดรูปสินค้าและรูปโปรไฟล์อย่างปลอดภัย | phai-image, phai-qr |
| PHS-ล4 `phs::crypto`, `phs::Decimal` | เข้ารหัส ลงนาม และเงินบาทแม่น | phai-crypto |
| PHS-ล5 zip, gzip ของหน้า | ดาวน์โหลดเป็นชุด, หน้าเล็กลง | phai-zip, phai-gzip |
| PHS-ล6 ข้อความไทย: เรียงลำดับ, ตัดคำ, TIS-620 | ค้นหาและเรียงชื่อไทยถูก | phai-sql, phai-text |
| PHS-ล7 `phs::mail` | อีเมลยืนยันและแจ้งเตือน | phai-mail, phai-tls |
| PHS-ล8 `phs::xml` และ SOAP | งานภาครัฐและระบบเก่า | phai-xml |
| PHS-ล9 `phs::regex` (เวลาเป็นเส้นตรง) | ตรวจรูปแบบโดยไม่เสี่ยง ReDoS | เขียนจากหลักของ Thompson NFA |
| PHS-ล10 `phs run`, `phs sbom`, `phs version --parts` | งานตามเวลา, รายการชิ้นส่วน | - |

ทุกชิ้น**เสร็จเมื่อ**มีครบสามอย่าง:
- เทสต์ตามสเปก
- อยู่ในชุด fuzz ถ้ามันอ่านข้อมูลจากนอก
- มีตัวเลขเทียบกับ PHP ใน docs/bench.md

ส่วนที่ยกมาจาก crate ของ Studio หรือ phai-office:
- ยกมาเป็น crate ที่ใช้ร่วมกันโดยไม่พึ่ง UI
- ถ้าต้องแก้ในบ้านแม่ (Studio) ทำตามกฎข้อ 5 ใน CLAUDE.md
- crate ของ phai-office ต้องบอก session ของ phai-office ก่อน

## 3.4 ครอบครัวไผ่มาก่อน: ใครจะใช้ PHS ทำอะไร (ตรวจจากโค้ดใน D:\Project.Rust)

ห้องสมุดของ PHS รองรับครอบครัวไผ่ก่อน ลำดับของห้องสมุด PHS-ล (ข้อ 3.3) จึงเรียงตามโค้ดที่ครอบครัวไผ่ใช้อยู่จริง ไม่ใช่ตามรายการของ PHP
ตัวเลขข้างล่างนับจากไฟล์ในเครื่อง

| โปรเจกต์ | เว็บที่มี | ใช้อะไรของ PHP | ย้ายมา PHS ต้องมี |
|---|---|---|---|
| **Phai Desk · รีโมทไผ่** | หลังบ้าน `PHP_Server/` 174 ไฟล์ (api 62 ไฟล์, tests 29, `lang/th`) และ `relay-rs/registration` (PHP 17 ไฟล์) | PDO MySQL 450 จุด, `preg_*` ~160, `json_encode` 98, `random_bytes` 30, `password_hash` 18, `hash_hmac` 14, `curl_multi` 11, `openssl_sign`/`verify`/`pkey` 13, `mail` 5, `ZipArchive` 4, session, อัปโหลด | PHS-ล1 MySQL, PHS-ล4 crypto (HMAC, ลงนาม RSA/ECDSA), PHS-ล2 fetch ยิงพร้อมกันหลายตัว, PHS-ล9 regex, PHS-ล7 mail, PHS-ล5 zip **ผู้ใช้รายใหญ่ที่สุด** |
| **Phai ERP · บัญชีไผ่** | PHP ทั้งระบบ (phai-erp.monrak.net) | MySQL, เงิน, รายงาน | PHS-ล1 MySQL, `phs::Decimal` (PHS-ล4), PDF (phai-pdf), ฟอร์ม `.phf` (PHS-ร2) **ตัวพิสูจน์ใหญ่ของ 1.0** |
| **เว็บของครอบครัว** | `site/` ของ phai-sql, phai-database-studio, phai-studio และ `publish/` ของ phai-desk: หน้านิ่งที่มี `router.php` ไว้ดูในเครื่อง | `parse_url`, ส่งไฟล์, กันโฟลเดอร์ `storage/` | ไฟล์นิ่ง + กันเส้นทาง; `release.json` และหน้าดาวน์โหลด |
| **ชุมชนคนรัก Rust** (phai-studio `site/board.php`) | กระดานถามตอบ ไม่ต้องสมัคร มีหลังบ้าน `/board/admin` จำกัด login ห้าครั้งต่อสิบห้านาที | SQLite, session, login | phai-sql, session, login + ขีด login ต่อ IP (PHS-ป5) **เป็นเว็บจริงตัวแรกที่ย้าย** |
| **Phai Suite · ชุดรวมไผ่** | `www/index.php` (Alpine + PHP, จะเป็น Rust) | หน้าติดตั้ง | PHS บน Phai Server แทน PHP |
| **Phai OS · Phai Server** | หน้าแอดมิน `/phai/` (phai-admin, phaid), บทบาทเว็บเซิร์ฟเวอร์ (phai-web มี FastCGI) | - | PHS เป็น "ภาษา" ของบทบาท Phai Web; phai-roles จัดการเว็บของ PHS; หน้าแอดมินเขียนเป็น `.phs` ได้ |
| **Phai Studio** | `phai-data/src/tunnel.php` (ทางเข้าฐานข้อมูลผ่าน HTTP บนโฮสต์ที่มีแต่ PHP) | PDO | ตัว tunnel เดียวกันเขียนเป็น PHS; โปรเจกต์ "เว็บไซต์ไผ่" (phai-studio `docs/phs_blueprint.md`) |
| **phai-sql** | เป็นฐานข้อมูลของ PHS และมีเซิร์ฟเวอร์ MySQL ในตัว | - | PHS-ล1 (phai-data) ต่อ phai-sql server ได้ด้วย (ฐานข้อมูลอยู่คนละเครื่องกับเว็บ) |
| **Phai Database Studio** | - | - | **ตัวต่อฐานข้อมูลของ PHS คือ phai-data ตัวเดียวกับของ Studio** ใช้ Studio ออกแบบตารางแล้วให้ PHS ใช้ |
| **Phai Browser · เบราว์เซอร์ไผ่** | - | - | เว็บของ PHS แสดงถูกใน Phai Browser: ใช้เป็นเป้าทดสอบของ PHS-ร1.7 |
| **HELIX** | ไม่มีเว็บ | - | หน้าดูลมและอากาศเป็น PWA + PHS ภายหลัง (งานลับของลูกค้า) |
| **รากไผ่, สะพานไผ่, Phai Office** | ไม่มีเว็บ | - | - |

**ลำดับห้องสมุด (ครอบครัวมาก่อน):**
- **PHS-ล1 MySQL:** Phai Desk และบัญชีไผ่ใช้
- **PHS-ล4 crypto และ Decimal:** Phai Desk ลงนามใบอนุญาต ส่วนบัญชีไผ่ต้องใช้กับเงิน
- **PHS-ล9 regex:** Phai Desk เรียก `preg_*` ราว 160 จุด
- **PHS-ล2 fetch:** `curl_multi` ของ Phai Desk
- **PHS-ล7 mail**
- **PHS-ล5 zip**
- **จากนั้น:** PHS-ล3 รูป, PHS-ล6 ข้อความไทย, PHS-ล8 XML, PHS-ล10

**เว็บแรกที่ย้าย:** กระดานชุมชนคนรัก Rust ใช้ของที่ PHS มีทั้งหมด
**ตัวใหญ่ตัวแรก:** หลังบ้านของ Phai Desk ซึ่งมีเทสต์ PHP อยู่ 29 ไฟล์ ใช้เทียบผลได้ทีละ API
ทั้งสองงานเป็นของ session ของโปรเจกต์นั้น ตามกฎว่าแต่ละ session แตะเฉพาะ repository ของตัวเอง PHS เตรียมห้องสมุดให้พร้อม

## 3.5 ชื่อ, logo และเลขรุ่น

**ชื่อ** (decisions.md #6, #7 และตารางชื่อของ D:\Project.Rust\CLAUDE.md): ชื่อไทยขึ้นก่อนทุกที่
- ภาษาไทย: **ภาษาไผ่** (บอกว่าทำอะไร: ภาษาเขียนเว็บ และมี ไผ่ ท้ายชื่อตามกฎของครอบครัว)
- อังกฤษ: **PHS**, ชื่อเต็ม **Phai Hypertext Server**
- แสดงคู่กันเป็น `ภาษาไผ่ · PHS` คำโปรยไทย "ภาษาไผ่ พัฒนาด้วยภาษา Rust" ส่วนคำโปรยอังกฤษ "Write it like a page. Run it like Rust." (ไม่เอ่ยชื่อผลิตภัณฑ์อื่น ตามกฎของหน้าเว็บ)
- ชื่อในเครื่อง: คำสั่ง `phs`, crate `phs` และ `phs-compile`, ไฟล์ `.phs` และ `.phsa`, บริการ `phs`, repository `phai-phs`

**logo: วงรีแดงขอบเขียว ตัว `phs` สีเขียวเอียงขอบขาว**
- ไฟล์อยู่ที่ `docs/brand/logo/`: `phs-logo-3d` (มีเงา ใช้กับปกและหน้าเว็บ), `phs-logo-2d` (สีเรียบ ใช้กับไอคอนและที่เล็ก), `phs-logo-bw` (ขาวดำ ใช้พิมพ์และที่สีเดียว)
  แต่ละแบบมี `.svg` (1024×1024) และ `.png` พื้นใส; `phs-logo-suite` คือทั้งสามแบบบนพื้นขาว
- SVG ไม่มี script ไม่มีลิงก์ออกไปข้างนอก ไม่มีภาพฝัง
- ร่างที่ไม่ได้ใช้ (π และ `<?`) อยู่ใน decisions.md
- logo สีทำใน Studio ได้เมื่อ Studio วาดและส่งออก logo สีได้ (`phai-icon` วาดไอคอนสีเดียว `currentColor`) เป็นงานของบ้านแม่ตามกฎข้อ 5 ใน CLAUDE.md

**แท็ก `<?=` `<?phs` และกฎหมาย** (ข้อมูลทั่วไป ไม่ใช่คำปรึกษาจากทนาย; ถามทนายก่อนเปิดตัวถ้าต้องการความแน่นอน)
- **รูปแบบภาษาไม่เป็นของใคร:**
  - ศาลยุติธรรมของสหภาพยุโรป (คดี SAS Institute v World Programming, 2012) ตัดสินว่าภาษาโปรแกรมและการทำงานของโปรแกรมไม่ได้รับความคุ้มครองตามกฎหมายลิขสิทธิ์
  - ศาลสูงสหรัฐฯ (คดี Google v. Oracle, 2021) ตัดสินว่าการเขียน API เดิมขึ้นใหม่เป็นการใช้งานที่เป็นธรรม
- **`<? ... ?>` ไม่ได้เริ่มที่ PHP:** มาจาก processing instruction ของ SGML และ XML (`<?xml ?>`) ภาษาอื่นก็ใช้แท็กทำนองนี้ (`<%= %>`)
- **เราไม่ได้เอาโค้ดของ PHP มาเลย:** ทุกบรรทัดเขียนเองจากสเปกของเรา (docs/phs.md) และ PHP License 3.01 ใช้กับซอฟต์แวร์ที่มาจากโค้ดของ PHP เท่านั้น
- **สิ่งที่ต้องระวังคือชื่อ:**
  - PHP License 3.01 ข้อ 4 ห้ามใช้คำว่า "PHP" ในชื่อผลิตภัณฑ์ที่มาจากโค้ดของเขา
  - ชื่อของเราเป็น PHS และภาษาไผ่ ไม่มีคำว่า PHP
  - ห้ามใช้ logo ของ PHP
  - ห้ามบอกว่าเป็น "PHP รุ่นใหม่" หรือ "เข้ากันได้กับ PHP"
  - หน้าเว็บไม่เอ่ยชื่อ PHP เพื่อเทียบ (กฎของครอบครัว) ส่วนเอกสารภายใน (docs/bench.md, blueprint) เทียบได้
  - **ยกเว้นตัวเลขความเร็ว:** ตารางวัดที่บอกวิธีวัดเทียบได้ แต่คำโปรยและคำบรรยายไม่ยืมชื่อผลิตภัณฑ์อื่น ("ง่ายแบบ PHP" ไม่ใช้) เล่าแบบของเราเอง

**Rust และการขาย** (ข้อมูลทั่วไป ไม่ใช่คำปรึกษาจากทนาย)
- **ขายได้:** ตัว compiler และ standard library ของ Rust ใช้ใบอนุญาตคู่ MIT / Apache-2.0 ทำโปรแกรมขายหรือเก็บต้นฉบับเป็นความลับก็ได้
  - phai-os, phai-sql และ Studio เป็นของไผ่เอง PHS เป็น GPL-2.0-or-later พร้อมข้อยกเว้นตัวรัน: เว็บและโปรแกรมที่สร้างด้วย PHS (รวมตัวรันที่ link อยู่ข้างใน) ขายหรือปิดซอร์สได้ ตัว PHS ที่แก้แล้วแจกเป็น GPL-2.0-or-later และใช้ชื่ออื่น
- **สิ่งที่ต้องทำ: แนบข้อความใบอนุญาตของชิ้นส่วนที่ติดไปกับโปรแกรม**
  - standard library ของ Rust (MIT/Apache-2.0)
  - musl ในไฟล์ Linux แบบ static (MIT)
  - ให้ `phs sbom` และแพ็กเกจทุกตัวมีไฟล์ `THIRD-PARTY-NOTICES`
- **build บน Windows:** ใช้ linker และ runtime ของ Microsoft (MSVC) ซึ่งมีเงื่อนไขของ Visual Studio
  - Community ใช้ในองค์กรใหญ่เชิงพาณิชย์ไม่ได้
  - ตรวจใบอนุญาตของเครื่องที่ใช้ build ก่อนขาย หรือใช้ target `*-windows-gnullvm` ที่ไม่พึ่ง MSVC
- **ชื่อ Rust เป็นเครื่องหมายการค้าของ Rust Foundation:**
  - พูดว่า "เขียนด้วย Rust" ได้
  - ใส่คำว่า Rust ในชื่อผลิตภัณฑ์ต้องขออนุญาต
  - ห้ามทำให้ดูเหมือนเป็นของทางการของ Rust
  - ชื่อของเรา (ภาษาไผ่, PHS) ไม่มีคำว่า Rust และ logo ไม่ใช้ logo ของ Rust
  - คำโปรย **"ภาษาไผ่ พัฒนาด้วยภาษา Rust"** บอกว่าเราสร้างด้วย Rust ไม่ใช่ Rust สร้าง และไม่ได้แยกมาจาก Rust

**ใบอนุญาตและลายเซ็น:** PHS ทั้งที่เก็บใช้ **GNU GPL version 2 หรือรุ่นใหม่กว่า (ผู้รับเลือกได้)** (GPL-2.0-or-later, LICENSE) เหมือน Phai OS พร้อมสิทธิ์เพิ่มเติม **ข้อยกเว้นตัวรันของ PHS** (LICENSES/PHS-runtime-exception.txt, NOTICE): หน้าเว็บที่คนเขียนและโปรแกรมที่ `phs` สร้างจากมัน ซึ่ง link กับตัวรัน (phs, phs-db, phs-form, phs-js, phs-keep, phai-alloc และ crate ของไผ่ที่มันดึงมา) แจก ขาย หรือปิดซอร์สได้ตามที่เจ้าของเว็บเลือก ของที่สร้างด้วย PHS เป็นของคนสร้าง; การแก้ตัว PHS เอง (ตัว compile, `phs`, ตัวแปลง, ซอร์สของตัวรัน) เป็น GPL-2.0-or-later; GPL ให้สิทธิ์ในโค้ด ไม่ได้ให้ชื่อ "ไผ่ / Phai", "ภาษาไผ่ / PHS" ฉบับที่แก้แล้วแจกจ่ายใช้ชื่ออื่น; ไม่มีการรับประกัน ลายเซ็นท้ายหน้าเป็น**ค่าตั้งต้น**ของ PHS ไม่ใช่เงื่อนไขของใบอนุญาต เว็บปิดมันได้ crate ของ phai-os ที่ PHS อ่านด้วย path เป็น GPL-2.0-or-later ของ Studio และ phai-sql เป็นใบอนุญาตไผ่ 1.1 หรือ GPL-2.0-or-later
- **บรรทัด:** อยู่กลางหน้า เป็นสิ่งสุดท้ายของหน้า บรรทัดเดียว `หน้านี้ PHS สร้างใน <b>X</b> มิลลิวินาที · <a href="https://phai-phs.monrak.net/speed?ms=X&amp;lang=th" target="_blank" rel="noopener">วัดอย่างไร</a>`
  ลิงก์เปิดแท็บใหม่และพาเวลาของหน้าไป หน้า `/speed` บอกว่าหน้าที่เพิ่งเปิดใช้เวลาเท่าไร บนเว็บไหน (จาก origin ใน Referer) และเครื่องของผู้ชมเท่าที่เบราว์เซอร์บอก
  (จำนวน thread ของ CPU, หน่วยความจำแบบปัด, ระบบ, เบราว์เซอร์, หน้าจอ, ชนิดเครือข่าย) อ่านในเครื่องของผู้ชม ไม่ส่งไปที่ไหน
  (หน้าภาษาอังกฤษ: `This page was made by PHS in <b>X</b> ms · how it is measured`) X คือเวลาจริงที่หน้านั้นใช้ นับจากคำขอพร้อมถึงตอนเขียนบรรทัด ไม่บอกรุ่นหรืออะไรอื่น
  ภาษาตาม `<html lang>` ของหน้า: `th` หรือไม่บอก เป็นไทย ภาษาอื่นเป็นอังกฤษ
- **หน้าตา:** เล็กกว่าตัวอักษรของเว็บ (0.8rem) จางลงเล็กน้อย ใช้ฟอนต์ สี และสีลิงก์ของเว็บนั้น ไม่มีกล่อง ไม่มีพื้น ไม่ลอยทับเนื้อหา เข้ากับธีมมืดและสว่าง
  หน้าตามาจาก stylesheet เล็ก ๆ ที่ `phs` ส่งเองที่ `/__phs/sign.css` (ลิงก์ไว้หน้าบรรทัด) จึงผ่าน Content-Security-Policy แบบ `style-src 'self'` ไม่ต้องมี style ในบรรทัดหรือ script;
  ที่ที่ stylesheet ถูกกันไว้ `align="center"` และ `<small>` ยังให้บรรทัดเล็กอยู่กลาง
- **อยู่ที่ไหน:** ทุกหน้า HTML ที่เป็นเอกสารทั้งหน้า (หน้าที่ compile, หน้าที่ `.rs` สร้าง, หน้าที่แปลงมาจาก PHP, หน้า 403/404 ของ phs) ก่อน `</body>` ตัวสุดท้าย
  (ไม่มีก็ก่อน `</html>` ตัวสุดท้าย ไม่มีอีกก็ท้ายหน้า) **ไม่ใส่** ใน JSON, ไฟล์, ไฟล์ใน `public/` (ส่งตามที่เป็น รวม `.html`), redirect, HEAD, 204/205/206/304/1xx,
  ของที่ให้ดาวน์โหลด (`Content-Disposition: attachment`), body ที่บีบอัด และชิ้นส่วนของหน้า (htmx, fetch: body ที่ไม่ขึ้นต้นเป็นเอกสารและไม่มี `<html`, `<body`, `</body`)
  หน้าเต็มที่ script ขอมาสลับทั้งหน้า (hx-boost) มีลายเซ็นตามปกติ ตัดสินจากเนื้อของคำตอบ ไม่ใช่จาก header ของคำขอ
- **ค่าตั้งต้น เว็บปิดได้:** ใบอนุญาตไม่บังคับ เว็บใหม่มีเสมอ เว็บปิดใน `Cargo.toml` ของเว็บเอง `[package.metadata.phs]` `signature = false` (ไม่บอกหรือ `true` คือเปิด ค่าอื่นเป็นข้อผิดพลาดตอน build
  สะกดผิดจึงไม่ปิดเงียบ ๆ) phs-compile อ่านค่านี้ (`site::signature_setting`) และเขียนลง `SITE.sign` (`Seal { .., on }`) ที่ใส่มีสองชั้น (`crates/phs/src/sign.rs`): phs-compile เขียน `out.sign()?;`
  ก่อน `</body>` ตัวสุดท้ายของทุกหน้าและ layout ที่เป็นเอกสาร และนับลง `Seal`; ตอนส่ง `Out` และคำตอบของ server (HTTP และ FastCGI: `Wire::signs`) ใส่เองให้เอกสารทั้งหน้าที่ไปถึงท้ายโดยไม่มีมัน
  (โค้ดที่ compile ถูกแก้, หน้าจาก `.rs`) เมื่อ `on` เป็น false ทั้งสองชั้นไม่ใส่อะไร (`out.sign()` ไม่เขียน) `phs::serve` ไม่รันเว็บที่ compile ด้วยแบบ (scheme) อื่นเท่านั้น
  เพราะโค้ดที่ compile กับตัวรันจะไม่ตรงกัน หน้าที่ไม่มี `out.sign()` ไม่ใช่เหตุให้ไม่รัน เว็บที่เขียนเป็นโค้ดใช้ `Seal::CODE` (เปิด) หรือ `Seal::OFF` (ปิด)
- **หน้าใหญ่และ stream:** ไม่เก็บหน้าไว้ทั้งหน้า ภาษาอ่านจากชิ้นแรก (ไม่เกิน 64 KiB) ที่ใส่หาจากสิ่งที่ยังอยู่ในมือ (ไม่เกินหนึ่งชิ้น 32 KiB) หน้า 20 MB ใช้หน่วยความจำเท่าเดิม
- **รุ่นที่ออกเป็นทางการ** ลงนาม (ข้อ 6.1 PHS-ป4, docs/release.md ข้อ 6)

**เลขรุ่น:** Semantic Versioning เลขเดียวกับ `version` ใน `[workspace.package]` ของ Cargo.toml ที่ `phs --version` บอก tag ของ git เป็น `vX.Y.Z`

| รุ่น | เมื่อไร | สัญญาอะไร |
|---|---|---|
| 0.1.0, 0.2.0 | งานภายใน (PHS-ร1 ถึง PHS-ร3, PHS-ป) ไม่มีชุดติดตั้ง | ไม่มี |
| **0.3.0** | ลายเซ็นและใบอนุญาตไผ่ 1.0, crate ของ phai-os ชุดเดียว, ชุดติดตั้ง Linux (x86_64, aarch64) และ Windows | **รุ่นแรกที่ให้ดาวน์โหลด** ยังไม่สัญญาว่ารูปแบบจะไม่เปลี่ยน |
| 0.3.1 | ใบอนุญาตไผ่ 1.1, `Timing-Allow-Origin` คู่กับ `Server-Timing`, หน้าความเร็ววัดเว็บนั้นจากเครื่องผู้ชม | เหมือน 0.3.0 |
| 0.3.2 | ชุดดาวน์โหลดทำเว็บแบบลากวางและเว็บที่มีฐานข้อมูลได้, สลับ `.phsa` และอัปเกรด `phs` บน Linux โดยไม่มีเว็บไหนหยุด | เหมือน 0.3.0 |
| 0.x.0 | ทุกครั้งที่เพิ่มความสามารถหรือเปลี่ยนสิ่งที่คนใช้เห็น (PHS-ล ชิ้นใหม่, PHS-ร2 ฟอร์ม `.phf`, OS ใหม่) | ก่อน 1.0 อาจเปลี่ยน API ได้ แต่ต้องบอกใน CHANGELOG และ `phs check` บอกวิธีแก้ |
| v0.x.y | แก้บั๊กหรือช่องโหว่ | ไม่เปลี่ยนอะไรนอกจากตัวแก้ ออกพร้อมเทสต์ที่โจมตีมัน และลงนาม (PHS-ป4, PHS-ป7) |
| **v1.0.0** | บัญชีไผ่และหลังบ้านของ Phai Desk รันบน PHS ใช้งานจริง, PHS-ป1-ป7 ครบ, PHS-อ1-อ2 ครบ | สัญญาว่าภาษา `.phs`, API ของ `phs` และรูปแบบ `.phsa` จะไม่เปลี่ยนจนถึง 2.0 |

- รุ่นของรูปแบบ `.phsa` (`format = 1`) นับแยกจากรุ่นของโปรแกรม: engine รุ่นใหม่อ่าน `.phsa` รุ่นเก่าได้เสมอ
- `phs --version` บอกรุ่น, commit และวันที่ build ส่วน header `Server` ไม่บอกรุ่น (PHS-ป1)

## 4. หนึ่งคำขอเดินอย่างไร

```
เบราว์เซอร์ ── GET /shop ──▶ phai-http อ่านคำขอ (ขีดจำกัด, timeout)
                              │
                              ▼
                         phs: /shop → pages/shop.phs
                              │  ถ้ามี session อ่าน cookie; ถ้า POST ตรวจ CSRF
                              ▼
                         shop::load(req, db) → Page          (โค้ดของคนเขียนเว็บ)
                              │
                              ▼
                         shop_page::render(&page, out)       (phs-compile เขียนจาก shop.phs)
                              │  เขียนออกทีละส่วน (chunked) ไม่รอทั้งหน้า
                              ▼
เบราว์เซอร์ ◀──── HTML ───────┘    ทุกค่าของคำขอนี้ถูกทิ้ง; การเชื่อมต่อฐานข้อมูลอยู่ต่อ
```

เหมือน PHP ตรงที่คำขอหนึ่งไม่เห็นของอีกคำขอ (panic ของหน้าหนึ่งตอบ 500 แค่คำขอนั้น) ต่างตรงที่ไม่ต้องเริ่มโปรแกรมใหม่ทุกครั้ง

## 5. ระยะ

แต่ละระยะจบเมื่อเทสต์ผ่านและวัดได้บนเครื่องที่มันจะรัน พร้อมตัวเลขจดใน HANDOFF

### PHS-ร1: หน้าตามไฟล์

1. **PHS-ร1.1 `phs-compile` อ่านแท็ก:** แท็กทั้ง 7 ของ docs/phs.md ข้อ 2, คำสั่งข้อ 3, ตัดบรรทัดที่มีแต่ `<?phs ?>`, `?>` ในข้อความของโค้ด
   เทสต์: ไฟล์ตัวอย่างทุกแบบ รวมแบบผิด (ปีกกาไม่ครบ, แท็กไม่ปิด) ต้องได้ error พร้อมบรรทัดและคอลัมน์
2. **PHS-ร1.2 escape ตามที่:** ตัวอ่าน HTML ของเราเอง (ตาม WHATWG HTML ส่วน tokenizer) รู้ว่าแต่ละ `<?=` อยู่ในข้อความ, attribute,
   URL, `<script>` หรือ `<style>` เทสต์: ทุกแถวของ docs/phs.md ข้อ 5 และชุดค่าโจมตี XSS ที่รู้จัก ต้องไม่หลุดสักตัว
3. **PHS-ร1.3 สร้าง Rust:** `.phs` → `<หน้า>_page.rs` พร้อม `#[line]`-แบบ map บรรทัดกลับ (error ของ rustc ชี้ `.phs`)
   เทสต์: หน้าที่ใช้ชื่อฟิลด์ผิดต้อง build ไม่ผ่านและชี้บรรทัดใน `.phs`
4. **PHS-ร1.4 `phs`:** หาหน้าจาก URL (`[id]`, ไทย, `%xx`, `..` ห้าม), `public/`, layout, part, `Reply`, thread pool ขนาดคงที่
   เทสต์: ทุกข้อของ docs/phs.md ข้อ 8 ที่เกี่ยวกับ URL
5. **PHS-ร1.5 แก้แล้วเห็นผล:** `phs-dev` ดูไฟล์ build เฉพาะที่เปลี่ยน รีสตาร์ต รีเฟรชเบราว์เซอร์
   **เกณฑ์: แก้ `.phs` หนึ่งบรรทัดถึงเห็นในเบราว์เซอร์ ≤ 2 วินาทีบนเครื่องพัฒนา (Windows)** (วัดและจด)
6. **PHS-ร1.6 `phs` CLI และ Studio:** `phs new/dev/build/check` ใช้ได้โดยไม่มี Studio; ฝั่ง Studio (โปรเจกต์ "เว็บไซต์ไผ่", ตัวแก้ `.phs` พร้อมสีของแท็ก, Run) อยู่ใน phai-studio `docs/phs_blueprint.md`
7. **PHS-ร1.7 วัด:** หน้า 100 แถวจาก phai-sql, คำขอต่อวินาทีบนเครื่องพัฒนาและบน Alpine-Phai (VM), หน่วยความจำ จดตัวเลข

**PHS-ร1 เสร็จเมื่อ:** เว็บตัวอย่าง "ร้านไผ่" (หน้าแรก รายการสินค้า หน้าสินค้า `[id]`) สร้างใน Studio รันบนเครื่องพัฒนาและบน Alpine-Phai
เปิดจากมือถือได้ ภาษาไทยถูก เทสต์ escape ผ่านทั้งชุด และมีตัวเลขของข้อ 5 กับ 7

### PHS-ร2: ฟอร์ม `.phf` บนเซิร์ฟเวอร์

ฟอร์มที่ออกแบบใน Studio เป็นหน้าบนเซิร์ฟเวอร์ด้วยธีม CSS เดิม กดปุ่มแล้ว post กลับ `on_click` เดิมทำงานบนเซิร์ฟเวอร์
ตารางที่ผูกฐานข้อมูลไม่ต้องผ่าน data-server อีก ฝั่งออกแบบ (เว็บฟอร์มไผ่, ไฟล์ของหนึ่งฟอร์ม, ธีม) อยู่ใน phai-studio `docs/phs_blueprint.md`
ฝั่ง PHS คือ crate `phs-form`: ยก `phai_surface::html` (หน้าแอดมินของ phai-os) มาใช้ ไม่เขียนชุดที่สอง, post กลับแบบ 303 + session (รีเฟรชไม่ส่งซ้ำ),
grid ที่ผูกอ่านทีละหน้า, phs-compile ตาม `include!("x_ui.rs")`, `phs new --form`
**เสร็จเมื่อ:** ฟอร์มหนึ่งตัวของ `D:\phai-tmp\score_book` รันได้ทั้ง Windows, PWA และภาษาไผ่ จากไฟล์ `.phf` และ `.rs` เดียวกัน

### PHS-ร3: เว็บจริง และติดตั้งบน Linux ทั่วไป

`phs serve` เป็นบริการ (systemd, OpenRC), FastCGI ให้ nginx/Apache, `site.phsa`, แพ็กเกจ `.deb` `.rpm` `.apk` ไฟล์ static x86_64/aarch64

session (cookie `HttpOnly` `SameSite`), login (รหัสผ่านเก็บแบบ hash ของ phai-crypto), CSRF ทุกฟอร์ม, อัปโหลดลงดิสก์ทีละส่วน,
keep-alive และส่งทีละส่วนใน phai-http, **Publish** จาก Studio ขึ้น Phai Server เป็น service ของ OpenRC หลัง HTTPS ของ Apache/nginx
**เสร็จเมื่อ:** ติดตั้ง `phs` บน Debian, Alpine และ Phai Server (VM) ด้วยคำสั่งเดียว ทั้งแบบตอบเอง และหลัง nginx; เว็บที่มี login และอัปโหลดรันบน Phai Server จริง (VM) เป็นเวลา 24 ชั่วโมงภายใต้โหลดทดสอบ หน่วยความจำไม่โต

### PHS-ร4: หลายเว็บบนเซิร์ฟเวอร์เดียว

แต่ละเว็บเป็นโมดูล WASM วางแล้วใช้ได้ทันทีแบบ hosting ของ PHP ตัวรัน WASM เขียนจากสเปก WebAssembly (repository ของตัวเองเมื่อถึงเวลา)
แยกเว็บออกจากกันด้วยหน่วยความจำและเวลาของแต่ละโมดูล

### ต่อจากนั้น

- TLS 1.3 ของไผ่ (phai-tls ของ phai-os) แทน Apache/nginx ข้างหน้า: **ไม่ใช่ทางแนะนำจนกว่าใบรองรับของ phai-tls ครบ (phai-os `docs/cert`)** crypto ที่เขียนเอง (RSA, ECDSA, TLS ฝั่งเซิร์ฟเวอร์) ซ่อนบั๊กแบบ timing side channel ได้หลายปีโดย fuzz ไม่เจอ (ไม่ panic แค่รั่วทีละนิด) ใบรองรับจึงมีเทสต์เวลาคงที่ ระหว่างนี้ HTTPS ให้ nginx หรือ Apache ถือไว้ข้างหน้า
- **ใบรับรองของ HTTPS ที่ PHS ถือเอง** (ฝั่งเซิร์ฟเวอร์ของ phai-tls): กุญแจ ECDSA P-256 ใบออกโดย Let's Encrypt ผ่าน ACME (RFC 8555)
  ทำกุญแจและต่ออายุเองก่อนหมด ไม่ใช้กุญแจ RSA ฝั่งเซิร์ฟเวอร์: การลงลายเซ็นทุกครั้งที่ต่อเป็นของ P-256 ซึ่งเป็นเวลาคงที่ในใบรองรับของ phai-crypto
  ส่วน RSA ของ phai-crypto ใช้ลงลายเซ็นเอกสาร (e-Tax, `openssl_sign`) และตรวจลายเซ็นของคนอื่น
- **บัญชีไผ่ (Phai ERP)** ย้ายจาก PHP มาภาษาไผ่ เป็นตัวพิสูจน์ใหญ่ (convert-blueprint.md) ตัวที่แปลงแล้วอยู่ใน repository ของมันเอง `phai-erp`
- หน้าแอดมินของ Phai Server (`/phai/`) เขียนเป็น `.phs` ได้

## 5.1 สถานะ

อยู่ใน [status.md](status.md) และ HANDOFF.md

## 5.2 ทางสู่ทั่วโลก

สิ่งที่ต้องมีวันประกาศ:

1. **รันได้จริงพร้อมตัวเลข** ไม่ใช่คำโฆษณา (PHS-ร1.7, docs/bench.md)
2. **ลองได้ในหนึ่งนาที:** ติดตั้งคำสั่งเดียว `phs new` `phs dev` แล้วเห็นหน้าของตัวเอง
3. **GPL-2.0-or-later พร้อมข้อยกเว้นตัวรัน** ทุกคนใช้ แก้ และรันเว็บของตัวเองได้ฟรีโดยไม่ต้องถามใคร เว็บที่สร้างเป็นของเขา (ฉบับที่แก้แล้วแจกใช้ชื่ออื่น) ลายเซ็นที่เว็บคงไว้พาคนกลับมาหา PHS
4. **ไทยก่อน พูดภาษาโลกด้วย:** เอกสารและ error สองภาษาตั้งแต่วันแรก; ชื่อ PHS อ่านได้ทั่วโลก "ภาษาไผ่ พัฒนาด้วยภาษา Rust" เล่าว่ามาจากไหน
5. **ของจริงตัวใหญ่ใช้อยู่:** บัญชีไผ่บน PHS
6. **อยู่ที่ที่คนเขียน Rust อยู่:** crates.io, GitHub, แพ็กเกจของ Debian, Alpine, Arch
7. หน้าเว็บของ PHS ไม่เอ่ยชื่อผลิตภัณฑ์อื่นเพื่อเทียบ (กติกา) ยกเว้นตารางวัดความเร็วที่บอกวิธีวัด คำโปรยของ README และคู่มือ: **"เร็วแบบ Rust · แข็งแรงและเบาแบบไผ่"** (*Rust-fast. Bamboo-light.*) ตามด้วยตัวเลขที่วัดได้

## 5.3 แปลงทุกภาษาเป็น phs: แปลงโค้ดไผ่ · Phai Converter

**แผนเต็มของตัวแปลงอยู่ที่ [convert-blueprint.md](convert-blueprint.md):** ทางเดินของการแปลง, ขั้น PHS-ก1 ถึง PHS-ก5, PHP framework (PHS-ฟ), TypeScript (PHS-ท), pattern JSON, runtime ของ PHP, การวัด และงานถัดไป
ย่อหน้าข้างล่างคือภาพรวม

คนที่อยากออกจาก PHP, Node, Python ไม่ต้องเขียนเว็บใหม่: แปลงแล้วได้เว็บ phs (Rust) ที่ขึ้น Phai Server ได้เลย

- **โปรแกรม:** แปลงโค้ดไผ่ · Phai Converter มีหน้าต่างเดียว คือฟอร์มของ Studio (`phai-studio/apps/studio/src/php_convert.phf`) เปิดจากเมนูของ Studio
  หรือเปิดเดี่ยวเป็น `phai-converter` ซึ่งใช้ฟอร์มเดียวกันนั้น ไม่มีหน้าต่างของตัวเอง. หน้าแรก: ต้นทาง (ภาษา + โฟลเดอร์, "ให้โปรแกรมดูให้"),
  ปลายทาง, ฐานข้อมูล (เลือกแค่ว่าใช้ฐานไหน รหัสผ่านไม่เขียนลงที่ใด); แล้ว ตรวจ, แปลง, ผล แล้วเปิดโปรเจกต์ใน Studio. รายการยาวเป็นพันแถววาดเฉพาะที่เห็น, งานแปลงอยู่นอก thread ของหน้าจอ, ยกเลิกได้
- **โครง:** ตัวแปลงหนึ่งตัวต่อภาษา เสียบเข้าได้ ส่งรายงานรูปเดียวกัน ("จุดนี้ต้องดู", "ยังไม่ได้เขียน", error รายไฟล์);
  runtime ของแต่ละภาษาใน phs ทำให้โค้ดที่แปลงแล้วทำงานตามความหมายของภาษานั้น (PHP: `phs::php`)
- **ชั้นเข้ากันได้ (compat):** `phs::php` คือชั้นเข้ากันได้ของ PHP เว็บที่แปลงมาเปิดใช้เองรายเว็บ เว็บที่ไม่เปิดไม่มีส่วนนี้ในโปรแกรม
  ของที่ตัวหลักไม่มีอยู่ที่นี่เท่านั้น: include ที่คำนวณ (จากตารางไฟล์ที่ตัวแปลงเขียน ไม่ใช่ไฟล์ใหม่ตอนรัน), serialize ของ session แบบ PHP,
  Reflection ส่วนที่รู้ได้ตอนแปลง, regex แบบ backtrack ที่มีเพดานก้าว, proc_open; `phs audit` บอกทุกเว็บที่เปิดชั้นนี้
- **ลำดับ:** PHP → TypeScript/JavaScript ฝั่ง server (Node, Express; หน้าเว็บ React/.tsx เป็นหน้าจอของ Studio
  ออกเป็น PWA) → Python (Flask, Django) → C# ASP.NET (DesktopServer ย้ายได้ทางนี้) → Java, Ruby, Go ตามที่คนขอ
- **ความเสี่ยง (บอกครั้งเดียว):** ภาษาที่รันแบบ dynamic มาก (eval, monkey-patch ของ JS/Python, ไลบรารีใน node_modules เป็นพัน)
  แปลงได้ไม่หมด; ทางรับคือ runtime ของภาษานั้น + รายงานจุดที่แปลงไม่ได้ให้คนแก้ เหมือนที่ PHP ทำ

## 6. "ถ้า..." ระดับระบบ (ของหน้าอยู่ใน docs/phs.md ข้อ 8)

| ถ้า | รับอย่างไร |
|---|---|
| คนต่อพร้อมกันหลายพัน, เน็ตช้า, คนส่งช้า ๆ ตั้งใจค้าง | thread pool ขนาดคงที่ คิวมีขีด เกินตอบ 503; timeout ทั้งอ่านหัว อ่าน body และเขียน |
| body ใหญ่, header ยาว | ขีดจำกัดของ `phai-http` (`Limits`) ตั้งได้ต่อเว็บ; อัปโหลดเขียนลงดิสก์ ไม่อ่านเข้าหน่วยความจำ |
| หน้า panic | `catch_unwind` ต่อคำขอ ตอบ 500 thread กลับเข้า pool |
| หน้าวนไม่จบ | งานของหน้ามีเวลาสูงสุด เกินตอบ 503 และจดชื่อหน้า (thread ถูกแทนด้วยตัวใหม่) |
| เซิร์ฟเวอร์รันหลายเดือน | ไม่มีอะไรสะสมต่อคำขอ: session หมดอายุถูกล้างเป็นรอบ, log หมุนไฟล์ |
| ฐานข้อมูลถูกล็อก/ล่ม | คำขอนั้นตอบ 503 พร้อมข้อความไทย หน้าอื่นที่ไม่ใช้ฐานข้อมูลยังทำงาน |
| อัปเดตเว็บระหว่างมีคนใช้ | ตัวใหม่เริ่มก่อน รับคำขอใหม่ ตัวเก่าทำคำขอที่ค้างให้จบแล้วจึงปิด |
| Windows กับ Linux ต่างกัน (ตัวใหญ่เล็กของชื่อไฟล์, `\`) | Studio เตือนตอน build; URL ใช้ `/` เสมอ |
| บั๊กในตัวอ่านหน้าประตู (แบบ PHP2Shell) | ไม่มี unsafe, fuzz ทุกคืน (PHS-ป2), ถึงถูกยึดก็อยู่ในกำแพง ไม่มี shell (PHS-ป3) |
| คนร้ายเขียนไฟล์ลงเครื่องได้ | ไม่มีตัวแปลภาษาตอนรัน ไฟล์ที่วางไว้จึงรันไม่ได้; รุ่นใหม่ต้องลงนาม (PHS-ป4) |
| คนร้ายใช้ AI ยิงไม่หยุด | ขีดต่อ IP, log การปฏิเสธ, บล็อกผ่าน phai-fw (PHS-ป5, PHS-ป6) |
| คนเขียนเว็บลืมปิดช่องโหว่ | ค่าเริ่มต้นปลอดภัยทุกตัว: escape, CSRF, cookie `HttpOnly`, ห้าม `..` จะปิดต้องเขียนชัดใน `.rs` |

## 6.1 ความปลอดภัย: แข็งกว่า PHP เพราะออกแบบมาตั้งแต่ต้น

PHS แข็งแรงกว่า PHP และวางแผนความปลอดภัยเป็นระยะ PHS-ป1 ถึง PHS-ป7 โดยถือว่าคนร้ายใช้ AI ได้เท่าเรา

### บทเรียนจาก PHP2Shell

PHP2Shell คือช่องโหว่สองตัวในตัว engine ของ PHP (CVE-2026-109618, CVE-2026-109619) ให้คนนอกรันโค้ดบนเครื่องได้โดยไม่ต้อง login
PHP ออกตัวแก้เมื่อ 2026-10-21 (8.5.12, 8.4.27, 8.3.36, 8.2.35) และมีการโจมตีจริงตามมาภายในไม่กี่ชั่วโมง ข้อมูลข้างล่างมาจากบทวิเคราะห์ของหลายแหล่ง
(F5 Labs, ManageEngine, OffSec, BleepingComputer) ยังไม่ได้อ่านประกาศของ PHP เอง: **อย่าอ้างหมายเลข CVE และรุ่นที่แก้ที่ไหนจนกว่าตรวจกับประกาศของ PHP** (เอกสารภายใน)

เส้นทางของมันคือ ระหว่างอ่านฟอร์ม multipart คุณสมบัติ session upload progress เขียนสถานะของ session **ก่อนที่โค้ดของเว็บจะเริ่ม**
เมื่อคำขอใช้หน่วยความจำเกิน `memory_limit` PHP กระโดดออกกลางทาง (longjmp) และทิ้งของค้างไว้ คำขอถัดไปใน process เดียวกันจึงไปใช้
หน่วยความจำที่ถูกคืนแล้ว (use-after-free) ซึ่งพาไปถึงการรันคำสั่ง หนักที่สุดบน mod_php เพราะทำงานก่อนโค้ดของเว็บทุกบรรทัด
ช่องโหว่นี้มีมาราวสิบปี และพบด้วยเครื่องมือ AI

ห้าบทเรียนที่ PHS รับ:

| บทเรียน | PHS รับอย่างไร |
|---|---|
| 1. บั๊กในโค้ดที่ทำงาน **ก่อน** โค้ดของเว็บ โดนทุกเว็บพร้อมกัน | ตัวอ่าน HTTP, FastCGI, multipart, cookie, ฟอร์ม และ URL มีขีดจำกัดทุกตัว และอยู่ในชุด fuzz; คำขอที่เปลี่ยนข้อมูลถูกตรวจที่มาก่อนอ่าน body และไม่มีอะไรลงดิสก์ก่อนตรวจ token (PHS-ป1, PHS-ป2) |
| 2. หน่วยความจำไม่ปลอดภัยพาไปถึงการรันโค้ด | `#![forbid(unsafe_code)]` ใน phs, phs-compile, phs CLI และ crate ของ phai-os ที่ใช้ (ยกเว้นจุด syscall ที่บอกไว้); ไม่มี crate จากนอก; เทสต์ล้มเมื่อมีใครเอา forbid ออก (`phs audit`) |
| 3. ของของคำขอหนึ่งไปถึงอีกคำขอ | `Request` ถูกทิ้งทั้งก้อนเมื่อจบคำขอ ที่ใช้ร่วมกันมีแค่ session (ด้วย id) และตารางหน้า (คงที่); `phs audit` เตือน `static` หรือ `thread_local!` ใน `.rs` ของเว็บ |
| 4. ทางออกตอนผิดพลาดที่ทำไม่จบ | panic ถูกคืนทุกอย่างตามลำดับ (unwind) แล้วตอบ 500; หน่วยความจำหมดจะปิด process (ล่ม แต่ไม่ถูกยึด) แล้ว `phs serve` เปิดให้ใหม่; งบหน่วยความจำต่อคำขอ (PHS-ป5) |
| 5. จากตัวแก้ถึงการโจมตีใช้เวลาเป็นชั่วโมง และคนร้ายใช้ AI อ่าน diff แล้วเขียน exploit | `phs serve` สลับรุ่นได้โดยไม่ตัดคนใช้; รุ่นลงนาม (PHS-ป4) และทางออกตัวแก้ที่เร็วและเชื่อได้ (PHS-ป7) |

**สิ่งที่ PHS ได้มาจากการออกแบบ:** ไม่มีตัวแปลภาษาตอนรัน หน้าทุกหน้าถูกแปลเป็นโปรแกรมตอน build
คนร้ายจึงอัปโหลดไฟล์ `.phs` หรือ `.php` แล้วสั่งรันไม่ได้ เพราะไม่มีอะไรรันมัน (เส้นทาง webshell ที่ PHP โดนบ่อยที่สุดไม่มีใน PHS)
`public/` ส่งได้แค่ไฟล์นิ่ง และไฟล์อัปโหลดอยู่ใน `$PHS_DATA` นอก `public/`

### หลักคิด: ถือว่าคนร้ายเก่งเท่าเรา และมี AI เท่าเรา

- คนร้ายจะอ่านโค้ดของเราทุกบรรทัดเมื่อเปิด repository และอ่าน diff ของทุกตัวแก้ภายในไม่กี่นาที
- **กำแพงหลายชั้น แต่ละชั้นยืนได้เองเมื่อชั้นอื่นพัง** แม้มีบั๊กที่ยังไม่มีใครเห็น ก็ต้องไม่ได้ shell ไม่ได้ไฟล์ของเว็บอื่น และไม่ได้เปลี่ยนโค้ด
- **ค่าเริ่มต้นปลอดภัย** จะปิดอะไรต้องเขียนชัดในโค้ด และ `phs check` บอกทุกครั้ง
- **คนทำงานใช้ AI เป็นเครื่องมือฝั่งเราด้วย** (ไม่ใส่ในตัวโปรแกรม) ช่วยอ่านทุก diff หาช่องโหว่ เขียนเทสต์โจมตี และขยายชุด fuzz ก่อนออกทุกรุ่น

### เครื่องมือของ phai-os ที่ใช้ (ผ่าน path dependency: ของที่ PHS ต้องการแต่ยังไม่มี เพิ่มในนั้นพร้อมเทสต์)

| crate | ทำอะไร | PHS ใช้ทำ |
|---|---|---|
| `phai-box` | กำแพงรอบ process: Landlock, seccomp-bpf, namespaces, NO_NEW_PRIVS; รายงานว่ากำแพงไหนยืนอยู่ | ขังแต่ละเว็บบน Linux แม้ถูกยึดก็เปิด shell ไม่ได้ (PHS-ป3); OS อื่นใช้กำแพงของ OS นั้นผ่าน `phs-os` (ข้อ 3.2) |
| `phai-beneath` | เปิดไฟล์ใต้โฟลเดอร์ด้วย openat2 RESOLVE_BENEATH, ไม่ตาม link ใด ๆ ไม่มีช่วงระหว่างตรวจกับเปิด | ไฟล์ใน `public/` (PHS-ป1) |
| `phai-fuzz` | ป้อนข้อมูลที่ถูกบิดจนตัวอ่าน panic ค้าง หรือตาย, หาเจอซ้ำได้จากสองตัวเลข, ใช้เป็น library ได้ | fuzz ตัวอ่านทุกตัวที่ทำงานก่อนโค้ดของเว็บ (PHS-ป2) |
| `phai-crypto` | SHA-256/512, Ed25519, HMAC, AES-GCM, ChaCha20-Poly1305, SHA-512-crypt, argon2id | ลงนาม `.phsa`; รหัสผ่าน (PHS-ป4) |
| `phai-update` | ไฟล์อัปเดตที่ลงนาม ตรวจทุกไบต์ก่อนเขียน มี journal กันไฟดับ | ปรับ `phs` ตัวเองให้ทันเมื่อมีตัวแก้ (PHS-ป4) |
| `phai-fw` | กฎ firewall ส่งให้ nf_tables ทาง netlink | เปิดแค่พอร์ตของเว็บ และกันที่อยู่ที่ถูกบล็อก (PHS-ป5, PHS-ป6) |
| `phai-tls` | TLS 1.3 (สองฝั่ง) และ TLS 1.2 (ฝั่งขอ) ของไผ่ | HTTPS ในตัว ไม่ต้องพึ่ง Apache หรือ nginx ข้างหน้า (ต่อจากนั้น; เมื่อใบรองรับครบ) |
| `phai-clean` | ตรวจกติกาบนต้นฉบับทั้งต้น | แบบอย่างของ `phs audit` ที่ตรวจกติกาความปลอดภัยของ PHS (PHS-ป1) |

### ระยะ PHS-ป (ปลอดภัย): เดินคู่กับ PHS-ร ทีละชิ้น แต่ละชิ้นมีเทสต์ที่โจมตีจริง

**PHS-ป1 ปิดช่องที่รู้แล้ว**
- **ตรวจก่อนอ่าน body:** คำขอที่เปลี่ยนข้อมูลถูกตรวจ `Sec-Fetch-Site`, `Origin` และ cookie จาก header ก่อนแกะ body; คำขอข้ามเว็บถูกปฏิเสธโดยไม่มีอะไรลงดิสก์
  แล้วจึงอ่าน multipart: ไม่เขียนไฟล์จนกว่า `_csrf` (ซึ่ง compiler ใส่เป็นช่องแรกของฟอร์ม) มาก่อนและถูก (บทเรียน 1)
- **ไฟล์นิ่งเปิดครั้งเดียวแล้วส่ง handle นั้น** บน Linux ด้วย openat2 ใต้ `public/` (`phai-beneath`) ไม่ตาม `..` และ link ใด ๆ แม้ link ที่ชี้ในโฟลเดอร์
- **`phs audit`** (และเรียกจาก `phs check`):
  - error: `unsafe`, `static mut` (`phs check` ไม่ผ่าน)
  - warning: `.rs` ของเว็บมี `static` ที่เปลี่ยนค่าได้ หรือ `thread_local!` (บทเรียน 3), SQL ที่ต่อจากสตริง (`format!` เข้า query) แทนการส่งค่าเป็น parameter, `Command`, `main.rs` ไม่มี `forbid(unsafe_code)`
  - note: ทุกที่ที่เว็บปิดค่าเริ่มต้นที่ปลอดภัย (`CSRF = false`, `Html::raw`, `req.set_header`)
  - ยอมรับรายจุดด้วย `phs-audit: ok เหตุผล` ซึ่งยังแสดงอยู่; ไม่อ่านโค้ดเทสต์ที่ไม่อยู่ในโปรแกรมที่ขึ้นเซิร์ฟเวอร์ (`#[cfg(test)]`, `tests/`, `benches/`)
  - ทุก crate ของ PHS และของ phai-os ที่ใช้มี `forbid(unsafe_code)` ยกเว้น `phai-beneath` ที่เรียก syscall (openat2) อยู่ในตัวเล็ก ๆ ที่เดียว
- **ไฟล์ของ session และไฟล์อัปโหลดเป็น 0600 โฟลเดอร์ข้อมูลเป็น 0700**
  - ถ้า `$PHS_DATA` อยู่ใต้ `public/` ไม่ยอมเริ่ม
- **header ที่ปลอดภัยครบ:**
  - `Content-Security-Policy`: script ได้จากเว็บเองหรือที่มี nonce ของคำตอบนั้น (compiler ใส่ nonce ในทุก `<script>` ของหน้าเอง ค่าที่หลุดก็ยังรันไม่ได้), `object-src 'none'`, `base-uri 'self'`, `frame-ancestors 'self'`
  - `Strict-Transport-Security` เมื่อเป็น HTTPS
  - `Permissions-Policy`
  - cookie ชื่อ `__Host-` เมื่อเป็น HTTPS และอ่านเฉพาะชื่อนั้น
  - header `Server` ไม่บอกรุ่น (ส่งแค่ `phs`)
- **รู้ว่าเป็น HTTPS อย่างเชื่อได้:** เชื่อ `X-Forwarded-Proto` และ `X-Forwarded-For` เฉพาะจาก proxy ที่ตั้งไว้ (`trust_proxy` ใน `phs.toml`) และ FastCGI ใช้ param `HTTPS`
- **เสร็จเมื่อ:** เทสต์ของแต่ละข้อผ่านบน Windows และ Alpine-Phai และ `phs audit` บนร้านไผ่ไม่พบอะไร

**PHS-ป2 fuzz ทุกตัวอ่านที่อยู่หน้าประตู** (ใช้ `phai-fuzz` เป็น library)
- `apps/phs-fuzz` (ไม่อยู่ใน `phs` ที่ติดตั้ง): http, fastcgi, multipart, path (และไฟล์ใน public/), escape, compile, toml, phsa;
  แต่ละตัวตรวจคำสัญญาด้วย (path ที่แกะแล้วไม่มี `..`, ไฟล์ที่ส่งอยู่ใน public/, `.phsa` ไม่เขียนนอกโฟลเดอร์, ข้อความที่ escape ไม่มี `<`)
- **เป้า:**
  - บรรทัดคำขอและ header ของ HTTP, record และ params ของ FastCGI, multipart, cookie, ฟอร์ม urlencoded, query, path ของหน้า
  - ตัวแปลง `.phs`, การแกะ `.phsa`, `phs.toml`
- **วิธีรัน:** รันทุกคืนตามเวลาที่ตั้ง ทุกตัวที่ fuzz เจอกลายเป็นเทสต์ถาวร
- **ชุดค่า XSS ของ escape:** ขยายต่อเรื่อย ๆ และเทียบกับตัวอ่าน HTML (WHATWG) ว่าค่าไม่หลุดออกจากที่ของมัน
- **ชุดโจมตีที่รู้จัก เป็นเทสต์บนเซิร์ฟเวอร์จริง (`known_attacks`):**
  - request smuggling (CL+TE, CL สองค่า, TE แปลก)
  - header พับบรรทัด, CR และ CRLF ใน header และ cookie; ชื่อ header จากโค้ดหน้าถูกตรวจ และหน้าตั้ง `Content-Length`/`Transfer-Encoding` เองไม่ได้
  - path traversal ทุกรูปแบบ (`%2e%2e`, `%c0%ae`, `\`, ชื่อยาวมาก, Unicode)
  - cookie tossing
  - open redirect (`Reply::redirect` ปฏิเสธตัวควบคุมและ `\` ทุกตัว)
  - ฟอร์มใหญ่และ multipart ที่จงใจทำให้ช้า
- **เสร็จเมื่อ:** ทุกเป้ารันได้ 2 ชั่วโมงไม่มี panic ไม่ค้าง และหน่วยความจำไม่โต

**PHS-ป3 กำแพงรอบแต่ละเว็บ** (`phai-box` บน Linux; Windows, macOS, FreeBSD ใช้กำแพงของตัวเองตามตารางข้อ 3.2)
- **เว็บตั้งกำแพงเองก่อน thread แรกเมื่อ `phs serve` ขอ** (`crates/phs/src/wall.rs`, `PHS_WALL=1`; `wall = "strict"` ไม่เริ่มถ้าไม่ครบ, `"0"` ปิด):
  - Landlock: อ่านได้แค่โฟลเดอร์ของรุ่นนั้น เขียนได้แค่ `$PHS_DATA` และ**รันโปรแกรมอื่นไม่ได้เลย**
  - seccomp: ห้าม `execve`, ptrace, mount, การสร้าง namespace และ `bpf`
  - NO_NEW_PRIVS และผู้ใช้ของเว็บเอง
  - rlimit ของหน่วยความจำและจำนวน process (phai-box ของ phai-os)
  - ต่อออกได้เฉพาะที่ตั้งไว้ (ฐานข้อมูล, API ที่เว็บประกาศ) ผ่าน phai-fw ตามผู้ใช้ของเว็บ (Landlock เปิด/ปิด TCP ได้ทั้งหมดเท่านั้น)
- **ผล:** แม้บั๊กที่ยังไม่มีใครรู้จะพาไปถึงการรันโค้ด ก็**ไม่มี shell** (ชื่อ "2shell" จบตรงนี้) ไม่เห็นเว็บอื่น และแก้ไฟล์ของเว็บตัวเองไม่ได้
- **ใน log:** `phs serve` จดว่ากำแพงไหนยืนอยู่ (Report ของ phai-box) และเคอร์เนลที่ขาดกำแพงใดถูกบอกชัด ไม่ใช่เงียบ
- **เสร็จเมื่อ:** หน้าเว็บทดสอบที่พยายามรัน `/bin/sh`, อ่าน `/etc/shadow`, เขียนทับโปรแกรมของตัวเอง และต่อออกอินเทอร์เน็ต ถูกปฏิเสธทุกข้อบน Alpine-Phai

**PHS-ป4 รันได้แค่โค้ดของเจ้าของเว็บ** (`apps/phs/src/sign.rs`)
- `phs pack --sign KEY` ลงนาม `.phsa` ด้วย Ed25519 (phai-crypto): ลายเซ็นเป็นสมาชิกแรก `phsa.sig` ของ ustar (Ed25519 ทับ SHA-512 ของทุกไบต์หลังมัน) ยังเป็นไฟล์เดียว
- `phs serve` คัดลอกไฟล์มาที่โฟลเดอร์ของตัวเองก่อน แล้วตรวจและแกะสำเนานั้น (สลับไฟล์หลังตรวจไม่ได้)
- เมื่อมีกุญแจใน `/etc/phs/keys/` รับแค่รุ่นที่ลงนามด้วยกุญแจนั้น; ไม่มีกุญแจ รับที่ไม่ลงนามแต่จด log ทุกครั้ง
- คนที่เขียนไฟล์ลงเครื่องได้ แต่ไม่มีกุญแจ เปลี่ยนเว็บไม่ได้
- ใน `phsa.toml` จด hash ของต้นฉบับและตัว build เพื่อ build ซ้ำแล้วเทียบได้
- `phs` เองออกรุ่นเป็นไฟล์อัปเดตที่ลงนาม (phai-update)
- **เสร็จเมื่อ:** `.phsa` ที่ไม่ได้ลงนามหรือถูกแก้แม้ไบต์เดียวถูกปฏิเสธ และ log บอกเหตุ

**PHS-ป5 ทนการถล่ม** (`crates/phs/src/guard.rs`)
- timeout ทุกขั้น และ keep-alive ใน phai-http กัน slowloris: ค่าเริ่มต้นหัว 10 วินาที, body ≥ 16 KB/s
- ขีดต่อที่อยู่ IP: 32 การเชื่อมต่อและ 100 คำขอต่อวินาที (ทีละ 200) ต่อที่อยู่ (IPv6 นับต่อ /64), login ผิดเกิน 3 ครั้งรอ 1, 2, 4 ... สูงสุด 15 นาที ไม่ล็อกบัญชี
- คิวเต็มตอบ 503 ไม่หายเป็น reset
- งบหน่วยความจำต่อคำขอ: body, จำนวนฟิลด์, จำนวน part, ขนาดรวมของสิ่งที่หน้าเขียนออก, และ rlimit ของ process (PHS-ป3) เป็นด่านสุดท้าย
- `phs firewall` พิมพ์บรรทัดให้ phai-fw เปิดแค่พอร์ตของเว็บ (phs ไม่แตะ nf_tables เอง: เครื่องหนึ่งมีเจ้าของกฎเดียว)
- **เสร็จเมื่อ:** ยิง slowloris, ฟอร์มยักษ์ และ login ผิดรัว ๆ บน Alpine-Phai แล้วเว็บยังตอบคนอื่นได้ พร้อมตัวเลข

**PHS-ป6 รู้ตัวเมื่อโดน** (`crates/phs/src/log.rs`, `apps/phs/src/status.rs`)
- **บรรทัดใน log ทุกครั้งที่ปฏิเสธ:** ระบุเหตุ (CSRF, path ที่ไม่มี, body ใหญ่, header เสีย) และ IP
  - ไม่จดรหัสผ่าน token หรือค่าของฟอร์มเด็ดขาด
- **`phs serve status`:** สรุปที่อยู่ที่ยิงหนัก และ path ที่ถูกสแกน (`/wp-login.php`, `*.php`, `/.env`, `/.git/`)
- **บล็อกอัตโนมัติผ่าน phai-fw:** เมื่อถึงเกณฑ์ เป็นตัวเลือกที่ผู้ดูแลเปิดเอง

**PHS-ป7 ตอบเร็วกว่าคนร้าย** (`SECURITY.md`, `docs/release.md`)
- **ก่อนออกรุ่น:** fuzz (PHS-ป2), ชุดโจมตี, `phs audit` และให้ AI ช่วยอ่าน diff หาช่องโหว่ จดผลไว้ใน HANDOFF
- **เมื่อพบช่องโหว่:** ตัวแก้ เทสต์ที่โจมตีมัน และรุ่นที่ลงนาม ออกพร้อมกัน แล้ว `phs serve` สลับรุ่นโดยไม่ตัดคนใช้
- **SECURITY.md:** วิธีแจ้งช่องโหว่และเวลาที่สัญญาว่าจะตอบ เมื่อ repository เปิดสาธารณะ
- **ตรวจจากภายนอก:** รายงานของผู้ตรวจทุกข้อตรวจกับโค้ดของ main ก่อน ข้อจริงแก้ด้วยเทสต์ที่ล้มก่อนแก้ และแก้ในชั้นที่เป็นต้นเหตุ (รวม crate ของ phai-os ที่ PHS ใช้)

**ลำดับ:**
- ทำก่อน: PHS-ป1 และ PHS-ป2
- ตามด้วย: PHS-ป4 และ PHS-ป3 (PHS-ป3 ต้องลองบน Alpine-Phai)
- สุดท้าย: PHS-ป5, PHS-ป6 และ PHS-ป7 ซึ่งเดินไปพร้อม PHS-ร3
- **ก่อนเปิดตัว (5.2):** PHS-ป1-ป4 ต้องเสร็จ

## 7. ความเสี่ยง (บอกครั้งเดียว)

- **เวลา build ของ Rust คือศัตรูของ "แก้แล้วเห็นผล"** เป้า ≤ 2 วินาทีวัดตั้งแต่ PHS-ร1.5 ถ้าไม่ถึง ทางต่อไปคือแยกแต่ละหน้าเป็น
  ชิ้นที่ build แยก หรือเปลี่ยนฟังก์ชันระหว่างรันผ่านตารางกระโดด (ความคิดจาก subsecond, docs/research.md)
- **คนอื่นทำก่อน:** ตัวที่ใกล้ที่สุด (sailfish, hust) เป็นแค่ template ยังไม่มีใครมีหน้าตามไฟล์ + Studio + escape ตามที่
  ทางกันที่ดีที่สุดคือมีของที่รันได้จริงพร้อมตัวเลข แล้วจึงเปิด repository
