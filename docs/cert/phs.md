# ใบรับรองของตัวรัน PHS (ประตู)

ตัวรันของภาษาไผ่ (`crates/phs`: เซิร์ฟเวอร์ HTTP ของมันเอง, FastCGI, ฟอร์ม, การอัปโหลด, cookie, session และ CSRF) รับคำขอจากผู้เข้าชม
ทุกคนก่อนที่โค้ดของเว็บจะทำงาน จึงเป็นประตู บั๊กที่จุดนี้โดนทุกเว็บพร้อมกัน ใบนี้ใช้รูปแบบเดียวกับใบรับรองของประตูทุกใบ
(`D:\Project.Rust\phai-os\docs\cert\README.md`) มีสี่ส่วน แต่ละส่วนเขียนว่า **ผ่าน** ได้ก็ต่อเมื่อมีหลักฐานที่รันได้

ตัวรันนี้เป็นทางหลักของเครื่องได้เมื่อใบครบ ระหว่างที่ยังไม่ครบ ค่าเริ่มต้นของมันคือฟังที่ 127.0.0.1:8080 และควรมีเว็บเซิร์ฟเวอร์อยู่ข้างหน้า

## 1. มาตรฐาน

| สเปก | ไผ่ทำอย่างไร | test | ผล |
|---|---|---|---|
| RFC 9112 (HTTP/1.1: ข้อความ, การแบ่งขอบเขต, keep-alive) | `phai-http` ของ phai-os (ชุดเดียว อ่านด้วย path) แล้ว `server.rs` | ใบของ phai-http ใน phai-os ผ่าน (RFC 9112 34 test, 9110 11 test) บนชุดเดียวกับที่ PHS ใช้; ใน PHS: `known_attacks` (smuggling CL+TE, CL สองค่า, TE ที่ไม่รู้จัก, header พับบรรทัด, CR ใน header), `bare_lf_refused_and_continue_answered`, `heads_in_pieces_and_requests_in_a_row`, `keep_alive_*` | ผ่าน |
| FastCGI 1.0 (Open Market): record, BEGIN/PARAMS/STDIN/STDOUT/END_REQUEST, name-value pair ทั้งความยาว 1 และ 4 ไบต์, GET_VALUES, UNKNOWN_TYPE, role ที่ไม่ใช่ RESPONDER | `fastcgi.rs` | `pairs_both_lengths`, `a_request_as_nginx_sends_it`, `limits_roles_and_management`, `answers_go_out_as_cgi_on_stdout`, `fastcgi_behind_a_web_server`, `fastcgi_streams_uploads` | ผ่าน |
| RFC 7578 (multipart/form-data) และ RFC 2046 5.1 (boundary) | `upload.rs` อ่านตามที่ข้อมูลมาถึง แล้วเขียนไฟล์ลงดิสก์ทันที | `fields_and_files`, `a_boundary_split_anywhere_and_its_look_alikes_in_the_data`, `what_a_sender_may_try`, `a_boundary_look_alike_inside_a_file_is_data` | ผ่าน |
| application/x-www-form-urlencoded และ RFC 3986 (percent-decoding ของ path และ query) | `request.rs` | `forms_read_every_field`, `urls`, fuzz `path` (path ที่ถอดแล้วต้องไม่มี `..` และไฟล์ที่ส่งต้องอยู่ใน `public/`) | ผ่าน |
| RFC 6265 (cookie) และ prefix `__Host-` ของ RFC 6265bis | `request.rs`, `secure.rs` | `host_cookies_over_https`, fuzz `http` (ค่า cookie ต้องไม่มี `;` หรือขึ้นบรรทัด) | ผ่าน |
| Fetch Metadata (`Sec-Fetch-Site`), `Origin` และ CSRF แบบ double submit | `secure.rs` ตรวจก่อนอ่าน body; ฟอร์ม multipart ไม่เขียนไฟล์จนกว่า `_csrf` ที่ถูกต้องจะมาก่อน | `csrf_every_way_it_can_go`, `csrf_and_sessions`, `a_forged_upload_keeps_no_file`, `a_gate_keeps_no_file_without_the_token` | ผ่าน |
| CSP ระดับ 3 (nonce), `frame-ancestors` | `out.rs` | `pages_carry_a_strict_policy` | ผ่าน |

## 2. เวลาคงที่

