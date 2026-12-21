# ก่อนออกรุ่น · Before a release (docs/blueprint.md 6.1, ป7)

ทุกขั้นต้องผ่านและจดผลไว้ใน HANDOFF ก่อน tag; ข้อไหนไม่ผ่าน ไม่ออกรุ่น

1. **เทสต์ทั้งหมด:** `cargo test --offline` บน Windows และบน Alpine-Phai
   (`cargo test --offline -p phs --target x86_64-unknown-linux-musl --no-run` แล้วรันตัวเทสต์ใน VM รวม `tests/wall.rs`)
   เทสต์ที่อ่านไฟล์ข้อมูล (more, preg, sapi, no_unsafe, openssl ใน lib) ใช้ที่อยู่ของ Windows ที่ compile ติดมา: ใน VM วางต้นฉบับ
   (`git ls-files crates apps` ของ phai-phs, crate phai-http/phai-tar/phai-crypto ของ phai-os, phai-gzip ของ Studio) ที่ `/w/<repo>`
   แล้วรันจาก `/w/run` ที่มี link ชื่อ `D:\Project.Rust\phai-phs\crates\phs` ชี้ไป `/w/phai-phs/crates/phs`
2. **fuzz:** `cargo build --offline --release -p phs-fuzz` แล้ว `target/release/phs-fuzz all --minutes 10`
   ต้อง `0 found` ทุกตัว; ถ้าเจอ ไฟล์ใน `fuzz-found/` ย้ายเข้า `apps/phs-fuzz/found/` เป็นเทสต์ถาวร แก้ แล้วรันใหม่
3. **ชุดโจมตีที่รู้จัก:** `tests/server.rs` (`known_attacks`, `slow_heads_do_not_hold_the_threads`,
   `one_address_cannot_take_the_site`) อยู่ในข้อ 1 แล้ว; ถ้ามีช่องโหว่ใหม่ของเว็บเซิร์ฟเวอร์อื่นในข่าว เพิ่มเป็นเทสต์ก่อน
4. **`phs audit`** บนทุกตัวอย่างใน `examples/` ไม่มี error หรือ warning ที่ไม่มีเหตุผลกำกับ
5. **ให้ AI ช่วยอ่าน diff หาช่องโหว่:** `git diff <tag ก่อน>..HEAD` ทั้งหมด ถามเรื่อง escape, path, CSRF, การอ่าน
   ข้อมูลจากคนนอก, unsafe, การเขียนไฟล์ และสิ่งที่โตไม่มีขีด; จดสิ่งที่พบและสิ่งที่แก้ไว้ใน HANDOFF
6. **ลงนาม:** ตัวอย่างเป็น `.phsa` ที่ลงนามด้วย `phs pack --sign` (Ed25519 ของ phai-crypto: มีแล้ว)
   ชุดที่ออกมี `SHA256SUMS` (ข้อ 7) ที่ประกาศคู่กับรุ่น ส่วนการลงนามตัว `phs` เองยังเปิดอยู่: phai-os มี phai-update (ไฟล์อัปเดตที่ลงนาม
   Ed25519 ทั้งไฟล์ ตรวจก่อนเขียน) ใช้กับ `phs` ได้เมื่อ ป4 ส่วนสุดท้ายเสร็จ และ Authenticode ของ `phs.exe` บน Windows ยังไม่มีใบ
   (ไม่ทำ crypto ใหม่เอง)
   **ลายเซ็นท้ายหน้า (ค่าตั้งต้นของ PHS):** `cargo test -p phs --test sign` ต้องผ่าน และเปิดหน้าหนึ่งของตัวอย่างจากตัวที่จะออกดูว่ามีบรรทัด
   "หน้านี้ PHS สร้างใน" ครั้งเดียว
