# HANDOFF: เว็บไผ่ · Phai Serve

## 2026-12-10: ตั้งโปรเจกต์ (Phai Studio's session)

เจ้านาย: "ฉันอยากเอา rust ไปรันบนเว็บ เหมือน php" แล้ว "เขียนไว้เป็น อีกหนึ่ง project และ ไปหาดูซิมีคนทำหรือยัง"

ตกลงกันแล้ว (ในแชทวันนั้น):
- หนึ่งไฟล์หนึ่งหน้า HTML ปนแท็ก; แท็กต้องเห็นชัด (`<?=`, `<?phs`) ไม่ใช่ `{...}` ลอย
- ไม่มี echo/print; `<?=` แสดงค่าทางเดียว
- ฟังก์ชันเขียนใน `.rs` (ของหน้า, `src/site.rs`) `.phg` เรียกใช้ได้ ประกาศเองไม่ได้

มีแล้ว: `docs/blueprint.md` (แผนทั้งหมด ร1-ร4, ข้อที่รอเจ้านาย ร-ก ถึง ร-จ), `docs/phg.md` (สเปกร่าง), `docs/research.md` (ผลค้น), crate `phai-serve` ว่าง (build --offline ได้),
`phai-serve.phj`, อยู่ใน `D:\Project.Rust\Phai.phw` และตาราง garden ของ D:\Project.Rust\CLAUDE.md
(ตาราง garden ใน AGENTS.md ของ repository อื่นยังไม่มีแถวนี้: แต่ละ session เพิ่มเองเมื่อแก้ไฟล์นั้น)

รอเจ้านาย:
- ชื่อ: "เว็บไผ่ · Phai Serve" เป็นร่าง (Phai Web ชนกับ crate `phai-web` ของ Studio ที่เป็น PWA)
- ไฟล์หน้าเป็น `.phg` เพราะ `.phs` เป็นไฟล์คำแปลของฟอร์มใน Studio แล้ว; แท็กยัง `<?phs` ตามที่เจ้านายให้
- เริ่ม ร1 เมื่อเจ้านายสั่ง

ร1 ต่อไป (docs/phg.md ข้อ 9): ยก HTTP จาก phai-studio `crates/phai-data/src/server.rs` มาเป็น `crates/phai-serve`
(ยกแล้วขยาย ไม่เขียนใหม่) → ตัวแปลง `.phg` เป็น Rust พร้อมเทสต์ escape ทุกแถวของข้อ 5 → โปรเจกต์ "เว็บไซต์ไผ่" ใน Studio