| ที่แตะความลับ | ทำอย่างไร | ผล |
|---|---|---|
| เทียบ token ของ CSRF และ session | `secure::same` เทียบทุกไบต์โดยไม่หยุดเมื่อเจอไบต์ที่ต่างกัน และรับเฉพาะ token ที่เป็น hex 64 ตัว (`is_token`) | ผ่าน (อ่านโค้ด) |
| สร้าง token | 32 ไบต์สุ่มจากเคอร์เนล (`phai-sys`) | `tokens_are_random_and_whole` ผ่าน |
| รหัสผ่าน (`password_hash`, SHA-512-crypt) | `phai-crypto` ของ phai-os (ชุดเดียว); รหัสยาวไม่เกิน 256 ไบต์ จำนวนรอบไม่เกิน 1,000,000 | `passwords` ผ่าน; ใบเวลาคงที่ของ phai-crypto (phai-os `docs/cert/phai-crypto.md`) วัดบนชุดเดียวกับที่ PHS ใช้ |
| login ผิด | ชื่อเดียวกันและที่อยู่เดียวกันถูกหน่วง ครั้งแรก ๆ ไม่หน่วง หลังจากนั้นรอนานขึ้นเรื่อย ๆ สูงสุด 15 นาที | `wrong_passwords_slow_the_name_and_the_address`, `a_login_waits_counts_and_renews` | ผ่าน |

## 3. ขีดจำกัด

ค่าเริ่มต้น ปรับได้ด้วยตัวเลือกของ `phs` และ `phs.toml`

| สิ่งที่คนนอกส่งมาได้ | เพดาน | เกินแล้ว | test | ผล |
|---|---|---|---|---|
| บรรทัดคำขอ | 8 KB | 414 | `known_attacks` (path 100 KB) | ผ่าน |
| header ทั้งหมด / จำนวน header | 16 KB / 64 ตัว | 431 | phai-http, fuzz `http` | ผ่าน |
| body ที่ไม่ใช่ multipart (`--max-body`) | 1 MB | 413 | `pages_small_and_large` | ผ่าน |
| multipart ทั้งก้อน (`--max-upload`) | 64 MB (ส่วนไฟล์เขียนลงดิสก์ ส่วนข้อความเก็บในหน่วยความจำได้ไม่เกิน `--max-body`) | 413 และไม่ทิ้งไฟล์ค้างไว้ | `uploads_past_their_limits`, `a_large_upload_is_streamed_and_the_connection_goes_on`, `a_large_file_costs_no_more_memory_than_a_small_one` | ผ่าน |
| param ของ FastCGI | 4 เท่าของเพดาน header (64 KB) | ปฏิเสธ | `limits_roles_and_management` | ผ่าน |
| เวลาส่ง head (กัน slowloris) / ความเร็วต่ำสุดของ body | 10 วินาที / 16 KB ต่อวินาที หลังผ่อนผัน 10 วินาที | ปิดการเชื่อมต่อ | `slow_heads_do_not_hold_the_threads`, `an_upload_is_held_to_its_pace_not_to_the_page_limit` | ผ่าน |
| การเชื่อมต่อพร้อมกันจากที่อยู่เดียว (IPv6 นับเป็น /64) | 32 | 503 | `one_address_cannot_take_the_site`, `one_address_cannot_hold_the_threads` | ผ่าน |
| คำขอต่อวินาทีจากที่อยู่เดียว | 100 ต่อวินาที (เกินได้ชั่วคราวถึง 200) | 429 | `a_kept_connection_does_not_go_around_the_rate`, `behind_a_proxy_each_visitor_is_its_own`, `fastcgi_holds_each_visitor_to_its_rate` | ผ่าน |
| ที่อยู่ที่จำไว้ | 100,000 (`guard.rs`) | เก่าสุดถูกลืม | unit test ของ `guard.rs` | ผ่าน |
| คิวรอ thread / backlog | thread × 64 / 4,096 | 503 พร้อม Retry-After | `a_full_queue_answers_503_at_once`, `a_flood_turned_away_reads_its_503` | ผ่าน |
| keep-alive | 5 วินาที, 1,000 คำขอต่อการเชื่อมต่อ | ปิด | `keep_alive_has_ends`, `a_kept_connection_never_keeps_others_out` | ผ่าน |
| เวลาของหน้า | 30 วินาที | 500 และ thread ใหม่มาแทน | `a_page_that_never_ends_is_cut_and_replaced`, `stuck_pages_do_not_start_threads_without_end` | ผ่าน |
| คำตอบที่ถือไว้ในหน่วยความจำ | 64 MB (`out.rs`) | ส่งเป็นชิ้น | `pages_small_and_large` | ผ่าน |
| session | 64 KB ต่อ session; หมดอายุเมื่อว่าง 2 ชั่วโมง | ไม่เก็บ แล้วเขียนลง log | `sessions_end_and_never_pile_up`, `a_session_cut_short_or_too_big_is_never_taken` | ผ่าน |
| log | 20 บรรทัดต่อวินาที | ส่วนเกินถูกนับ ไม่ถูกเขียน | `log.rs` | ผ่าน |
| หน่วยความจำต่อคำขอ (`--max-memory`, `max_memory` ใน phs.toml) | 256 MB ต่อหน้า นับบน thread ของคำขอ (phai-alloc `Counted`) | เกิน 256 MB: หน้าหยุดที่การเขียนครั้งถัดไป (`Out`, `Answer`) ตอบ 500 แล้ว thread เดิมรับคำขอถัดไป; ถ้าจะจองเกิน 384 MB (1.5 เท่า) โดยไม่เขียนเลย: ไม่จองให้ thread นั้นหยุดค้างถาวร (ถือไว้ไม่เกิน 384 MB) watch ตอบ 500 และเริ่ม thread ใหม่แทน; thread ที่หยุดค้างครบเท่าจำนวน thread หรือหยุดค้างแล้วเริ่ม thread แทนไม่ได้: process ปิดตัวเอง (status 70) ให้ `phs serve` เปิดใหม่ | `a_page_past_its_memory_budget_is_stopped_at_a_write`, `a_page_that_grows_without_writing_is_frozen_and_replaced`, `frozen_threads_end_the_process_before_they_add_up`, `the_budget_counts_an_armed_thread` (phai-alloc) | ผ่าน |