7. **ชุดที่ออก:** `PHS_PACKAGE_BUILD=1 sh tools/package.sh` ทำชุดซอร์ส `out/package/phai-phs-<รุ่น>-src.tar.gz` ที่พา crate ของ phai-os
   มาใน `vendor/` (ทั้งสอง repository ต้อง commit แล้ว: สคริปต์เอาของที่ commit) แกะในโฟลเดอร์ว่างแล้ว `cargo build --offline --release`
   และ build `phs` ไฟล์เดียวลง `out/package/bin/<target>/` (Linux musl x86_64 และ aarch64, Windows x86_64 ที่มี C runtime อยู่ข้างใน)
   แต่ละตัวคัดลอกไปเครื่องที่ไม่มี phai-os แล้วรัน `phs --version` และเว็บเล็ก ๆ หนึ่งเว็บ (docs/cert/phs.md ข้อที่ยังขาด 3)
8. **ชุดติดตั้ง:** `sh tools/installers.sh` ทำใน `out/package/`: `phs-<รุ่น>-linux-x86_64.tar.gz`, `phs-<รุ่น>-linux-aarch64.tar.gz`
   (`phs` แบบ static, `install.sh`, บริการ systemd และ OpenRC, ตัวอย่าง nginx/Apache, LICENSE, NOTICE, README) และ
   `phs-<รุ่น>-windows-x86_64.zip` พร้อม `SHA256SUMS` (ไบต์เดิมทุกครั้งจากซอร์สเดิม) แล้ว `sh tools/test-install.sh`
   (ติดตั้ง อัปเกรด ถอน purge ใน DESTDIR ชั่วคราว ไม่ต้องเป็น root) ต้องผ่าน
   **บนเครื่องจริง** (VM ที่ว่าง: Alpine-Phai หรือ Debian; ทำเมื่อ VM ไม่มี session อื่นใช้):
   1. คัดลอก tar.gz ไปเครื่อง แตก แล้ว `sh install.sh` ด้วย root: `phs --version` ตรงรุ่น, `rc-service phs status` หรือ `systemctl status phs` ทำงาน,
      `id phs` มี, `ls -ld /etc/phs/sites /var/lib/phs/run /var/log/phs` เป็น 0750 0711 0750
   2. วาง `.phsa` ของร้านไผ่ (`phs pack --sign`) และ `/etc/phs/sites/raan-phai.toml` (จาก example.toml.off, chmod 600) แล้ว curl หน้าแรก:
      มีลายเซ็นท้ายหน้า
   3. รัน `sh install.sh` อีกครั้งด้วยชุดใหม่ระหว่างวนยิง `phs bench` ไปที่เว็บ: ไม่มีคำขอผิด และ pid ของเว็บ (`/var/lib/phs/run/<เว็บ>/*/pid`) ไม่เปลี่ยน
      (จาก 0.3.1 หรือเก่ากว่า engine รับช่วงต่อไม่ได้ จึงรีสตาร์ต: มีคำขอผิดได้ครั้งนั้น)
      เทสต์ `apps/phs/tests/upgrade.rs` และ `serve.rs` รันใน VM ได้ด้วย `PHS_TEST_BIN=<ที่อยู่ phs>` ในนามผู้ใช้ที่ไม่ใช่ root
   4. `sh install.sh --uninstall`: บริการและ `phs` หายไป เว็บและข้อมูลยังอยู่; `--purge`: หมด รวมผู้ใช้ `phs`
   5. ไม่ใช้ root: `sh install.sh` ได้ `~/.local/bin/phs`, `phs new a && cd a && phs dev` เปิดหน้าได้
   **Windows:** แตก zip ในโฟลเดอร์ว่างบนเครื่องที่ไม่มี Rust, `phs.exe --version` และรันตัวอย่างที่ build แล้วด้วย phs.exe ตัวนั้น
   (setup.exe ที่ใส่ PATH และ Start menu รอ Studio: phai-studio docs/requests.md "ตัวติดตั้งของโปรแกรมบรรทัดคำสั่ง")
9. **tag** `vX.Y.Z` ตามเลขใน Cargo.toml (blueprint ข้อ 3.5) และ push เมื่อเจ้านายสั่งเท่านั้น

**เมื่อมีคนแจ้งช่องโหว่ (SECURITY.md):** เขียนเทสต์ที่โจมตีมันก่อน (ต้องแดง) แก้ (เขียว) แล้วทำข้อ 1-8 ทั้งหมด
ออกรุ่นพร้อมบันทึกที่บอกว่ารุ่นไหนโดน และให้ `phs serve` สลับรุ่นโดยไม่ตัดคนใช้
