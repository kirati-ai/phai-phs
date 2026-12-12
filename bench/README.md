# วัด PHS เทียบ Go และ TypeScript · bench

หน้า `/products` ของร้านไผ่ (100 แถว) เขียนสามแบบ งานต่อคำขอเท่ากัน: nonce ของ CSP และ token ของ CSRF จากตัวสุ่มที่ปลอดภัย,
header ความปลอดภัยชุดเดียวกัน, escape ทุกค่า หน้าที่ได้เท่ากันทุกไบต์ ยกเว้นค่าสุ่ม (Go: `html/template` ใส่ช่องว่าง 2 ตัวใน `<script>`)

| ที่อยู่ | build / รัน |
|---|---|
| ร้านไผ่ (อ่าน phai-sql ทุกคำขอ) | `cd examples/raan-phai && phs build --release && target/release/raan-phai --listen 127.0.0.1:18086` |
| `phs-mem` (ข้อมูลในหน่วยความจำ) | `cd bench/phs-mem && phs build --release && target/release/bench-phs-mem --listen 127.0.0.1:18090` |
| `go` | `cd bench/go && go build -o bench-go.exe . && ./bench-go.exe 127.0.0.1:18087` |
| `ts` ในหน่วยความจำ | `cd bench/ts && node server.ts 127.0.0.1:18088` |
| `ts` อ่านฐานข้อมูลทุกคำขอ | `cp examples/raan-phai/data/shop.phdb bench/ts/ && node server.ts 127.0.0.1:18089 shop.phdb` |
| `ts` หนึ่ง process ต่อ core | `node server.ts 127.0.0.1:18091 cluster` |

วัดแต่ละตัว: `phs bench http://127.0.0.1:PORT/products --conns 8 --seconds 8` (และ `--conns 32`) สลับกันอย่างน้อย 3 รอบ ตอนเครื่องว่าง
จด CPU ของเครื่องก่อนแต่ละรอบ และหน่วยความจำของแต่ละเซิร์ฟเวอร์หลังวัด ใส่ผลทุกรอบใน docs/bench.md

ไม่ใช้ package จากภายนอกเลย (Go ไลบรารีมาตรฐาน, Node 24 รัน `.ts` เองได้) Go ไม่มีฝั่งอ่านฐานข้อมูล เพราะต้องดาวน์โหลด driver ของ SQLite
