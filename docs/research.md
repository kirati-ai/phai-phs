# มีใครทำ Rust แบบ PHP แล้วหรือยัง (ค้น 2026-12-10)

ค้นจากเว็บวันที่ 2026-12-10 (docs.rs, lib.rs, GitHub) ยังไม่ได้ลงไปอ่านโค้ดของใคร และ **ไม่ได้ดาวน์โหลดอะไร**
ใช้เป็นที่ดูความคิดเท่านั้น โค้ดของเว็บไผ่เขียนเองจากสเปก `docs/phg.md`

## สรุป

มีคนทำ "บางส่วน" อยู่หลายตัว แต่ยังไม่เจอตัวที่รวมทุกอย่างที่เราจะทำ:
หน้าตามไฟล์ + แท็กแบบ PHP + compile ตรวจชนิด + escape ตามที่ที่ค่าไปอยู่ + ออกแบบหน้าเป็นภาพในเครื่องมือ +
ฟอร์มเดียวกันบนเดสก์ท็อปและเว็บ + ภาษาไทยก่อน + ไม่พึ่งเฟรมเวิร์กของคนอื่น

## เครื่องมือแม่แบบ (template) ที่ compile เป็น Rust

| ชื่อ | แท็ก | สิ่งที่น่าเรียน | ที่เราต่าง |
|---|---|---|---|
| sailfish | `<% %>` `<%= %>` (แบบ JSP/PHP) | ใกล้แท็กที่เราจะใช้ที่สุด เน้นเร็ว; README บอกเองว่ายังไม่นิ่ง | เป็นแค่แม่แบบ ไม่มีหน้าตามไฟล์ ไม่มีเซิร์ฟเวอร์ |
| ructe | `@` | แปลงแม่แบบเป็นฟังก์ชัน Rust ใน `build.rs` ไม่มีเวลาแปลงตอนเปิดหน้าครั้งแรก | ไวยากรณ์ `@` ไม่ใช่แท็ก |
| askama (รวม rinja กลับมาแล้ว) | `{{ }}` `{% %}` แบบ Jinja | derive บน struct ที่ถือค่าของหน้า ตรวจชนิดตอน compile ดูแลต่อเนื่อง | ปีกกาลอย ซึ่งเจ้านายไม่เอา |
| hust (tracks-rs) | `<%= %>` แบบ ERB | "HTML ก่อน แล้วฝัง Rust" ตรงความคิดเรา | 0.1.0 ปี 2024 ตัวเดียว ไม่มีเอกสาร |
| rshtml | `@` | แม่แบบ `.rs.html` ในโฟลเดอร์ views | ไวยากรณ์ `@` |
| markup.rs, maud | macro ใน `.rs` | HTML เขียนในโค้ด | ขัดกับหลักหน้าจอแยกจากโค้ด |

## เฟรมเวิร์กที่มีหน้าตามไฟล์

| ชื่อ | เป็นอย่างไร |
|---|---|
| rejoice | ไฟล์ `.rs` ใน `src/routes/` เป็นหน้า มี live reload ใช้ SolidJS ฝั่งหน้า |
| Tuono | หน้าตามไฟล์แบบ Next.js หน้าเป็น React หลังเป็น Rust |
| Topcoat (tokio-rs, ข่าว 2026-10) | เฟรมเวิร์กเว็บฝั่งเซิร์ฟเวอร์ มี pages, layouts, API routes |
| nextrs | หน้าตามไฟล์บน axum + askama |
| Densha, Ruxt | เล็ก เอกสารน้อย |
| Cogs | ภาษาแม่แบบของตัวเองที่ compile เป็น Rust คู่กับ HTMX ไม่มี release |

ทุกตัวตั้งบน tokio/axum/actix ของคนอื่น ส่วนเราเขียนเซิร์ฟเวอร์เอง (มีจุดเริ่มแล้วใน `phai_data::server` ของ Studio)

## แก้แล้วเห็นผลเร็ว

subsecond (ของ Dioxus) เปลี่ยนฟังก์ชันที่ compile ใหม่ระหว่างโปรแกรมรันอยู่ ผ่านตารางกระโดด (jump table)
ไม่ต้องรีสตาร์ต; ทำได้เฉพาะ debug, ยังทดลองอยู่, เปลี่ยนรูปของ struct ต้อง build ใหม่ทั้งหมด
ร1 ของเราใช้วิธีรีสตาร์ตเซิร์ฟเวอร์ (ง่าย ทนกว่า) ส่วนความคิดตารางกระโดดเก็บไว้ดูเมื่อรีสตาร์ตช้าเกินเป้า 1-2 วินาที

## ที่หยิบมาใช้

- compile แม่แบบเป็น Rust ใน build (ructe, askama): ตรงกับที่เราจะทำ ความผิดเจอตั้งแต่ build
- struct ของค่าในหน้า (askama): ตรงกับ `load() -> Page`
- แท็กแบบ PHP/JSP มีคนใช้อยู่แล้ว (sailfish, hust) คนที่มาจาก PHP คุ้นทันที
- ที่ยังไม่เห็นมีใครทำ: escape ตามที่ที่ค่าไปอยู่และไม่ยอม build เมื่อวางค่าในที่อันตราย, `.phg` ที่ไม่เห็นฐานข้อมูล,
  ออกแบบหน้าเป็นภาพใน Studio, ฟอร์ม `.phf` ตัวเดียววิ่งทั้ง Windows, PWA และเซิร์ฟเวอร์

## ที่มา

- sailfish: https://docs.rs/crate/sailfish/latest , https://github.com/postgresml/sailfish
- ructe: https://docs.rs/crate/ructe/latest , https://github.com/kaj/ructe/
- askama: https://github.com/djc/askama , https://docs.rs/crate/askama/latest
- hust: https://github.com/tracks-rs/hust , https://lib.rs/crates/tracks-hust
- rshtml: https://rshtml.github.io
- markup.rs: https://docs.rs/crate/markup/latest
- Cogs: https://github.com/FilterUnfiltered/Cogs
- rejoice: https://docs.rs/crate/rejoice/0.9.2
- Tuono: https://docsearch.algolia.com/mcp/docs/repo/tuono-labs/tuono
- Topcoat: https://github.com/tokio-rs/topcoat/wiki , https://www.devclass.com/devops/2026/10/30/topcoat-enables-rust-to-render-server-side-web-apps/5306490
- nextrs: https://docs.rs/crate/nextrs/0.3.4
- Densha: https://docs.rs/crate/densha/0.1.0 ; Ruxt: https://github.com/duncanlutz/ruxt
- subsecond: https://docs.rs/subsecond/