### งบหน่วยความจำ: ทำไมแบบนี้จึงปลอดภัย

Rust ไม่ยอมให้ allocator โยน panic ออกมา (UB) และบน stable ถ้า allocator ตอบว่าจองไม่ได้ process ทั้งตัวจะปิด (`handle_alloc_error`)
จึงหยุดหน้ากลางการจองไม่ได้ งบจึงมีสองเส้น (`crates/phai-alloc`, `Watch` และ `Counted`):
- **เส้นอ่อน** (`--max-memory`): เกินแล้วยังจองให้ แต่ทำเครื่องหมายไว้ จุดปลอดภัยของหน้า (ทุกการเขียนของ `Out`, `Answer::page`, `Answer::reply`)
  เห็นแล้วคืน error ธรรมดา หน้าจบ หน่วยความจำของมันคืนหมด ตอบ 500 และ thread เดิมทำงานต่อ ไม่มีอะไร unwind ใน allocator
- **เส้นแข็ง** (1.5 เท่า): การจองที่จะเกินไม่ถูกจองเลย thread นั้นหลับถาวรใน allocator (`std::thread::sleep` ไม่จองหน่วยความจำ)
  ถือไว้ไม่เกินเส้นแข็ง watch เห็นภายในครึ่งวินาที ตอบ 500 และเริ่ม thread ใหม่แทน เหมือนหน้าที่ค้างเกินเวลา หน่วยความจำของ thread
  ที่หลับคืนได้ทางเดียวคือ process จบ จึงปิดตัวเองให้ `phs serve` เปิดใหม่ก่อนจะสะสม (ครบเท่าจำนวน thread) หรือเมื่อเริ่ม thread แทนไม่ได้แล้ว
  (thread ที่หลับอาจถือ lock ที่ตัวอื่นรอ)

นับเฉพาะ thread ที่รันหน้าเว็บ ตั้งแต่ก่อนเรียกหน้าจนหน้าจบ: สิ่งที่มาก่อนหน้า (คำขอ, body) มีเพดานของมันเองในตารางข้างบน
thread ที่หน้าเว็บเริ่มเองไม่ถูกนับ (โค้ดของเจ้าของเว็บ ไม่ใช่ของผู้เข้าชม: ถ้าหน้าใดต้องเริ่ม thread เอง ให้คุมขนาดเอง)

## 4. fuzz

