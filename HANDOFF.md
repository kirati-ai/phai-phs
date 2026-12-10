# HANDOFF: ภาษาไผ่ · PHS

## 2026-12-10: ตั้งโปรเจกต์ (Phai Studio's session)

เจ้านาย: "ฉันอยากเอา rust ไปรันบนเว็บ เหมือน php" แล้ว "เขียนไว้เป็น อีกหนึ่ง project และ ไปหาดูซิมีคนทำหรือยัง"

ตกลงกันแล้ว (ในแชทวันนั้น):
- หนึ่งไฟล์หนึ่งหน้า HTML ปนแท็ก; แท็กต้องเห็นชัด (`<?=`, `<?phs`) ไม่ใช่ `{...}` ลอย
- ไม่มี echo/print; `<?=` แสดงค่าทางเดียว
- ฟังก์ชันเขียนใน `.rs` (ของหน้า, `src/site.rs`) `.phs` เรียกใช้ได้ ประกาศเองไม่ได้

มีแล้ว: `docs/blueprint.md` (แผนทั้งหมด ร1-ร4, ข้อที่รอเจ้านาย ร-ก ถึง ร-จ), `docs/phs.md` (สเปกร่าง), `docs/research.md` (ผลค้น), crate `phai-phs` ว่าง (build --offline ได้),
`phai-phs.phj`, อยู่ใน `D:\Project.Rust\Phai.phw` และตาราง garden ของ D:\Project.Rust\CLAUDE.md
(ตาราง garden ใน AGENTS.md ของ repository อื่นยังไม่มีแถวนี้: แต่ละ session เพิ่มเองเมื่อแก้ไฟล์นั้น)

รอเจ้านาย:
- ชื่อ: "ภาษาไผ่ · PHS" เป็นร่าง (Phai Web ชนกับ crate `phai-web` ของ Studio ที่เป็น PWA)
- ไฟล์หน้าเป็น `.phs` เพราะ `.phs` เป็นไฟล์คำแปลของฟอร์มใน Studio แล้ว; แท็กยัง `<?phs` ตามที่เจ้านายให้
- เริ่ม ร1 เมื่อเจ้านายสั่ง

ร1 ต่อไป: docs/blueprint.md ข้อ 5 (ร1.1 ตัวอ่านแท็ก → ร1.7 วัด) เซิร์ฟเวอร์คือ `phai-http` ของ phai-os (ร-ค)

## 2026-12-10 (ต่อ): ชื่อ PHS (Phai Studio's session)

เจ้านาย: "รับ PHS" และ "ชื่อ ภาษาไทย ฉันขอ เป็น ภาษาไผ่ โดย รัส"
- ชื่อ: **ภาษาไผ่ · PHS (Phai Hypertext Server)** คำโปรย "ภาษาไผ่ โดย รัสต์"
- โฟลเดอร์ phai-serve → **phai-phs**, crate `phai-serve` → `phs`, `.phj` → `phai-phs.phj`, สเปก docs/phg.md → **docs/phs.md**, ไฟล์หน้า `.phg` → **`.phs`**
- ไฟล์คำแปลของฟอร์มใน Studio (`x.en.phs`) จะย้ายไป `.pht` ใน ร1.6 (blueprint ร-ข) ยังไม่ได้ย้าย
- แก้ Phai.phw, ตาราง garden ใน D:\Project.Rust\CLAUDE.md และตารางชื่อ (CLAUDE.md, phai-names.md)
- คำโปรยเป็น **"ภาษาไผ่ โดย รัสต์"** (Rust ทับศัพท์ตามหลัก -st = -สต์ แบบ โพสต์ ลิสต์; เจ้านาย: "อนุมัติ")
