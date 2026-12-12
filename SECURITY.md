# ความปลอดภัย · Security

## แจ้งช่องโหว่ / Reporting a vulnerability

**อย่าเปิด issue สาธารณะ** ใช้ปุ่ม **Report a vulnerability** ในแท็บ Security ของ repository นี้
(GitHub private vulnerability reporting) เรื่องจะเห็นแค่ผู้ดูแลจนกว่าตัวแก้จะออก

**Do not open a public issue.** Use **Report a vulnerability** in this repository's Security tab
(GitHub private vulnerability reporting): only the maintainers see it until a fix is out.

บอกเรามาด้วย / Please include:
- รุ่นของ `phs` (`phs --version`) และ OS / the `phs` version and OS
- วิธีทำให้เกิด หน้า `.phs` หรือคำขอที่สั้นที่สุด / the shortest page or request that shows it
- ผลที่เกิด (อ่านไฟล์ได้ รันคำสั่งได้ ข้ามการตรวจ CSRF ได้ ...) / what it lets an attacker do

## สิ่งที่เราสัญญา / What we promise (ร่าง รอเจ้านายยืนยัน · draft)

| | |
|---|---|
| ตอบรับว่าได้เรื่องแล้ว / first answer | ภายใน 3 วัน / within 3 days |
| บอกว่ารับเป็นช่องโหว่หรือไม่ / confirmed or not | ภายใน 7 วัน / within 7 days |
| ตัวแก้สำหรับเรื่องร้ายแรง (รันโค้ด อ่านไฟล์นอกเว็บ) / a fix for a critical one | ภายใน 14 วัน / within 14 days |
| ตัวแก้สำหรับเรื่องอื่น / a fix for the others | ในรุ่นถัดไป / in the next release |

ตัวแก้ เทสต์ที่โจมตีช่องนั้น และรุ่นที่ลงนาม ออกพร้อมกัน; `phs serve` สลับไปรุ่นใหม่โดยไม่ตัดคนใช้
ผู้แจ้งได้ชื่อในบันทึกรุ่น ถ้าต้องการ

The fix, a test that attacks the hole, and a signed release come out together; `phs serve` moves
to the new version without dropping anyone. Reporters are thanked in the release notes if they wish.

## รุ่นที่ได้รับการแก้ / Supported versions

ก่อน 1.0 แก้เฉพาะรุ่นล่าสุด / Before 1.0, only the latest release gets fixes.

## สิ่งที่ PHS ทำอยู่แล้ว / What PHS already does

ดู docs/blueprint.md ข้อ 6 และ 6.1 / See docs/blueprint.md sections 6 and 6.1: escaping by place,
CSRF on every change, a strict CSP with a nonce, the wall around each site (Landlock, seccomp, no
programs), signed `.phsa`, limits per address, and a log line for every refusal.
