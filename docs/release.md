# ก่อนออกรุ่น · Before a release (docs/blueprint.md 6.1, ป7)

ทุกขั้นต้องผ่านและจดผลไว้ใน HANDOFF ก่อน tag; ข้อไหนไม่ผ่าน ไม่ออกรุ่น

1. **เทสต์ทั้งหมด:** `cargo test --offline` บน Windows และบน Alpine-Phai
   (`cargo test --offline -p phs --target x86_64-unknown-linux-musl --no-run` แล้วรันตัวเทสต์ใน VM รวม `tests/wall.rs`)
2. **fuzz:** `cargo build --offline --release -p phs-fuzz` แล้ว `target/release/phs-fuzz all --minutes 10`
   ต้อง `0 found` ทุกตัว; ถ้าเจอ ไฟล์ใน `fuzz-found/` ย้ายเข้า `apps/phs-fuzz/found/` เป็นเทสต์ถาวร แก้ แล้วรันใหม่
3. **ชุดโจมตีที่รู้จัก:** `tests/server.rs` (`known_attacks`, `slow_heads_do_not_hold_the_threads`,
   `one_address_cannot_take_the_site`) อยู่ในข้อ 1 แล้ว; ถ้ามีช่องโหว่ใหม่ของเว็บเซิร์ฟเวอร์อื่นในข่าว เพิ่มเป็นเทสต์ก่อน
4. **`phs audit`** บนทุกตัวอย่างใน `examples/` ไม่มี error หรือ warning ที่ไม่มีเหตุผลกำกับ
5. **ให้ AI ช่วยอ่าน diff หาช่องโหว่:** `git diff <tag ก่อน>..HEAD` ทั้งหมด ถามเรื่อง escape, path, CSRF, การอ่าน
   ข้อมูลจากคนนอก, unsafe, การเขียนไฟล์ และสิ่งที่โตไม่มีขีด; จดสิ่งที่พบและสิ่งที่แก้ไว้ใน HANDOFF
6. **ลงนาม:** ตัว `phs` เป็นไฟล์อัปเดตที่ลงนาม (phai-update; ยังไม่ได้ทำ: รอ ป4 ส่วนสุดท้าย) และตัวอย่างเป็น `.phsa`
   ที่ลงนามด้วย `phs pack --sign`
7. **ชุดที่ออก:** `PHS_PACKAGE_BUILD=1 sh tools/package.sh` ทำชุดซอร์ส `out/package/phai-phs-<รุ่น>-src.tar.gz` ที่พา crate ของ phai-os
   มาใน `vendor/` (ทั้งสอง repository ต้อง commit แล้ว: สคริปต์เอาของที่ commit) แกะในโฟลเดอร์ว่างแล้ว `cargo build --offline --release`
   และ build `phs` ไฟล์เดียวลง `out/package/bin/<target>/` (Linux musl x86_64 และ aarch64, Windows x86_64 ที่มี C runtime อยู่ข้างใน)
   แต่ละตัวคัดลอกไปเครื่องที่ไม่มี phai-os แล้วรัน `phs --version` และเว็บเล็ก ๆ หนึ่งเว็บ (docs/cert/phs.md ข้อที่ยังขาด 3)
8. **tag** ตามข้อ 3.5 (`v0.1.0-preview.N`) และ push เมื่อเจ้านายสั่งเท่านั้น

**เมื่อมีคนแจ้งช่องโหว่ (SECURITY.md):** เขียนเทสต์ที่โจมตีมันก่อน (ต้องแดง) แก้ (เขียว) แล้วทำข้อ 1-8 ทั้งหมด
ออกรุ่นพร้อมบันทึกที่บอกว่ารุ่นไหนโดน และให้ `phs serve` สลับรุ่นโดยไม่ตัดคนใช้