`apps/phs-fuzz` ป้อนข้อมูลเข้าตัวอ่านทั้ง 8 ตัวที่อยู่หน้าประตู ได้แก่ http, fastcgi, multipart, path, escape, compile, toml, phsa
แต่ละตัวตรวจคำสัญญาของตัวอ่านด้วย ไม่ได้ดูแค่ว่าล้มหรือค้าง

| รอบ | ผล |
|---|---|
| 2026-12-12 อย่างละ 1 นาที บนโค้ดวันนั้น: http 11.8 ล้าน, fastcgi 9.8 ล้าน, toml 9.7 ล้าน, escape 7.6 ล้าน, path 5 ล้าน, compile 3 ล้าน, multipart 280,000, phsa 20,000 | ไม่เจอ |
| 2026-12-16 อย่างละ 1 นาที บนโค้ดล่าสุด (release, ขณะที่ session อื่นก็ใช้เครื่องอยู่): http 3.8 ล้าน, fastcgi 1.38 ล้าน, multipart 100,000, path 3.84 ล้าน, escape 5.8 ล้าน, compile 2.32 ล้าน, toml 10.56 ล้าน, phsa 20,000 (ชุดเดียวกินเวลา 8.6 นาที เพราะต้องเขียนดิสก์ทุกครั้ง) | ไม่เจอ |
| 2026-12-16 21:20 ถึง 2026-12-17 อย่างละ 2 ชั่วโมงบนโค้ดล่าสุด (release, ทีละตัว, `out/fuzz-2h/<ตัวอ่าน>.txt`): http 1,190,460,000, fastcgi 1,135,660,000, multipart 22,640,000, path 854,660,000, escape 1,191,660,000, compile 213,580,000 | ไม่เจอในตัวอ่าน (ดูข้อถัดไป) |
| ที่ http บันทึกไว้ว่า "ค้าง" 1 ครั้ง: `http-hang-31760009.bin` (POST /login 224 ไบต์) ไม่ใช่ตัวอ่านช้า แต่เป็น `place()` ของเครื่องมือ fuzz เองที่ล้างโฟลเดอร์เก่าใน %TEMP% (3,593 รายการ) ระหว่างที่ input แรกของรอบถูกจับเวลา 5 วินาที ตอนเครื่องกำลัง build งานอื่น: รันซ้ำแบบเย็น 15.8 วินาที แบบอุ่น 8 มิลลิวินาที | แก้ที่เครื่องมือแล้ว (c9d2d1a: ทำโฟลเดอร์ใน `main()` ก่อนจับเวลา) รันซ้ำ 0.001 วินาที และ http 20,000 ครั้ง 1.6 วินาที ไม่เจอ |
| toml และ phsa อย่างละ 2 ชั่วโมง (รอบเดียวกัน จบ 2026-12-17 13:21): toml 350,280,000, phsa 440,000 (ทุกครั้งแกะไฟล์ลงดิสก์จริง) | ไม่เจอ |

## 5. สิ่งที่ห้ามหลุด

`tests/no_unsafe.rs`: crate ทุกตัวที่ข้อมูลของผู้เข้าชมไปถึงต้องมี `#![forbid(unsafe_code)]` ได้แก่ phs, phs-compile, phs-convert, phs-db, phs-form
และโปรแกรม `phs` รวมทั้ง phai-http และ phai-tar ของ phai-os และ phai-gzip ของ Phai Studio (test หาที่ `../phai-os/crates`, `../phai-studio/crates`
หรือ `vendor/` ของชุดซอร์ส) ถ้าตัวไหนหลุดไป test นี้จะล้ม phai-crypto ล้างความลับโดยไม่มี `unsafe` เลย (ศูนย์ แล้ว `black_box` กับ compiler fence)
แต่ตั้งแต่ phai-os cbf76e2 (2026-12-18) มันเรียกคำสั่ง AES-NI และ PCLMULQDQ ของ CPU สำหรับ AES-GCM จึงเป็น `#![deny(unsafe_code)]` ที่ยอมให้มี
`unsafe` ในไฟล์เดียว คือ `aes_ni.rs`: test ล้มเมื่อ deny หายไป หรือไฟล์อื่นของ phai-crypto ยอมให้มี `unsafe` (2026-12-18)
ตอนเพิ่ม test นี้พบว่า phs-db ยังไม่มี `forbid` จึงเพิ่มให้แล้ว (ไม่มี `unsafe` อยู่ในนั้น)

