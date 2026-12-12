<p align="center"><img src="docs/brand/logo/phs-logo-2d.svg" width="200" alt="ภาษาไผ่ · PHS"></p>

# ภาษาไผ่ · PHS

Rust บนเว็บแบบที่ PHP ทำ: หนึ่งไฟล์เป็นหนึ่งหน้า เซิร์ฟเวอร์สร้าง HTML ส่งไป แก้ไฟล์แล้วรีเฟรชก็เห็นผล
แต่ทุกหน้า compile เป็น Rust ก่อนขึ้นเว็บ ความผิดจึงเจอตั้งแต่ build และค่าที่แสดงถูก escape ให้เสมอ

```html
<?phs layout "main" ?>
<h1>สวัสดี <?= user.name ?></h1>
<ul>
<?phs for p in products { ?>
  <li><?= p.name ?> · <?= baht(p.price) ?></li>
<?phs } ?>
</ul>
```

หน้า (`shop.phs`) คู่กับโค้ดของมัน (`shop.rs`) เหมือนฟอร์ม `.phf` กับ `.rs` ของสตูดิโอไผ่ (Phai Studio):
หน้าแสดงค่า โค้ดดึงข้อมูลและตอบ event

- แผน: [docs/blueprint.md](docs/blueprint.md)
- ชุดไผ่ทั้งชุด (PWA + PHS + phai-sql + Studio): `D:\Project.Rust\phai-stack.md`
- สเปก: [docs/phs.md](docs/phs.md)
- มีใครทำแล้วบ้าง: [docs/research.md](docs/research.md)
- ทำถึงไหน: [HANDOFF.md](HANDOFF.md)

ภาษาไผ่ โดย รัสต์

สถานะ (2026-12-12): ร1 ใช้ได้ และ ร3 ไปมาก: `.phs` แปลงเป็น Rust พร้อม escape ตามที่, เซิร์ฟเวอร์ (HTTP และ FastCGI หลัง nginx/Apache),
`phs new / build / check / dev / bench / pack / serve`, session (เป็นไฟล์ รีสตาร์ตไม่หลุด), CSRF ทุกฟอร์ม, อัปโหลด, ติดตั้งบน Linux (`packaging/install.sh`)
ตัวอย่าง [ร้านไผ่](examples/raan-phai) ใช้ phai-sql · เริ่มต้น: [docs/start.md](docs/start.md) · วัดเทียบ PHP: [docs/bench.md](docs/bench.md)
ยังไม่มี: keep-alive และอัปโหลดลงดิสก์ทีละส่วน (phai-http), แพ็กเกจ .deb/.apk/.rpm · ใบอนุญาต MIT