## ที่ยังขาดก่อนใบนี้จะครบ

1. **fuzz อย่างละ 2 ชั่วโมง** บนโค้ดล่าสุด ต้องรันตอนเครื่องว่าง (`phs-fuzz all --minutes 120`): เริ่มรันแล้ว 2026-12-16 ทีละตัว
   ผลเขียนลง `out/fuzz-2h/<ตัวอ่าน>.txt` (ไม่ commit): ครบทั้ง 8 ตัวแล้ว 2026-12-17 ไม่เจอในตัวอ่าน (ตารางข้อ 4): ข้อนี้ผ่าน
2. ~~งบหน่วยความจำต่อคำขอ~~ ทำแล้ว 2026-12-16 (แถว "หน่วยความจำต่อคำขอ" ในข้อ 3 และหัวข้อ "งบหน่วยความจำ" ข้างล่าง)
3. ~~**ชุดเดียว**~~ ทำแล้ว 2026-12-17: PHS อ่าน phai-http, phai-tls, phai-crypto, phai-ssh, phai-sys, phai-beneath, phai-box, phai-tar
   และ phai-fw ของ phai-os ด้วย path (`../phai-os/crates`) สำเนาใน `crates/` ของ PHS ลบแล้ว ของที่ PHS เพิ่มเองยกไป phai-os ก่อน
   (phai-os 9025334: การล้างความลับของ phai-crypto ที่ไม่ใช้ `unsafe`, RSA ฝั่งกุญแจลับที่ทั้งสองฝั่งมีอยู่แล้วรวมเป็นของ phai-os พร้อม
   `from_pkcs8`, `aes::cbc_decrypt`, `des`/`rc2` แบบถอดอย่างเดียวสำหรับ PKCS #12 รุ่นเก่า, TLS client เป็น `phai_tls::client`,
   `phai_sys::listen`/`signal`, การแก้ความปลอดภัยของ phai-beneath และ phai-box) ผลของใบ phai-crypto และ phai-http ของ phai-os
   จึงนับให้ PHS ได้แล้ว คนที่ได้ PHS ไปอย่างเดียวโดยไม่มี phai-os ข้าง ๆ (ตรวจ 2026-12-17 ตาม "ผล" ข้างล่าง):
   - **Linux x86_64:** `phs` ไฟล์เดียว musl static-pie (6.4 MB) คัดลอกไปโฟลเดอร์ว่างบน Alpine 3.24 (เครื่องที่ไม่มี phai-os, Rust หรือ
     library ใด ๆ) `phs --version` ตอบ, `phs serve` ในนามผู้ใช้ธรรมดา รันเว็บเล็ก (`.phsa` ที่ pack สำหรับ musl) ตอบหน้าใน 2 วินาที
     (`<p>ภาษาไผ่ alone: 42</p>`, 200) และ `phs serve stop` หยุดใน 1 วินาที ไม่เหลือ process
   - **Linux ARM64:** `phs` musl static (6.1 MB) และโปรแกรมของเว็บ aarch64 รันใต้ qemu-aarch64 (user mode) บนเครื่องเดียวกัน:
     `phs --version` ตอบ, โปรแกรมของเว็บตอบหน้าเดียวกัน `phs verify` อ่าน `.phsa` ได้ (`phs serve` ที่เปิดโปรแกรมของเว็บเป็น process
     ลูกต้องมีเครื่อง ARM จริงหรือ binfmt ของ qemu ซึ่งเครื่องทดสอบไม่มี: ยังไม่ได้ลองบน ARM จริง)
   - **Windows x86_64:** `phs.exe` ไฟล์เดียว (5.8 MB, C runtime อยู่ข้างใน: `.cargo/config.toml` ตั้ง `+crt-static`) import แค่ DLL
     ของ Windows เอง (KERNEL32, ADVAPI32, WS2_32, CRYPT32, ntdll, bcryptprimitives, api-ms-win-core-synch: ตรวจด้วย llvm-objdump)
     ไม่มี VCRUNTIME คัดลอกไปโฟลเดอร์ว่าง `phs --version` ตอบ, `phs serve` รันเว็บเล็กตอบหน้าเดียวกันใน 2 วินาที (200)
   - **ชุดซอร์ส:** `tools/package.sh` ทำ `phai-phs-0.2.0-src.tar.gz` (3.8 MB) ที่พา crate ของ phai-os 8 ตัวที่ workspace ใช้มาใน
     `vendor/phai-os/crates` พร้อม LICENSE ของ phai-os และ `[workspace.package]` ของมันเขียนลงใน Cargo.toml ของแต่ละตัว แกะในโฟลเดอร์ว่าง
     ที่ไม่มี `../phai-os` แล้ว `cargo build --offline --release` ผ่านบน Windows (2 นาที 49 วินาที) และจากชุดเดียวกัน build `phs` สำหรับ
     x86_64-unknown-linux-musl, aarch64-unknown-linux-musl และ x86_64-pc-windows-msvc ได้ครบ (ไม่โหลดอะไร: workspace ไม่มี crate นอก)
     การ build ชุดซอร์สบน Linux เองยังไม่ได้ลอง: เครื่องทดสอบไม่มี Rust และการลง Rust คือการโหลด (รอเจ้านาย)
   - **ต่างกันตาม OS:** บน Windows ไม่มีกำแพง (phai-box; `wall.rs` บอกใน log และ `strict` ปิดตัว), ไม่มีผู้ใช้แยกต่อเว็บ, ไม่ตรวจสิทธิ์
     ของโฟลเดอร์และพอร์ตต่ำ, FastCGI และ HTTP ผ่าน TCP เท่านั้น (ไม่มี unix socket, ไม่มีการส่ง socket จาก systemd); งานเหล่านี้ทำงานบน Linux
     เหมือนเดิม
   - **พบและแก้ระหว่างตรวจ:** `phs serve --state lib` (path สัมพัทธ์) บน Linux เปิดโปรแกรมของเว็บไม่ได้ (ENOENT วนไป) เพราะเว็บเริ่มใน
     โฟลเดอร์ข้อมูลของมัน Windows หาจากโฟลเดอร์ของ phs จึงไม่เห็น: ตอนนี้ `phs serve` ทำ config, state และ log เป็น path เต็มก่อน
     (test `relative_folders_are_made_whole`; ลองซ้ำบน Linux ด้วย path สัมพัทธ์ ตอบใน 2 วินาที) และ `proc.rs` เตือน `unused_mut` ทุกครั้งที่
     build สำหรับ Linux: แยกตาม OS แล้ว
   - **ยังเหลือ:** รุ่นที่ขึ้น GitHub ต้องอ่าน phai-os จาก `kirati-ai/phai-os` เมื่อ repository นั้นเปิดให้ทุกคน (git dependency ตรึงที่ tag
     ของ phai-os) ระหว่างนี้ชุดซอร์สของ `tools/package.sh` คือทางเดียวสำหรับคนที่ไม่มี phai-os

## ผล

รันครั้งสุดท้าย (2026-12-17 หลังย้ายมาใช้ crate ของ phai-os, Windows, debug): workspace ผ่าน 319 ตก 0 ข้าม 2 (phs lib 103, server 44,
more 5, sapi 4, preg 2, cli 1, no_unsafe 1; phs-cli 40 + serve, gate, from_studio; phs-compile 58; phs-convert 31; phai-gzip 21; phai-alloc 5);
phs-db 9, phs-form 11; phai-os 9025334 ทั้ง workspace 1,840 ผ่าน

รันก่อนหน้า (2026-12-16 หลังงบหน่วยความจำ, debug): crate `phs` ผ่าน 160 ตัว (lib 103, server 44, more 5, sapi 4, preg 2, cli 1, no_unsafe 1) ตก 0; phai-alloc ผ่าน 5


ส่วนที่ 1 ผ่าน, ส่วนที่ 2 ผ่านในโค้ดของ PHS เอง และส่วนของ phai-crypto นับตามใบของ phai-os (ชุดเดียวกัน; test เวลาคงที่ 10 ตัวผ่าน ตัวควบคุมของมันต้องรันบนเครื่องที่นิ่งจึงตัดสินได้), ส่วนที่ 3 ผ่านครบ 17 ข้อ และส่วนที่ 4 ผ่านรอบ 2 ชั่วโมงครบทั้ง 8 ตัว และข้อที่ยังขาด 3 (ชุดเดียวกับ phai-os) ปิดแล้ว 2026-12-17 ใบนี้จึงครบทั้งสี่ส่วนบน Windows และ Linux x86_64 (ARM64 รันใต้ qemu-user; `phs serve` บนเครื่อง ARM จริงยังไม่ได้ลอง)
