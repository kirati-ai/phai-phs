# HANDOFF: ภาษาไผ่ · PHS

## 2026-12-27: เอาที่อยู่ ชื่อผู้ใช้ และชื่อกุญแจของ VPS ออกจาก repository (session ของ phai-studio ตามคำสั่งเจ้าของ)

- `website/Cargo.toml` ใช้ `to = "phai-vps"` แล้ว: เป็น Host ใน `~/.ssh/config` ของเครื่องที่ deploy (HostName, User, IdentityFile) เครื่องใหม่ต้องตั้งก่อน `phs deploy`
- HANDOFF และ docs/review-fable-2026-12-13.md ไม่มีที่อยู่เครื่องและโฟลเดอร์ผู้ใช้แล้ว อย่าเขียนกลับเข้ามา
- ยังเหลือ: ประวัติ git เดิมบน GitHub ยังมีข้อมูลนี้ และ commit นี้ยังไม่ push

## 2026-12-20 (ต่อ 9): `strip.rs` อ่าน TypeScript ของ `phaicity-1.0` ผ่าน 100% (`1,295 / 1,295` ไฟล์, error TS เหลือ `0`)

แก้ edge cases 4 แบบใน `crates/phs-convert/src/ts/strip.rs`:
1. `export function` / `export async function` overload ที่ไม่มี body: ลบตั้งแต่คำว่า `export` (เดิมทิ้ง `export` ค้างไว้)
2. parenthesized function return type ของ arrow function (`(x: T): ((a: U) => R) => ...`): ไม่ให้ `skip_type_inner` กลืน `=>` นอกสุด
3. non-null assertion `x! / y`: เรียก `self.lx.set_expr_end()` ก่อน `self.bump()` เพื่อไม่ให้ `/` ถัดไปถูกอ่านเป็น regex
4. `.catch(...) as T`: ไม่นับ `catch` หลัง `.` เป็น `try/catch` keyword (`was_dot` ใน `bump()` และ guard `"catch"` ใน `step_word()`)
- **ผลวัดจริงบน `D:\DesktopServer\www\phaicity-1.0` (`1,301` ไฟล์ · `502,325` บรรทัด):**
  - `1,201` (96 error) → `1,223` (74 error) → `1,279` (18 error) → **`1,295` / `1,301` (`2` error เหลือเฉพาะ snippet JS 2 ไฟล์ที่มี `return` ระดับบนสุด: `catchmonks2.js`, `wait.js`; ไฟล์ที่ build แล้ว 4 ไฟล์ข้ามตามปกติ)**
  - **ไฟล์ TypeScript / module ผ่าน 100% (`0` error)** และเขียนเป็น Rust แล้ว `1,295` ไฟล์ที่ `D:\DesktopServer\www\phaicity-1.0.phs`
- **เทสต์:** `cargo test -p phs-convert --test ts_code` ผ่าน **4/4 ข้อ (`0.00s`, 0 warning)**

## 2026-12-20 (ต่อ 8): เชื่อม `three` เข้า `phai-3d` ของ Studio (3D-4, ทดสอบผ่าน 11/11)

- **`crates/phs-js/src/npm/three.rs`** (ใหม่, เพิ่ม `phai-3d` path dependency ใน `crates/phs-js/Cargo.toml`):
  - `require("three")` รองรับ `Scene`, `Group`, `PerspectiveCamera`, `BoxGeometry`, `PlaneGeometry`, `SphereGeometry`, `CylinderGeometry`, `MeshBasicMaterial`, `MeshStandardMaterial`, `AmbientLight`, `DirectionalLight`, `Mesh`, `WebGLRenderer` (`setSize`, `render`, `getPixel`, `pixelsLength`) วาดด้วย `phai-3d` จริง
- **เทสต์:** `cargo test -p phs-js` ผ่าน **11/11 ข้อ (0 warning)** — `node_and_npm` 6/6 (`0.02s`), `runtime` 4/4 (`0.02s`), `three` 1/1 (`0.01s`: วาดกล่องเขียว 3D ผ่าน `require("three")` → `phai-3d` ได้ `(0, 255, 0)` และขนาด `64*64*4`)

## 2026-12-20 (ต่อ 7): ลงลึก ท2–ท4 (`node:http`, `async`/`await`, `super`, `get`/`set`, `import`/`export`, `tests/ts/hello.out`)

- **`crates/phs-js/src/node/http.rs`** (ใหม่): `http.createServer((req, res) => ...)` รองรับ `req.method`/`url`/`headers`, `res.statusCode`/`setHeader`/`writeHead`/`write`/`end`, `server.listen`/`close`/`dispatch`, ลงทะเบียนเป็น `http` และ `node:http`
- **`crates/phs-js/src/event_loop.rs`**: เพิ่ม `promise_await(a, v)` (คลาย fulfilled `Promise`, คืน `Err` สำหรับ rejected, ผ่านค่าธรรมดาตามเดิม)
- **`crates/phs-convert/src/ts/code.rs`**:
  - lower `import` (default, namespace, named) ผ่าน `require` และ `export` (decl, default, named alias, `* from`) ลง `env`
  - lower `super.prop` / `super.method(...)` ผ่าน `phs_js::super_get` / `super_call_method`
  - lower class `get` / `set` ผ่าน `phs_js::define_accessor`
  - lower `async function` / `async () =>` (ห่อผลเป็น `promise_resolve` / `promise_reject`) และ `await expr` (`promise_await`)
- **`crates/phs-convert/tests/ts/hello.ts` + `hello.out`**: เก็บผลอ้างอิงจริงจาก Node `v24.12.0` (`items=2 total=35`)
- **End-to-end parity check ผ่านจริง (จับและแก้บั๊กได้ 2 ข้อ):**
  - แยกตัวแปรชั่วคราวก่อนเรียก `phs_js::*(a, ...)` แก้ double `&mut Agent` borrow ครบทุกจุด
  - เก็บตัวแปรของ `for-of` / `for-in` ใน `collect_decls` และบันทึกใน `scope.locals` ตอน `emit_bind` (แก้ `total=NaN`)
  - ผลรันจริงของ `phs convert hello.ts --out ...` → `cargo run`: `items=2 total=35` **ตรงกับ `hello.out` จาก Node ทุกตัวอักษร**
- **เทสต์ที่รันจริงและผ่านทั้งหมด 14/14 ข้อ (0 warning):**
  - `cargo test -p phs-js`: `runtime` 4/4 (`0.02s`), `node_and_npm` 6/6 (`0.05s`)
  - `cargo test -p phs-convert --test ts_code --test ts_views_react`: `ts_code` 2/2 (`0.00s`), `ts_views_react` 2/2 (`0.00s`)

## 2026-12-20 (ต่อ 6): วางโครงครบทุกขั้น PHS-ท2 ถึง PHS-ท7 (build + test ผ่านหมด, 0 warning)

ไม่แก้ `phai-javascript` ของ `phai-browser` (ใช้ตามที่เป็น), ไม่ดาวน์โหลด crate นอกเพิ่ม:
- **ท2 (ต่อ):**
  - `crates/phs-js/src/modules.rs`: `ModuleRegistry` (cache, circular import, `node:` prefix, strip `.ts`/`.js`, global `require()`, CommonJS `bind_cjs`)
  - `crates/phs-js/src/lib.rs`: เพิ่ม `define_accessor`, `super_get`, `super_call_method`
- **ท3 (async / event loop):**
  - `crates/phs-js/src/event_loop.rs`: `EventLoop` (microtask queue ระบายก่อน timer, `setTimeout`, `setInterval`, `setImmediate`, `clear*`, `queueMicrotask`, limit กันลูปไม่จบ, helper `promise_resolve`/`promise_reject`/`promise_pending`)
- **ท4 (Node built-ins):**
  - `crates/phs-js/src/node/mod.rs`: `path`, `querystring`, `url`, `events` (`EventEmitter`), `util` (`inspect`, `format`), `buffer` (`Buffer.from`/`toString` utf8/hex/base64), `fs` & `fs/promises` (กัน `..` หนีออกนอกโฟลเดอร์ข้อมูล), `crypto` (`randomUUID`), `process` (`env`, `platform`, `version`, `cwd`, `nextTick`)
  - `Js::with_node(data_root)` ติดตั้ง Node + npm ให้ครบในคำสั่งเดียว
- **ท5 (Express & templates):**
  - `crates/phs-js/src/npm/mod.rs`: `express` (`app.get/post/put/patch/delete/all/use/handle/listen`, `express.json/urlencoded/static`, `:param` route matching, `req`/`res`: `status`, `send`, `json`, `set`, `redirect`, `dispatch_express`)
  - `crates/phs-convert/src/ts/view.rs`: แปลง EJS (`<%= %>`, `<%- %>`, `<% %>`) และ Handlebars (`{{}}`, `{{{}}}`, `#if`, `else`, `/if`, `#each`, `/each`) เป็น `.phs`
- **ท6 (npm & framework shims):**
  - `crates/phs-js/src/npm/mod.rs`: เพิ่ม `cors`, `dotenv`, `uuid` และ `fastify` (`get/post/put/patch/delete/inject`)
- **ท7 (React `.tsx`):**
  - `crates/phs-convert/src/ts/react.rs`: `scan_components` ตรวจหา React component, hook (`useState`, `useEffect`...) และ `dangerouslySetInnerHTML` เพื่อเตรียมย้ายไป Studio `.phf`
- **เทสต์ที่รันจริงและผ่านทั้งหมด (0 warning):**
  - `cargo test -p phs-js`: `runtime` 4/4 (0.02s), `node_and_npm` 4/4 (0.03s)
  - `cargo test -p phs-convert --test ts_code --test ts_views_react`: `ts_code` 1/1 (0.00s), `ts_views_react` 2/2 (0.00s)
- **ยังไม่ทำ (งานรอบถัดไปตามเกณฑ์ "เสร็จเมื่อ" ของ blueprint 10.7):** เทียบผล `.out` กับ Node จริงใน `tests/ts`, `async`/`await` + generator lowering ใน `ts/code.rs`, เชื่อม `http` server ของ Node เข้า `phai-http` ของ `phai-os`, ตัวเชื่อมฐานข้อมูลจริง (`mysql2`, `pg`, `better-sqlite3` -> `phai-data`/`phai-sql`), NestJS container + ORM (`TypeORM`/`Prisma`/`Drizzle`/`Knex`), และแปลง React `.tsx` เป็น `.phf`

## 2026-12-20 (ต่อ 5): TypeScript ท2 เริ่มแล้ว (`crates/phs-js`, `ts/code.rs`, `phs convert --out`) + แก้ blueprint 10.2

- **แก้ `docs/convert-blueprint.md` ข้อ 10.2** และบันทึก `docs/decisions.md` ให้ตรงกับที่ย้ายตัวอ่าน TypeScript/JSX มาอยู่ใน `phs-convert/src/ts/` (ไม่แก้ `phai-javascript`)
- **`crates/phs-js`** (ใหม่, เพิ่มใน `Cargo.toml` workspace):
  - `Js` (wraps `phai_javascript::runtime::Agent` ของ `phai-browser` ตามที่เป็น), `console.log`/`info`/`warn`/`error` พร้อม `inspect` แบบ Node
  - environment object (`env_new`/`env_get`/`env_set`/`env_def`) ใน slot 0 ของ host function และ home object ใน slot 1
  - helper ค่า/ตัวดำเนินการ/เรียกฟังก์ชัน/construct/array/object spread/`Flow` สำหรับ `try`/`catch`/`finally`
  - `define_class` และ `define_method` (ห่อ constructor ให้สร้าง `this` จาก `new_target.prototype` เมื่อเรียกด้วย `new`)
- **`crates/phs-convert/src/ts/code.rs`** (ใหม่): ตัวเขียน AST ของ TypeScript/JavaScript เป็น Rust เรียก `phs_js` (`write_file`, `write_program`):
  - function, arrow, closure, class/method, var/let/const (รวม destructuring/default), if/else, while/do-while/for/for-of/for-in, switch, try/catch/finally (`Flow`), template literal, array/object/spread, `?.`, binary/logical/unary/update/assign, regexp
  - จุดที่ยังไม่รองรับ (`await`, `yield`, `with`, `for-await-of`, anonymous class expr) ใส่คอมเมนต์ `/* ⚠ phs convert: ... */` และบันทึกเป็น `Hard`
- **`apps/phs/src/convert.rs`**: `phs convert SRC --out OUT` สำหรับเว็บ Node เขียนโปรเจกต์ Cargo (`Cargo.toml`, `src/main.rs`, `src/<mod>.rs`, `CONVERT.md`) แล้ว
- **เทสต์ผ่าน (0 warning ในโค้ดที่เพิ่ม):**
  - `cargo check -p phs-js -p phs-convert -p phs-cli` ผ่าน (3.78s)
  - `cargo test -p phs-js --test runtime`: 4/4 ผ่าน (0.01s) — จับและแก้บั๊ก `this` เป็น `Undefined` ระหว่าง `new Class()` ใน `define_class` แล้ว
  - `cargo test -p phs-convert --test ts_code`: 1/1 ผ่าน (0.00s)
- **ยังไม่ทำใน ท2:** เชื่อมหลายไฟล์ (`import`/`export` และ `require` ระหว่างโมดูล), `super` / `get` / `set` / private fields ใน class, `finally` แบบคืนค่าหลัง return/throw, และรันเทียบผล `.out` กับ Node จริงใน `tests/ts` จากนั้นต่อ ท3 (`Promise`, event loop, timer, generator)

## 2026-12-20 (ต่อ 4): TypeScript ท1 เสร็จ (commit 69cce97) หยุดก่อน ท2 ตามที่เจ้านายสั่ง (Studio's session; "เขียนตาม blueprint ทั้งหมด" แล้ว "หยุดไว้ก่อน เขียนใน handoff")

**เจ้านายสั่งด้วย:** phai-javascript เป็นของ phai-browser ให้ใช้ตามที่เป็น ไม่แก้ ("อาจจะมี bug บ้าง ก็รอให้ phai-browser เขียนต่อ ไม่ต้องไปทำนอก phs convert")
ไฟล์ค้างของ phai-javascript ใน phai-studio commit ให้แล้วตามคำสั่ง (51f926d, build ผ่าน ไม่ได้รันเทสต์). ตัวอ่าน TypeScript จึงย้ายจาก
blueprint 10.2 (โหมด TS ใน ParseOptions ของ phai-javascript) มาอยู่ใน phs-convert: **ต้องแก้ตาราง 10.2 ให้ตรง** (ยังไม่ได้แก้) และบันทึก decisions.md

**ท1 ที่ทำแล้ว** (build ผ่าน `phs-convert`, `apps/phs`; **ยังไม่ได้รันอะไรเลย** แม้แต่ไฟล์เดียว):
- `crates/phs-convert/src/ts/lex.rs` ตัวตัดคำ JS/TS ของตัวเอง (regex ตัดสินจาก token ก่อนหน้า, template, `skip_balanced` ที่รู้จัก JSX)
- `ts/strip.rs` ทำ TypeScript เป็น JavaScript บรรทัดเดิม: ลบชนิด, interface, type, generics, `as`/`satisfies`/`!`, declare, overload,
  modifier, `import type`/`export type`, `this` param, index signature, abstract; แปลงลง: enum, namespace (รวม `export` ข้างใน),
  parameter property (หลัง `super()` ในคลาสลูก), `experimentalDecorators` + `emitDecoratorMetadata` (`__decorate`/`__param`/`__metadata`),
  `import x = require()`, `export =`. ที่ไม่แน่ใจ ไม่ลบ ให้ parser หยุดแล้วรายงาน. decorator แบบมาตรฐาน (ไม่มี experimental) = จุดต้องดู
- `ts/jsx.rs` JSX เป็น `React.createElement` (ตามกฎข้อความของ React, entity), factory จาก tsconfig
- `ts/project.rs` package.json, tsconfig.json (คอมเมนต์, comma ท้าย, extends ในเว็บ), framework, ไฟล์แรกที่รัน (scripts/main/dist→src),
  ไฟล์ของ server (ไม่อ่าน node_modules, dist, build, .d.ts, .min; รู้ไฟล์ที่ build แล้วจากเนื้อ); ไม่เปิด `.env`
- `ts/look.rs` จุดต้องดูจาก AST ของ phai-javascript: eval, new Function, with, import/require ชื่อตอนรัน, child_process ฯลฯ, native addon,
  ws/socket.io, MongoDB/Redis; รายชื่อ module ทุกตัวพร้อมบรรทัด
- `ts/mod.rs` `read_site`/`read_file`; `patterns/npm.json` package ที่จะมีของแทนพร้อมขั้น (ท4-ท6)
- `phs convert SRC` เห็น package.json (ไม่มี composer.json/index.php/artisan) ก็อ่านเป็นเว็บ Node: รายงานไฟล์, จุดต้องดู, package ที่ไม่มีของแทนทุกบรรทัด;
  `--out` ยังบอกว่า "ท2 ยังไม่ทำ"

**สิ่งที่รู้ว่าอาจผิด (ดูตอนเปิดเทสต์):** `if (x) /re/` อ่านเป็นการหาร; arrow lookahead เป็น O(n×ความลึกวงเล็บ); `function f(): {a:1}` ไม่มี `;`
อาจถูกนับว่ามี body; ข้อความ note ใน JSX braces หายไป; ตัวแปลงยังไม่ตัด import ที่ใช้เป็นชนิดอย่างเดียวโดยไม่มี `type` (TypeScript ตัด: ต้องทำใน ท2 จาก AST)

**ท2 ที่จะทำต่อ (ยังไม่เริ่ม):** crate `crates/phs-js` บน API ของ phai-javascript ที่มีอยู่ (`Agent::get_v/set_prop/call/construct/binary/to_boolean/
type_of/new_host_function + host_function_slot`, `JsResult = Result<_, Value>`); แผน: ตัวแปรที่ closure จับอยู่ใน env object (`%up` ต่อกัน, ใส่ใน slot 0
ของ host function), ตัวอื่นเป็น `let mut` ของ Rust; ตัวแปรระดับ module อยู่ใน env object ของ module (export เป็น getter สด); try/catch เป็น closure
คืน `Result<Flow, Value>`; class ด้วย host function constructor + prototype, `super` ผ่าน home object ใน slot 1; ไม่เก็บขยะระหว่างรอบ (ท3 ทำที่ปลาย loop);
console.log เลียนแบบ util.inspect. แล้ว `ts/code.rs` ตัวเขียน, ท3-ท7 ตาม blueprint 10.7

## 2026-12-20 (ต่อ 3): CONVERT.md บอกทุกจุดที่ต้องแก้เอง (Studio's session; เจ้านาย: "convert เสร็จ จะต้องมี .md ให้ user ตรวจสอบ แค่นั้น คือภาระเรา")
- CONVERT.md ขึ้นต้นด้วย "แก้เองตรงไหน" (นับทุกจุด, ทางแก้สองทาง); จุดในโค้ดของเว็บมีโค้ด PHP บรรทัดนั้นแล้ว (`code::Spot.code`);
  ฟังก์ชันที่ phs ไม่มีบอกทุกที่ที่เรียกพร้อมโค้ด (`CodeOut.missing_calls`, `SiteOut.code_missing_calls`) ไม่ใช่แค่ที่แรก
- blueprint 11.2 หลัก "พยายามให้สุด แปลงไม่ได้บอกทุกจุด", decisions.md บันทึก. build ผ่าน ยังไม่รันเทสต์ (รอเปิดทีเดียว)

## 2026-12-20 (ต่อ 2): เขียนครบทุกตัว ยังไม่เปิดเทสต์ (Studio's session; เจ้านาย: "ยังไม่ต้องทดสอบ เขียน code อย่างเดียวให้หมด ก็พอ แล้วเรามาเปิด ทดสอบกันทีเดียวเลย")

ทุกอย่างข้างล่าง build ผ่าน (`cargo build --workspace --tests`, phai-converter) **ยังไม่ได้รันเทสต์สักตัว** รอเปิดเทสต์ทีเดียว
- **pattern ของ framework:** `patterns/yii.json` 178, `laravel.json` 89, `codeigniter.json` 45 (CI3 และ CI4): request, session,
  ผู้ใช้ (Yii), Html/Json/security (Yii), e/Str/Hash/dd (Laravel), esc (CI4); ตัวแปลงโหลดตาม framework ที่พบ (`Patterns::for_site(root,
  platform)`, ลำดับ: ของเว็บ, framework, ภาษา); `out::write_site_on` รับ platform เดียวกับตัวตรวจ (`phs convert` ส่งให้)
- **patterns.rs รับเพิ่ม:** `when` อ่าน property ทั้งสาย (key `.ชื่อ`), `$this` และชื่อ static property (`Yii::$app`) เป็นอย่างที่เขียน
  ไม่ใช่ช่อง, `$__ชื่อ` เป็นของ `then` (closure ที่ต้อง unset), เป้าของ `=` `isset` `unset` ไม่ถูกแทน (แทนเฉพาะข้างใน)
- **php.json 82** (ลบ 6 ชื่อที่ phs รู้จักอยู่แล้ว: key_exists is_long is_integer is_double doubleval chop)
- **phs เพิ่ม:** `php/mbregex.rs` (mb_ereg mb_eregi mb_ereg_replace mb_eregi_replace mb_split mb_ereg_match mb_regex_encoding
  mb_regex_set_options และ mb_ereg_search ทั้ง 7 บน re.rs ของ preg), stream_set_blocking stream_set_write_buffer stream_get_meta_data
  (proc.rs; File เก็บ uri และ mode แล้ว), ini_restore, mb_strwidth (ตารางความกว้างเดียวกับ mb_strimwidth ซึ่งได้ช่วง FE30-FE4F,
  FFE0-FFE6, 20000-3FFFD เพิ่ม); mb_ereg/mb_eregi ลงตาราง by-ref ของ code.rs
- **blueprint:** ข้อ 4 (ไฟล์ framework, property, `$this`, `$__`, ปุ่ม), ข้อ 11 ใหม่ "ทุกภาษาเข้าโครงเดียว"; decisions.md บันทึกคำสั่ง
- **ตอนเปิดเทสต์ จะเจอ (รู้แล้ว):**
  1. เทสต์ patterns 3 ตัวแดง: 68 ตัวใหม่ใน php.json และทุกตัวของ framework ยังไม่มี `example` (`the_converters_own_file_reads`
     ตรวจแค่ php.json; ไฟล์ framework ต้องมีเทสต์ของมันเพิ่ม และ run_patterns ต้องรู้จักไฟล์ framework)
  2. `then` ที่เรียกสิ่งที่ phs ยังไม่มี: highlight_file (show_source), exif_read_data (read_exif_data), datefmt_set_timezone
  3. mb_ereg* ใช้ syntax ของ PCRE ไม่ใช่ Ruby ตรงที่ต่างกัน (`\h` ฯลฯ) เขียนไว้หัว mbregex.rs
  4. mysql_* ต้องลองกับ MySQL จริงที่ php56 ต่อ; เมธอด PDO ที่ใช้ phs-db มีครบ (ดูชื่อแล้ว)
  5. pattern ของ framework เทียบกับ framework จริงไม่ได้ด้วย php56 เปล่า ต้องมีเว็บตัวอย่างของแต่ละตัว

## 2026-12-20 (ต่อ): ปุ่มเพิ่ม pattern และ pattern ครบชุด ยังไม่เทสต์ (Studio's session; เจ้านาย: "เขียนให้ครบทีเดียว แล้วค่อย test ทีละ pattern ไป")

- **ปุ่ม เพิ่ม pattern** ใน Phai Converter (commit a6058eb): ตัวตรวจเห็นฟังก์ชันที่ phs ไม่มี เป็นแถว "ยังไม่มี pattern"
  ของไฟล์นั้น (`Hard.missing`, ใช้ `code::lacks` ตัวเดียวกับตัวเขียน), ปุ่มขึ้นเฉพาะไฟล์ที่มี, กดแล้ว `patterns::add_drafts`
  เขียนร่างลง `src/phs-patterns.json` ของเว็บ (สร้างถ้าไม่มี, id ไม่ซ้ำ, ของเดิมคงไว้) แล้วเปิดไฟล์ให้เติม `then`
  เทสต์ของ phs-convert --lib และ phai-converter ผ่าน; ยังไม่ได้ลองกดบนจอจริง (ขอสิทธิ์คุมหน้าต่างแล้วไม่ได้)
- **`patterns/php.json` 88 รายการ** (เดิม 14, เพิ่ม 74): mysql_* ทั้งชุดบน PDO (การเชื่อมต่อหลักเก็บใน
  `$GLOBALS['__phs_mysql']`, ผลล่าสุดใน `$GLOBALS['__phs_mysql_last']`, PDO แบบไม่โยน exception ให้คืน false อย่างเดิม;
  แต่ละตัวมีแบบมี `$link` และไม่มี), fgetss restore_include_path read_exif_data utf8_encode/decode session_is_registered
  set_socket_blocking datefmt_set_timezone_id, mbereg* 14 ชื่อ, และชื่อเดิม 14 ชื่อ (key_exists is_long is_integer
  is_double doubleval pos show_source ini_alter set_file_buffer socket_set_blocking socket_get_status socket_set_timeout chop strchr)
  ตัวตรวจของ pattern ยอม superglobal (`$GLOBALS`, `$_SESSION`...) ใน `then` แล้ว (ไม่ใช่ช่อง)
- **ยังไม่เทสต์ ตามคำเจ้านาย** เทสต์ของ patterns 3 ตัวแดงอยู่จนกว่าจะเทสต์ทีละ pattern:
  1. 74 ตัวใหม่ยังไม่มี `example` (เอา `out` จาก php56 จริง; mysql_* ต้องมีฐาน MySQL ให้ php56 ต่อ)
  2. `then` ที่เรียกสิ่งที่ phs ยังไม่มี: ini_restore highlight_file stream_get_meta_data stream_set_blocking
     stream_set_write_buffer exif_read_data datefmt_set_timezone mb_ereg* mb_split mb_regex_encoding
     (ต้องเขียนใน phs::php ก่อน หรือเปลี่ยน then)
  3. เมธอดของ PDO ที่ mysql_* ใช้ (query exec fetch rowCount columnCount getColumnMeta closeCursor lastInsertId quote
     errorInfo getAttribute) ต้องลองกับ phs-db ว่ามีครบ
- ทีละ pattern: ใส่ example, รัน `cargo test -p phs-convert --test run_patterns` (เทียบ php56), แก้จนผ่าน

## 2026-12-20: Pattern JSON ของตัวแปลงทำแล้ว (Studio's session; เจ้านาย: "ทำงาน phs converter เลย")

งานแรกของ docs/convert-blueprint.md ข้อ 8 ตามแบบที่เจ้านายรับ (2026-12-19) แบบอยู่ในข้อ 4 ของ blueprint
- `crates/phs-convert/src/patterns.rs`: ตัวอ่าน JSON ที่บอกบรรทัด, ช่อง `$x` และ `...$rest`, เดินต้นไม้แบบแก้ได้ครั้งเดียว,
  ไม่แทนฟังก์ชันที่เว็บประกาศเอง, ช่องที่ใช้ซ้ำ/ไม่ใช้/สลับลำดับรับเฉพาะโค้ดไม่มีผลข้างเคียง; ใช้ทั้งใน `read_site` (ตัวตรวจ) และ `write_site` (ตัวเขียน)
  ก่อน `index.learn`; `phs-patterns.json` ของเว็บมาก่อน ไฟล์ผิดหยุด `phs convert` บอกไฟล์:บรรทัด และเป็นแถวแรกในหน้าต่าง Phai Converter
- `patterns/php.json` 14 รายการ: ereg eregi ereg_replace eregi_replace split spliti is_real get_magic_quotes_gpc get_magic_quotes_runtime
  set_magic_quotes_runtime magic_quotes_runtime mcrypt_create_iv call_user_method call_user_method_array; `out` ของทุกตัวอย่างมาจาก php56 จริง
- CONVERT.md: "pattern ที่ใช้" และ "ร่าง pattern" ของฟังก์ชันที่ phs ยังไม่มี (`CodeOut.missing_at`: ไฟล์ บรรทัด จำนวนอาร์กิวเมนต์ของการเรียกครั้งแรก)
- **พบและแก้ใน phs:** `print_r` ไม่มีเลย (เว็บ PHP แทบทุกเว็บใช้) เขียนแล้วใน `php/text.rs` ตาม `zend_print_zval_r` (object, protected, *RECURSION*,
  `$return`) เทสต์ `tests/php/print_r.php` เทียบ php82; `preg_replace` อ่าน `\$` และ `\\` ในคำที่แทนไม่เหมือน PHP (`\$0` ได้ `\` + กลุ่ม แทน `$0`)
  แก้ `preg.rs` `fill` ตาม `preg_do_repl` เพิ่ม 11 กรณีใน `tests/preg/cases.php`, cases.json ทำใหม่ด้วย php82 (เพิ่มอย่างเดียว ของเดิมไม่เปลี่ยน)
- ลอง `phs convert` จริง: เว็บเล็กที่มี ereg/split/mysql_query แปลงและร่างถูก, `phs-patterns.json` ผิดหยุดพร้อมบรรทัด; บัญชีไผ่ 600 ไฟล์อ่านครบ
  2.3 วินาที (debug) ไม่มี pattern ที่ใช้ (โค้ดใหม่) รอบ pattern 0.15 วินาทีจาก parse 2.5
- เทสต์: phs-convert ทั้งชุดผ่าน (lib 39 รวม patterns 11, run_php, run_site, run_patterns), phs ทั้งชุดผ่าน (116, 45, preg 2...), phs-cli ทั้งชุดผ่าน;
  phai-converter build ผ่าน
- **ต่อไป:** ปุ่มเพิ่ม pattern จากแถวในหน้าต่าง (ฟอร์มของ Studio `php_convert.phf`), `then` ที่เป็น Rust, รายการ mysql_* (ต้องคิดแบบก่อน: ทั้งกลุ่ม
  ไม่ใช่ทีละฟังก์ชัน) แล้วข้อ 8 ข้อ 2 (หน้าจอที่ยังไม่เป็น `.phs`)

## 2026-12-19: GitHub build ฝั่ง Linux ให้ (session ของ Studio; เจ้านาย: "ทำเลย กับทุก project")

- `.github/workflows/packages.yml` ใหม่: build Linux x86-64 และ ARM64 บนเครื่องของ GitHub แทนเครื่องนี้ (tag `v*` หรือกด Run workflow) ด้วย `tools/installers.sh` เก็บไฟล์ไว้กับ run ไม่ขึ้นเว็บเอง
- ใช้ได้แล้ว: secret `PHAI_OS_KEY` (กุญแจอ่านอย่างเดียวของ phai-os, เจ้านายอนุญาต 2026-12-19) และ push แล้ว; run 50439760148 ผ่าน 8 นาที; โปรแกรมที่ได้ยังไม่ได้ลองเปิดบน Linux จริง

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
- ชื่อ: **ภาษาไผ่ · PHS (Phai Hypertext Server)** คำโปรย "ภาษาไผ่ พัฒนาด้วยภาษา Rust" (เจ้านาย 2026-12-12: "ภาษาไผ่ พัฒนาจาก rust", "หรือ ด้วยภาษา rust"; เดิม "ภาษาไผ่ โดย รัสต์")
- โฟลเดอร์ phai-serve → **phai-phs**, crate `phai-serve` → `phs`, `.phj` → `phai-phs.phj`, สเปก docs/phg.md → **docs/phs.md**, ไฟล์หน้า `.phg` → **`.phs`**
- ไฟล์คำแปลของฟอร์มใน Studio (`x.en.phs`) จะย้ายไป `.pht` ใน ร1.6 (blueprint ร-ข) ยังไม่ได้ย้าย
- แก้ Phai.phw, ตาราง garden ใน D:\Project.Rust\CLAUDE.md และตารางชื่อ (CLAUDE.md, phai-names.md)
- คำโปรยเป็น **"ภาษาไผ่ โดย รัสต์"** (Rust ทับศัพท์ตามหลัก -st = -สต์ แบบ โพสต์ ลิสต์; เจ้านาย: "อนุมัติ") · เปลี่ยนเป็น "ภาษาไผ่ พัฒนาด้วยภาษา Rust" 2026-12-12

## 2026-12-10 (ต่อ): แผนรายสัปดาห์ (Phai Studio's session)

เจ้านาย: "ยังก่อน เขียนไว้ใน blueprint weekly น้อยๆ" ยังไม่เริ่มโค้ด: blueprint ข้อ 5.1 แบ่ง ร1-ร3 เป็น 14 สัปดาห์
สัปดาห์ละชิ้น, ข้อ 5.2 สิ่งที่ต้องมีวันประกาศสู่ทั่วโลก สัปดาห์ 1 (ตัวอ่านแท็ก) เริ่มเมื่อเจ้านายสั่ง

## 2026-12-11 ถึง 12: ร1 ทำจริง (phai-phs's session)

เจ้านาย: "เริ่มไปเรื่อยๆ ทุก ร ไป" ทำตาม docs/blueprint.md 5.1 ทีละสัปดาห์ commit ทีละชิ้น

**มีแล้ว**
- `crates/phs-compile` (ไม่พึ่งใคร): แท็กทั้ง 7 แบบพร้อมบรรทัดและคอลัมน์ (tags.rs), lexer ของ Rust และกฎที่หน้าเขียนไม่ได้ (rust.rs),
  WHATWG tokenizer ส่วนที่ใช้ บอกที่ของทุกค่า (text, attribute, URL, script) หรือไม่ยอม build (html.rs), หน้า/part/layout (page.rs),
  เขียนเป็น Rust พร้อมแผนที่กลับ `.phs` (gen.rs), ทั้งเว็บ: route จากไฟล์, `[id]`, layout, part, API `.rs`, `post_<ชื่อ>` (site.rs)
- `crates/phs` (runtime บน phai-http ของ phai-os): escape, `Out` ส่งทีละ 16 KiB, `Request`/`Reply`/ฟอร์ม/CSV, เงินบาทและวันที่ไทย,
  route ที่หาด้วยตัวแรกของ path (5,000 หน้าไม่ช้าลง), `public/`, เซิร์ฟเวอร์ thread คงที่ คิวเต็มตอบ 503, panic ตอบ 500,
  หน้าที่ค้างเกินเวลาถูกตัดและได้ thread ใหม่, **FastCGI** (fastcgi.rs, จากสเปก 1.0: `--fastcgi` หรือ `PHS_FASTCGI=1` หลัง nginx/Apache แบบ php-fpm),
  **CSRF ทุกฟอร์ม** (compiler ใส่ `<input type="hidden" name="_csrf">` หลังทุก `<form method="post">`, เซิร์ฟเวอร์ตรวจก่อนหน้าไหนจะรัน:
  `Sec-Fetch-Site`, `Origin` กับ `Host`, token กับ cookie `phs_csrf`; route ที่ให้ที่อื่นส่งมาเขียน `pub const CSRF: bool = false;` ใน `.rs`),
  **session** (`req.session/set_session/remove_session/renew_session/end_session`, cookie `phs_session` HttpOnly SameSite=Lax, Secure เมื่อมาทาง HTTPS,
  เก็บในหน่วยความจำ หมดอายุเมื่อไม่ใช้ 2 ชั่วโมง กวาดทุกนาที ไม่เกิน 100,000), **รหัสผ่าน** `phs::secure::hash_password/verify_password`
  (SHA-512-crypt 100,000 รอบ ของ phai-crypto), `Server.waiting/busy`
- `apps/phs` (โปรแกรม `phs`): `new`, `build [--release]` (error ของ rustc ชี้กลับ `.phs`), `check`, `dev` (ดูไฟล์ build รีสตาร์ต รีเฟรชเบราว์เซอร์;
  รันสำเนาของ exe เพราะ Windows ไม่ให้เขียนทับตัวที่รันอยู่), `bench URL --conns N --seconds S`
- `examples/raan-phai` ร้านไผ่: หน้าแรก, สินค้า 100 ชิ้นจาก phai-sql, หน้าสินค้า `[id]` สั่งซื้อ (ตัดสต็อกใน transaction เดียว, ฟอร์มผิดกลับ 422), part การ์ด, `/api/stock` เป็น JSON
- `.cargo/config.toml`: build เป็นไฟล์ static ของ Linux (musl) ด้วย rust-lld แบบ phai-os ไม่ต้องมี C toolchain
- phai-studio (แม่) commit `3872781`: phai-editor ระบายสี `.phs` และ Ctrl+/ ใส่ `<?# ?>` (ร1.6 ส่วนแรก)
- เทสต์: phs-compile 36, phs 22 + เซิร์ฟเวอร์จริง 10 (รวม FastCGI ทั้งเส้น, CSRF และ session แบบเบราว์เซอร์) ผ่านทั้งหมด

**ตัวเลข (เครื่องนี้ Windows 11, 22 thread; ตอนวัดมี rustc ของ session อื่นรันอยู่ 9-16 ตัว CPU 74-86%)**
- แก้ `.phs` แล้วเห็นผล (`phs dev`): มัธยฐาน 4.8 วินาที; ใส่ `[profile.dev] debug = 0` (อยู่ในแม่แบบของ `phs new` แล้ว) เหลือ 3.4 วินาที
  (build 2.5 + รีสตาร์ต 0.9; exe ใหม่ถูก Windows ตรวจครั้งแรก ~1 วินาที) เป้า ≤ 2 วินาทียังไม่ถึงบน Windows: ทางต่อ วัดบน Linux, ข้อ 7 (dylib ต่อหน้า)
- ร้านไผ่ release บน Windows, 8 การเชื่อมต่อพร้อมกัน แต่ละคำขอเปิดการเชื่อมต่อใหม่ (phai-http ยังไม่มี keep-alive):
  หน้าแรก 1,444 คำขอ/วินาที p50 1.8 ms; รายการ 100 สินค้า (19 KB) 1,108/วินาที p50 2.5 ms; ผิด 0; หน่วยความจำ 7 MB ตอนเริ่ม 17 MB หลังวัด
- ไฟล์ static ของ Linux: `raan-phai` 5.6 MB (มี phai-sql ในตัว), `phs` 1.2 MB
- Alpine-Phai (VM): รันได้ หน้าไทยถูก; ครั้งแรก 1 การเชื่อมต่อ /product/7 300/วินาที p50 5.8 ms แต่ต่อมา VM ช้าลงทั้งเครื่อง (curl 50 ครั้งไป PHS 2.4 วินาที, ไป Apache 3.2 วินาที)
  เพราะเครื่องจริงงานหนัก **ตัวเลขบน Linux ยังใช้ไม่ได้ ต้องวัดใหม่ตอนเครื่องว่าง** (`/root/phs-try` ใน VM มี `raan-phai` และ `phs` พร้อม)

**ยังไม่ได้ทำ (ตามลำดับ)**
1. วัดบน Alpine-Phai ใหม่ตอนเครื่องว่าง; ลองหลัง nginx จริง (VM ยังไม่มี nginx: ต้องขอเจ้านายก่อน `apk add`)
2. keep-alive และอัปโหลดลงดิสก์ทีละส่วน: เป็นงานใน phai-http ของ phai-os (ร-ค) บอก session ของ phai-os หรือเจ้านาย ไม่แก้เอง
3. `phs serve` เป็นบริการ (systemd, OpenRC, `/etc/phs/`), ชุดติดตั้ง `.deb` `.apk` `.rpm`, aarch64
4. โปรเจกต์ "เว็บไซต์ไผ่" ใน Studio (Run เรียก `phs dev`) และ `.phs` คำแปลของฟอร์มเป็น `.pht` (ร-ข: แตะ phai-os และ Studio ระวัง session อื่น)
5. session เก็บลง phai-sql (ตอนนี้รีสตาร์ตแล้วทุกคนหลุด), หน้า login ตัวอย่างในร้านไผ่, รัน 24 ชั่วโมงดูหน่วยความจำ
6. เอกสารไทยก่อน, เว็บของ PHS, แล้ว ร2 (`.phf` บนเซิร์ฟเวอร์) และ ร4 (WASM)

## 2026-12-12 (ต่อ): ร3 ส่วนใหญ่ และวัดเทียบ PHP บน DesktopServer (phai-phs's session)

เจ้านาย: "ทำ ร. ต่อๆ ไปเลย" และ "ถ้าจะลองบน linux ให้ลองบน desktopserver ก่อน ที่นี่มี apache อยู่ และ มี php หลายตัว จะได้วัดกันได้"

**มีเพิ่ม**
- `phs pack [DIR] [--target T] [--program F] [--out F]`: `site.phsa` (ustar ของ phai-tar: `phsa.toml`, `site`, `public/`) อ่านกลับทันทีที่เขียน;
  แกะเฉพาะในโฟลเดอร์ใหม่แล้วเปลี่ยนชื่อ ไม่รับ `..`, `/` นำหน้า, `\`, link, ไฟล์นอก `public/`, รุ่นรูปแบบที่ใหม่กว่า
- `phs serve` (apps/phs/src/serve.rs): `/etc/phs/phs.toml` + `/etc/phs/sites/*.toml` (ตัวอ่าน TOML ส่วนที่ใช้: conf.rs)
  เว็บละ process ในนามผู้ใช้ของมัน (ค่าเริ่มต้น `phs` ไม่รันด้วย root), ล่มแล้วเริ่มใหม่ (รอ 1, 2, 4... ถึง 60 วินาทีถ้าล่มซ้ำ),
  `.phsa` ใหม่: รอให้คัดลอกเสร็จ (ขนาดและเวลานิ่ง 2 วินาที) ลองรุ่นใหม่บนพอร์ตของมันเองก่อน ตอบ `/` ต่ำกว่า 500 จึงสลับ ตัวเก่าได้ stop file
  ทำงานที่ค้างให้จบแล้วปิด ตัวใหม่รอพอร์ต (`--bind-wait`); รุ่นที่เปิดไม่ขึ้นถูกจดใน log และรุ่นเดิมทำงานต่อ; เอาตั้งค่าออกคือหยุดเว็บ;
  engine ที่ถูกปิดแรงแล้วเปิดใหม่ เขียน stop file ให้ทุกรุ่นที่ค้างจากรอบก่อน; log ของเว็บผ่าน engine หมุนเมื่อเกิน `log_max_mb`; เขียน `pid` ของแต่ละรุ่น
  เทสต์ทั้งเส้น (apps/phs/tests/serve.rs): สลับรุ่นขณะ 4 ตัวถามตลอด **ตอบ 5,127 (อีกรอบ 1,890) ไม่ได้ตอบ 0**
- `packaging/`: `phs.service` (systemd), `phs.openrc` (OpenRC, supervise-daemon), `phs.toml`, `sites/example.toml`, `nginx-phs.conf`, `apache-phs.conf`,
  `install.sh` (ทุก Linux: ลง /usr/bin/phs, สร้างผู้ใช้ phs, โฟลเดอร์, บริการตามที่เครื่องมี) **ยังไม่ได้ลองบน Linux จริง**
- อัปโหลด (crates/phs/src/upload.rs, RFC 7578): ฟิลด์ข้อความเข้า form (CSRF ของฟอร์ม multipart จึงใช้ได้), ไฟล์ลงดิสก์ชื่อสุ่มใน `$PHS_DATA/.uploads`
  ลบเมื่อจบคำขอถ้าไม่ `save_to`, ชื่อไฟล์ทำให้ปลอดภัย, `--max-body MB`; body ยังอ่านทั้งก้อนก่อน (ขีดของ phai-http) ส่งลงดิสก์ทีละส่วนรอ ร-ค
- session เป็นไฟล์ใน `$PHS_DATA/.sessions` (หรือ `data/.sessions`): รีสตาร์ตหรือสลับรุ่นแล้วไม่หลุด ทั้งสองรุ่นเห็นชุดเดียวกัน
- ตัวหาหน้าจาก URL (Router) ไม่ช้าลงตามจำนวนหน้า; เทสต์ที่เคยพลาดเมื่อเครื่องยุ่ง เปลี่ยนเป็นรอสถานะจริงแทนการเดาเวลา
- docs/start.md (เริ่มต้น ไทยก่อน อังกฤษท้าย), docs/bench.md (วิธีวัดและตัวเลข)
- เทสต์ 79 ตัวผ่าน (phs 25 + เซิร์ฟเวอร์จริง 11, phs-cli 6 + serve 1, phs-compile 36)

**วัดบน DesktopServer** (docs/bench.md): ร้านไผ่หน้าเดียวกันทุกไบต์ (19,049) PHS release เทียบ Apache 2.4 + mod_php 8.4 + OPcache ตามที่ตั้งไว้
PHS **1.5-2.2 เท่า** (เช่น `/products` 32 การเชื่อมต่อ 2,034-2,085 ต่อวินาที เทียบ 927-1,061), p99 ราวครึ่งหนึ่ง ผิด 0 ทั้งสองฝั่ง;
PHS อ่าน phai-sql ทุกคำขอ ขณะที่ PHP อ่าน array ใน OPcache (PHP ได้เปรียบ); PHS ใช้ 18 MB
หน้า PHP อยู่ที่ `D:\DesktopServer\www\phs-bench\` (เพิ่มโฟลเดอร์นี้โฟลเดอร์เดียว ไม่ได้แก้ค่าใดของ Apache/PHP; ลบทิ้งได้)

**รอเจ้านาย**
- วัด PHP 5.6 / 7.4 / 8.2: ต้องสลับ module ของ Apache และรีสตาร์ต (เว็บอื่นของ DesktopServer สะดุดชั่วครู่)
- ให้ PHP อ่าน `.phdb` เดียวกัน: เปิด `extension=pdo_sqlite` ใน php.ini ของ DesktopServer
- ลง nginx บน Alpine-Phai (`apk add nginx`, ดาวน์โหลด) เพื่อลอง FastCGI และ install.sh บน Linux จริง

**ต่อไป**: แพ็กเกจ .deb/.apk/.rpm และ aarch64; keep-alive และอัปโหลดทีละส่วนใน phai-http (บอก session ของ phai-os, ร-ค); โปรเจกต์ "เว็บไซต์ไผ่" ใน Studio และ `.pht` (ร-ข);
รัน 24 ชั่วโมงดูหน่วยความจำ; เว็บของ PHS; ร2

**blueprint ข้อ 5.1 เขียนใหม่ (2026-12-12):** เจ้านาย "เราไม่ได้ เขียนเป็นสัปดาห์ ละ" ตารางรายสัปดาห์เปลี่ยนเป็นงานทีละชิ้นตามระยะ ร
แต่ละชิ้นมีสถานะและสิ่งที่เหลือ (ร1, ร3, เปิดตัว); ข้อ 8 งานถัดไปตามนั้น หัวข้อเก่าใน HANDOFF นี้ที่พูดถึงสัปดาห์เป็นบันทึกของวันนั้น

## 2026-12-12 (ต่อ): แผนความปลอดภัย ป1-ป7 (phai-phs's session)

เจ้านาย: "ฉันเห็น php โดนโจมตี ... php2shell ... อยากให้ phs แข็งแรงกว่า โดยไปตรวจดูใน phai-os ... เพิ่ม security เข้าไปใน blueprint ... hacker ใช้ ai"
- blueprint ข้อ 6.1 (ใหม่) อธิบาย PHP2Shell (CVE-2026-109618/109619, แก้ใน PHP 2026-10-21) จากบทวิเคราะห์ภายนอก และสรุปเป็นห้าบทเรียน
  เทียบว่า PHS ยืนตรงไหน เลือกเครื่องมือจาก phai-os (phai-box, phai-beneath, phai-fuzz, phai-crypto, phai-update, phai-fw, phai-tls, phai-clean)
  แล้ววางระยะ ป1-ป7 พร้อมเกณฑ์เสร็จ ข้อ 5.1 มีตารางสถานะของ ป และข้อ 6 กับข้อ 8 ปรับตามนั้น
- ที่ตรวจในโค้ด: ทุก crate ของ PHS และ phai-http, phai-tar, phai-crypto มี `forbid(unsafe_code)`; header `Server` ส่งแค่ `phs`;
  ช่องที่เจอ: multipart ถูกอ่านลงดิสก์ก่อนตรวจ CSRF; ไฟล์ใน `public/` ใช้ canonicalize แล้วเปิดทีหลัง (มีช่วงให้สลับเป็น link) ทั้งสองข้ออยู่ใน ป1
- เรื่องรุ่น PHP ของเครื่องที่ใช้วัด บอกเจ้านายแล้ว (ไม่จดรายละเอียดของเครื่องไว้ใน repository ที่จะเปิดเป็น public)
- ต่อไป: ป1 แล้ว ป2 (ทำบนเครื่องนี้ได้)

**blueprint ข้อ 3.2 (ใหม่ 2026-12-12): engine ติดตั้งได้ทุก OS** เจ้านาย: "วาง engine จะต้องไปติดตั้งได้ที่ os อื่น ด้วย"
ส่วนที่ผูกกับ OS ย้ายไปอยู่ใน crate `phs-os` ที่เดียว (มี unsafe ได้ที่นี่ที่เดียว และนับให้เห็น) ตารางของ Linux, Windows, macOS, FreeBSD และ Phai OS
บอก build, ติดตั้ง, บริการ, ที่อยู่ไฟล์, ผู้ใช้, กำแพง (ป3), การเปิดไฟล์ใต้โฟลเดอร์, ค่าสุ่ม, เว็บเซิร์ฟเวอร์ข้างหน้า และ firewall ของแต่ละ OS
มี "ถ้า..." ของแต่ละ OS และ `.phsa` หลาย OS วางระยะ อ1-อ5 (เสนอให้ทำ อ1 กับ อ2 Windows ก่อน) ข้อ 1 เพิ่มคำตัดสินที่ 10 (ความปลอดภัย) และ 11 (ทุก OS)

**blueprint ข้อ 3.3 (ใหม่ 2026-12-12): ทุกอย่างที่ PHP มี** เจ้านาย: "ตรวจดู ใน folder php ... เราต้องทำได้ เหมือนๆ เขา และมากกว่าคือ security และความเร็วมาเป็นอันดับ 1"
ตรวจ D:\DesktopServer\php84 (92 MB: โปรแกรม 5, DLL 20, ext 37 เปิดอยู่ 11, โมดูล 40) เทียบทีละตัวกับของไผ่ที่มีแล้ว
(phai-data มีตัวต่อ MySQL และ PostgreSQL, phai-zip ใน phai-office, phai-image, phai-xml, phai-json, phai-crypto, phai-mail, phai-directory)
ตัดสินไม่ทำ: mod_php, ffi, com_dotnet, eval, unserialize, include ตอนรัน, FTP พร้อมแผนความเร็ว (keep-alive ก่อน) และระยะ ล1-ล10 (ล1 MySQL/PostgreSQL ก่อน เพราะบัญชีไผ่ใช้)
ข้อ 1 เพิ่มคำตัดสินที่ 12

**blueprint ข้อ 3.4 และ 3.5 (ใหม่ 2026-12-12)** เจ้านาย: "lib ต่างๆ ต้อง support กับ phai family มาก่อน", "release version อะไรดี", "ต้องมี logo ด้วย ... ชื่อภาษาไทยและอังกฤษ"
- 3.4: ตรวจทุก repository ใน D:\Project.Rust ว่าใครใช้ PHP ทำอะไร: Phai Desk `PHP_Server` 174 ไฟล์ (PDO MySQL 450 จุด, preg ~160, curl_multi, openssl_sign, mail, zip)
  เป็นผู้ใช้รายใหญ่สุด; กระดานชุมชนคนรัก Rust (phai-studio site/board.php) ย้ายได้ก่อนด้วยของที่มีแล้ว; ลำดับ ล ใหม่: ล1 MySQL, ล4, ล9, ล2, ล7, ล5
- 3.5: ชื่อ ภาษาไผ่ · PHS (Phai Hypertext Server) ตามที่ตัดสินแล้ว; logo ร่าง `docs/brand/phs-mark.svg` (`<?` ที่ลำไผ่เป็นขา สีสนิม, ภาพเทียบ `phs-mark-preview.png`
  วาดด้วย Edge headless เพราะ phai-icon ของ Studio รับแค่ไอคอนสีเดียว: logo สีของครอบครัวก็ไม่ผ่าน = งานของ Studio); เลขรุ่นเสนอ v0.1.0-preview.1 ตอนนี้ (ยังไม่ tag: รอเจ้านาย),
  v0.1.0 เมื่อ ป1-ป4 + อ2 + ล1 + กระดานชุมชนรันจริง, v1.0.0 เมื่อบัญชีไผ่และ Phai Desk รันบน PHS; ใส่เป็น ร-ฉ ในข้อ 2 รอเจ้านาย

**logo ร่างที่ 2 (2026-12-12)** เจ้านาย: "ใช้ สัญลักษณ์ pi ได้ไหม", "ขีดบน ... อยากได้เป็นไม้ไผ่เสมือนจริง": `docs/brand/phs-pi.svg` (π, คานบนเป็นลำไผ่ไล่เงา มีข้อ
ปลายตัด ใบ; ขาสีสนิม; ไม่มีวงล้อมเพื่อห่างจาก logo π ของ Pi Network ที่จดไว้ในหมวดซอฟต์แวร์) ภาพ `phs-pi-preview.png` (Edge headless) รอเจ้านายเลือก

**ฐานข้อมูลของ PHS = phai-data (คำตัดสินที่ 14, 2026-12-12)** เจ้านาย: "เรื่อง database เรามี phai database studio อยู่แล้ว ใช้ได้เลย connect ได้ทุกอย่าง"
blueprint ข้อ 3.3 ล1 เขียนใหม่: `phs::db` บน `phai_data::Connection` (MySQL/MariaDB, PostgreSQL, SQL Server, Firebird, MongoDB, Redis, phai-sql, ผ่าน SSH; `execute` รับ params)
สิ่งที่ต้องเพิ่มในบ้านแม่: ค้างการเชื่อมต่อต่อ thread (วันนี้เปิด-ปิดทุกครั้ง) และเลิกพึ่ง crate นอก (native-tls = OpenSSL บน Linux ทำให้ไฟล์ static ไม่ได้; phai-crypto ยังขาด SHA-1, PBKDF2)

## 2026-12-12 (ต่อ): ป1 ทำจริง (phai-phs's session)

เจ้านาย: "เริ่มทำ เลยค่อยๆ ไล่ๆ ไปทีละ ป limit 5 ชม. ดูด้วย"

commit ทีละขั้น ทุกขั้นมีเทสต์ (รายละเอียดใน docs/blueprint.md 6.1 ป1 "ทำแล้ว"):
- `dbc24bc` ป1ก ตรวจหัวก่อน body, multipart ไม่เขียนไฟล์ก่อน `_csrf` ถูก (`secure::check_origin`, `upload::parse_gated`)
- `b2dc653` ป1ข CSP มี nonce (compiler ใส่ใน `<script>` ทุกตัว: `Node::Nonce`, `req.nonce_attr()`), Permissions-Policy, HSTS, `req.set_header`
- `8e89b16` ป1ค `secure::private_dir/private_file` (0700/0600), `secure::is_within`, ข้อมูลใต้ `public/` ไม่เริ่ม
- `fddc8e0` ป1ง `phs audit` (`apps/phs/src/audit.rs`), `phs check` ไม่ผ่านเมื่อมี error, `phs new` ใส่ `#![forbid(unsafe_code)]`
- `69b8f2a` ป1จ `files::public_file` คืนไฟล์ที่เปิดแล้ว บน Linux ผ่าน phai-beneath (dependency เฉพาะ Linux)
- `f892b54` ป1ฉ cookie `__Host-` เมื่อ HTTPS
- เทสต์: phs 27 + เซิร์ฟเวอร์จริง 14, phs-cli 10 + 1, phs-compile 37 ผ่านบน Windows; phs 29 + เซิร์ฟเวอร์ 13 ผ่านบน Alpine-Phai (เปิด VM เองแล้วปิดแล้ว)
- ร้านไผ่ build ใหม่ (`_page.rs` มี nonce), ดูหน้าจริงแล้ว: nonce ใน CSP ตรงกับใน `<script>`

ต่อไป: ป1 ข้อสุดท้าย (เชื่อ `X-Forwarded-Proto` เฉพาะจาก proxy ที่ตั้งไว้) แล้ว ป2 fuzz

## 2026-12-12 (ต่อ): คู่มือภาษาไผ่ (manual/)

เจ้านาย: "แล้วอย่างนี้ มันต้องมี help ไหม?" แล้ว "จัดเลย", "เขียนใน style help ของ phai studio นะ",
"พวกการต่อ database อะไรพวกนี้ด้วย โดยเน้นไปที่ Phai SQL นะ ขึ้นก่อนเป็นอันดับแรก"

- `manual/` เป็นเว็บภาษาไผ่ (`cd manual && phs dev`) หน้าตาตามคู่มือของ Phai Studio: ยก `help.css` และ `help.js` มาจาก
  phai-studio `docs/help/` (เมนูข้างพับได้ ค้นหาได้ กล่อง "ลองทำ"); เมนูและหน้าก่อน/ถัดไปอยู่ใน `manual/src/site.rs` (`MENU`)
- หน้าแรก, ภาษาไผ่คืออะไร, ติดตั้ง (บอกตรง ๆ ว่ารุ่นทดลองต้อง build `phs` จากต้นฉบับ วาง phai-phs, phai-os, phai-sql ข้างกัน),
  ร้านแรก ทีละขั้น, ต่อฐานข้อมูล (Phai SQL ก่อน; MySQL/PostgreSQL บอกว่ายังทำอยู่ผ่าน phai-data ล1)
- เจ้านาย: "ไม่ต้อง เอาภาษาอื่นมาเปรียบเทียบ อ่าน blueprint แล้วหรือยัง" (blueprint 373, ข้อ 7 ที่ 553): README, คู่มือ และ docs/start.md
  ไม่เอ่ยชื่อภาษาหรือผลิตภัณฑ์อื่นเพื่อเทียบ ตัดหน้า "มาจาก PHP" และส่วนเทียบ Go/TypeScript ออก README มีแต่ตัวเลขของ PHS
  แล้วเจ้านายบอกต่อ: "Rust บนเว็บ ง่ายแบบ PHP << เอามาเปรียบเทียบความเร็วได้ แต่ข้อความนี้ ไม่เอา จะนำเสนอสไตล์เรา"
  จึงใส่ตารางเทียบความเร็วกลับเข้า README (และหนึ่งบรรทัดในหน้า "ภาษาไผ่คืออะไร") ส่วนคำโปรยเป็น
  **"เร็วแบบ Rust · แข็งแรงและเบาแบบไผ่"** (*Rust-fast. Bamboo-light.*) กับ "เวลาตอบกลาง 2-8 ms ต่อหน้า · RAM 18 MB · ไฟล์เดียว";
  blueprint 373 และข้อ 7 จดข้อยกเว้นนี้ไว้ หน้า "มาจาก PHP" และส่วนเทียบ Go/TypeScript ยังไม่กลับ
- โค้ดในหน้าร้านแรกและหน้าฐานข้อมูล `include_str!` จากเว็บจริง `manual/examples/shop` และ `shop-db`: build ผ่าน,
  รันแล้วตรวจ: หน้า 200, สั่งซื้อ 303 แล้วเห็นผล, qty ผิด 422 พร้อมข้อความ, ไม่มี token 403, ไม่มีสินค้า 404,
  shop-db บันทึกใบสั่งลง `data/shop.phdb` และ `phs audit` ผ่าน
- ตรวจในเบราว์เซอร์ (1280x800 และมือถือ): ทุกหน้า 200, เมนูชี้หน้าปัจจุบัน, ก่อน/ถัดไปถูก, ไม่มี error ใน console
- ยังไม่มี: ภาษาอังกฤษ, หน้าภาษา (แท็กละเอียด), ฟังก์ชันทุกตัวหน้าละตัว, ความปลอดภัย, ขึ้นเว็บจริงละเอียด,
  `phs help` ที่เปิดคู่มือบนเครื่อง, เทสต์ที่ build ตัวอย่างในคู่มืออัตโนมัติ
- ข้อสังเกตถึง phai-sql (ไม่ได้แก้ที่นั่น): `Value` ไม่มีตัวอ่านค่า (`as_i64`, `as_text`...) หน้าเว็บจึงต้องเขียน closure แปลงเอง

## 2026-12-12 (ต่อ): ป1ช ถึง ป7, GitHub, logo (phai-phs's session)

เจ้านาย: "และทำตาม ป อื่นๆ ไปเรื่อยๆ ให้จบ", "และผูก github ที่นี่ และ ยังมี icon ที่ gemini ออกแบบมาให้ด้วย"

- `d348ba4` ป1ช `X-Forwarded-Proto` เชื่อเฉพาะจาก proxy ที่ตั้งไว้ (`trust_proxy`), FastCGI ใช้ param `HTTPS` เท่านั้น
- `1e63c1f` logo ของเจ้านายจาก Gemini ใน `docs/brand/logo/` (3D, 2D, ขาวดำ; SVG ตรวจแล้วไม่มี script/ลิงก์) README แสดง 2D;
  `phs-logos.zip` ที่เจ้านายวางไว้ยังอยู่ที่รากและไม่ได้ commit
- remote `origin` = https://github.com/kirati-ai/phai-phs.git (private, ว่าง) **ยังไม่ push**
- `cda6c1b` ป2 `apps/phs-fuzz` + ชุดโจมตี; แก้ชื่อ header/framing จากหน้า และ open redirect `/\t/evil`
- `c332d9f` ป4 ลงนาม `.phsa`; `ef57a90` ป3 กำแพง (+ 503 ตอนคิวเต็มไม่หายเป็น reset);
  `e5435e3` ป5 + log การปฏิเสธ; `52bd444` `phs serve status`, `phs firewall`; `05e4741` ป7 SECURITY.md, docs/release.md
- เทสต์บน Windows: phs 36 + เซิร์ฟเวอร์ 18, phs-cli 14 + serve 1 (รวมรุ่นที่ลงนาม/ไม่ลงนาม/ถูกแก้), phs-compile 37, phs-fuzz 5 ผ่านทั้งหมด;
  บน Alpine-Phai: กำแพง 1 + lib 32 ผ่าน (เปิด VM เองแล้วปิดแล้ว)

**ขอ phai-os (ไม่ได้แก้ที่นั่น: ไม่ใช่ repository ของเรา):**
- phai-box: rlimit (หน่วยความจำ, จำนวน process) ให้กำแพงของเว็บใช้
- phai-http: ตรวจชื่อ header ตอนเขียนคำตอบ (วันนี้ตรวจแค่ค่า; PHS กรองเองแล้วใน `out::clean_fields`) และ keep-alive

**รอเจ้านาย:** push ขึ้น GitHub; เวลาที่สัญญาใน SECURITY.md; เปิด private vulnerability reporting; บล็อกอัตโนมัติเปิดเป็นค่าเริ่มต้นไหม;
ไม่มีกุญแจแล้วยังรับ `.phsa` ที่ไม่ลงนาม (ข้อเสนอวันนี้) หรือให้เข้มเสมอ

ต่อไป: fuzz 2 ชั่วโมงต่อตัวตอนเครื่องว่าง, ล1ก/ล1ข (phai-data), อ1/อ2

## เริ่มตรงนี้ หลังโควตา 5 ชั่วโมง reset (เจ้านาย 2026-12-12: "จดไว้ใน handoff เริ่มเขียนทีละขั้น หลัง reset")

แผนครบใน docs/blueprint.md แล้ว (3.2 ทุก OS, 3.3 ทุกอย่างที่ PHP มี, 3.4 ครอบครัวก่อน, 3.5 ชื่อ/logo/รุ่น/กฎหมาย, 6.1 ความปลอดภัย)
ทุก commit อยู่ในเครื่อง ยังไม่ push; `Cargo.lock` มีการแก้ค้างจากก่อนหน้า (ดูก่อน commit)

**ลำดับที่จะเขียนโค้ด ทีละขั้น** แต่ละขั้นต้องมีเทสต์ commit แยก และจด HANDOFF
1. **ป1 ปิดช่องที่รู้แล้ว:**
   - ตรวจ Sec-Fetch-Site และ Origin ก่อนอ่าน body ของ multipart
   - เปิดไฟล์ใน `public/` ผ่าน phai-beneath บน Linux
   - สิทธิ์ไฟล์ 0600/0700 และห้ามให้ `$PHS_DATA` อยู่ใต้ `public/`
   - เพิ่ม header CSP, HSTS (เมื่อเป็น HTTPS) และ Permissions-Policy, cookie แบบ `__Host-`
   - `phs audit` (forbid unsafe, `static`/`thread_local` ใน `.rs` ของเว็บ, SQL ที่ต่อจากสตริง, จุดที่ปิดค่าปลอดภัย)
2. **ป2 fuzz:** ใช้ phai-fuzz เป็น library กับตัวอ่าน HTTP, FastCGI, multipart, cookie, ฟอร์ม, path, phs-compile, การแกะ `.phsa`, TOML
   และชุดโจมตีที่รู้จักทำเป็นเทสต์
3. **ล1ก `phs::db` บน phai-data:** ทดสอบกับ phai-sql server ที่ `127.0.0.1:3307` ห้ามแตะ MySQL ของ DesktopServer
   **ล1ข** ค้างการเชื่อมต่อต่อ thread ใน phai-data ทำในบ้านแม่ด้วย `git add` ทีละชื่อ และจดใน HANDOFF ของ Studio
4. **อ1 `phs-os`** แล้ว **อ2 Windows service**
5. **ย้ายกระดานชุมชนคนรัก Rust** (phai-studio `site/board.php`): บอกเจ้านายหรือ session ของ phai-studio ก่อน
6. **ขอ keep-alive ใน phai-http** จาก session ของ phai-os แล้ววัดใหม่บน Linux

**รอเจ้านาย:**
- logo: ภาพจาก Gemini (prompt อยู่ที่ `docs/brand/prompt-gemini.md`; ร่างที่ 3 คือ `docs/brand/phs-pi.svg`)
- tag `v0.1.0-preview.1`
- คำโปรย "ภาษาไผ่ เขียนด้วยรัสต์" ในที่ทางการ
- สลับ PHP ใน DesktopServer เพื่อวัด, เปิด pdo_sqlite, ลง nginx บน Alpine
- งานดูแลเครื่องที่ใช้วัด (บอกเจ้านายแล้ว)

**ก่อนเริ่มทุกครั้ง:** รัน `phai-studio.exe check D:\Project.Rust\Phai.phw` (รอบล่าสุดเจอ 9 เรื่อง ไม่มีของ phai-phs) แล้วรัน `cargo test --offline` (รอบล่าสุดผ่าน 79 ตัว)

## 2026-12-12 (ต่อ): `phs export` และคู่มือเป็น html (phai-phs's session)

เจ้านาย: "manual อยากได้เป้น html จะได้ไหม" ทำเป็นคำสั่งของ PHS เอง ทุกเว็บใช้ได้ ไม่ใช่สคริปต์ของคู่มือ:
`phs export [DIR] [--out OUT]` (ค่าเริ่มต้น `DIR/html`) build, รันเว็บที่พอร์ตว่างโดยไม่เปิด dev (ไม่มีสคริปต์ /__phs/dev.js),
ขอทุกหน้าที่ไม่มีส่วน `[ชื่อ]` เขียนเป็น `.html` คัดลอก public/ แล้วเปลี่ยนลิงก์ของเว็บเอง (`/start`, `/help.css`) เป็นแบบ relative
ตามความลึกของไฟล์ ตัด `?query` ทิ้ง เก็บ `#ที่` ไว้ ตัด `nonce="..."` ออก (ไฟล์บนดิสก์ไม่มี CSP และ nonce เปลี่ยนทุกครั้งจะทำให้ทุก export เป็นการแก้)
หน้าที่ไม่ตอบ 200 ข้ามพร้อมบอกชื่อ; `--out` ห้ามอยู่ใน pages/ parts/ layouts/ src/ public/; ข้าม symlink ตอนคัดลอก
เทสต์ `export_tests::links_become_relative_files` (16 เทสต์ของ phs-cli ผ่าน) ส่งออกคู่มือได้ 5 หน้า + 3 ไฟล์ที่ `manual/html/`
เปิดจากดิสก์ใน browser pane แล้ว หน้าตาและ CSS ครบ ต้อง export ใหม่ทุกครั้งที่แก้คู่มือ (`cd manual && phs export`)

## 2026-12-12 (ต่อ): แก้ตามการตรวจโค้ดด้านความปลอดภัย (phai-phs's session)

เจ้านาย: "Fix them now". รายงานการตรวจอยู่ที่ `code_security_audit.md` บนเครื่องนี้เท่านั้น (อยู่ใน .gitignore: มีวิธีเข้า ห้าม commit, ห้าม push)
ที่แก้ (ทุกข้อมีเทสต์):
- **escape ใน `<script>`:** `esc::json_string` ทำ backtick, `$`, `/` เป็น `\uXXXX` ด้วย; ตัว compile รู้จัก regex ของ JavaScript
  (ไม่ยอมค่าใน regex), comment บรรทัดจบที่ `\r` U+2028 U+2029 ด้วย, `<!--` ใน `<script>` ไม่ยอม build; ค่าใน `srcset`/`imagesrcset` และ `<base href>` ไม่ยอม build
- **เลขสุ่ม:** `secure::random` ใช้ `phai_sys::random::fill` ของ phai-os (getrandom, RtlGenRandom) ไม่มีตัวแทนที่เดาได้ kernel ไม่ให้: panic
- **`Reply::file`:** ใต้โฟลเดอร์ของเว็บเท่านั้น ผ่าน `files::public_file` (openat2 beneath บน Linux) ไม่ใช่: 404 และบันทึก;
  ใหม่ `Reply::data_file` (ใต้ $PHS_DATA) และ `Reply::file_anywhere` (ตั้งใจ, `phs audit` เตือน); คำตอบ html ที่ไม่มี header ความปลอดภัยได้ของหน้า + CSP
- **รหัสผ่าน:** นับตาม ชื่อ+ที่อยู่ และ ที่อยู่ (สูงสุด 15 นาที) ชื่อจากทุกที่รวมกันไม่เกิน 2 วินาที (`Backoff::failed_up_to`) ไม่มีที่อยู่: ไม่ทำกุญแจ ip ร่วม;
  `login_ok` ไม่ล้างตัวนับของที่อยู่
- **session เต็ม:** ทิ้ง 1 ใน 10 ทีเดียว (ทั้งในหน่วยความจำและในโฟลเดอร์) แทนทีละตัว; `get` เปิดอ่านอย่างเดียว; rename บน Windows ลองซ้ำ 3 ครั้ง
- **`phs serve`:** ไม่ตาม symlink ตอน chown (lchown, ต้องเป็นโฟลเดอร์จริง); มีโฟลเดอร์ keys แล้วแม้กุญแจอ่านไม่ได้ก็ไม่รับรุ่นที่ไม่ลงนาม;
  ใหม่ `phs serve stop` (ไฟล์ `<state>/stop`) ให้ทุกเว็บตอบที่ค้างให้จบก่อนหยุด ใช้ใน `ExecStop` ของ systemd และ `stop_pre` ของ OpenRC
  (ไม่ตั้ง signal handler เพราะต้องใช้ unsafe) เรื่อง supplementary groups: std ของ Rust เรียก setgroups(0) ให้เมื่อไม่ตั้ง groups (จากความจำ ยังไม่ได้ยืนยันด้วยการรัน)
- **ตัว compile:** `tags::find_end` รู้จัก char literal (`'"'`), `/* */` และ raw string; หน้าเรียก `open_db` ไม่ได้;
  `site::write` ลบ `*_page.rs`/`*_part.rs` ที่ phs เขียนแต่หน้าหรือ part ของมันหายไปแล้ว (ไฟล์ที่ไม่มีหัว "Written by phs" ไม่แตะ)
- **`phs audit`:** อ่านทีละคำสั่ง (`;` `{` `}`) ไม่ใช่ทีละบรรทัด; `phs-audit: ok` ต้องมีเหตุผลตามหลัง
- **FastCGI:** เวลารอคำขอถัดไปบนการเชื่อมต่อเดิมไม่นับเป็นเวลาของหน้า; `phs new` ไม่ใช้ `Box::leak`

ผล: `cargo test --offline --workspace` ผ่านทั้งหมด (phs 39+18, phs-compile 39, phs-cli 18 + serve 1 รวมขั้น `phs serve stop`), `phs audit` ของ 4 เว็บตัวอย่างผ่าน, build ใหม่ทุกเว็บตัวอย่างแล้ว
ยังเหลือ (ของ phai-os ไม่แก้ที่นี่): keep-alive ใน phai-http และ multipart แบบ stream: บอก session ของ phai-os

## 2026-12-12 (ต่อ): phai-phs build ได้จาก clone เดียว (phai-phs's session)

เจ้านาย: "Yes, copy them in" และ "ถ้าแก้ไขที่ phai-os จะมาที่นี่โดยอัตโนมัติ ก็ใช้ได้เลย"
- crate ของ phai-os 7 ตัวที่ phs ใช้ (phai-http, phai-crypto, phai-sys, phai-beneath, phai-box, phai-tar, phai-fw) คัดมาไว้ที่ `crates/` จาก phai-os `07d1c9d`
  ที่มาและวิธีดึงของใหม่: `crates/FROM-PHAI-OS.md`; ที่ต่างจาก phai-os มีจุดเดียว: เทสต์ firewall.conf ของ CD ของ phai-os ใน phai-fw
- `apps/phs-fuzz` เป็น workspace ของตัวเอง (ยังต้องมี phai-fuzz ของ phai-os ข้างๆ) ออกจาก workspace หลัก
- `.gitattributes`: testdata ไม่ถูกแปลงเป็น CRLF (clone บน Windows ทำเทสต์ ECDH ของ phai-crypto พัง)
- เมื่อ phai-os ขยับ: `cargo test` ล้มที่ `apps/phs/tests/from_phai_os.rs` พร้อมบอกชื่อ crate แล้วรัน `sh crates/from-phai-os.sh`
- ยืนยันแล้ว: clone ใหม่ไว้ใน scratchpad โดยไม่มี phai-os ข้างๆ `cargo test --offline --workspace` ผ่านทั้งหมด

## 2026-12-12 (ต่อ): ตามที่ Opus บนเว็บอ่าน docs (phai-phs's session)

เจ้านายเอา docs ให้ Opus บนเว็บอ่าน ตรวจทุกข้อกับไฟล์จริงแล้ว ที่จริงแก้แล้ว:
- **ค่ากลาง URL** (`href="/search?q=<?= q ?>"`) ได้แค่ HTML escape จึงแทรก parameter ได้ (`a&admin=1`): ใหม่ `Place::UrlPart` / `out.url_part`
  percent-encode ทุกตัวยกเว้น unreserved ของ RFC 3986 (เทสต์ `a_url_part_cannot_add_parameters`, html และ page) ต้น attribute ยังเป็น `Url` เหมือนเดิม
- **ตัวเลขความเร็ว** ใน blueprint และ README ติดป้าย "เบื้องต้น" (ตัววัดเก่า เครื่องไม่ว่าง) จนกว่าวัดใหม่
- **"ไม่มี crate นอก"** เขียนให้ตรง: แกนของ PHS 0 ตัว (Cargo.lock) เว็บที่ใช้ phai-sql ได้ของ phai-sql มา 124 ตัว, phai-data ทยอยถอด (ล1ค)
- **TLS ในตัว** ยังไม่แนะนำจนกว่าคนนอกตรวจ; **รหัสผ่าน** ล4 ไป argon2id (ร่างแผน เจ้านายแก้ได้)
- **ตาราง ป1-ป7** แยกช่อง "ผ่านเกณฑ์" ออกจาก "โค้ดมีแล้ว": ผ่านจริงแค่ ป4
- **ขัดกันเอง:** phs.md "7 แท็ก", `_page.rs` เขียนโดย `phs build` (Studio เรียกตัวเดียวกัน), คำโปรยเก่าใน 5.2, `let` บนสุดของหน้าที่ layout เห็น
  (phs.md ข้อ 7, start.md; ลองแล้ว: ไม่ตั้ง title ก็ build ไม่ผ่านโดยชี้บรรทัดใน layout), PHP2Shell: ห้ามอ้าง CVE จนกว่าตรวจกับประกาศของ PHP
ที่ยังเป็นข้อเสนอ (เจ้านายตัดสิน): keep-alive ใน phai-http (ตอนนี้ phai-http อยู่ใน crates/ แล้ว ทำที่นี่ได้แล้วส่งกลับ phai-os) แล้ววัดใหม่;
`phs dev` แก้แค่ HTML ไม่ต้อง build (อ่านส่วนคงที่จากไฟล์ข้างๆ); v0.1.0 แคบลงเหลือ Linux + keep-alive + วัดใหม่ + กระดานชุมชน

## 2026-12-12 (ต่อ): keep-alive (phai-phs's session)

เจ้านาย: "Yes, keep-alive" (ข้อเสนอของ Opus: ทำก่อนเรื่องอื่น)
- **phai-http:** `Response::head_framed_kept(now, framing, keep)` ไม่ใส่ `Connection: close` เมื่อถือไว้ (body แบบ Close ไม่ถือเสมอ)
  เป็นการแก้ในสำเนาของเรา ต้องส่งกลับ phai-os (บอก session ของ phai-os); `from_phai_os.rs` และ `from-phai-os.sh` ยกเว้นไฟล์นี้จนกว่า phai-os มี
- **server.rs `handle`:** วนตอบบนการเชื่อมต่อเดิม; ถือเมื่อ HTTP/1.1 ไม่มี `Connection: close`, ยังไม่ถึง `keep_alive_requests` (1,000),
  ไม่ `crowded` (คนรอมากกว่า thread ว่าง), ไม่กำลังหยุด; รอคำขอถัดไปไม่เกิน `keep_alive` (5 วินาที, `--keep-alive 0` ปิด) ดูทุก 50 ms
  ระหว่างรอไม่นับเป็นเวลาของหน้า; ทุกคำขอเพิ่มกินโควตาต่อวินาทีของที่อยู่ (`Ticket::again`) เหมือนเชื่อมต่อใหม่; หน้าที่ watcher ตัดทิ้งแล้วปิดเสมอ
- **เทสต์ใหม่ 4 ตัว** ใน `crates/phs/tests/server.rs`: หลายคำขอ/pipelined/หลัง body/หน้าใหญ่/close/HTTP 1.0, ขีด 3 คำขอ/รอเงียบ 1 วินาที/ปิด,
  thread เดียวคนเงียบไม่กันคนอื่น, rate ไม่หลุด
- **`phs bench --keep`** ถือการเชื่อมต่อแบบเบราว์เซอร์; `PHS_BENCH_DEBUG=1` บอกความผิดครั้งแรก
- **ผล (PHS อย่างเดียว, เครื่องไม่ว่าง):** `/` 12,000-30,000 คำขอ/วินาที, `/products` 7,700-15,500 เทียบ ~2,000 แบบปิดทุกคำขอ (docs/bench.md)
  ยังไม่เทียบ Apache แบบ keep-alive: รอบหน้าวัดทั้งสองฝั่งตอนเครื่องว่าง รอ TIME_WAIT ต่ำก่อนทุกรอบ

**phai-phs-v2 (ของ Gemini, เจ้านาย: "แค่ดู ไม่แก้ไขอะไร"):** แก้จาก 3695aec 18 ไฟล์ ไม่ได้ commit ไม่มีเทสต์ใหม่เลย และเทสต์เดิม 1 ตัวล้ม
(`a_value_written_makes_later_text_not_the_start`) ลองหน้าเสี่ยงด้วย phs ของมันแล้ว ปิดได้จริง 3 ช่องที่ main ยังเปิดอยู่ (`<script src="<?= ?>">`,
regex หลัง `return`, template `${...}` ซ้อน) และรายงานของมันชี้อีกหลายเรื่องที่ main ยังต้องตรวจ (ที่อยู่จริงหลัง proxy กับ backoff,
ความยาวรหัสผ่าน, CSRF token ไปกับ form action ภายนอก) ยังไม่ได้ยกเข้ามา รอเจ้านาย


## 2026-12-12 (ต่อ): แก้ตามรายงาน v2 และ v3 ของ Gemini (phai-phs's session)

เจ้านายให้ Gemini ตรวจในสำเนา `phai-phs-v2` (ไม่แตะ ไม่ commit ที่นั่น) แล้วสั่ง "อ่าน v2 และ v3 แก้ไข แล้วแก้ไขไปในชั้นเดียวกันเลย":
ทุกข้อตรวจกับโค้ดของ main ก่อน ข้อที่จริงแก้ใน main ด้วยเทสต์ที่ล้มก่อนแก้ (ยกโค้ดของ Gemini มาปรับเมื่อมี) และช่องใน crates ของ
phai-os แก้ในสำเนาของเรา (crates/FROM-PHAI-OS.md บอกรายการ ต้องส่งกลับ phai-os)

- **ตัว compile:** JS ใน `<script>`: regex หลัง `return`/`if (...)`, template `${}` ซ้อน, `++ /`, comment หลัง keyword, สตริงขึ้นบรรทัดใหม่,
  `-->` ต้นบรรทัด; ค่าใน `<script src>`; comment จบตามเบราว์เซอร์ (`--!>`, `<!-->`); ข้อความใน svg/math; ค่าใน `javascript:` URL;
  entity ใน action/method/http-equiv; `<div/>`; ฟอร์ม post ที่ action เป็นค่า: `out.form_action` + `csrf_for_action` (token ไม่ไปเว็บอื่น),
  `formaction` เป็นค่า: `out.local_url`; address ชนกัน (`shop.phs` กับ `shop/index.phs`) build ไม่ผ่าน; `br"..."` และ comment ซ้อนใน tags.rs
- **phs audit:** forbid(unsafe) ในโค้ดจริงเท่านั้น, `phs-audit: ok` ต้องอยู่บรรทัดของมันเอง, `br"`, `Command as X`, SQL ต่อด้วย `+`/`push_str`,
  Rust ในแท็กของ `.phs` ถูกตรวจด้วย, `<?raw` ต้องมีเหตุผล
- **runtime:** IP จริงหลัง proxy จาก X-Forwarded-For ของ proxy ที่เชื่อเท่านั้น (ทุกคำขอผ่าน Door, FastCGI ด้วย); thread กับ watch ไม่เขียน
  พร้อมกัน (Slot เป็น AtomicU64 + CAS); `max_per_ip 0` ไม่ปิด rate; IPv6 นับต่อ /64; รหัสผ่านยาวสุด 4096; `Reply::file` ไม่ส่งไฟล์ภายใน;
  หน้า panic แล้วเปิด db ใหม่; thread ทดแทนมีเพดาน; CSRF ใหม่เมื่อ renew_session; session เกิน 64 KiB/เขียนไม่ครบไม่รับ; CSV ช่องว่างนำ;
  โฟลเดอร์อัปโหลดของ process เอง
- **phs serve:** `.phsa` ชื่อซ้ำไม่รับ; แพ็กเกจต้องชื่อตรงกับเว็บ (`package`); รุ่นเก่ากว่าไม่รับ จำไว้ใน `<state>/run/<site>/.built` ข้ามการ
  restart (`allow_rollback`); โฟลเดอร์เหนือ data ต้องเป็นของ root; version ถึงนาโนวินาที; log 0600 (ค่าใหม่ดู packaging/sites/example.toml)
- **phai-http / phai-crypto / phai-box / phai-beneath:** ดู crates/FROM-PHAI-OS.md

**ยังไม่ทำ:** multipart แบบไหล (body ยังอยู่ใน RAM ไม่เกิน `--max-body`); ล้างความลับใน RAM แบบแน่นอน (phai-crypto ห้าม unsafe: เป็นการตัดสินใจ
ของเจ้านาย); ส่วน Linux (seccomp, landlock, โฟลเดอร์ของ root) compile ผ่านแต่ยังไม่รันบน Alpine-Phai; สลับลิงก์ระหว่างสองครั้งที่ดู
(phai-beneath นอก Linux); netlink ใน seccomp ต้องลอง getaddrinfo บน phai-os; สถานะเกิน 999 ใน phai-http

## 2026-12-12 (ต่อ): ส่วนที่เหลือของรอบ v2/v3 ทำแล้ว (phai-phs's session)

เจ้านาย: "แล้วทำไมไม่ทำ" ถึงรายการ "ยังไม่ทำ" ข้างบน ทั้งหมดทำแล้ว:
- อัปโหลดแบบไหล: ไฟล์อ่านจาก socket ทีละ 64 KiB ลงดิสก์ทันที (HTTP ทั้ง Content-Length และ chunked, FastCGI STDIN); ไฟล์ก่อน token รอใน
  ไฟล์ชั่วคราว ลบทิ้งถ้า token ผิดหรือไม่มา; `--max-upload` / `max_upload` (64 MiB, 0 = ไม่รับ); เวลาอ่าน body ไม่นับใน page_limit แต่ต้องได้
  ความเร็วขั้นต่ำ (`body_grace` + ที่ได้แล้ว / `min_body_rate`); ดิสก์เขียนไม่ได้ตอบ 500 ไม่เหลือไฟล์; token ถูกที่มาหลังไฟล์ตอนนี้รับ
- phai-crypto ล้างความลับจริง: `wipe` (write_volatile) ฟังก์ชันเดียวที่ `allow(unsafe_code)` ใต้ `deny(unsafe_code)`
- phai-beneath บน Windows: ถือโฟลเดอร์ไว้แล้วถามที่อยู่จริง (GetFinalPathNameByHandleW): junction ที่สลับเข้ามาระหว่างนั้นถูกปฏิเสธ
- phai-http: สถานะนอก 100-599 ส่งเป็น 500; ตัว compile: เฉพาะฟอร์ม post จำว่า action ไปเว็บอื่น
- **บน Alpine-Phai (เปิด VM เองแล้วปิดแล้ว):** phai-box 7 (เพิ่ม `the_network_still_finds_names_without_netlink`: netlink EPERM, getaddrinfo
  ยังหาชื่อได้), `phai-box-try` ปฏิเสธครบ 11 ทาง, phai-beneath 4, phai-crypto 51, phs 58 + server 34 + wall 1, phs-cli 25 (รวม
  `data_folder_only_under_roots_folders`) ผ่านทั้งหมด; เทสต์ `serve` ครบวงจรต้องมี cargo บนเครื่อง จึงรันบน Windows (ผ่าน)
- ยังเหลือตามธรรมชาติ (เขียนใน doc ของ crate): hard link ออกนอก root (RESOLVE_BENEATH ก็ไม่กัน), ตัวแปรชั่วคราวของเลขใหญ่ใน ed25519/ecdsa;
  การแก้ใน crates ของ phai-os ทั้งหมดต้องส่งกลับให้ session ของ phai-os (crates/FROM-PHAI-OS.md)

## 2026-12-12 (ต่อ): สองช่องสุดท้าย (phai-phs's session)

- phai-beneath: ไฟล์ที่มีมากกว่าหนึ่งชื่อ (hard link) เปิด/stat/may/set_times ไม่ได้ (EMLINK, ดูจาก handle ที่เปิดแล้ว: Linux nlink,
  Windows nNumberOfLinks); การ truncate รอจนตรวจผ่าน (เดิมล้างไฟล์ตอนเปิด ก่อนตรวจ); remove/rename ชื่อนั้นยังได้; ไฟล์จาก backup ที่ทำ hard link
  ต้องคัดลอกธรรมดาก่อน
- phai-crypto: ค่าชั่วคราวจากกุญแจ/nonce ใน ed25519, p256, ecdsa (ECDH), x25519 ถูกล้าง + `wipe_stack` 16 KiB; W ของ SHA ล้างทุก block;
  เวลาวัดไม่เห็นต่าง (เครื่องไม่ว่าง ±30%); ที่ยังไม่ถึง: register, Vec บน heap ของ bignum ใน ECDH แบบใช้ครั้งเดียว (ต้องเปลี่ยน API ของ Limbs)
- เทสต์: Windows ผ่านทั้งหมด; Alpine-Phai (ผู้ช่วยเปิดเองแล้วปิดแล้ว): crypto 52, beneath 5, phs 58 + server 34 + wall 1, phs-cli 25 + 1 ผ่าน

## 2026-12-12 (ต่อ): `Limbs` ล้างตัวเอง, และสิ่งที่รอพรุ่งนี้ (phai-phs's session)

- phai-crypto `bignum::Limbs` เป็นชนิดของตัวเอง (ไม่ใช่ `Vec<u32>`): ตอนทิ้งเขียนศูนย์ทับทั้ง buffer ถึง capacity, ไม่มีตัวไหนโตจนย้ายที่,
  Debug ไม่พิมพ์ค่า; ECDH แบบใช้ครั้งเดียวใน ecdsa.rs และ RSA ได้ผลนี้เอง (เทสต์ `a_dropped_number_is_wiped`,
  `the_wipe_reaches_the_spare_capacity`, `ecdh_shared_wipes_its_numbers`); phai-os ไม่มี crate อื่นใช้ `Limbs` (อ่านแล้ว ไม่แก้)
- ระหว่างทำ ผู้ช่วยสลับไฟล์เพื่อวัดเวลา แล้วสำเนาเก่าใน scratchpad ทับ 12 ไฟล์ของ phai-crypto; เจ้านายอนุญาตแล้ว ดึงคืนจาก HEAD
  (`git checkout HEAD -- ...`), ใส่การแก้ใน lib.rs กลับ, เทสต์ทั้งหมดผ่าน (phai-crypto 56) **บทเรียน:** วัดก่อน/หลังใน worktree หรือสำเนา
  ไม่สลับไฟล์ใน repo
- **เวลายังเชื่อไม่ได้:** RSA verify และ ECDH ดูช้าลง 1.3-1.5 เท่า แต่ ed25519 ที่ไม่ได้แก้ก็ช้าลง 15% ในรอบเดียวกัน (เครื่องไม่ว่าง):
  วัดใหม่ตอนเครื่องว่าง `cargo test --release -p phai-crypto -- --ignored --nocapture timings` เทียบกับ 0f80a7e
- **Linux:** การเปลี่ยน `Limbs` build musl ผ่าน แต่ยังไม่รันบน Alpine-Phai (เจ้านาย: VM ยังไม่ว่าง ทางโน้นแก้โค้ดอยู่)

**พรุ่งนี้ (2026-12-13):** Fable review โค้ดทั้งรอบ v2/v3 (commit ace8510, c050b48, 0f80a7e และ commit นี้; สรุปใน docs/blueprint.md ข้อ 6.1
"การตรวจจากภายนอก รอบที่ 2 และ 3"); รัน Linux ทั้งหมดอีกรอบเมื่อ VM ว่าง; ส่ง 20 ไฟล์ใน crates ของ phai-os (crates/FROM-PHAI-OS.md) ให้
session ของ phai-os

## 2026-12-13: Fable 5.2 ตรวจ, Opus 5.5 แก้รอบแรก (phai-phs's session)

- ใบสั่งงาน `docs/review-fable.md`; รายงาน `docs/review-fable-2026-12-13.md` (เก็บตามที่ได้มา): **6.3/10, พร้อมเมื่อแก้ P0-P1**
  (ไม่มี P0; P1 คือ F-01 และ F-02) เทสต์ตอนตรวจ 314 ผ่าน
- **แก้แล้ว (เทสต์ที่ล้มก่อนแก้):**
  - F-01 กำแพงไม่เคยขึ้นใต้ `phs serve`: `PHS_WALL` ถูกตั้งก่อน `env_clear()` จึงหาย ตอนนี้ `site_env` ตั้งทุกตัวหลังล้าง
    (`apps/phs/src/serve.rs`, เทสต์ `a_site_is_given_its_wall_after_the_environment_is_cleared`) **ยังต้องรันบน Alpine-Phai** ว่า log
    ของเว็บมี Landlock และ seccomp
  - F-03 ตรวจ root ล้มแบบปิด: อ่าน `/proc/self` ไม่ได้ = ไม่เริ่มเว็บ (`runs_as_root`)
  - F-04 โฟลเดอร์ข้อมูลของเว็บเป็น 0700 ทุกครั้งที่เริ่ม
  - F-07 รหัสผ่านใน `phs::secure` ไม่เกิน 256 ไบต์ (เดิม 4,096: 18 วินาทีต่อครั้ง) และ hash เกิน 1,000,000 รอบเป็น false ทันที
    **รหัสผ่านเดิมที่ยาวเกิน 256 ไบต์จะ login ไม่ได้** (เจ้านายเปลี่ยนเพดานได้ที่ `MAX_PASSWORD`)
  - F-08 ธงฟอร์มไปเว็บอื่นสะสม (`|=`) ไม่ถูกค่าที่สองล้าง (`crates/phs/src/out.rs`)
- **รอเจ้านาย:** F-02 (ที่อยู่เดียวยึด thread ได้ทั้งหมด) ทางแก้แตะค่าเริ่มต้นและโครงของ server (ดูข้อเสนอในรายงานผลของ session)
- **ยังไม่ทำ:** F-05, F-06, F-09 ถึง F-24 ตามลำดับในรายงาน
- เทสต์ Windows ผ่านทั้งหมด; `uploads_reach_the_page_and_do_not_pile_up` ล้มหนึ่งครั้งในการรันทั้ง workspace แล้วผ่าน 3 รอบติด
  (นับไฟล์ในโฟลเดอร์อัปโหลดที่ใช้ร่วมกับเทสต์อื่น: เทสต์ไม่นิ่ง ไม่เกี่ยวกับการแก้นี้; ควรให้เทสต์ใช้โฟลเดอร์ของตัวเอง)

## 2026-12-13 (ต่อ): F-02 แก้ที่โครง server ตามที่เจ้านายเลือก (phai-phs's session)

เจ้านาย: "แก้โครง server" (ไม่ลดค่าต่อที่อยู่)
- **ห้องรอ (`lobby` ใน `crates/phs/src/server.rs`):** thread ได้ connection ก็ต่อเมื่อหัวคำขอมาครบ; thread รอเองไม่เกิน 100 ms
  (connection ใหม่) หรือ 50 ms (keep-alive) แล้วส่งเข้าห้องรอ (ไม่รอเลยเมื่อมีคนรอ thread) ห้องรอเป็น thread เดียว อ่านแบบ non-blocking
  ทีละรอบทุก 1-10 ms จุได้ `queue` connection (เกินได้ 503) แต่ละตัวเก็บได้ไม่เกินขนาดหัว; หัวไม่ครบใน `head_timeout` ปิดทันที,
  keep-alive เงียบเกิน `keep_alive` ปิด; ไม่ใช้กับ FastCGI (web server ข้างหน้ารวบหัวให้แล้ว)
- **keep-alive ไม่ถูกปล่อยเมื่อคนแน่นอีกแล้ว** (เดิมปล่อยเพื่อคืน thread) เทสต์ `a_kept_connection_never_keeps_others_out` จึงเปลี่ยน:
  คนเงียบยังถามต่อได้
- **body ที่ยังมาไม่ครบ:** ที่อยู่หนึ่ง (IPv6 ต่อ /64) อ่านได้พร้อมกันไม่เกินหนึ่งในสี่ของ thread (อย่างน้อย 2; `Door::work`), อัปโหลดทั้งหมด
  รวมกันไม่เกินครึ่ง (อย่างน้อย 1); เกินได้ 503 ทันที คำขอที่ไม่มี body ไม่นับ (เบราว์เซอร์โหลดรูปทีละหกได้ และคนหลังที่อยู่เดียวกันในสำนักงานไม่โดน)
- **เทสต์:** `one_address_cannot_hold_the_threads` (ค่าเริ่มต้นจริง: 30 connection เงียบ แล้ว 6 body ช้า; อีกคนได้คำตอบใน 2 วินาที, 4 ใน 6 ได้ 503),
  `heads_in_pieces_and_requests_in_a_row`, `bodies_at_work_are_counted_by_address`; รันเทสต์ใหม่บนโค้ดเดิมใน worktree ชั่วคราว: สองตัวแรกล้ม
  (คนอื่นไม่ได้คำตอบ, คนเงียบถูกปล่อย) แล้วลบ worktree ทิ้ง เทสต์ Windows ผ่านทั้งหมด
- **ความเร็ว (docs/bench.md):** ไม่ช้าลง; 128 ผู้ใช้เร็วขึ้นราว 45% และ p99 จาก ~170 เหลือ ~50 ms
- **ยังต้องทำ:** รันชุด Linux บน Alpine-Phai (ห้องรอใช้ non-blocking ของ std เท่านั้น แต่ยังไม่ได้รันที่นั่น); F-05, F-06, F-09 ถึง F-24

## 2026-12-13 (ต่อ): P2 ของ Fable ครบ (phai-phs's session)

- **F-05** FastCGI ตอบเฉพาะที่อยู่ใน `trust_proxy` (web server ข้างหน้า, ค่าเริ่มต้น loopback); ไม่มีใครเลย (`none`) เว็บไม่เริ่ม
  (เทสต์ `fastcgi_only_from_the_web_server_named`) unix socket ยังไม่มี
- **F-06** accept ผิดพลาด (EMFILE) พักนานขึ้นทีละเท่าถึง 200 ms; บน Linux คิวถูกลดให้พอกับ `Max open files` ของ process (บอกใน log);
  `phs.service`: `LimitNOFILE=65536`, `NoNewPrivileges=true`, `PrivateTmp=true`, `UMask=0077`; `phs.openrc`: `rc_ulimit`, `umask`
  (**ยังไม่ได้ลองบน systemd จริง**; Alpine-Phai ใช้ OpenRC)
- **F-09** `phs audit`: `'\''` ไม่ซ่อนโค้ดหลังมันแล้ว, ทุกคำ `Command` และ `use ...process as`, SQL ด้วย `write!`/`.join(`, `include!` และ
  `#[path]`; ข้าม `_page.rs`/`_part.rs` เฉพาะที่ phs เขียน (บรรทัดแรกของ phs และมี `.phs` ข้างกัน) เทสต์ `what_it_was_blind_to`
- **F-10** Linux ที่ไม่มี openat2 (ENOSYS/EPERM) และเว็บมี `public/`: ไม่เริ่ม พร้อมบอกเหตุ (`files::can_serve`)
- **F-11** `phs serve` บอกก่อนเริ่มเว็บว่าพอร์ตต่ำกว่า `ip_unprivileged_port_start` ใช้ไม่ได้ และปฏิเสธผู้ใช้ที่อยู่กลุ่ม root; example.toml บอกทาง
- **F-12** GET/HEAD/OPTIONS ที่มี multipart ไม่เขียนไฟล์ (อ่านแค่ field); ไฟล์อัปโหลดอายุเกิน 3 ชั่วโมงถูกกวาดตอนเริ่มและทุกนาที
  (เทสต์ `a_get_keeps_no_upload_and_old_ones_are_swept`)
- **F-24 (บางส่วน)** phai-beneath เปิดด้วย O_NONBLOCK: FIFO ไม่แขวน thread (จดใน crates/FROM-PHAI-OS.md เพื่อส่งกลับ phai-os)
- build musl ผ่าน; เทสต์ Windows ผ่านทั้งหมด; ส่วน Linux (F-06, F-10, F-11, F-24) ยังไม่ได้รันบน Alpine-Phai

## 2026-12-13: Studio makes and runs a site (Studio's session, ร1.6)

Phai Studio now has File > New Project > Web > เว็บไซต์ไผ่: it calls `phs new DIR NAME` (Studio copies none of phs's files) and opens
`pages/index.phs`. Start (F5, Ctrl+F5) of a project whose Cargo.toml has `[package.metadata.phs]` runs `phs dev DIR --listen 127.0.0.1:FREE`,
shows its lines in Output and opens the browser when phs prints `http://.../` without "(not answering yet)"; Stop kills the tree (phs
and the site). Studio finds phs from `PHS`, PATH or beside phai-studio.exe. phai-studio 4577932, `apps/studio/src/phs.rs`.
What Studio reads from phs: the `[package.metadata.phs]` line and the "ready" line's address - keep them, or tell Studio.
Left in ร1.6: translation files as `.pht` (ร-ข), Publish of a site from Studio's menu.

## 2026-12-13 (ต่อ): P3 ของ Fable F-13 ถึง F-24 (phai-phs's session)

Commit 59eaf59 (F-13 ถึง F-19) และ commit นี้ (F-20 ถึง F-24) แต่ละข้อมีเทสต์
- **F-13** seccomp ปฏิเสธ clone ที่ขอ namespace ใหม่, clone3 ตอบ ENOSYS (libc ถอยไปใช้ clone), ปฏิเสธ pidfd_getfd, kcmp, process_madvise,
  syslog; Landlock ABI 6 กั้น abstract unix socket ด้วย
- **F-14** `.phsa` คัดลอกได้เฉพาะไฟล์ธรรมดา ไม่เกิน 4 GiB และเปิดแบบไม่รอ (FIFO ไม่แขวน)
- **F-15** โฟลเดอร์ใน `.phsa` มีได้แค่ใต้ `public/` และมีสมาชิกได้ไม่เกิน 200,000
- **F-16** compiler: ค่าหลัง block ที่เขียนลง URL นับเป็นส่วนของ URL (`java` + `script:` ไม่ได้แล้ว) โดยที่ else แต่ละกิ่งเริ่มจากต้น URL;
  comment จบด้วยการนับตัวอักษร ไม่ใช่ไบต์; ไม่รับค่าหลัง `/` ที่ตามหลัง of/yield/await; ไม่รับค่าใน `data:` ที่เปิดเป็นเอกสาร (ยกเว้นรูปใน
  `<img>`) และในการเคลื่อนไหวของ SVG; attribute ซ้ำในแท็กเดียวถือว่าผิด; `phs audit` เตือน (ไม่ใช่แค่ note) เมื่อ `Html::trusted` ใช้ค่าจากผู้ชม
- **F-17** `<script /<?# ?>>` ไม่ panic; `<?= a // note ?>` build ได้; `'\n'` อ่านถึงท้ายจริง; `[id]` กับ `[slug]` ที่เดียวกันถือว่าชนกัน
- **F-18** panic นอกหน้า (เปิดฐานข้อมูล อ่าน request) ไม่ทำให้เสีย thread อีก
- **F-19** หัวที่บรรทัดจบด้วย LF เดี่ยวได้ 400; `Expect: 100-continue` ได้คำตอบ 100 ก่อนอ่าน body; 204/304/1xx ไม่ส่ง body
- **F-20** ชื่อแบบสั้นของ Windows (`ENV~1`), COM0-9, LPT0-9, CONIN$, CONOUT$ ถูกปฏิเสธใน `public/` (ทั้งสองระบบ เว็บจะได้ทำงานเหมือนกัน);
  phai-beneath บน Windows ปฏิเสธชื่อที่มี `:` หรือ `~ตัวเลข`
- **F-21** `phai_sys::signal`: SIGTERM/SIGINT ทำให้ `phs serve` และเว็บแต่ละตัวหยุดอย่างนุ่มนวล เหมือนไฟล์ stop (รันบน Alpine-Phai: เว็บได้
  SIGTERM แล้วตอบ `test-site stopped (1 served)`); ตะขอ `PHS_TEST_SITE` ทำงานเฉพาะ debug build
- **F-22** `req.login(name, || ตรวจรหัส)` คืน `Login::Wait/Wrong/Signed`: รอ ตรวจ นับ หมุน session และ CSRF ให้ในครั้งเดียว;
  log บอกครั้งเดียวเมื่อคำขอจากที่อยู่ใน `trust_proxy` ไม่มี X-Forwarded-For หรือ X-Forwarded-Proto (ไม่บอกในโหมด dev)
- **F-23** AES จองที่ขยายกุญแจครั้งเดียว (ไม่ทิ้งสำเนากุญแจ); HKDF-Expand เกิน 255 บล็อก panic แทนการคืนสั้น; `phs key new` และ `phs sign`
  ล้าง seed และข้อความของไฟล์กุญแจ
- **F-24** phai-beneath หยุด build บน MIPS (เลข openat2 ต่างที่นั่น); เลขบนสถาปัตยกรรมอื่นเท่ากันหมด
- **รันบน Alpine-Phai แล้ว** (VM ว่าง เปิดแล้วปิดคืน): phs 60, server 39, wall 1, phai-box 8, phai-beneath 5, phai-sys 37 ผ่าน (tz 2 ข้อของ
  phai-sys อ่านไฟล์ตัวอย่างจาก path ของ Windows จึงรันใน VM ไม่ได้ ไม่เกี่ยวกับรอบนี้)
- **รอเจ้านายตัดสิน (F-21):** ช่องทางแจ้งช่องโหว่ใน SECURITY.md (repository ยังอยู่ในเครื่อง), การลงนามตัว `phs` และให้ `install.sh` ตรวจ,
  ผู้ใช้แยกต่อเว็บเป็นค่าเริ่มต้น, `CapabilityBoundingSet` ใน phs.service (ยังไม่มี systemd ให้ลอง)
- **เทสต์ `from_phai_os` แดง:** phai-os เพิ่ง commit `crates/phai-crypto/src/blake2s.rs` จึงต้องนำมา (`sh crates/from-phai-os.sh`) ในรอบถัดไป
  และส่งการแก้ของรอบนี้ (crates/FROM-PHAI-OS.md) กลับไป phai-os
- **ตามมา (เจ้านายสั่ง "Bring it in"):** ดึง phai-crypto จาก phai-os `12e32aa` แล้ว (BLAKE2s ใหม่, XChaCha20-Poly1305 ใส่ลงบน `chacha.rs`
  และ `lib.rs` ของเรา, เทสต์ 61 ผ่าน) `from_phai_os` เขียวแล้ว; การแก้ทั้งหมดของเราสำหรับ phai-os อยู่ใน `crates/TO-PHAI-OS.patch`
  (21 ไฟล์ ลองแล้วใส่ใน phai-os ได้ไม่ติด) **ยังไม่ได้ใส่ใน phai-os** เพราะ session ของ phai-os กำลังทำงานอยู่ (วิธีใส่: crates/FROM-PHAI-OS.md)
- **SECURITY.md ไม่ขึ้น GitHub** (เจ้านาย 2026-12-13: "SECURITY.md << ไม่เอาขึ้นนะ"): เอาออกจาก git แล้ว ไฟล์ยังอยู่ในเครื่อง อยู่ใน .gitignore
  และ README ทั้งสองภาษาไม่ชี้ไปหามันแล้ว (ยังมีอยู่ในประวัติ commit ตั้งแต่ 05e4741)

## 2026-12-13 (ต่อ): คู่มือ: โลโก้ 3D และ "เรียน Rust" 11 บทจากสตูดิโอไผ่ (phai-phs's session)

- หน้าแรกของคู่มือมีโลโก้ 3D ข้างชื่อ (`manual/public/logo-3d.svg`, ตัดจาก docs/brand/logo/phs-logo-3d.svg เหลือแต่วงรี; จอแคบขึ้นไปอยู่บนชื่อ)
- บทเรียน Rust ของสตูดิโอไผ่ (`phai-studio/docs/help/rust-01..11.html`) เป็นหน้า `manual/pages/rust-NN.phs` ยกเนื้อหามาเลย ไม่เขียนใหม่:
  ตัดปุ่มเมนูและแถบก่อนหน้า/ถัดไปของ Studio (layout ของคู่มือมีให้), ลิงก์ไปบทอื่นเป็น `/rust-NN`, ลิงก์ไปหน้าอื่นของ Studio ไม่ยอม (ต้องหาที่ให้ก่อน)
  เมนูมีกลุ่ม "เรียน Rust" แสดงเลขบท (`Item.num`) และหน้าแรกมีการ์ดกับลิงก์ไปบทที่ 1
- `apps/phs/tests/from_studio.rs` แดงเมื่อ Studio แก้บทเรียนแล้วคู่มือยังไม่ตาม เขียนใหม่ด้วย
  `PHS_WRITE_LESSONS=1 cargo test -p phs-cli --test from_studio` แล้ว `cd manual && phs export` (ไม่มี phai-studio ข้างกัน: บอกแล้วผ่าน)
- `phs audit` ของคู่มือผ่าน: `include_str!` ของโค้ดตัวอย่างที่แสดงเป็นข้อความได้ `phs-audit: ok` พร้อมเหตุผล
- `phs export` ส่ง X-Forwarded-For/Proto เอง log ของเว็บจึงไม่เตือนเรื่อง proxy ระหว่าง export
- export ได้ 16 หน้าที่ `manual/html/` เปิดดูใน browser pane แล้ว (เมนูมีเลขบท, ก่อนหน้า/ถัดไปถูก, ไม่มีลิงก์เสีย)
- ต่อไปตามแผน `docs/plan-manual-db.md`: ขั้น 2 เทสต์ phai-sql แบบฝังเพิ่ม

## 2026-12-13 (ต่อ): ขั้น 2 ของแผนฐานข้อมูล: เทสต์ phai-sql แบบฝังในเว็บ (phai-phs's session)

เจ้านาย: "ทำต่อเลย", "ถ้าเจอปัญหาใดๆ ใน phai sql เราก็แก้ไข แล้ว commit เลย เพราะไม่มี session ใดทำงานอยู่"

- `manual/examples/shop-db/src/site_tests.rs` (`cd manual/examples/shop-db && cargo test`, ราว 1 นาทีใน debug) 12 เทสต์จากมุมของเว็บ:
  8 thread ต่างเปิด `open_db()` พร้อมกันแล้วสั่งของ 400 ใบ (id ไม่ซ้ำ, สินค้าตั้งต้นลงครั้งเดียว), transaction ที่ล้มกลางทาง (CHECK, UNIQUE,
  NOT NULL, การเชื่อมต่อที่หายไประหว่าง BEGIN), ไฟล์เข้ารหัส (ชื่อ เบอร์โทร และหัวไฟล์ไม่อยู่บนดิสก์, รหัสผิดเปิดไม่ได้, backup ก็เข้ารหัส),
  `backup_to` ขณะมีคนสั่งของ (รอบที่วัด: 23 backup, 21 ครั้งจับได้กลางการเขียน, ทุกครั้งครบและเรียง), `query_each` 200,000 แถวและการหยุดกลางทาง,
  ภาษาไทย (วรรณยุกต์ เลขไทย emoji, length เป็นตัวอักษร, LIKE, substr), NULL และ BLOB 1 MB, ไฟล์เสีย 5 แบบ (error ไม่ panic), ดิสก์เต็ม
  (storage ที่เต็ม, และไฟล์จริงที่การเขียนล้มกลาง commit ผ่าน `phai_sql::testing`), ค่าที่พยายามเป็น SQL, และคนเขียนที่ต้องรอ (Busy หลัง timeout)
- **พบปัญหาใน phai-sql และแก้ที่นั่น** (commit ใน phai-sql): commit ที่ไม่มี journal บนดิสก์ (storage ของ `from_storage`, journal_mode MEMORY/OFF)
  เมื่อการเขียนล้มกลางทาง (ดิสก์เต็ม) ไฟล์ค้างครึ่งทาง ("the header says 29 pages, the file holds 25") ตอนนี้เก็บหน้าเดิมไว้ในหน่วยความจำ
  และเขียนคืนก่อนส่ง error แบบ journal ในหน่วยความจำของ SQLite; เทสต์ `phai-sql/tests/full_disk.rs` (ล้ม 2 ใน 3 เมื่อไม่มีการแก้)
  ไฟล์บนดิสก์ที่มี journal (แบบที่เว็บใช้) ปลอดภัยอยู่แล้ว: การเชื่อมต่อเดิมเห็นข้อมูลเดิมและเขียนต่อได้
- **`phs audit` ไม่อ่านโค้ดเทสต์** (`apps/phs/src/audit.rs` `without_tests`): รายการใต้ `#[cfg(test)]`, ไฟล์ของ `#[cfg(test)] mod x;` และที่อยู่ใต้มัน,
  ไฟล์ที่ขึ้นต้น `#![cfg(test)]`, `tests/` และ `benches/` ของเว็บ เพราะไม่อยู่ในโปรแกรมที่ขึ้นเซิร์ฟเวอร์ (เดิมเตือน `+` ใน assert ของเทสต์ว่าเป็น SQL ต่อข้อความ)
  ส่วนที่ไม่แน่ใจยังอ่าน: `cfg(any(test, ..))`, `cfg(not(test))`, โมดูลเทสต์ที่มี `#[path]`; เทสต์ `test_code_is_not_read`
- `docs/plan-manual-db.md`: ขั้น 2 ทำแล้ว; ข้อ ข4 ตัดสินแล้วตามคำตัดสินที่ 14 (phai-data)
- ต่อไป: ขั้น 3 (phai-data ถือการเชื่อมต่อต่อ thread, เลิก native-tls ด้วย phai-tls และ phai-crypto, `phs::db`) **session ของ phai-studio
  เสนอรับไปทำเป็น ผ2 ต่อจาก ผ1** (2026-12-13): session นี้ไม่แตะ phai-data ระหว่างนั้น รอผลแล้วคัดลอกมาตามข้อ ข4 ของแผน

## 2026-12-13 (ต่อ): คู่มือการต่อฐานข้อมูลทีละตัว (phai-phs's session)

เจ้านาย: "ส่วน phai-data << ฉันให้แกมาทำ manual ในการต่อ database แต่ละตัว", "แกรัน แล้วเขียน อธิบายใน manual เลย",
"มีให้คลิกเลือก database ตัวไหนก้ได้ ไม่ใช่ แสดง หน้าเดียวนะ"

- หมวด "ฐานข้อมูล" ของคู่มือ: `/db` (การ์ดเลือกฐาน + วิธีใช้ phs-db ที่ทุกฐานใช้ร่วม), `/database` (ฐานข้อมูลไผ่ในตัวเว็บ + 12 เทสต์ของ shop-db),
  `/db-phai-sql-server`, `/db-mysql`, `/db-postgresql`, `/db-sql-server`, `/db-firebird` หัวทุกหน้ามีแถบเลือกฐาน (`manual/parts/dbpick.phs`,
  รายการใน `DBS` ของ `manual/src/site.rs`, หน้าปัจจุบัน `aria-current`) ตรวจที่ 375 px แล้ว ปุ่มไม่ตกบรรทัด หน้าไม่ล้นจอ
- `manual/examples/shop-any`: ร้านเดียวกับ shop-db บน `phs-db` (ของ session ของ Studio) SQL เหมือนกันทุกฐาน ต่างแค่ `make_tables` (ชนิด id)
  และเลขใบสั่ง (RETURNING / OUTPUT INSERTED.id / last_insert_id) `src/site_tests.rs` ชุดเดียวกับทุกฐาน ที่อยู่ใน `PHS_TEST_MYSQL`,
  `PHS_TEST_PG`, `PHS_TEST_MSSQL`, `PHS_TEST_FIREBIRD` (ไม่ตั้ง = ข้าม) ผล: ไฟล์ 0.1-0.4 ms ต่อหน้าแรก, phai-sql-server 1.8-2.3 ms,
  MySQL 1.8-2.8 ms (KILL แล้วต่อใหม่เอง), SQL Server 1.3-15 ms (เครื่องทำงานหนักตอนรัน) ผ่านทั้งหมด
- SQL Server: session ของ Studio แก้แล้ว (Studio 72fddc0, phai-phs 259a408): `?` เป็น `@P1` ผ่าน `Connection::mark`, `last_insert_id` ใช้ `@@IDENTITY` (ผิดเมื่อมี trigger: คู่มือแนะนำ `OUTPUT INSERTED.id`) shop-any ผ่านอีกครั้งบน phs-db ที่ commit แล้ว ทุกฐานในเครื่อง
  ผมไม่ได้แตะไฟล์นั้น ส่งสิ่งที่เจอไปให้ session นั้นแล้ว: `?` ของ SQL Server, `last_insert_id` ของ SQL Server ว่าง (SCOPE_IDENTITY หลัง
  sp_executesql), login ของ phai-sql-server ใน debug build เกิน 10 วินาทีเมื่อเครื่องหนัก (shop-any ใช้ `[profile.dev.package."*"] opt-level = 3`)
- ผู้ใช้ทดสอบ `phs_test` + ฐาน `phs_test`: MySQL (localhost และ 127.0.0.1) และ SQL Server (SQL login, db_owner, collation Thai_100_CI_AS, TCP
  พอร์ตสุ่มอ่านจาก registry) รหัสผ่านอยู่ใน environment ของผู้ใช้ Windows `PHS_TEST_PASSWORD` เท่านั้น ไม่อยู่ในไฟล์ใด
- PostgreSQL: ผู้ใช้ `phs_test` และฐาน `phs_test` (UTF8) สร้างโดยเจ้านายด้วย PowerShell ของเจ้านายเอง โดยเพิ่ม `trust` ให้ postgres จาก 127.0.0.1
  ใน pg_hba.conf ชั่วคราว แล้วคืนไฟล์เดิม (เทียบกับฉบับสำรองแล้วเหมือนทุกไบต์ และ login เป็น postgres โดยไม่ใส่รหัสถูกปฏิเสธ) shop-any ผ่าน
  หน้าแรก 1.0 ms
- ต่อไป: `/db-ssh` เมื่อ phs-db ต่อผ่าน SSH
- `/db-ssh` (2026-12-13): เขียนจากผลของ session ของ Studio (phs-db `through_a_real_ssh_server`, MariaDB 11.8 ใน Alpine-Phai ผ่าน sshd
  ชั่วคราวที่ AllowTcpForwarding yes): ใช้ได้ ไทยและ 300 KB ครบ กุญแจเซิร์ฟเวอร์ผิดถูกปฏิเสธ แต่ช้า 32-43 ms ต่อคำสั่ง (คาดว่า Nagle กับ
  delayed ACK ยังไม่พิสูจน์) หน้าบอกว่า SSH ไม่ได้มาเพื่อความเร็ว และให้ตั้ง `Match User` + `AllowTcpForwarding local` + `PermitOpen`
  เมื่อแก้ความช้าได้ ให้แก้ตาราง "ทดสอบแล้ว" ใน `/db-ssh` และแถว SSH ใน `/db`

## 2026-12-13 (ต่อ): เว็บ phai-phs.monrak.net ในเครื่อง และบันทึกความเปลี่ยนแปลง (phai-phs's session)

เจ้านาย: subdomain phai-phs.monrak.net สร้างแล้ว "ให้สร้าง เว็บใน local ก่อน ให้ดูดี ก่อนฉันจึงจะอนุมัติให้ขึ้น เว็บจริง", "theme แดงเขียว",
"เก็บทุกอย่างที่เป็น release หรือ แก้ bugs บอกวันที่ ด้วย และบอก ด้วยว่า เวอร์ชั่นทดสอบ", ส่วนท้ายแบบ php.net ("เอาแบบนี้ด้วยไหม")

- **`CHANGELOG.md`** (ใหม่): บันทึกเดียวของทุกรุ่นและทุกการแก้บั๊ก บอกวันที่ รุ่นตอนนี้ `0.1.0 | รุ่นทดสอบ` รูปแบบเขียนไว้ที่หัวไฟล์
  (`## รุ่น | สถานะ`, `### YYYY-MM-DD` วันล่าสุดบน, `- ชนิด: ข้อความ` ชนิด ใหม่/แก้บั๊ก/ความปลอดภัย/ออกรุ่น) **ทุก session ที่ออกรุ่นหรือแก้บั๊ก
  เพิ่มบรรทัดที่นี่** เว็บอ่านไฟล์นี้ตรง ๆ เทสต์ `the_changelog_reads_whole` ใน website ล้มเมื่อรูปแบบผิด
- **`website/`** (ใหม่): เว็บของภาษาไผ่ เขียนด้วยภาษาไผ่เอง (workspace ของตัวเอง) หน้าแรก (หัว: ป้ายรุ่นทดสอบ, คืออะไร, ทำงานอย่างไร,
  ความปลอดภัย, ฐานข้อมูล, เรียน) และ `/changes` สีจากโลโก้ (แดง #dc1620 ทำ, เขียว #2d8a49 เสร็จและปลอดภัย) โครงแบบเว็บพี่น้อง
  (phai-sql.monrak.net) ส่วนท้ายสีเข้ม: โลโก้ 3D, ข้อความวิทยาทาน, คอลัมน์ ภาษาไผ่/เรียน/ตระกูลไผ่ (ชื่อไทยก่อน)/สิทธิ์, ลายเซ็นของเจ้านาย
  ไม่มีปุ่มบริจาคหรือไอคอนโซเชียล (ยังไม่มีช่องทาง) ไม่ลิงก์ GitHub (repository ยัง private) ไม่เทียบกับผลิตภัณฑ์อื่น
- `sh website/build.sh`: export คู่มือ คัดลอกเป็น `public/manual` (ไม่ commit) แล้ว export เว็บเป็น `website/html` ลิงก์เป็นแบบ relative
  จึงเปิดได้ทั้งที่ราก และในโฟลเดอร์ย่อย ตอนนี้คัดลอกไว้ที่ `D:\DesktopServer\www\phai-phs` เปิดดู http://127.0.0.1/phai-phs/
- ตรวจแล้ว: phs check, phs audit, cargo test (2) ผ่าน; ดูใน browser ที่ 1280 px และ 375 px ปุ่มไม่ตกบรรทัด ไม่ล้นจอ
- **ยังไม่ขึ้นเว็บจริง: รอเจ้านายอนุมัติ** ทางที่เสนอเมื่ออนุมัติ: เป็นไฟล์ static บน VPS (aaPanel/nginx แบบเว็บพี่น้อง) ก่อน ภายหลังให้
  `phs serve` รันเองหลัง nginx เพื่อให้เว็บเป็นตัวอย่างของภาษาไผ่ที่รันจริง

## 2026-12-13 (ต่อ): คู่มือย้ายเข้าเว็บ (website/pages/manual) ตามที่เจ้านายสั่ง

- เจ้านาย: "ยก manual ทั้งหมดไปใส่ด้วย" ความหมาย: สอนให้คนใช้ภาษาไผ่ และ/หรือ สอนให้รู้จัก Rust
- `manual/` ไม่มีแล้ว ย้ายด้วย `git mv` (ประวัติตามไป): หน้า `website/pages/manual/*.phs` (ที่อยู่ `/manual/...`),
  เมนูและรายการฐานข้อมูล `website/src/manual.rs` (site.rs ดึงเข้ามาด้วย `#[path]`), layout `website/layouts/manual.phs`
  (หัวและท้ายของเว็บ + เมนูข้างของคู่มือ), `website/parts/dbpick.*`, `website/public/help.css` + `help.js`, ตัวอย่าง `website/examples/`
- `help.css` ทุกกฎอยู่ใต้ `.doc` จึงไม่แตะหัวและท้ายเว็บ สีมาจาก `site.css` (เขียว = หน้าที่อยู่, แดง = ลิงก์) ไม่มีโหมดมืดแล้ว
  (เว็บไม่มี) บนจอแคบปุ่มเมนูอยู่บนหัวเนื้อหา (`position: absolute`) เพราะหัวเว็บบนโทรศัพท์สูงกว่า
- ลิงก์ในคู่มือทั้งหมด `/x` เป็น `/manual/x` (51 ที่) หน้าแรกของคู่มือคือ `/manual` (export เป็น `manual.html`)
- เทสต์ `apps/phs/tests/from_studio.rs` อ่านบทเรียนจากที่ใหม่แล้ว (ผ่าน: บทเรียน Rust ตรงกับของ Studio)
- `website/build.sh` เหลือแค่ `phs export` (25 หน้า) ไฟล์ html ไม่ commit (`website/html` อยู่ใน .gitignore) README บอกวิธีทำเอง
- ตรวจแล้ว: phs check 25 หน้า, phs audit ผ่าน, ทุกหน้าที่ 375 px ไม่ล้นจอ ไม่มีปุ่มตกบรรทัด, เมนูบนโทรศัพท์เปิดและปิดได้
- หน้าแรก: กล่องโค้ดย้ายไปข้าง "หนึ่งไฟล์คือหนึ่งหน้า", เลขในการ์ดมองเห็นแล้ว, ใบไผ่หน้าลิงก์ในส่วนท้าย, โลโก้หัวเว็บสูง 46 px (โทรศัพท์ 38)
- ยังไม่ขึ้นเว็บจริง: รอเจ้านายอนุมัติ

## 2026-12-13 (ต่อ): เว็บรันด้วย phs ทั้งในเครื่องและบน VPS (เจ้านาย: "ทั้ง local และ vps เลย และเปลี่ยนเป็น .phs เลย")

**VPS (`ssh phai-vps`: ที่อยู่ ผู้ใช้ และกุญแจอยู่ใน `~/.ssh/config` ของเครื่องเจ้าของ, Ubuntu 24.04, aaPanel):**
- ติดตั้ง phs ด้วย `packaging/install.sh` (systemd `phs.service`, ผู้ใช้ phs) เว็บ: `/etc/phs/sites/phai-phs-website.toml`
  (`listen = "127.0.0.1:9101"`, `fastcgi = false`, `package = "phai-phs-website"`), `.phsa` ที่ `/var/lib/phs/sites/`,
  กุญแจสาธารณะ `/etc/phs/keys/phai-phs-website.pub` (เครื่องนี้รับเฉพาะที่ลงนาม)
- กุญแจลับสำหรับลงนามอยู่ที่ `~\.phs\phai-phs-website.key` (เจ้าของคนเดียว นอก repository ห้าม commit)
- ส่งรุ่นใหม่: `cd website && phs pack --target x86_64-unknown-linux-musl --sign ~/.phs/phai-phs-website.key`
  แล้ว `scp` ไป `/tmp` และ `sudo install -o phs -g phs -m 0644 ... /var/lib/phs/sites/` phs serve ลองรุ่นใหม่แล้วสลับเอง
- บั๊กที่เจอบนเครื่องจริง: `UMask=0077` ของ service ทำให้ `run/<site>` เป็น 0700 ของ root เว็บ (ผู้ใช้ phs) เปิดโปรแกรมตัวเองไม่ได้
  แก้ใน `apps/phs/src/serve.rs` `open_to_site`: root:<กลุ่มเว็บ> โฟลเดอร์และโปรแกรม 0750 ไฟล์อื่น 0640 `run/` 0711
  ยืนยันบน VPS แล้ว (ทุกหน้า 200 ราว 1.5 ms เว็บรันเป็นผู้ใช้ phs) ยังไม่มีเทสต์อัตโนมัติ (ต้องรันด้วย root บน Linux): ควรเพิ่มเทสต์ที่รันเมื่อเป็น root
- **ขึ้นแล้ว https://phai-phs.monrak.net/** (เจ้านาย: "เข้าไปเพิ่มเองใน aaPanel ได้เลย") ทำผ่านโค้ดของ aaPanel เอง (`cd /www/server/panel`
  แล้ว `pyenv/bin/python3` ที่ `sys.path.insert(0, "class")`): `panelSite.AddSite` (Static, site id 14, ไม่มี FTP หรือฐานข้อมูล),
  `acme_v2.apply_cert_api` (Let's Encrypt แบบ http หมด 2027-03-13 panel ต่ออายุเอง), `SetSSL`, `HttpToHttps`, `CreateProxy`
  (Reverse proxy ชื่อ phs: `/` ไป `http://127.0.0.1:9101`) แล้วเพิ่ม `proxy_set_header X-Forwarded-Proto $scheme;` ในไฟล์ proxy ของเว็บ
  (cookie จึงเป็น `__Host-` + Secure และมี HSTS) ตรวจจากข้างนอก: ทุกหน้า 200, http ย้ายไป https, console ไม่มี error

**ในเครื่อง (DesktopServer Apache):**
- `D:\DesktopServer\apache24\conf\extra\phai-phs.conf` + บรรทัด `Include` ท้าย `httpd.conf` (สำรองไว้ที่ `httpd.conf.before-phai-phs`)
  เปิด `mod_proxy`, `mod_proxy_http`, `mod_headers` เว็บอยู่ที่ http://phai-phs.localhost/ ส่วน http://localhost/ เหมือนเดิม
- Apache เปิดเว็บตอนสตาร์ทผ่าน piped log (`CustomLog "|...phai-phs-website.exe --until-stdin-closes ..."`) และเว็บหยุดเองเมื่อ Apache หยุด
  (ตัวเลือกใหม่ของ phs: หยุดเมื่อ stdin ปิด ลองแล้ว: หยุดใน 0.06 วินาที) โปรแกรมและ public/ คัดลอกไว้ที่ `D:\DesktopServer\phs\phai-phs\`
- `httpd -t` ผ่าน ต้อง restart Apache จาก DesktopServerManager หนึ่งครั้งจึงมีผล
- บั๊กที่เจอ: Apache บน Windows อ่าน config สองครั้ง (ตัวหลักและตัวลูก) จึงเปิด piped log สองตัว ตัวที่สองจองพอร์ตไม่ได้ ปิดตัว Apache เปิดซ้ำวนไป
  จน Apache ล้ม แก้ใน `crates/phs/src/server.rs`: ใน `--until-stdin-closes` ถ้าพอร์ตถูกจอง ตัวนั้นรอ (อ่านท่อทิ้ง) และรับพอร์ตต่อเมื่อตัวแรกหยุด
  ลองแล้ว: สองตัวพร้อมกัน ตัวแรกหยุด ตัวที่สองรับต่อ; Apache จริง: localhost และ phai-phs.localhost ได้ 200, ปิด Apache แล้วไม่เหลือ process
- หน้าต่างดำ: เว็บที่ Apache เปิดเป็นโปรแกรม console Windows จึงเปิดหน้าต่างให้ (ปิดหน้าต่าง = เว็บหยุด) ตัวที่ใช้กับ Apache build แบบไม่มีหน้าต่าง
  `RUSTFLAGS="-C link-arg=/SUBSYSTEM:WINDOWS -C link-arg=/ENTRY:mainCRTStartup" CARGO_TARGET_DIR=target/no-window cargo build --release`
  (ใน website/ ไม่ต้องแก้โค้ด stderr ยังไปลง error.log ของ Apache ลองผ่านท่อแล้ว: 200 และหยุดเมื่อท่อปิด) วิธีอยู่ในหัว `extra/phai-phs.conf`
  ควรให้ `phs` ทำเองในวันหน้า (เช่น `phs build --release --no-window`) จะได้ไม่ต้องจำ RUSTFLAGS

## 2026-12-13: ล1ก ครบ (Phai Studio's session, Studio's phs_blueprint พ2)

- `phs serve`: `db` และ `db_key` ใน `/etc/phs/sites/*.toml` ส่งเป็น `PHS_DB` / `PHS_DB_KEY` ให้เว็บ (หลัง env_clear);
  ไฟล์ตั้งค่าที่มีรหัสผ่าน (ใน address, `ssh_password=`, `key=`, หรือ `db_key`) ต้อง `chmod 600` ไม่อย่างนั้นไม่เริ่มเว็บ;
  ไฟล์ `.phdb` หรือ `ssh_key_file` ที่อยู่นอกโฟลเดอร์ข้อมูลของเว็บ (หรือมี `..`) ไม่เริ่มเว็บ เพราะกำแพงไม่ให้เปิด เว้นแต่ `wall = "0"`
  (apps/phs/src/serve.rs `check_db`, `holds_secret`, `files_of`; เทสต์ `a_site_s_database_settings`, `what_a_database_address_holds`)
- `phs new`: เว็บใหม่มี phs-db (`src/site.rs` มี `Db` และ `open_db()`, `data/site.phdb` เกิดเอง) และ `.phj` มี `language = "phs"`;
  `--no-db` ไม่เอา; ไม่มี phai-studio ข้าง phai-phs ก็สร้างแบบไม่มีฐานข้อมูลแล้วบอก (เทสต์ `a_new_site_with_its_database_and_without`)
  ลองจริง: `phs new` + `phs dev` หน้าแรกตอบ, `data/site.phdb` เกิด, build ครั้งแรก 128 วินาที
- phs-db: `Db::each` อ่านทีละแถว (MySQL, PostgreSQL, ไฟล์ phai-sql ไม่ถือทั้งผล); ใช้ `db` ซ้ำในฟังก์ชันของ `each` เป็นข้อผิดพลาด ไม่ panic
- ยังไม่ได้: ลอง PostgreSQL จริง (ต้องมีผู้ใช้ทดสอบจากเจ้านาย)
- บั๊กที่สองบน VPS: `low_port_allowed` นับพอร์ต 0 (ที่ phs serve ใช้ลองรุ่นใหม่ก่อนสลับ) เป็นพอร์ตต่ำ รุ่นใหม่ทุกรุ่นถูกกันไว้ แก้แล้ว
  เทสต์ `serve::tests::port_0_is_not_a_low_port` (unix) รันบน VPS แล้ว: 33 เทสต์ของ phs ผ่าน ส่ง phs ตัวใหม่ขึ้น VPS แล้ว รุ่นใหม่ของเว็บขึ้นเอง
- ในเครื่อง: http://localhost/phai-phs/ ส่งต่อ (302) ไป http://phai-phs.localhost/ (`RedirectMatch` ใน `extra/phai-phs.conf`)
  โฟลเดอร์ `D:\DesktopServer\www\phai-phs` (ไฟล์ .html ที่ export ไว้) ยังอยู่แต่ไม่มีใครเข้าถึงแล้ว ลบได้เมื่อเจ้านายตกลง
- รุ่นเว็บ (2026-12-13, เจ้านาย: "เราไม่สามารถรู้เลยว่า เว็บทำงานถูกต้อง หรือได้ เวอร์ชั่นใหม่หรือยัง"):
  `phs::Build` (crates/phs/src/build.rs), `BUILD` ใน phs_site.rs (phs-compile `Site.build`), รหัสจาก `phsa::build_id`
  เวลาคงไว้จาก phs_site.rs เดิมเมื่อรหัสเท่าเดิม (`build_stamp` ใน main.rs: build ซ้ำไม่เปลี่ยนไฟล์ phs check ตรงกัน)
  `.phsa` มี `build` และ `pages` (หน้าที่ไม่มี [param], percent-encoded) phs serve ถามทุกหน้า (ไม่เกิน 120 วินาทีรวม)
  `run/<site>/.status` (0600) เขียนโดย phs serve, `phs status` (หรือ `phs serve status`) อ่าน; เทสต์ serve.rs มีรุ่นที่หน้า /boom ตอบ 500
  ใช้ phs ใหม่แล้วไฟล์ phs_site.rs เก่าต้อง build ใหม่ (phs check บอก out of date): ทำแล้วกับทุกเว็บในที่เก็บนี้

## 2026-12-13 (ต่อ): เว็บฟอร์มไผ่ (Phai Studio's session, Studio's phs_blueprint พ3)

- `crates/phs-form` ใหม่ (workspace ของตัวเอง แบบ phs-db; ต้องมี phai-studio ข้าง ๆ): ฟอร์มที่ Studio ออกแบบ (`.phf`
  `platform = "phs"`) เป็นหน้าของเว็บ ยก `phai_surface::html` มาใช้ (ไม่มีสคริปต์) กดปุ่ม = POST `?form` + CSRF, เรียก method,
  เก็บสภาพฟอร์มใน session ครั้งเดียว แล้ว 303 กลับหน้าเดิมพร้อม query; grid ที่ผูกตารางอ่านทีละ 20 แถว (เทสต์ 5 ข้อ: build ใน
  `crates/phs-db/target` ได้ด้วย `CARGO_TARGET_DIR` เพื่อไม่ build phai-data ซ้ำ)
- phs-compile: `.rs` ของหน้านับสิ่งที่ `include!("x_ui.rs");` ข้าง ๆ, `x_ui.rs` ที่มี `x.phf` ข้าง ๆ ไม่เป็นหน้า; phs: `Request::queries`
- `phs new --form`: เว็บที่หน้าแรกเป็นฟอร์ม (Studio เขียน `index_ui.rs` และ `index.phs`: New Project > เว็บฟอร์มไผ่ หรือ `phai-studio --gen`)
- ลองจริงแล้ว (GET, กดปุ่ม, ไม่มี token 403); ที่ยังไม่ได้อยู่ใน Studio's docs/phs_blueprint.md พ3
- ส่วนที่เหลือของ พ3 (2026-12-13, เจ้านาย: "ทำต่อ", Studio's session): กดครั้งเดียวได้ผลครั้งเดียว (`_press` ใน session, เปิดค้าง 16 หน้า);
  `crates/phs-form/src/grid.rs` grid ที่ผูกและมี keys แก้ เพิ่ม ลบแถวบนหน้าได้ตามที่ `Ui::allow` (Studio เขียนจาก ReadOnly,
  AllowAddRows, AllowDeleteRows) ลบถามก่อน, บันทึก/ลบเฉพาะเมื่อแถวยังเป็นอย่างที่เปิด (มีคนแก้ก่อน: บอกและเปิดค่าใหม่); ปุ่ม ‹ ก่อนหน้า
  ถัดไป › รับแค่ prev/next; หน้าตา: Studio เขียน `public/phai-form.css` จาก theme.css ของเว็บ (หน้าของฟอร์มลิงก์เอง). เทสต์ 8 ข้อ;
  ลองจริงด้วย phs dev: แก้ (Enter บันทึก), ลบ, เพิ่ม, สองคนแก้แถวเดียวกัน (curl สอง session), ส่งหน้าเดิม 3 ครั้งได้แถวเดียว, 375 px ปุ่มไม่ตกบรรทัด
- สองภาษาในไฟล์เดียว (2026-12-13, เจ้านาย: "สลับภาษาทั้งเว็บ", "1 ไฟล์ 1 หน้า"): แท็กใน phs-compile/src/tags.rs แปลงเป็น
  `req.tr(..)` และ `if req.lang() == ".." {` ตอนอ่าน (ไม่มีชนิดชิ้นใหม่); crates/phs/src/lang.rs: `?lang=` > cookie `phs_lang`
  (`__Host-` บน HTTPS) > ไทย, `lang::remember` เรียกใน server.rs ก่อนหน้า; เลือก cookie แทน /en/ เพราะทุกลิงก์ใช้ได้ทั้งสองภาษา
  โดยไม่ต้องแก้ลิงก์ (ข้อเสีย: เครื่องค้นหาเห็นภาษาเดียว ถ้าต้องการให้ทำ /en/ ทีหลัง). เว็บ: หัวและท้ายเป็น parts/top, parts/foot,
  ชื่อเมนูอังกฤษใน src/manual.rs (`title_in`, ...; บทเรียน Rust ยังไทย รอ Studio มีอังกฤษ), CHANGELOG ยังไทย หน้า changes บอกไว้
- `phs deploy` / `phs put` (2026-12-13, apps/phs/src/deploy.rs, docs/phs.md 10): ส่ง .phsa ทาง stdin ของ ssh
  (`-o BatchMode=yes`, `sudo -n phs put SITE -`), put ตรวจ (ชื่อ package, ลายเซ็นเมื่อมี /etc/phs/keys, ขนาด) แล้ว rename แล้วรอ
  `run/SITE/.status` (last_at >= ตอนวาง และ build ตรง). เทสต์: settings 2 ตัว, tests/serve.rs ใช้ put กับรุ่นดี (2p) รุ่น /boom
  รับไม่ได้ ไม่มีอะไรส่งมา เว็บไม่มี ชื่อแปลก. phs ใหม่ติดตั้งบน VPS แล้ว; website/Cargo.toml มีที่ขึ้นของ phai-phs.monrak.net:
  `cd website && phs deploy` (ครั้งแรก build 185f5def2153, 26 หน้า, 11 วินาที). ที่เครื่อง: exe ใหม่ (no-window) อยู่ใน
  D:\DesktopServer\phs\phai-phs แล้ว รอเจ้านาย restart Apache แล้วลบ phai-phs-website.old2.exe
  รหัสรุ่นเว็บนับไฟล์ include_str!/include_bytes! นอกโฟลเดอร์ และ crate ผ่าน path แล้ว (phsa.rs build_id, ปิดช่องที่ deploy ครั้งที่สองเจอ)
- ที่เครื่อง (DesktopServer) ใช้ phs serve แล้ว ไม่ต้อง restart Apache อีก (2026-12-13, เจ้านาย: "restart Apache นี่แหละปัญหา"):
  Apache `CustomLog "|D:/DesktopServer/phs/phs.exe serve --config D:/DesktopServer/phs/etc --until-stdin-closes"`; phs.exe นั้น build
  แบบไม่มีหน้าต่าง (RUSTFLAGS /SUBSYSTEM:WINDOWS, CARGO_TARGET_DIR=target/no-window), etc/phs.toml (state lib/, log log/),
  etc/sites/phai-phs-website.toml (listen 127.0.0.1:8090), etc/keys/*.pub. รุ่นใหม่: `cd website && phs deploy --to local`.
  phs serve: ล็อก run/.engine (std File::try_lock) ตัวที่สองถูกปฏิเสธ, --until-stdin-closes รอแล้วจบตามท่อ; เว็บที่เปิดบน Windows
  ใช้ CREATE_NO_WINDOW. ลองแล้วบนพอร์ตสำรอง: เริ่ม 2 วินาที, put สลับรุ่นได้, ท่อปิดแล้วทุกอย่างหยุด. conf เดิม: D:/DesktopServer/phs/phai-phs.conf.before-serve
  โฟลเดอร์เก่า D:/DesktopServer/phs/phai-phs (exe ที่ Apache รันอยู่ตอนนี้) เลิกใช้หลัง restart Apache ครั้งสุดท้าย ลบได้เมื่อเจ้านายว่า
- `phs deploy --to local --watch` (deploy.rs `watch`): ดู build_id ทุกวินาที นิ่ง 1.5 วิ แล้ว deploy, id ที่ลองแล้วไม่ลองซ้ำ, ห้ามใช้กับ
  `to` (เว็บจริงคนสั่งเอง). ลองบน DesktopServer: แก้คำในหน้าแรก เห็นที่ phai-phs.localhost ใน 15 วิ; ใส่ <?th ?> ไม่ปิด: ไม่ขึ้น
  บอก pages/index.phs:208 เว็บยังรุ่นก่อน (200); คืนไฟล์: กลับรุ่น 9850ddef3e41 ใน 16 วิ. (id A>B>A ทำให้ BUILD.at ใน phs_site.rs ใหม่: ไม่เป็นไร)
- ความเร็ว (2026-12-13, เจ้านาย: "เร่งให้แรง ให้ถึงใจผู้คน") ขั้นที่ 1 ไฟล์นิ่ง: files.rs `etag` (ยาว+เวลา ns), `none_match`, `cache_control`
  (`?v=` = ปี immutable, ไม่มี = no-cache), server.rs ตอบ 304; `Build::asset`; phs-compile ยอม `BUILD.asset("/ตัวอักษร")` ใน <script src>
  เท่านั้น (page.rs `fixed_asset`, ค่าว่างก่อนหน้า). เว็บใช้ทุก css/js/svg. เทสต์ files_not_sent_again_when_unchanged.
  ยังเหลือ: วัดบน Linux (VPS สำเนาแยกพอร์ต), ลดงานต่อคำขอ, ด่าน bench 5%, ตัวเลขบนเว็บ.
  บน VPS nginx ของ aaPanel gzip ให้แล้ว (Content-Encoding: gzip) และเก็บ cache 60 วิ: gzip ใน PHS ไว้ทีหลัง
  เทสต์ที่บางครั้งล้มเมื่อรันพร้อมกัน: a_get_keeps_no_upload_and_old_ones_are_swept (โฟลเดอร์อัปโหลดร่วม) รันเดี่ยวผ่าน

## 2026-12-13 (ต่อ): phs convert ก1 ตัวอ่าน PHP (Phai Studio's session, Studio's phs_blueprint พ4)

- เจ้านาย: "ทำ พ4 ต่อเลย", "ฉันอยากทำ tools สำหรับ convert php เป็น phs และ database เป็น phai sql ด้วย", "php มันมีหลาย platform
  มาก ต้องมีให้เลือก platform ด้วยนะ ซึ่ง phai erp ไม่มี platform เป็น pure php", "ลองเอา pure php และ yii ก่อน ส่วนตัวอื่น
  ค่อยเพิ่มเติมทีหลัง ถ้ามีเสียงเรียกร้อง"
- `crates/phs-convert` (ใหม่ อยู่ใน workspace ไม่มี crate นอก): `lex.rs` (HTML/`<?php`/`<?=`/`?>`, string ทุกแบบรวม heredoc,
  cast, operator), `parse.rs` (PHP 8 ทั้งหมดที่เว็บเขียน รวม `if (): endif;` ของหน้า, class/enum/trait/attribute, `match`, `fn`,
  `?->`; `$s{0}` ของ PHP 7), `ast.rs`, `platform.rs` (pure, yii ทำ; laravel codeigniter symfony wordpress cakephp slim laminas
  drupal joomla รู้จักชื่อ ดูจาก composer และไฟล์ บอกว่ายังไม่มีชั้นของมัน), `lib.rs` (`read_site`: ทุกไฟล์ .php ไม่อ่าน vendor
  เว้นแต่ขอ, TIS-620 อ่านได้, จุดที่ต้องให้คนแปลง: eval, $$, extract, compact, global, goto, include ชื่อจากตัวแปร, new $class,
  ->$name, `command`)
- เทสต์ 13 ข้อ; `PHS_CONVERT_SITE=folder[;folder]` (และ `PHS_CONVERT_VENDOR=1`) อ่านเว็บจริงทั้งเว็บ: บัญชีไผ่ 599/599,
  Yii sangtawan 602/602 (รวม vendor 4,230/4,230 ไฟล์ 663,752 บรรทัด 2.84 วิ release), lisg3 860/860
- `phs convert SRC [--platform NAME] [--vendor]` (apps/phs/src/convert.rs): ขั้นนี้อ่านแล้วรายงานอย่างเดียว ไม่เขียนอะไร
- ต่อไป: ก2 `phs convert-db` MySQL → phai-sql, ก3 หน้าจอเป็น `.phs`, ก4 class/logic เป็น Rust (Studio's docs/phs_blueprint.md พ4)

## 2026-12-13 (ต่อ): เร่งความเร็ว (phai-phs's session)

เจ้านาย: "ทำเลย เราต้องเร่งให้แรง ให้ถึงใจผู้คน" แล้ว "Yes, measure"
- ขั้น 1 (f40c244): ไฟล์ public/ มี ETag/304 และ `?v=` เก็บหนึ่งปี, `BUILD.asset()`
- วัดบน VPS (สำเนาแยกพอร์ต 18090-18094 ใน /tmp/phsbench ลบแล้ว, เว็บจริงไม่ถูกแตะ) + `perf`: เวลาราว 60% อยู่ใน lock ของ malloc ของ musl
- `crates/phai-alloc` (ใหม่, ใน workspace): allocator 8 shard, 40 ขนาดถึง 32 KiB, เก็บไม่เกิน 32 KiB ต่อขนาดต่อ shard (รวมสูงสุด 10 MiB)
  มี unsafe ของมันเอง (phs ยัง `forbid(unsafe_code)`); phs ตั้งเป็น global allocator เฉพาะ `linux` + `musl` (lib.rs); เทส 4 ตัว
  (ขนาด, 12 thread จองที่หนึ่งคืนอีกที่ ตรวจทุกไบต์, realloc ข้ามขนาด, ไม่เก็บเกิน KEEP)
- esc.rs `scheme_of`: `url_allowed`/`url_goes_elsewhere` อ่านตัวอักษรตรง ๆ ไม่สร้าง String (กฎเดิมทุกข้อ เทสเดิมผ่าน); out.rs PIECE 16 → 32 KB
- ผล (docs/bench.md): /products 1,500 → ~11,000 req/s, p50 5 → 0.6 ms; shop-db 5,700 → 32,000; หน่วยความจำ 1.2 → 1.7 MB และ 5.0 → 4.6 MB
- เว็บ: ตัวเลขใหม่ในหน้าแรก manual/start, manual/database (ลบการเทียบกับ Apache + PHP ออกจาก start: ห้ามเอ่ยชื่อของคนอื่นบนเว็บ)
- ขึ้นเว็บจริงแล้ว (เจ้านาย "Deploy it"): รุ่น 1c63973cb04a, 42 วินาที; หลัง nginx หน้าแรก ~20,300 req/s p50 0.36 ms, หน่วยความจำ 2.2 MB
- ต่อไป: perf รอบสอง memcpy 18%, alloc 17% (สตริงเล็กต่อแถว), escape 7%; bench gate (ช้าลงเกิน 5% ไม่ออกรุ่น);
  ร้านไผ่ build musl จาก Windows ไม่ได้ (phs-db ดึง OpenSSL)
- เทส `a_page_that_never_ends_is_cut_and_replaced` (จำกัด 1 วินาที) ล้มได้ตอนเครื่องกำลัง build คู่กัน ผ่านเมื่อรันเดี่ยว
- nginx ของ aaPanel (เจ้านาย "Yes, remove it"): ใน proxy ของ phai-phs.monrak.net
  (`/www/server/panel/vhost/nginx/proxy/phai-phs.monrak.net/5eba…conf`) ปิด `expires 1m` ของ css/js/รูป เป็นคอมเมนต์ สำรองไว้ที่
  `/home/ubuntu/phai-phs-proxy.conf.before-cache-202612131859`; ตอนนี้ `?v=` ได้ `immutable` หนึ่งปีถึงเบราว์เซอร์ (nginx เก็บไว้ด้วย: X-Cache HIT)
  ที่อยู่ไม่มี `?v=` ยังไม่ได้ 304 ผ่าน nginx: `proxy_cache cache_one` ใน `/www/server/nginx/conf/proxy.conf` (ของทุกเว็บในเครื่อง) ทำให้ nginx
  ไม่ส่ง If-None-Match ต่อ; ไฟล์ของเว็บเราใช้ `?v=` ทุกตัวแล้ว จึงไม่กระทบ ถ้าจะให้ได้ใส่ `proxy_cache off;` ใน proxy ของเว็บนี้ (รอคำเจ้านาย)


## 2026-12-13 (ต่อ): พ4 ก2 `phs convert-db` และ "จุดนี้ต้องดู" พร้อม code (Phai Studio's session)

- **จุดที่แปลงเองไม่ได้** (เจ้านาย: "เราก็แจ้งเขาไปว่า จุดนี้ต้องดูนะ เอา code มาแสดง เท่านั้นก็พอ"): `phs convert` แสดงแต่ละจุด
  เป็น "จุดนี้ต้องดู / to look at" ไฟล์ บรรทัด ว่าเป็นอะไร และ code PHP ของบรรทัดนั้น (`Hard::code`, ตัดที่ 200 ตัวอักษร).
- **`crates/phs-convert-db`** (workspace ของตัวเอง เหมือน phs-db: ใช้ phai-data ของ Studio อ่าน MySQL และ phai-sql เขียนไฟล์;
  build ด้วย `cargo build --release --manifest-path crates/phs-convert-db/Cargo.toml`, target ใช้ร่วมกับ phs-db ได้ด้วย
  `CARGO_TARGET_DIR=../phs-db/target`). `phs convert-db SOURCE FILE.phdb [--time-zone +07:00] [--replace]` เรียกโปรแกรม
  `phs-convert-db` ที่อยู่ข้าง phs หรือใน PATH. SOURCE: `mysql://user@host/db` (รหัสผ่านใน `PHS_DB_PASSWORD`; ใส่ในที่อยู่ ปฏิเสธ)
  หรือ dump `.sql`. `PHS_DB_KEY` ตั้งไว้ ไฟล์เข้ารหัส. แปลภาษา SQL ด้วย `phai_sql::server::import_mysql` อย่างเดียว.
  จากเซิร์ฟเวอร์: snapshot เดียว, ทีละแถว เป็นส่วนละ 8 MB, BLOB เป็น hex, BIT เป็นตัวเลข, TIMESTAMP ในเขตเวลาของไฟล์, คอลัมน์
  generated (`VIRTUAL`/`STORED`/`PERSISTENT`; ไม่ใช่ `DEFAULT_GENERATED` ของ MySQL 8) ให้ phai-sql คำนวณ, view ตามลำดับที่ทำได้,
  trigger, procedure / function / event แสดงพร้อม code. เขียนเป็น `.part` แล้วค่อยตั้งชื่อ; นับแถวเทียบ ไม่ตรงจบด้วย 1.
- Tests (3): `values_written_as_mysql_takes_them`, `a_dump_made_a_file` (ไทย, quote, TIMESTAMP จาก UTC เป็น +07:00, procedure ถูก
  ปฏิเสธไม่เหลือไฟล์, `--replace`, เข้ารหัส), `a_server_made_a_file` (ต้องมี `PHS_TEST_PASSWORD`: DECIMAL, TIMESTAMP, BIT, BLOB,
  ENUM, generated, FK, 1,234 แถว, view ซ้อน view; ลบตาราง pcdb_* ของมันเองหลังจบ).
- **ลองกับบัญชีไผ่:** schema + seed 5 ไฟล์ลง phs_test ของ MySQL 8.0.27 แล้วแปลง: จากเซิร์ฟเวอร์ 3.9 วินาที, จาก mysqldump 3.6 วินาที;
  125 ตาราง 8,957 แถว 68,840 ค่า เทียบกับ MySQL ทีละค่า (sqlite3 ของ Python อ่านไฟล์): ต่าง 0. ลบตารางออกจาก phs_test แล้ว (ว่างเหมือนก่อน).
- ที่แก้ที่อื่น: Studio phai-data `Session::text` (MySQL ไม่ยอม prepare `START TRANSACTION WITH CONSISTENT SNAPSHOT`, 1295);
  phai-sql รับ `b'0101'`. ต่อไป: ก3 หน้าจอ `views/*.php` เป็น `.phs`.

## 2026-12-13 (ต่อ): เร่งความเร็วรอบสอง (phai-phs's session)

เจ้านาย: "ทำรอบต่อไปเลย ลด memcpy กับ alloc" ผลและรายละเอียดอยู่ใน docs/bench.md "รอบสอง": /products 11,000 → 16,500 req/s,
shop-db 32,000 → 37,000 (VPS, สำเนาแยกพอร์ต 18090-18098, ลบแล้ว)
- thai.rs `write_money`; phai-http `head_framed_kept_into`, `date::push_imf_fixdate`; out.rs `Wire::whole` (ค่าเริ่มต้น head+body+end),
  server.rs `HttpWire::whole` (writev, `write_all_vectored`), `Out::text`/`check` inline และ `check_full` ที่ #[cold]
- FastCGI และ MemoryWire ใช้ `whole` แบบเดิม (head, body, end)
- เทส serve (`serve_keeps_a_site_running_through_crashes_and_new_versions`) ล้มหนึ่งครั้ง: รุ่น 2pb (หน้า /boom ต้องตอบ 500) ถูกรับ
  รันซ้ำผ่าน 2 ครั้ง (64 s, 84 s) และเว็บทดสอบที่รันเองตอบ /boom 500 ถูกต้อง; ยังไม่รู้สาเหตุ ถ้าเจออีกให้ดู log ของ probe ก่อน
- เว็บ: ตัวเลข 16,000 / 37,000 / 2-6 MB ในหน้าแรก manual/start, manual/database (ยังไม่ขึ้นเว็บจริง)
- วัดด้วย perf: build ด้วย `RUSTFLAGS="-C force-frame-pointers=yes" CARGO_TARGET_DIR=../../target/prof` แล้ว
  `perf record -F 1999 --call-graph fp -p PID`, `perf report ... | c++filt` (c++filt ของ Ubuntu อ่านชื่อ Rust v0 ได้)
  ระวัง `pgrep -f`/`pkill -f` ทาง ssh: เจอคำสั่ง ssh ของตัวเองแล้วฆ่าทิ้ง (ใช้ `pgrep -x` ชื่อไม่เกิน 15 ตัว)

## 2026-12-13 (ต่อ): โชว์ความเร็วบนเว็บ (phai-phs's session)

เจ้านาย: "ฉันอยากเอาความเร็วไปโชว์บนเว็บ" แล้ว "Build it" (ข้อเสนอ: เวลาท้ายทุกหน้า, หน้า /speed, ปุ่มวัดจากเครื่องคนดู)
- phs: `out::server_timing`, `HttpWire.began` (ตั้งตอนสร้าง wire ของคำตอบ หลังอ่านเนื้อคำขอ), `FcgiWire::timed`; docs/phs.md 11
  เทส: `how_long_an_answer_took`, ไฟล์/หน้า/404 มี header (files_not_sent_again_when_unchanged), FastCGI (fastcgi_behind_a_web_server)
- เว็บ: `pages/speed.phs`, `public/speed.js` (โหลดใน layout ทั้งสอง, defer), ท้ายหน้า `#took` ซ่อนไว้จนกว่า script อ่านเวลาได้,
  ตัวเลขใน `src/site.rs` `SPEED_ROWS`/`SPEED_DB` (ค่ากลาง 3 รอบจาก docs/bench.md ปัดเป็นร้อย), แท่งเป็น SVG `<rect width>`
  เพราะ `<?= ?>` ใน `style=` ไม่ผ่าน build; ปุ่มวัดขอ `/` 20 ครั้งทีละคำขอ แล้วพัก 5 วินาที (ไม่ใช่ทางยิงเซิร์ฟเวอร์)
- ตรวจบนเครื่องนี้ (`phs deploy --to local`, รุ่นเว็บ 45d27c8dd48a+): 1280 และ 375 px ทั้งสองภาษา ไม่มีเลื่อนข้าง ปุ่มบรรทัดเดียว
  ปุ่มวัดได้ phs 0.12 ms ไปกลับ 0.60 ms; หน้าคู่มือก็แสดงเวลา
- ขึ้นเว็บจริงแล้ว (เจ้านาย "Deploy it"): รุ่น 9b2cfb6bc834, 60 วินาที; ผ่าน nginx: header มาครบ, ท้ายหน้า 0.42 ms, ปุ่มวัดจากเครื่องนี้ phs 0.44 ms ไปกลับ 37 ms


## 2026-12-13 (ต่อ): พ4 ก3 หน้าจอ PHP เป็น `.phs` และเวลาที่จะเสร็จ (Phai Studio's session)

เจ้านาย: "Go on to ก3 first" (push ทั้งสามที่เก็บรอคำสั่ง) และระหว่างทำ "น่าจะมีเวลาที่จะ convert เสร็จด้วยน่าจะดี"
- **`phs::php`** (`crates/phs/src/php.rs`, `php/f.rs`, `php/tests.rs`): ค่าแบบ PHP 8 (`Value`, array เรียงตามที่ใส่, `==`/`===`,
  ต่อข้อความ, เลขทศนิยม precision 14, `round` แบบ PHP, JSON) และฟังก์ชันของ PHP ราว 90 ตัวเป็น `f::ชื่อ(&[ค่า])`; ผลเทียบกับ
  php 8.2 ของ DesktopServer แล้วตรง. `f::todo` panic บอกสิ่งที่ยังไม่แปลง (หน้าตอบ 500)
- **`crates/phs-convert/src/view.rs`** เขียน template เป็น `.phs`: ใช้ตัวอ่าน HTML ของ phs build (`phs_compile::html::Tokenizer`)
  ค่าแต่ละตัวจึงเขียนตามที่มันไปอยู่ (ข้อความ, attribute, ที่อยู่, script เป็น JSON) และที่ build ไม่รับ view นั้นไม่เขียน บอกเหตุ.
  `out.rs`: `phs convert SRC --out DIR` เขียนเว็บทั้งเว็บ (Cargo.toml, .phj, src/site.rs, src/app.rs ชื่อของเว็บรอ ก4, parts/,
  layouts/, public/ ไม่เอา .php, CONVERT.md, `.phs-convert` บอกไฟล์ที่มันเขียน) `clock.rs`: เวลาที่ใช้, เวลาที่เสร็จ, ความคืบหน้า
- **บัญชีไผ่:** 243 จาก 288 view เป็น `.phs`, `phs build` ผ่าน (11 วินาทีจากศูนย์), 45 ที่ทำงานเอง (layout ทั้งสองด้วย) รอ ก4,
  จุดนี้ต้องดู 119; รายละเอียดใน Studio's docs/phs_blueprint.md ก3
- **`phs convert-db`** บอกทุก 5 วินาที ไปแล้วกี่แถว อีกราวเท่าไร เสร็จราวกี่โมง (ลอง 2 ล้านแถวใน phs_test: บอก 68 วินาที ใช้จริง 74.8;
  ลบตารางแล้ว phs_test ว่างเหมือนเดิม)
- Tests: phs-convert 24 (view 8, out 1, clock 2), phs 75 (php 12), phs-convert-db 3, phs-cli 37 + 40, phs-compile 0 failed
- ที่ยังค้าง ไม่ใช่ของงานนี้: `apps/phs/tests/from_phai_os.rs` ล้ม เพราะ phai-os แก้ `crates/phai-http/src/date.rs` หลังคัดลอกมา
  (ทำตามที่เทสบอก: `sh crates/from-phai-os.sh` แล้วจดใน FROM-PHAI-OS.md); `website/src/phs_site.rs` เปลี่ยนรหัสรุ่นเป็น 9b2cfb6bc834
  ไม่ได้ commit ในงานนี้ (ตรงกับรุ่นที่ phai-phs's session ขึ้นเว็บ)
- ต่อไป: ก4 ฟังก์ชันและ class ของ ERP เป็น Rust (`src/app.rs`, ส่วนที่ทำงานเองของ 45 view), ก5 เทียบหน้ากับหน้า

## 2026-12-13 (ต่อ): เร่งความเร็วรอบสาม: ตัวเลขและ escape (phai-phs's session)

เจ้านาย: "ทำรอบต่อไปเลย ตัวเลขกับ escape"; ผลและรายละเอียดใน docs/bench.md "รอบสาม": /products +24% (19,200), หน้าฐานข้อมูลไม่เปลี่ยน
- out.rs `phs_put!`, `Put`, `PutFast`, `PutAny`, `Out::value_int`, `Out::value_str`; esc.rs `text_into`, `may_need`; phs-compile gen.rs เขียน `phs_put!`
  (prefix ยาว 19 ตัว: เทสคอลัมน์ของ layout ใช้ 21); prelude ของ phs มี `phs_put`
- ต้นไม้หลัก build phs ไม่ผ่านตอนทำ (งานของ Studio ใน `crates/phs/src/php*` กำลังแก้อยู่ 11 error): ทดสอบและ build ใน git worktree ที่ scratchpad
  (HEAD + 4 ไฟล์ของเรา, `core.autocrlf false` ให้ .phs เป็น LF เหมือนต้นไม้หลัก) แล้วเอาไฟล์ที่ phs build เขียนกลับมา
  commit นี้จึงมีเฉพาะไฟล์ของเรา; `crates/phs/src/lib.rs` มีเฉพาะบรรทัด prelude (บรรทัดอื่นของ Studio ไม่แตะ)
- ทดสอบใน worktree: phs 77 + 40, phs-compile 57, เว็บ (หลัง phs build) ตามข้างล่าง
- HEAD 9be5fc3 วัดได้ต่ำกว่า 656e2c9 ราว 5% (p99 สูงกว่า) โค้ดที่เพิ่มไม่อยู่ในทางของคำขอ: ยังไม่รู้สาเหตุ ดูต่อถ้าด่านตรวจความเร็วมาถึง
- /speed: รอบที่ 4 ของหน้า 100 แถว 19,200; ขึ้นเว็บจริงแล้ว (เจ้านาย "Deploy from worktree"): รุ่น 813d37ba574c deploy จาก worktree, 49 วินาที; หน้าแรกของเว็บจริงหลัง nginx 25,039 req/s p50 0.26 ms (ก่อนรอบสาม 20,304)


## 2026-12-13 (ต่อ): พ4 ก4.1 code ของเว็บ PHP เป็น Rust (Phai Studio's session)

เจ้านาย: "Go on to ก4" (push รอคำสั่ง). รายละเอียดและตัวเลขใน Studio's docs/phs_blueprint.md พ4 ก4.1.
- **`phs::php::rt`** (`crates/phs/src/php/rt.rs`, commit f63fc58 แล้วต่อ): สิ่งที่ code ที่แปลงจาก PHP รันบน: `Value::Obj` (object เป็นตัวชี้),
  `ClassInfo`/`MethodInfo` ที่เว็บลงทะเบียน (`rt::register`), `new` `call` `scall` `invoke` `fcall`, `R = Result<Value, Throw>`, class
  exception ของ PHP 8, static ของ class/`global`/`static $x` (cell) อยู่หนึ่งคำขอ (`begin_request`), `set_path` เขียนลง array,
  `echo`/`ob_*`/`take_output`, `own_function`: ฟังก์ชันของ PHP ที่เขียนลงอาร์กิวเมนต์ (sort ทั้งหมด, array_push/pop/shift/unshift/splice) และ
  ของ object/class, `define`, `site_path` (`__DIR__`), `exit` (class `Phs\Exit` ที่ไม่ใช่ Throwable). `Func` คืน `R`: `func` ของหน้ายังเป็น
  ฟังก์ชันธรรมดา, `func_r` ของ code; `array_map`/`array_filter` ส่ง exception ต่อ (`f::CALLS_BACK`), หน้าใช้ `.page()` (exception ในหน้า =
  500 พร้อมข้อความ เหมือน PHP ที่ view ไม่ catch). `Array::remove` ไม่เป็นกำลังสอง (เว้นช่องแล้วบีบเมื่อว่างครึ่ง)
- **`crates/phs-convert/src/code.rs`** เขียนไฟล์ที่ประกาศ class/function เป็น `src/code/<ไฟล์>.rs` + `code/mod.rs` (ตาราง CLASSES FUNCTIONS
  CONSTS, `ready()`); วิธีเขียนอยู่หัวไฟล์ (ตัวแปร `let mut` ข้างบน, try เป็น label + match, switch ตกต่อ, `&` เขียนคืน...). `view::app_forward`
  เขียน `src/app.rs` ให้ชื่อที่หน้าเรียกไปที่ code จริง. `out.rs` ไม่แปลงโฟลเดอร์ `tests/` ของเว็บ, CONVERT.md มีส่วน "code ของเว็บ" (จุดนี้ต้องดู
  พร้อม code, ฟังก์ชันของ PHP ที่ยังไม่มี เรียงตามจำนวนครั้ง)
- **บัญชีไผ่:** 211 ไฟล์ 36,976 บรรทัด Rust (class 210, method 1,325) + หน้าจอ 243 `phs build` ผ่าน 156 วินาทีจากศูนย์; จุดนี้ต้องดู 36,
  ฟังก์ชันของ PHP ที่ยังไม่มี 119 ชื่อ (ก4.2). code ยังไม่อยู่ใน exe เพราะยังไม่มีหน้าที่เรียก (route มาใน ก4.3) แต่ rustc ตรวจครบทุกบรรทัด
- **ตรวจว่าทำเหมือน PHP:** `crates/phs-convert/tests/run_php.rs` แปลง `tests/php/*.php` สร้าง crate ใน tmp ของ cargo (target ของมันเอง)
  build แล้วรัน `main()` ของแต่ละตัว เทียบกับ `*.out` ที่ได้จาก `D:\DesktopServer\php82\php.exe x.php`: classes, flow, errors ตรงทุกตัวอักษร.
  เพิ่มโปรแกรม: เขียน .php ที่มี `function main()` และ `main();` ท้ายไฟล์ แล้วเขียน .out ด้วย php82
- Tests: phs-convert 24 + run_php 1, phs php 15 (รวม unset 200,000 ตัว), phs 80 + 40, phs-cli 37; clippy ไฟล์ของงานนี้สะอาด.
  `tests/dump_ast.rs` เป็นของสำรวจ (ไม่ commit)
- ที่ยังค้าง ไม่ใช่ของงานนี้: `from_phai_os` ล้มเหมือนเดิม (ดูข้างบน)
- ต่อไป: ก4.2 ฟังก์ชันของ PHP ที่ ERP ใช้ (regex ของเราเอง ก่อน: `preg_match` 114 ครั้ง), ก4.3 route/Request/PDO, ก4.4 view ที่ทำงานเอง

## 2026-12-13 (ต่อ): ด่านตรวจความเร็ว (phai-phs's session)

เจ้านาย: "ทำด่านตรวจความเร็วต่อเลย"; วิธีใช้และผลที่ลองอยู่ใน docs/bench.md "ด่านตรวจความเร็ว"
- `apps/phs/src/gate.rs` (`decide`, `median`, `mask`, `run`), `phs gate` ใน main.rs; `measure()` แยกออกจาก `bench()` ให้ใช้ร่วม
- เทส: `the_gate_decides_by_medians`, `medians_and_masks` (bins), `tests/gate.rs` (build เดียวกันทั้งสองข้างผ่าน, build ที่ไม่มีถูกบอกชื่อ)
- `bench/gate.sh`: ลองบน VPS ผ่าน (+2.3%) และกรณีที่ต้องไม่ผ่าน (−25.7%, exit 1); ไม่มีอะไรค้างบน VPS
- worktree ของรอบสามใน scratchpad ลบแล้ว (เจ้านาย "ลบ worktree ได้เลย") พร้อม junction ไป phai-sql (ลบแค่ลิงก์)

- Pushed to GitHub (เจ้านาย "แล้ว push เอาตัวนี้ละไปไว้บนเว็บ"): b0a10bc..b5ee81a, 17 commits (this session's and Studio's convert work); then deployed live
  from a clean worktree of b5ee81a (Studio's uncommitted php work left out) as 299254473ba4, 66 s, 27 pages checked before the swap

## 2026-12-13 (ต่อ): พ4 ก4.2 ฟังก์ชันของ PHP ที่บัญชีไผ่ใช้ (Phai Studio's session, Studio's phs_blueprint พ4)

เจ้านาย: "Go on to ก4.2". ทุกตัวเทียบกับ `D:\DesktopServer\php82\php.exe` (php 8.2)
- **`phs::php::re`** regex ของเราเอง (เขียนจากเอกสารของ PCRE ไม่ใช่ wrapper): backtracking มี stack ของตัวเอง, `/../flags` ตัวคั่นใดก็ได้
  (`i m s x u D U A`), class, `\d\w\s\h\v\R\N`, `\p{L,Lu,Ll,N,Nd,P,S,Z,M,Thai,Latin,Han,Any}`, POSIX class, anchor, group ชื่อ (สามแบบ),
  lookahead/lookbehind (ยาวคงที่ต่อทางเลือก), back reference, quantifier greedy/lazy/possessive, inline flag, `\Q..\E`. ไม่มี `u` อ่านเป็น byte.
  **ไม่ค้าง:** จำนวนก้าวมีเพดาน 20 ล้าน + 20 ต่อ byte ของข้อความ: `(a+)+$` กับ a 40 ตัวแล้ว b คืน false เหมือน PHP (backtrack limit),
  `.*?` บน 5 MB ทำเสร็จ. pattern compile ครั้งเดียวต่อ thread (เก็บ 4096)
- **`phs::php::preg`**: `preg_match`, `preg_match_all` (PATTERN/SET order, OFFSET_CAPTURE, UNMATCHED_AS_NULL, ชื่อ group), `preg_replace`
  (array, `$1 \1 ${1}`, limit, count), `preg_replace_callback`, `preg_split` (NO_EMPTY, DELIM_CAPTURE, OFFSET_CAPTURE), `preg_quote`, `preg_grep`,
  `preg_last_error(_msg)`; test `tests/preg.rs` 123 กรณีตรงกับ php 8.2
- **`Value::Bytes`**: string ที่ไม่ใช่ UTF-8 (ผลของ `pack`, `random_bytes`, `hash(.., true)`, `base64_decode`, ไฟล์) อยู่เป็น byte ครบ
  (`Value::from_bytes` ให้ `Str` เมื่อเป็น UTF-8), `strlen`/`substr`/`.`/`===`/`$s[i]` เป็น byte; `json_encode` ให้ false เหมือน PHP
- **`phs::php::hash`**: `hash`/`hash_hmac`/`hash_file` (md5 sha1 sha256 sha384 sha512 crc32b; ตัวอื่น ValueError), `hash_equals` (เวลาคงที่),
  `md5` `sha1` `crc32`, `random_bytes`/`random_int` (จาก kernel ไม่มี modulo bias), `password_hash`/`password_verify` (bcrypt `$2y$` ของเรา:
  ตาราง Blowfish คำนวณจากเลขฐานสิบหกของ π โดย `tools/pi-hex.py` ไม่ได้คัดลอก; ตรวจกับ hash ที่ `crypt()`/`password_hash` ของ PHP ทำ
  ทั้งสองทาง, รหัสยาวเกิน 72 byte ตัดเหมือน PHP; อ่าน `$6$` ด้วย), `password_needs_rehash`, `password_get_info`
- **`phs::php::text`**: string, base64 (strict), `pack`/`unpack` (ทุกรหัส), `iconv`/`mb_convert_encoding` (TIS-620, Windows-874 ใน iconv;
  mbstring ปฏิเสธเหมือน PHP), `parse_url`, `version_compare`, `filter_var`, `var_export`, คณิต, array ที่ขาด, `ini_*`, เขตเวลา
- **`phs::php::file`**: ไฟล์ในโฟลเดอร์ของเว็บ (`site_path`): อ่าน เขียน (LOCK_EX เขียนไฟล์ชั่วคราวแล้ว rename) `mkdir` `glob` (ไม่ระเบิดเวลา)
  `scandir` `realpath` `pathinfo`...; URL ใน `file_get_contents` เป็น false พร้อมจุดนี้ต้องดู
- **`phs::php::datetime`**: `DateTime`/`DateTimeImmutable`/`DateTimeZone`/`DateInterval`, `strtotime` (รูปแบบที่ ERP ใช้ + `next month`,
  `first day of`, `ago`...), `createFromFormat`, `diff` (เดือนนับแบบ PHP), `modify`, `setTimezone`; เขตเวลาที่ไม่มีเวลาฤดูร้อน
- **`f.rs`**: ฟังก์ชันในโมดูลอื่นอยู่ในตาราง `MORE_R`/`MORE_V` พร้อมทางของมันใน Rust: `f::rust_path`, `knows`, `throws`.
  **phs-convert ถามที่นี่** (`F_NAMES`/`CALLS_BACK`/`RT_OWN` ของมันเองหายไป, phs เป็น dependency ปกติ): รายชื่อของตัวเขียนกับของ phs
  ไม่มีวันแยกกัน. closure ที่รับ `&$v` (ที่ `array_walk` ส่ง) เขียนกลับให้ผู้เรียกแล้ว (เดิมเป็นจุดนี้ต้องดู)
- **ตรวจผ่านตัวแปลง:** `tests/php/dates.php`, `functions.php` (preg ที่เขียนลง `$m`, `parse_str`, `array_walk` by-ref, hash, pack, bytes,
  ไฟล์, exception ของ `intdiv` และ `hash`, bcrypt) แปลง build รัน: ตรงกับ php 8.2 ทุกตัวอักษร (`run_php` 5 โปรแกรม)
- **บัญชีไผ่:** แปลงใหม่ 10.3 วินาที, `phs build` ผ่าน 126.6 วินาที. ฟังก์ชันของ PHP ที่ยังไม่มี **119 → 39 ชื่อ**: เหลือแต่ของทีหลัง
  (session/header/`http_response_code` ของ ก4.3; curl, openssl, proc_open, stream/socket, gz/inflate, `getimagesizefromstring`)
- Tests: phs 82 + 40 + more 5 + preg 2, phs-convert 24 + run_php 1; clippy ไฟล์ของงานนี้สะอาด (เหลือ 2 ของ test เก่าใน rt.rs)
- ยังขาด: output ของ `echo`/`ob_*` เป็น String: ส่ง byte ออก (รูป, PDF) ต้องมี Response ที่เป็น byte ใน ก4.3
- ต่อไป: ก4.3 ชั้น pure (route, Request/Response/session/superglobals/CSRF, PDO บน phs-db), ก4.4 view ที่ทำงานเอง 45

## 2026-12-13 (ต่อ): ความเร็วรอบสี่ (phai-phs's session)

เจ้านาย: "ทำรอบต่อไปเลย"; รายละเอียดและตัวเลข docs/bench.md "รอบสี่". ด่านตรวจความเร็ว +16.2% (7 รอบ) ผ่าน
- phai-http `head_fields_into` (ส่งกลับ phai-os ด้วย: FROM-PHAI-OS.md), phs `server::head_of`, `out::ServerTiming`, `MoneyText`, `phs_put_url!`,
  `Out::url_str`, `Out::value_clean`; phs-compile: `phs_put_url!` และ CR LF -> LF ในข้อความของหน้า
- เจ้านาย: "เรื่องเงินบาท หรือเงินสกุลอื่นๆ เราแค่ estimate ให้เท่านั้น แล้วแต่ user จะแก้ไขเอง": baht()/money() เป็นค่าเริ่มต้น
  เขียนไว้ใน docs/phs.md; ฟังก์ชันเงินของเว็บเองที่คืน String ก็ได้ทางลัดอยู่แล้ว
- /speed: แถวที่ห้า 22,300 และวิธีวัดของรอบห้า; push (fbf8aec..3452807) และขึ้นเว็บจริงแล้ว (เจ้านาย "Push and deploy"): รุ่น df7b0dcedf79 จากสำเนาสะอาดของ 3452807, 49 วินาที; หน้าแรกบนเซิร์ฟเวอร์ 28,250 req/s p50 0.26 ms (ก่อนรอบนี้ 25,039), ไม่มี \r ในหน้าแล้ว


## 2026-12-13/14: พ4 ก4.3 เว็บ PHP รันด้วยทางเข้าของมันเอง (Phai Studio's session, Studio's phs_blueprint พ4)

เจ้านาย: "Go on to ก4.3". แผนที่ทำ (Studio 7a50731): ไม่เขียน route ของ ERP ใหม่ ให้ `public/index.php` ของมันทำงาน แล้ว phs เป็น PHP ให้มัน
- **commit ของงานนี้:** 96c8d3a (`php::sapi`, `php::serial`, route `[...rest]`), 107b1e6 (Reflection), 0cc7bde (`require`/`include` ตาราง
  ไฟล์ของเว็บ, ตัวอ่านค่า `config.php`, DirectoryIterator), bda65c3 (PDO บน phs-db), และ commit นี้ (หน้าทางเข้า, ต่อจนบัญชีไผ่รันได้)
- **PDO (phs-db `src/pdo.rs`)**: ไฟล์ Phai SQL ของเว็บไปทาง MySQL server ของ phai-sql เอง เปิดในโปรแกรมเดียวกันบน 127.0.0.1 (port ที่ระบบให้,
  ผู้ใช้ `phs` รหัสผ่านสุ่มทุกครั้งที่เริ่ม เก็บแค่ในไฟล์ผู้ใช้ของ phai-sql `data/_users.phdb`) เพื่อให้ SQL ของ MySQL ได้คำตอบแบบ MySQL
  (DECIMAL `"12.50"`, SHOW, SET, ตารางของคอลัมน์, รหัส error) โดยไม่ต้องเขียนซ้ำ; DSN/รหัสผ่านใน PHP ไม่ใช้. `exec` ส่งแบบข้อความ (DDL
  ได้), คำสั่งที่ server ไม่ยอม prepare (1295: `SHOW FULL COLUMNS`) ส่งแบบข้อความพร้อมค่าที่ quote แล้ว เหมือน pdo_mysql ทำ. RSA ของ
  rsa/crypto-bigint คอมไพล์แบบเร็วใน debug (login แรกเคยเกิน 10 วินาทีแล้วหลุด) และ login_timeout 120 วินาที (เฉพาะ client ในโปรแกรม)
- phai-data (Studio 3861206, 5c60f13): `Result1.kinds` และ `.tables` ของ MySQL prepared statement; phs-db `Table` ส่งต่อให้ `getColumnMeta`
- **หน้าทางเข้า**: `phs convert` เขียน `pages/[...path].rs` เมื่อเว็บมี `public/index.php` (แทน `pages/index.phs`): ทุกที่อยู่ (นอกจากไฟล์ใน
  `public/`) → `sapi::serve(req.incoming(..), "public/index.php")`, CSRF ของ phs ปิด (เว็บตรวจ token ของมันเอง); ใช้ PDO ก็ได้ phs-db ใน
  Cargo.toml และ `phs_db::pdo::ready()` ก่อน `code::ready()`. phs: `Request::incoming`, `Reply: From<sapi::Outgoing>`, `sapi::serve`,
  server บอก `php::rt::set_root(--root)`; `rt::class` หา class ของ library ที่ให้มาหลังตารางทำแล้วด้วย; ค่าคงที่ `PHP_URL_*` `ENT_XML1`
  `FILEINFO_MIME_TYPE` `PHP_BINARY`; phs-db หา `data/site.phdb` ใต้โฟลเดอร์ของเว็บ; **`phs dev` รันเว็บในโฟลเดอร์ของเว็บ** (`--root .`,
  current_dir) เหมือน `phs serve`: เดิม session และฐานข้อมูลไปอยู่ในโฟลเดอร์ที่สั่ง `phs dev`
- **ผลกับบัญชีไผ่ (ก4.3 เสร็จตามเกณฑ์):** แปลง 10.2 วินาที, `phs build` 246 วินาที, `phs dev` บนไฟล์ phai-sql ของ ก2 (สำเนาใน scratchpad,
  config.php ทำจาก config.example.php ไม่ใช่ของจริง, ผู้ใช้ทดสอบ `tester` role ADMIN ใส่ในสำเนาเท่านั้น). เทียบกับ **PHP 8.2 ตัวจริง**
  (php82 `-S` กับ ERP ชุดเดียวกัน ต่อ phai-sql-server บนสำเนาข้อมูลเดียวกัน): `/api/login` รหัสผิดและรหัสถูก ตอบเหมือนกันทุกไบต์ (CSRF,
  bcrypt, session ใหม่หลัง login), **API อ่านข้อมูล 108 ตัว (ทุก `#[Get('/api/...')]` ที่ไม่มีพารามิเตอร์ ยกเว้น install) เหมือนกันทุกไบต์ 107**
  ตัวที่ 108 `/api/users` ต่างแค่ `us_last_login`/`updated_at` (สองฝั่ง login คนละวินาที). สคริปต์เทียบ: scratchpad `cmp_erp.py` (ไม่ commit)
- **บั๊กของ phai-sql ที่เจอ (แก้แล้ว 2026-12-14 ตามคำเจ้านาย "Fix it here": phai-sql 5dff03d, `Database::inside()`; ลองบัญชีไผ่ที่แปลงแล้วบนไฟล์ WAL: login ผิด 422, ถูก 200, lg_hist ได้ 2 แถวที่มี created_at, integrity ok):** ไฟล์โหมด WAL + ตารางที่มี `DEFAULT CURRENT_TIMESTAMP`
  INSERT แล้ว panic `assertion failed: self.writing` (wal.rs:1019, debug build; release ไม่มี assert = ปล่อย write lock กลางคำสั่ง). ต้นเหตุ:
  `dml.rs` `default_of` เรียก `db.query("SELECT CURRENT_TIMESTAMP")` ซ้อน, `ReadGuard` drop → `unlock_if_idle` → ยังไม่มีการเปลี่ยน →
  `wal_end_write`. ทำซ้ำได้: `Database::create`, `PRAGMA journal_mode=WAL`, `CREATE TABLE t (id INTEGER PRIMARY KEY, a TEXT, b TEXT DEFAULT
  CURRENT_TIMESTAMP)`, `INSERT INTO t (a) VALUES ('x')`. บัญชีไผ่ทุกตารางที่มี `created_at` โดน; ทดสอบข้างบนจึงตั้งสำเนาเป็น
  `journal_mode=DELETE`. อีกเรื่อง (ช่องว่าง ไม่ใช่บั๊ก): server ของ phai-sql ไม่ prepare `SHOW ...` (MySQL 8 ทำได้) PDO จึงถอยไปส่งแบบข้อความ
- ยังไม่ได้/ต่อไป: หน้าที่ใช้ view/layout (`/login`, `/`) ตอบ 500 "View not found" = **ก4.4**; `$_FILES` (อัปโหลด) ยังว่าง; `set_error_handler`
  ยังไม่เรียก handler; bindParam ผูกค่าตอนเรียก; ไฟล์ที่ไม่ใช่ PHP ข้าง code (นอก public/) ไม่ได้คัดลอก; ไฟล์เข้ารหัสผ่าน PDO ยังไม่ทำ
  (บอกเป็น error); pg/tds/firebird ไม่บอก kinds
- Tests: phs 83 + 5 + 2 + 4 + 40, phs-compile 58, phs-convert 25 + run_php + run_site, phs-db 6 + pdo, phs-cli ทั้งหมดผ่าน; `tests/serve.rs`
  ตก 4 ครั้งระหว่างแก้ (16 วินาที: รุ่นที่ /boom ตอบ 500 ถูกรับ): 3 ครั้งตอนที่ server.rs ย้าย session ไปใต้ `--root` (เอาออกแล้ว, ใช้
  current_dir ของ `phs dev` แทน) และ 1 ครั้งหลังจากนั้น แล้วผ่าน 5 ครั้งติด (53 วินาที): ยังไม่รู้ต้นเหตุ ดูไว้

## 2026-12-14: พ4 ก4.4 เริ่มแล้ว (Studio's session; เจ้านาย: "Start ก4.4", แล้ว "ทำต่อไป เรื่อยๆ ให้จบเลยนะ")

- **ทางที่เลือก (เจ้านายแก้ได้):** เว็บที่มีทางเข้าเอง (`public/index.php` เป็น code) render view ของมันเอง (`View::file`: `is_file`,
  `extract`, `require`, `ob_*`) ดังนั้นตัวแปลงเขียน `views/` เป็น code ลงตารางไฟล์ของเว็บด้วย (out.rs `front`) ให้รันอย่างที่ PHP รัน
  ทุกไบต์ ไม่ผ่าน part ของ ก3; part `.phs` ของ ก3 ยังเขียนอยู่ (ไว้ให้คนรับเว็บไปเป็นของตัวเอง)
- แก้ตัวเขียน code (code.rs): ตัวแปรที่ส่งคืนให้ไฟล์ที่ include ชื่อ `s` และ by-ref ชื่อ `s` ชนกับตัวแปร `$s` ของ PHP (view 13 ไฟล์ build
  ไม่ผ่าน) เปลี่ยนเป็น `__s`/`__p` (ชื่อที่ขึ้นต้น `__` ของ PHP ถูกเติม `_` อยู่แล้ว). ทดสอบ: tests/site view มี `$s` และ `bump(int &$s)`,
  site.out ทำใหม่ด้วย php82: `cargo test -p phs-convert` ผ่านหมด
- บัญชีไผ่ (scratchpad erp3): view 288 ไฟล์อยู่ในตาราง, build ผ่าน, `/login` ตอบ 200 (12,541 byte; เดิม 500 "View not found"),
  login ผ่าน; `/` ครั้งแรก 500 ครั้งต่อมา 200 (12,541 byte เท่า /login: น่าจะส่งกลับไปหน้า login ยังไม่ได้ดู) ต้องตามต่อ
- **ต่อไป:** ตามว่า `/` ตอบอะไรหลัง login (session/redirect), หาที่อยู่ของหน้าในเมนู (`#[Get('/...')]` ที่ไม่ใช่ /api), เทียบกับ PHP 8.2
  แบบ ก4.3 (`cmp_erp.py` ใน scratchpad, php82 -S + phai-sql-server บนสำเนา) ทีละหน้า, แล้วจดใน phs_blueprint ก4.4.
  ระบบทดสอบ localhost/phaierp ของเจ้านายใช้ดูหน้าตาได้ (เจ้านาย: "เป็นแค่ระบบทดสอบ"; บัญชีอยู่ใน scratchpad `erp-admin.txt` ไม่ใส่ที่นี่)
- **ต่อ (2026-12-14 เช้า):** ข้อมูลสำหรับเทียบ: สำเนาเดิมมีแต่ seed (ไม่มีเอกสารเลย) จึงใช้ตัวโหลดข้อมูลตัวอย่างของ ERP เอง (`php bin/phai demo`:
  บริษัทสมมติ 2 เดือน ซื้อ ผลิต ขาย จ่าย ผ่าน API ของมัน) บนฝั่ง PHP (ผ่าน phai-sql-server) แล้วคัดลอกไฟล์เดียวกันให้ฝั่ง phs.
  เทียบ 139 หน้า (85 ไม่มีพารามิเตอร์, 54 ที่มีพารามิเตอร์เติมจากข้อมูล, ฟอร์ม `/new`): **เหมือน PHP 8.2 ทุกไบต์ 107 หน้า** (token CSRF
  ไม่นับ); ที่ต่างทั้งหมดคือ PDF/zip: หน้าพิมพ์ PHP ส่ง PDF ที่ Edge ทำ (`Pdf::fromHtml` เรียก browser ผ่าน `proc_open`) phs ส่ง HTML
  ให้ "Save as PDF" (phs ยังไม่มี `proc_open`), หน้าแรกต่างแค่ลิงก์ `?pdf=1`, `/etax/xml/{month}` ต้องการ `ZipArchive`. 9 แบบไม่มีข้อมูล
  ในชุดตัวอย่าง (envelopes, files, signatures, stock-counts) ยังไม่ได้เทียบ
- แก้: `[, $icon, $key]` (ช่องที่ข้าม) ใน `[...] =`/foreach (code.rs; tests/php/flow.php), `strtotime` วันในสัปดาห์ (`monday`,
  `next/last/this monday`, `monday this week`, `+2 sat`, `first monday of next month`...) ตาม php.net Relative Formats (datetime.rs;
  dates.php 87 กรณีเทียบ php82; `tues`/`thurs` PHP ไม่รับ phs ก็ไม่รับ; "<วัน> ... ago" ยังไม่ได้ดูว่า PHP ทำอย่างไร), `rt::register`
  หลังตารางถูกสร้าง (test 2 ตัวตกตามลำดับที่รัน) เก็บแบบ library ที่มาทีหลัง
- **ต่อ (2026-12-14 สาย): จุดที่ CONVERT.md ของ ERP ชี้ 23 จุด เหลือ 0.** ตัวเขียนโค้ด (code.rs) ทำได้แล้ว 3 อย่างที่เคยเขียนผิดแบบเงียบ:
  - `return` ใน try ที่มี finally (และใน catch): ค่าถูกเก็บไว้ (`__rv`), finally ทำก่อน แล้วจึงคืน ผ่าน finally ชั้นนอกด้วย; finally ที่
    `return` เองชนะ (ตาม PHP)
  - `use (&$x)`: ตัวแปรที่ closure ยืมแบบอ้างอิงเป็น "กล่อง" (`rt::bx`, object ที่ใช้ร่วมกัน) อ่าน/เขียนผ่านทางเดียวกับ global/static
    (`rt::cell*` รับทั้งชื่อและกล่องแล้ว: trait `CellKey`); closure ที่เรียกตัวเอง (`use (&$walk)`) เป็นวงที่ Arc ปล่อยเองไม่ได้ จึง
    `begin_request` เทกล่องของ request ก่อนทิ้ง (Weak list ตัดตัวที่ตายแล้วเมื่อยาวเกิน 1024)
  - `$h = &$a[$k]` (และ `&$this->p[$k]`): ชื่อนั้นกลายเป็นที่ตรงนั้นจนกว่าจะ `unset($h)` หรือออกจาก block; คีย์คิดครั้งเดียว; ช่องที่ยังไม่มี
    ถูกสร้างเป็น null ตาม PHP. `=&` แบบอื่น (`$a = &$b`) ยังเป็นจุดใน CONVERT.md
  - ทดสอบ: tests/php/refs.php (counter, errors[], tree ที่เดิน closure เรียกตัวเอง, ค่าที่เห็นหลังเปลี่ยน, closure ซ้อน, array_walk,
    finally 7 แบบ, Maps แบบ PdfKit Writer, holders แบบ PettyCash, alias ใน if) ผลเทียบ php82 ตรงทุกบรรทัด
  - ERP: แปลงใหม่ 139 หน้า ยังเหมือน PHP 107 หน้าเท่าเดิม (ที่ต่างคือ PDF/zip ดังข้างบน); สั่ง MRP (`POST /api/mrp/run`) ทั้งสองฝั่ง
    แล้ว `/api/mrp` ตรงกัน (เว้นเวลา): 6 รายการ ระดับ BOM จาก `$walk` ตรงกัน

## 2026-12-14: พ4 ก5 เริ่ม: proc_open, ZipArchive, zlib (Studio's session)
- **phs::php::proc** (ใหม่): `proc_open` (array = เรียกโปรแกรมตรง, string = ผ่าน shell `/bin/sh -c` / `cmd.exe /s /c`; descriptor `pipe`
  และ `file`; ตัวที่ไม่ให้มาไม่สืบจาก server แต่เป็น null; Windows ไม่เปิดหน้าต่าง console), `proc_close`, `is_resource` (resource เป็น
  object ของคลาส `Phs\Process`/`Phs\Stream` ที่ PHP ไม่เห็นชื่อ, `is_object` ตอบ false), `fclose`, `stream_get_contents`, `fread`, `fgets`,
  `feof`, `fwrite`/`fputs`, `getmypid`. ของที่ request ทิ้งไว้ (child ที่ยังรัน) ถูกหยุดเมื่อ request ถัดไปเริ่ม. ยังไม่มี `fopen` ของไฟล์
  (stream ทั้งหมดอยู่ที่เดียวกัน เพิ่มได้ง่าย)
- **ZipArchive** ตาม APPNOTE.TXT: open (CREATE, EXCL, OVERWRITE, ไฟล์ว่าง = ใหม่, ER_*), addFromString, addFile, getFromName,
  getNameIndex, locateName, deleteName, count, numFiles, close (ไม่มี entry = ไม่เขียน); deflate ด้วย **phai-gzip** (คัดจาก phai-os
  `f56d693` ไม่แก้: crates/phai-gzip, อยู่ในสคริปต์ from-phai-os.sh และ FROM-PHAI-OS.md แล้ว); อ่าน zip ที่ PHP (libzip) เขียน (test
  `reads_what_php_wrote`) และ php82 เปิด zip ที่ phs เขียนด้วย CHECKCONS ได้ Python `testzip` ผ่าน (ไม่ทำ ZIP64, เข้ารหัส)
- **zlib**: `gzdeflate/gzinflate`, `gzcompress/gzuncompress` (RFC 1950, Adler-32), `gzencode/gzdecode`; อ่าน bytes ที่ php82 ทำได้
- แก้ระหว่างทาง: `(string)` และ `strval()` ทำ bytes ที่ไม่ใช่ UTF-8 เสีย (PDF ที่อ่านจากไฟล์ออกมาเป็น EF BF BD) → `Value::strval()`
  เก็บ bytes ไว้; `"\xff"`/`"\377"` ในโค้ด PHP เคยเป็นตัวอักษร Latin-1 → ตอนนี้เป็น byte (`lex::raw_bytes`; ที่เป็น UTF-8 กลายเป็นข้อความ
  เช่น `"\xe0\xb8\x81"` = ก ตาม PHP); root ของเว็บเป็น path เต็ม (`__DIR__` ของ PHP เต็มเสมอ: Pdf.php ส่ง `file:///` ให้ Edge)
- tests/php/procs.php เทียบ php82 ตรง (pipe, exit code, stderr, fgets, file descriptor, bytes, ZipArchive 29 ค่า, zlib)
- ERP: แปลงใหม่ 139 หน้า **เหมือน PHP 127 หน้า**; ที่เหลือ 12 คือ PDF จาก Edge: ขนาดเท่ากัน ต่างแค่ `/CreationDate` และเลข node
  ภายในของ Edge ที่เปลี่ยนเองระหว่างรอบ (หน้าเดียวกันขอ 3 ครั้งทั้งสองฝั่ง: ตรงกันทุกไบต์เมื่อไม่นับวันที่; รอบสองหน้าที่ "ต่าง" สลับกันไป)
  CONVERT.md: ฟังก์ชันที่ยังไม่มี 31 → 21 (curl_*, openssl_*, getimagesizefromstring, stream_socket_* ...)
- ต้องรู้: Edge ครั้งแรกของเครื่องช้า (PHP ครั้งแรก 78 วินาที) phs dev ตัดหน้าที่เกิน 30 วินาที (503) ครั้งต่อไป ~10 วินาที. เครื่องที่ใช้
  `phai-pdf` (Phai Server) ไม่มีปัญหานี้
- **ต่อ ก5 (2026-12-14 บ่าย): tests/e2e ของบัญชีไผ่** (กำลังทำ; ทุกอย่างใน scratchpad ของ session ไม่ใช่ที่เก็บ):
  - phs-db: เมื่อ `PHS_DB` ชี้ MySQL server **โดยไม่ระบุฐาน** (`mysql://user:pw@host:port`) PDO ใช้ `dbname` ใน DSN อย่าง PHP (ตัวติดตั้งของเว็บ:
    ต่อ server, `CREATE DATABASE`, แล้วต่อด้วยชื่อ) connection แยกตามชื่อ; `PHS_DB` ที่ระบุฐานหรือไฟล์ของเว็บเอง: เหมือนเดิม (tests/pdo_dsn.rs)
  - `extension_loaded`: pdo/pdo_mysql (เมื่อมี phs-db), zip, zlib, session, reflection ตอบ true (ตัวติดตั้งของ ERP ตรวจ pdo_mysql)
  - วิธีรัน e2e: สำเนา ERP `e2e-php` (tests/e2e แก้ใน **สำเนา** เท่านั้น: `PHAI_DB_PORT` เพราะ DSN เดิมไม่มี port = 3306 คือ MySQL จริงของ
    DesktopServer ห้ามแตะ; `PHAI_SITE` = โฟลเดอร์ของเว็บที่ทดสอบ สำหรับ config.php/storage) ฝั่ง PHP: php -S 8097 + phai-sql-server
    `e2e-data` :3398; ฝั่ง phs: `phs convert e2e-php --out e2e-phs`, phai-sql-server `e2e-data2` :3397, `PHS_DB=mysql://phs:PW@127.0.0.1:3397 phs dev --listen 127.0.0.1:8081`
  - ผล PHP (baseline บน phai-sql-server): install 39, master 78, inventory 98, purchase 99, sales 97 ok; production 80 ok + 1 FAIL
    (URL ภาษาไทยไป php -S), accounting 182, ai 0 (FAIL ใน PHP เอง) ...
  - phs: install ตกที่ `Table 'phaierp_e2e.co_mstr' doesn't exist` หลังสร้าง schema; ทำซ้ำใน test กับ phai-sql ปัจจุบันไม่เจอ
    (tests/pdo_dsn.rs ผ่าน) ตัว phai-sql-server.exe release ที่ใช้เป็นของ 2026-12-13 13:37 (เก่ากว่า HEAD): กำลัง build จาก HEAD
    (git archive, ไม่เอางานค้างของ session อื่นใน src/server) แล้วลองใหม่
  - **พบและแก้:** install ตกเพราะ `phs convert` ไม่เอาไฟล์ที่ไม่ใช่ PHP ของเว็บมาด้วย (`database/schema/*.sql` ที่ตัวติดตั้งรัน: ไม่มีไฟล์ = ไม่มี
    คำสั่ง แล้ว UPDATE co_mstr ตก; log ของ phai-sql-server `--log` เห็นชัด). ตอนนี้ไฟล์ของเว็บเองที่ไม่ใช่ PHP ไปอยู่ที่เดิม (out.rs
    `the_site_s_own_files_go_with_it`), `storage/` ทำแค่โฟลเดอร์, ไม่เอา tests, vendor, dotfile, ชื่อที่ phs เขียนเอง; ลบจากเว็บแล้วลบตาม
  - phai-sql-server HEAD (build จาก git archive ใน scratchpad 19 นาที) ใช้แทนตัว release เก่าบนฝั่ง phs
  - **ทำแล้ว:** `set_time_limit` เป็นเวลาของหน้าเอง (24123e2); `$s[$i]` เป็นไบต์อย่าง PHP (3902412: เดิมไทยกลายเป็น U+FFFD, comment ใน schema เสีย)
  - **กำลังทำ:** `$x .= y` ของ phs คัดลอกทั้งสตริงทุกครั้ง (O(n²)): Installer::statements() ตัด seeds/10_geography.sql (692 KB, INSERT
    เดียว) ทีละไบต์ ค้างเกิน 300 วินาที. แผน: `Value::Str(Arc<String>)`, `Value::Bytes(Arc<Bin>)` (Bin จำว่า UTF-8 ถูกถึงไหน, เสียแน่หรือแค่
    หางไม่ครบ) และ `rt::append(&mut x, &y)` ต่อในที่เมื่อไม่มีใครถือร่วม (Arc::make_mut); converter เขียน `.=` บนตัวแปรเป็น rt::append
  - **ทำแล้ว:** `.=` ต่อในที่ (5d5bad4): install ของ ERP บน phs ผ่านแล้ว; connection ของ PDO ปิดเมื่อจบ request อย่าง PHP (`rt::on_request_end`,
    `pdo::close_all`): เดิมค้างไว้ข้าม request ทำให้ USE/SET/transaction ของ request ก่อนติดไป และ DROP DATABASE ของ e2e ถูก phai-sql ปฏิเสธ
  - phai-sql (บอก session ของมัน, ไม่ได้แก้ที่นั่น): `SELECT DATABASE()` เมื่อยังไม่เลือกฐานให้ 1046 แต่ MySQL ให้ NULL; `DROP DATABASE`
    ขณะ connection อื่นใช้อยู่ phai-sql ปฏิเสธ (1235) แต่ MySQL ทำได้
  - **ผล e2e บน phs รอบ 2 (14:30, ก่อน ec9a6eb..d403659 บางส่วน):** 02 install 36/39 (เดิม 10), 03 master 77/78, 04 inventory 98,
    05 purchase 99, 06 sales 97 (= PHP ทุกตัว), 07 production 80 + 1 FAIL ตัวเดียวกับที่ PHP ตกเอง (ชื่อไทยใน URL ของ php -S).
    รอบ 1: 08 accounting 150 (PHP 182), 09 ai 11 (PHP ล้มเองที่ 0), 10 security 40 (41), 11 demo 11, 12 petty-cash 37, 13 signatures 27
    (ยังไม่ได้เทียบกับ PHP: baseline ใน scratchpad e2e-php-all.txt มี 10 41, 11 12, 12 39)
  - **ทำแล้วหลังรอบ 2:** finfo/getimagesize (ec9a6eb), run_php 8 MB, preg บน bytes (f6f4b59), PATHINFO_*, inflate_init/add (3d522a1),
    phai-crypto PrivateKey sign_pkcs1 = bytes ของ OpenSSL (d403659)
  - **ต่อไป (e-Tax, 08 ที่เหลือ):** โมดูล `phs::php::openssl` ใหม่: `openssl_pkcs12_read` (RFC 7292: PFX, AuthenticatedSafe, bags;
    PBES2 = PBKDF2-HMAC-SHA256 + AES-256-CBC ที่ OpenSSL 3 ใช้ (e2e ทำด้วย openssl_pkcs12_export ของ php82), และแบบเก่า
    pbeWithSHAAnd3-KeyTripleDES-CBC / RC2-40 ของใบรับรองจาก CA ไทย: ต้องเขียน 3DES, RC2, SHA-1, KDF ของ PKCS#12 ภาคผนวก B; MAC),
    `openssl_pkey_get_private` (PEM PKCS#8/PKCS#1 → PrivateKey::from_pkcs8/from_der), `openssl_sign`/`openssl_verify`
    (OPENSSL_ALGO_SHA256/384/512 = 7/9/10?) ตรวจค่ากับ php82), `openssl_x509_parse` (อ่าน DER ด้วยโค้ดยกมาจาก phai-os phai-tls cert.rs),
    `openssl_error_string`. แล้ว **DOMDocument** (createElementNS, setAttribute, appendChild, documentElement, C14N 1.0 แบบ inclusive,
    saveXML) ที่ Xades.php และ EtaxXml.php ใช้: phs ยังไม่มี DOM เลย; phai-os phai-xml อ่านได้อย่างเดียว
  - flaky: `one_address_cannot_hold_the_threads` (ตอบภายใน 2 วินาที) ตกครั้งหนึ่งตอนเครื่องหนัก (e2e + build พร้อมกัน); รันเดี่ยวผ่าน 3/3
  - phai-sql (บอก session ของมัน): `SELECT DATABASE()` ไม่มีฐาน = 1046 (MySQL ให้ NULL); DROP DATABASE ขณะคนอื่นใช้ = 1235
  - **ชิ้นที่ PKCS#12 ต้องการ (ตรวจแล้ว 2026-12-14):** phai-crypto มี AES แค่ encrypt (ต้องเขียน inverse cipher FIPS 197 5.3 + CBC +
    PKCS#7 unpad), mac::Hash มีแค่ Sha256/Sha384 (ต้องเพิ่ม Sha1 และ Sha512 สำหรับ HMAC; SHA-1 มีใน phs `php::hash::sha1`),
    PBKDF2 (RFC 8018 5.2) ยังไม่มี, KDF ของ PKCS#12 (RFC 7292 ภาคผนวก B.2) ยังไม่มี, 3DES (SP 800-67) และ RC2 (RFC 2268) ยังไม่มี.
    ไฟล์ทดสอบ: ทำด้วย php82 แบบ e2e 08 (openssl.cnf เล็ก ๆ ใน temp, openssl_pkcs12_export) และแบบเก่า (`'encrypt_key_cipher'`? หรือ
    php82 + legacy.dll ที่ D:\DesktopServer\php82\extras\ssl) ; ค่า OPENSSL_ALGO_SHA1=1 SHA224=6 SHA256=7 SHA384=8 SHA512=9
  - **ความคืบหน้า openssl (2026-12-14 15:00):** phai-crypto มีแล้ว: PrivateKey sign (d403659), AES decrypt + cbc_decrypt (7823ac6),
    HMAC SHA-1/512 + pbkdf2 (ddcdfcd). ข้อมูลทดสอบจาก php82: `crates/phs/tests/data/test.p12` (+ README, ผลของ pkcs12_read,
    x509_parse, sign). **ขั้นต่อไป:** เขียน `crates/phs/src/php/openssl.rs` (DER, PFX → bags → PBES2 → PKCS#8 → PEM "BEGIN PRIVATE
    KEY"; cert → PEM "BEGIN CERTIFICATE"; MAC ตรวจด้วย KDF ของ PKCS#12 ภาคผนวก B.2 (ID 3) ไม่ใช่ PBKDF2; รหัสผ่านของ MAC เป็น BMPString
    + 00 00, ของ PBES2 เป็น UTF-8) แล้ว test เทียบ json ทั้งสามไฟล์; จากนั้น 3DES/RC2 ของไฟล์แบบเก่า, แล้ว DOMDocument + C14N
  - **openssl ใน phs แล้ว (2026-12-14):** `crates/phs/src/php/openssl.rs`: openssl_pkcs12_read (PBES2 PBKDF2 + AES-CBC, MAC ด้วย KDF
    ของ RFC 7292 B.2), openssl_pkey_get_private (PKCS#8/PKCS#1, PEM/DER), openssl_sign/verify (SHA-256/384/512), openssl_x509_parse
    (ทุกช่องเท่า PHP ยกเว้น `hash`, `purposes`; extensions ให้เป็น OID => hex ของ DER), openssl_error_string, class
    OpenSSLAsymmetricKey, OPENSSL_ALGO_*. test: ไฟล์ของ php82 อ่านได้ PEM เดียวกัน, ลายเซ็นเท่ากันทุกไบต์, procs.php เท่า PHP.
    **ยังไม่มี:** ไฟล์ .p12 แบบเก่า (3DES/RC2 ของ CA ไทยบางราย: บอกเป็นคำใน openssl_error_string), `hash`/`purposes` ของ x509_parse,
    `var_dump` (phs ไม่มีเลย!), แล้ว DOMDocument + DOMXPath + C14N
  - **แก้แล้ว:** `rt::register` แข่งกับ `table()`: ถ้าอีก thread สร้างตารางระหว่างที่ดูกับที่สร้าง class, function, const ของรอบนี้หาย
    (เทสต์ objects_classes_and_exceptions ตกบางครั้ง; เว็บจริงก็โดนได้ถ้ามีการหา class ก่อน ready()). ตอนนี้ที่ให้มาช้าเก็บเป็น late
    และหาได้หลังตาราง; รายการเดิมที่ให้ซ้ำทุก request ตรวจด้วย address ครั้งเดียว. `route::tests::many_routes_stay_fast` วัดเวลา:
    ตกได้ตอนเครื่องหนัก (e2e วิ่งอยู่), เดี่ยวผ่าน 3/3
  - **DOM ใน phs แล้ว (2026-12-14):** `crates/phs/src/php/dom.rs`: DOMDocument (createElement/NS, createTextNode, appendChild,
    insertBefore, removeChild, saveXML, loadXML, C14N, getElementsByTagName), DOMElement (set/get/has/removeAttribute,
    setAttributeNS ของ xmlns), DOMText, DOMNodeList (item, length), DOMXPath (registerNamespace, query/evaluate ของ path แบบ
    child step, `//`, `.`, `..`, `[@a="v"]`, `[n]`); property สด (textContent, parentNode, documentElement...) ผ่าน hook ใน
    Value::prop และ rt::set_prop. namespace ตอน appendChild ตามที่ php_dom (dom_reconcile_ns) ทำ, C14N 1.0 แบบ inclusive,
    saveXML ตาม libxml; ตัวอ่านจำกัดความลึก 256 อย่าง libxml, ไม่อ่าน DTD. procs.php dom_case เท่า PHP 8.2 ทุกไบต์.
    **ยังไม่มี:** formatOutput, DOMAttr, ฟังก์ชันและ axis อื่นของ XPath, C14N exclusive/with comments (โยน Error บอก)
  - **var_dump แล้ว** (scalar, float แบบ PHP 8, array, object, *RECURSION*); property ที่ไม่ public แสดงเป็น `:protected` เสมอ
    เพราะ ClassInfo.hidden ไม่แยก private กับ protected (ต้องเพิ่มใน converter ถ้าจะให้ตรง)
  - **สคริปต์ command line ของเว็บแล้ว (2026-12-14):** converter ถือไฟล์ไม่มีนามสกุลที่บรรทัดแรกเป็น `#!...php` (bin/phai,
    artisan) เป็น PHP: แปลงเข้า code/ ไม่คัดลอก, ตัด `#!` (เลขบรรทัดคงเดิม); main.rs ของเว็บที่แปลงตอบ `<site> cli bin/phai demo`
    (โฟลเดอร์เว็บคือที่รัน หรือ PHS_ROOT) ผ่าน `phs::php::sapi::cli`: $argv $argc $_SERVER (มี env), PHP_SAPI `cli` (เว็บเป็น `fpm-fcgi`),
    php_sapi_name, STDIN/STDOUT/STDERR (echo ที่ค้างออกก่อนเพื่อลำดับถูก), exit(n) เป็นสถานะ, exception ที่ไม่มีใครจับ 255.
    test: phs tests/cli.rs, out.rs. **e2e 11-demo ยังตก** เพราะเทสต์ของ ERP เรียก `php <site>/bin/phai` ตรง ๆ (ERP อ่านอย่างเดียว):
    ต้องให้เทสต์ของ ERP รับคำสั่ง CLI จาก env (เช่น PHAI_CLI) จึงจะลองบน phs ได้; ลองด้วยมือแทน
  - **.p12 แบบเก่าอ่านได้แล้ว:** 3DES (สองและสามกุญแจ) และ RC2 40/128 บิตของ RFC 7292 ภาคผนวก C (phai-crypto des.rs, rc2.rs ถอดอย่างเดียว);
    ไฟล์ทดสอบ test-3des.p12, test-legacy.p12 (แบบ Windows) ทำด้วย openssl 3.5.4 ของ Git ให้กุญแจและใบรับรองเดียวกัน

## 2026-12-14: Phai Converter (เจ้านาย: "ใช้ชื่อ Phai Converter เริ่มทำหน้าแรกเลย")
- ชื่อ: **แปลงโค้ดไผ่ · Phai Converter** (ชื่อไทยเป็นข้อเสนอของผม เจ้านายไม่ได้แย้ง; จดลง D:\Project.Rust\phai-names.md ด้วย)
- แผนเต็ม: docs/blueprint.md ข้อ 5.3. **หน้าแรก** (ฟอร์ม `.phf` ออกแบบใน Studio, โค้ดของโปรแกรมใน `.rs` ของฟอร์ม, ห้ามแก้ `_ui.rs`):
  กล่อง 1 ต้นทาง: ภาษา (ให้โปรแกรมดูให้ / PHP / TypeScript "กำลังมา"), โฟลเดอร์ (เลือก/ลากวาง), สรุปทันที (framework, ไฟล์, บรรทัด, TIS-620)
  กล่อง 2 ปลายทาง: โฟลเดอร์ (เสนอ `<ชื่อ>-phs`), เตือนถ้ามีของ, ห้ามอยู่ในต้นทาง
  กล่อง 3 ฐานข้อมูล: ใช้ฐานเดิม (host port user password db + ปุ่มทดสอบ) / ย้ายเข้า phai-sql (.phdb, phs convert-db) / ยังไม่ต่อ;
  รหัสผ่านไม่เขียนลงที่ใด. ปุ่ม "เริ่มแปลง" กดได้เมื่อสามกล่องผ่าน
- ที่ตั้งที่เสนอ: `apps/phai-converter` ใน phai-phs (ใช้ crate phs-convert ตรง ๆ) เป็นโปรเจกต์ Studio มี `.phj`; เพิ่มเข้า Phai.phw
  เมื่อเจ้านายบอก (หรือถือว่าคำว่า "เริ่มทำ" คือบอกแล้ว: ถามในรายงาน)
- ความเร็วที่วัดแล้ว (debug, เครื่องรัน e2e อยู่): 568 ไฟล์ 52,643 บรรทัด 42 วินาที; 1,984 ไฟล์ 141,391 บรรทัด 100 วินาที
  (เส้นตรง ~0.7-0.8 ms ต่อบรรทัด). e2e รอบ all3: 02 39, 03 78, 04 98, 05 99, 06 97, 07 80 (=PHP), 08 155 (PHP 182) ยังต้องดู
- **ทำแล้ว (a0f6c48):** `apps/phai-converter` โปรเจกต์ Studio (`.phj`, ฟอร์ม `src/main_window.phf`, ธีม `src/theme.css`), อยู่นอก
  workspace ของ phai-phs (`[workspace]` ของตัวเอง; phs ไม่รับ crate ข้างนอก). หน้าแรกทำงาน: ดูต้นทาง (ภาษา, ไม่เดินโฟลเดอร์ที่ไม่ใช่เว็บ,
  PHP/TypeScript), เสนอปลายทาง `<ชื่อ>-phs`, กันปลายทางในต้นทาง, ทดสอบฐานด้วยคำทักของ MySQL (ไม่ส่งรหัสผ่าน, 3 วินาที), ปุ่มเริ่มแปลง
  บอกว่าขาดอะไร. เทสต์ 3 ตัวผ่าน; ลองบนหน้าต่างจริงกับสำเนา ERP: "PHP · PHP ล้วน · 598 ไฟล์ · 3.5 MB". Studio ได้ `background-image: none`
  (phai-studio fb9ddc5). **ยังไม่ทำ:** เพิ่มเข้า Phai.phw (รอเจ้านาย), หน้า ตรวจ/แปลง/ลองรัน/ผล, ลากโฟลเดอร์มาวาง, การ์ดพื้นขาว (group ยังไม่วาด
  background ของ CSS), ข้อความ error ของธีมบอก selector ผิด (":root.contrast" ทั้งที่ผิดที่ button.primary:disabled; ดูใน phai-theme)

## 2026-12-14: e2e รอบ all3 จบ (phs หลัง a6bf1f8: openssl, DOM, var_dump; ยังไม่มี CLI, 3DES)
02 39, 03 78, 04 98, 05 99, 06 97, 07 80, 10 41, 12 39, 13 36 = PHP. ต่าง:
- 08 155 (PHP 182): e-Tax XML 4 ข้อ ได้ JSON แทน XML (`$xml` เป็น "Array") ทั้งที่ทุกฟังก์ชันที่ Etax.php ใช้ phs มีแล้ว
  (openssl_pkcs12_read/sign/verify/x509_parse, DOM createElementNS/C14N, DOMXPath). **ถัดไป:** ดู JSON error ที่ /api/etax/<inv>/xml ตอบ
  (เพิ่มบรรทัดพิมพ์ `$xml` หลังบรรทัด 449 ของ scratchpad/e2e-php/tests/e2e/08-accounting.php แล้วรันชุด 08 ชุดเดียว; env ของ run:
  PHAI_URL=http://127.0.0.1:8081 PHAI_DB_HOST=127.0.0.1 PHAI_DB_PORT=3397 PHAI_DB_USER=phs PHAI_DB_PASS=(ไฟล์ลับใน scratchpad), PHAI_SITE=โฟลเดอร์เว็บที่แปลงแล้ว)
  แล้วเทียบกับ PHP ข้อที่ผิดอาจเป็นที่ DOM/openssl ของเรากับข้อมูลจริง (ใบรับรองจาก openssl_csr_sign ของ PHP 8.2 ไม่ใช่ไฟล์ทดสอบเรา)
- 09 11: AI ปิด (PHP เองล้มทั้งชุด) · 11 11: `php bin/phai` ตรง ๆ (ทดสอบของ ERP ต้องรับคำสั่งจาก env) · 07: ข้อเดียวกับ PHP
- 14 36: "boss signs with his saved signature" 503 เกิน 30 วินาที (`/invoices/IV2026110001/print` ก็เกิน 30 วินาทีใน e2e-phs-dev9.log): หน้าพิมพ์ช้าบน debug build: วัดกับ release
- phs dev ของรอบนี้ยังฟังที่ 8081 (PID 13380 ของ session นี้)

## 2026-12-14: Phai Converter หน้า 2 (ตรวจและแปลง) และ e-Tax บน phs
- **Phai Converter (ad9db2d):** ฟอร์มมี `tabs` ที่ซ่อน (`pages`, แบบ template wizard ของ Studio) หน้า 0 ตั้งค่า หน้า 1 ตรวจและแปลง.
  `src/run.rs`: ตรวจในโปรแกรม (phs_convert::read_site: ตัวเลข + รายการจุดต้องดู สูงสุด 3,000 แถว) แล้ว `phs convert --out` เป็นโปรแกรมแยก
  (หยุดได้) แล้ว `phs convert-db` เมื่อย้ายฐาน (รหัสผ่านทาง env PHS_DB_PASSWORD เท่านั้น). `run_one` ยกมาจาก Studio apps/studio/src/php_convert.rs.
  เทสต์ 7 ตัวผ่าน; บนหน้าต่างจริงกับสำเนา ERP: 598 ไฟล์ 57,211 บรรทัด อ่านไม่ได้ 0 จุดต้องดู 24, เขียนเสร็จ 6.1 วินาที.
  **ยังไม่ทำ:** คำอธิบายจุดต้องดู (Hard.what) เป็นอังกฤษ: ให้ phs-convert ให้ภาษาไทยก่อน; ตัวเลข 24 (จุดในโค้ด) ต่างจาก 119 ในรายงาน
  (จุดในหน้าจอ views) ควรแสดงทั้งสองแบบ; ตรวจขั้น 1 หยุดกลางทางไม่ได้ (ผลถูกทิ้ง); หน้า 3 ลองรัน, หน้า 4 ผล; ลากโฟลเดอร์มาวาง.
- **e-Tax (898ccee):** สาเหตุที่ชุด 08 ได้ JSON แทน XML: Xades.php ทำ UUID ด้วย `$b[6] = chr(...)` บน random_bytes (เขียนสตริงตามตำแหน่ง)
  ที่ phs ไม่รองรับ และ createElement('ram:ID') ที่ phs โยน Namespace Error. แก้ทั้งสอง ตรงกับ PHP ทุกไบต์ (procs.php),
  ลายเซ็น XAdES ที่ phs ทำ ตรวจด้วย openssl_verify ของ PHP ผ่าน (1). ยังต้องรันชุด 08 ทั้งชุดอีกรอบ (phs dev ต้องเริ่มด้วย
  `PHS_DB=mysql://phs:...@127.0.0.1:3397` ไม่งั้นเว็บเขียนฐานลง data/ ของตัวเอง).
- ข้อสังเกต: PHP 8 `$s = ''; $s['k'] = 1` ไม่แปลงเป็น array แล้ว (Error) แต่ rt ยังแปลง (set_path แถว `Value::Str(s) if s.is_empty()`) ยังไม่แก้
- **Phai Converter ตารางรายไฟล์ (เจ้านาย 2026-12-14: "เอาใส่ datagrid ... มี status ... คลิกเปิดดูได้ว่า ทำไม convert ไม่ได้ ชี้จุด
  หรือ ทำ remark ในไฟล์เลย"):** grid `files` หนึ่งแถวต่อไฟล์ (✓ แปลงได้ / ⚠ ต้องดู / ✗ อ่านไม่ได้ มีสี, เรียง กรอง ค้นหา Ctrl+F
  ส่งออกได้จาก grid ของ Studio) คลิกแล้วโค้ดของไฟล์ขึ้นข้างล่าง มีเลขบรรทัด ▶ ที่จุด เหตุผลใต้บรรทัด เลือกและเลื่อนไปจุดแรก.
  phs convert เขียน remark `/* ⚠ phs convert: FILE:LINE: เหตุผล · โค้ด PHP */` ในไฟล์ .rs ตรงที่แปลงไม่ได้ (70db46e) และหน้าต่างอ่าน
  remark กลับมาใส่ตาราง. ข้อความของตัวอ่านเป็นไทยก่อนแล้ว. ทดสอบ: converter 8, phs-convert 27 + run_php + run_site; บนหน้าต่างจริงกับ ERP.
  ไม่เขียนลงไฟล์ PHP ต้นทาง (ตัวแปลงอ่านอย่างเดียว).
- ชุด 08 บน phs หลังแก้ e-Tax: **181** (PHP 182) e-Tax ผ่านทั้ง 4 ข้อ เหลือ "payment voucher print" ยังไม่ได้ดู
- **เว็บแอป (PWA) ทุกเว็บ phs** (เจ้านาย 2026-12-14: "บันทึกเป็น icon แบบ pwa ได้ไหม", "เป็นเว็บ app"): `phs web-app DIR [--name --short
  --color --icon img/x.svg] [--off]` เขียน public/manifest.webmanifest, phs-sw.js, phs-app.js (และ phs-icon.svg ถ้าไม่ให้ไอคอน); เมื่อมี
  manifest phs ใส่ link กับ script ก่อน `</head>` ทุกหน้า (crates/phs/src/web_app.rs). worker ไม่เก็บหน้า (ข้อมูลของคน) เก็บเฉพาะไฟล์
  css/js/font/รูป สูงสุด 300 ไม่มีเน็ตขึ้นหน้าบอก. ลองกับบัญชีไผ่ (erp3): Edge headless ลง worker ได้ (activated) manifest และไอคอนถูก.
  เบราว์เซอร์ในแอป Claude ไม่ยอมลง worker. ยังไม่ทำ: เว็บใต้ path (/erp/), ไอคอน PNG ของ iPhone (apple-touch-icon), ช่องใน Phai Converter.
- **phs ไม่ใส่ CSP ให้หน้าที่แปลงจาก PHP แล้ว** (859ed0e): สคริปต์ในหน้าของบัญชีไผ่ถูกบล็อก เดือนขึ้น "undefined 2026"
- **Phai Converter ไม่มีหน้าลองรัน** (เจ้านาย 2026-12-14: "convert เสร็จไม่ต้องเปิดเว็บทดสอบนะ เปิด studio ของ project นี้มาเลย", "ไม่ต้องทดลองอะไรเลย
  แต่ convert และ บอกว่า บันทัดไหน ที่ convert ไม่ได้ พอ ใส่ comment ไว้ให้มันไปแก้เอง", "ตัว convert เราต้องแปลงให้ได้มากที่สุด เป็นพอ"): แปลงเสร็จแล้วเปิด
  `<ปลายทาง>/<name>.phj` ในสตูดิโอไผ่ทันที (หา PHAI_STUDIO, %LOCALAPPDATA%\Programs\Phai Studio, PATH, ข้างโปรแกรม); ไม่มี Studio บอกว่าไม่มี
  และมีปุ่ม "ดาวน์โหลด Studio" ไป phai-studio.monrak.net ("ถ้าไม่ได้ลง studio ก็บอกว่า ไม่มี studio ให้ไป download"). ลองบนหน้าต่างจริง 2026-12-14: ERP 570 ไฟล์
  52,793 บรรทัด 14 จุดต้องดู แล้ว Studio 0.2.26 เปิดโปรเจกต์ขึ้นมาเอง. หน้าลองรันที่เขียนไว้ (เปิดเว็บ PHP กับ phs เทียบทุกหน้า) ไม่ได้ commit
  (ลองแล้วพบ: phs ตอบ 500 ทุกหน้าที่ต้องเข้าระบบเมื่อใช้ config.php ของเว็บเดิม: ยังไม่ได้ดูสาเหตุ).
- **ฐานข้อมูลในหน้า 1 เลือกได้อย่างเดียวว่าใช้ฐานไหน** (เจ้านาย: "database ให้เป็น combobox สิ", "ใส่ phai sql ด้วย", "เลือก database คือต้องการจะใช้
  database ไหน ไม่ต้องมี login database นั้นๆ"): combobox ฐานข้อมูลไผ่ (Phai SQL) / MySQL / MariaDB ไม่มีช่องเครื่อง พอร์ต ผู้ใช้ รหัส; ที่เลือกเขียนลง
  Cargo.toml ของเว็บใหม่ `[package.metadata.phs] database = "phai-sql" | "mysql"` (ยังไม่มีใครอ่าน: Studio กับ phs ใช้ต่อได้). การย้ายข้อมูลเข้า .phdb
  (phs convert-db) ไม่อยู่ในหน้าต่างแล้ว ยังใช้จาก CLI ได้.
- Studio: แม่แบบ wizard ใช้ `tab_strip = false` แทน `visible = false` (เปิดมาว่าง) ff96901 ใน phai-studio; หน้าต่างแปลงโค้ดไผ่ก็เช่นกัน.
- **14 จุดต้องดูของ ERP เหลือ 0** (เจ้านาย 2026-12-14 "Fix the 14 spots"): 13 จุดเป็นตัวตรวจ (lib.rs Look) บอกเกินจริง: `include $file`,
  `new $class`, `->$p`, `->$m()`, `::$m()`, `global`, `call_user_func`, `compact('a')`, `extract` (EXTR_OVERWRITE/SKIP) code.rs เขียนและรันได้อยู่แล้ว
  ตอนนี้ตัวตรวจบอกเฉพาะที่แปลงไม่ได้จริง (eval, $$name, create_function, get_defined_vars, parse_str 1 ตัว, assert สตริง, compact ชื่อจากค่า,
  extract แบบอื่น). อีก 1 จุดเป็นบั๊กจริง: ไฟล์ที่ขึ้นต้นด้วย `#!/usr/bin/env php` (bin/phai) ตัวเขียนใช้ชื่อ (`use`) ของคำสั่งแรก คือบรรทัด #! ที่ยัง
  ไม่มี use จึงหา constructor ของ `new InstallInput(db_host: ...)` ไม่เจอ; แก้: lex ข้ามบรรทัด #! อย่าง PHP CLI (ไม่ส่งออก เลขบรรทัดคงเดิม)
  และใช้ชื่อ ณ คำสั่งสุดท้ายของ namespace แรก. เทสต์ `a_scripts_first_line_is_skipped_and_its_names_hold`, `what_is_hard_is_found` ปรับ.
  phs-convert lib 28, run_php, run_site ผ่าน. แปลง ERP ใหม่: remark ⚠ ในโค้ด 0. ที่เหลือจริง: ฟังก์ชัน PHP 12 ตัวที่ phs::php ยังไม่มี
  (curl_*, stream_socket_*, stream_context_create, opcache_invalidate, http_get_last_response_headers) เรียกแล้วเกิด exception.

## 2026-12-14: phai-tls (TLS 1.3 ของไผ่เอง) และ curl_* / stream_socket_* ใน phs (Studio's session)

เจ้านาย: "ทำเลย ข้อ 1 กับ 2 ... อันไหนไม่มี เราก็เขียนใหม่". Rust std ไม่มี HTTP/TLS จึงเขียนเอง
- `crates/phai-tls`: TLS 1.3 ฝั่งผู้ขอ (RFC 8446) บน phai-crypto: X25519, P-256/P-384 ผ่าน HelloRetryRequest,
  AES-128/256-GCM, ChaCha20-Poly1305, CertificateVerify ECDSA และ RSA-PSS; ตรวจใบรับรอง X.509 (ชื่อ, เวลา, CA,
  ลายเซ็น, EKU) ถึงรากของเครื่อง (Windows ROOT store, Linux bundles, หรือ PHAI_TLS_CA_FILE). เทสต์ 5 ข้อ
  (สร้าง chain เองแล้วลองทุกทางที่ต้องปฏิเสธ) และ `examples/get.rs`
- ลองของจริง: example.com, google, cloudflare, github, api.openai.com, api.anthropic.com, phai-studio.monrak.net,
  scb.co.th, kasikornbank.com, bot.or.th, mozilla.org ได้หมด (handshake 57-232 ms)
- `crates/phs/src/php/net.rs`: curl_init/setopt/setopt_array/exec/getinfo/error/errno/close/reset/version
  (POST, header, chunked, gzip, redirect, timeout, multipart), stream_socket_client (tcp:// ssl://),
  stream_socket_enable_crypto (STARTTLS), stream_set_timeout; socket เป็น `Phs\Stream` ใน proc.rs จึงใช้ fgets/fwrite/fclose ได้.
  เทสต์ 6 ข้อบนเซิร์ฟเวอร์ในเครื่อง + ของจริงเมื่อ PHAI_TLS_NET=1 (4 เว็บได้ 200, smtp.gmail.com:587 STARTTLS ได้ถึง AUTH)
- TLS 1.2 (เจ้านาย: "มันก็ต้องทำทั้ง 1.1, 1.2, 1.3 ไหมน่ะ"; ตกลงทำ 1.2 กับ 1.3, ไม่ทำ 1.1/1.0 เพราะ RFC 8996 เลิกแล้ว):
  ECDHE + AEAD เท่านั้น (AES-GCM, ChaCha20), extended master secret (RFC 7627), กันการถูกบังคับลดรุ่น (DOWNGRD).
  ไม่มี RSA key transport, CBC, renegotiation. ได้กับ rd.go.th (กรมสรรพากร, P-384, AES-256-GCM) และ badssl ecc256/ecc384/
  rsa2048/rsa4096/sha256; expired, wrong.host, self-signed, untrusted-root ถูกปฏิเสธพร้อมเหตุผล. PRF ตรง test vector.
  จุดที่เจอระหว่างทาง: record หลัง ServerHello ต้องเป็น 3.3 (ไม่งั้นได้ illegal_parameter / protocol_version);
  ECDSA ใน 1.2 บอกแค่ hash (0603 = SHA-512 บน P-256) จึงตัด hash ให้เท่าเส้นโค้ง (FIPS 186-4). PHAI_TLS_DEBUG=1 พิมพ์ชนิด record
- ตรวจการเพิกถอน (`src/revoke.rs`, เจ้านาย: "Yes, add it"): OCSP ที่เซิร์ฟเวอร์แนบมา (status_request, ทั้ง 1.3 และ 1.2),
  ถาม OCSP responder (RFC 6960, CertID SHA-1), แล้ว CRL (RFC 5280) จำไว้ในหน่วยความจำจนถึง nextUpdate (256 รายการ, CRL ไม่เกิน 32 MB).
  เชื่อเฉพาะคำตอบที่ผู้ออกใบเซ็นหรือ responder ที่ผู้ออกมอบ (id-kp-OCSPSigning), สดอยู่, ตรง serial. `Config.revocation`:
  Off / Soft (ค่าเริ่ม: เพิกถอน=ปฏิเสธ, ถามไม่ได้=ผ่าน เหมือนเบราว์เซอร์) / Hard. ตรวจเฉพาะใบของเซิร์ฟเวอร์ ไม่ตรวจ CA ชั้นกลาง.
  ของจริง: example.com และ kasikornbank (stapled), github (Sectigo OCSP), rd.go.th (DigiCert OCSP), phai-studio.monrak.net,
  mozilla, google (CRL), revoked.badssl.com ถูกปฏิเสธ (CRL ของ Let's Encrypt) → curl error 60. เทสต์ใหม่ 3 ข้อ (OCSP ดี/เพิกถอน/
  คนอื่นเซ็น/เก่า/อนาคต/responder ที่ได้รับมอบและไม่ได้, CRL, ที่อยู่ในใบรับรอง). การเชื่อมต่อครั้งแรกช้าลง (google 137→466 ms)
- ยังไม่ได้ทำ: stream_context_create (http),
  http_get_last_response_headers, การทดสอบผ่านหน้า ERP ที่แปลงแล้ว, กุญแจแบบทนควอนตัม (X25519MLKEM768), ECH

## 2026-12-14 (ต่อ): curl และอีเมลผ่านหน้า ERP ที่แปลงแล้ว (Studio's session)

เจ้านาย: "Yes, test ERP". แปลง ERP (scratchpad `erp-php`) ใหม่เป็น `erp4` ด้วย phs วันนี้ (5.4 วินาที; ฟังก์ชันที่ขาดเหลือ 3:
stream_context_create, http_get_last_response_headers, opcache_invalidate); config และ data/site.phdb คัดลอกจาก erp3
(port ฐานข้อมูลใน config ของสำเนาเปลี่ยนเป็น 3399 กันไม่ให้แตะ MySQL จริง 3306); `phs dev` build 298 วินาที.
สคริปต์ `net-try/drive.py` (scratchpad, ไม่ commit) ใช้ API ของ ERP เอง: login tester, PUT /api/settings/etax, POST
/api/settings/etax/test, PUT /api/settings/ai, POST /api/ai/chat. `ai.endpoint` ใส่ใน config ของสำเนา (หน้าตั้งค่าไม่มีช่องนี้).
- เซิร์ฟเวอร์จำลอง (`net-try/standin.py`): อีเมลทดสอบ 200 (0.64 s) อีเมลที่รับได้ถอดหัวเรื่องและเนื้อความไทยถูก; AI 200 (1.14 s)
  คำถามไทยไปถึงพร้อม x-api-key และ anthropic-version คำตอบกลับมาในหน้า
- ของจริงไม่ใช้บัญชี: smtp.gmail.com:587 STARTTLS แล้ว Gmail ตอบ 530 Authentication Required กลับมาในหน้า (Gmail ตอบอย่างนี้หลัง
  STARTTLS เท่านั้น = TLS ผ่าน stream_socket_enable_crypto จริง), api.anthropic.com ด้วย key ปลอม: 401 invalid x-api-key กลับมาเป็น 502
- แก้: `extension_loaded('curl')` และ `'openssl'` ตอบ true (Chat::enabled ของ ERP ตรวจ curl: AI เปิดไม่ได้ถ้าไม่ตอบ)
- หลังแปลง CSRF token ของ session ใหม่ถูกสร้างเมื่อเปิดหน้าถัดไป (เหมือน PHP)

## 2026-12-14 (ค่ำ): ฟังก์ชันสุดท้ายของ ERP และขอบเขตของตัวแปลง (Studio's session)

เจ้านาย: "Yes, write them". `stream_context_create`, `stream_context_get_options`, `file_get_contents('http(s)://…', false, $ctx)`
(method, header, content, timeout, user_agent, ignore_errors, follow_location, max_redirects, ssl verify_peer; 4xx/5xx = false
เว้นแต่ ignore_errors), `http_get_last_response_headers` / `http_clear_last_response_headers` (หัวทุกคำตอบเรียงกันเมื่อตาม redirect),
`opcache_invalidate` (false อย่าง PHP ที่ไม่มี OPcache). curl กับ http stream ใช้ `transfer()` เดียวกัน; ส่ง `Connection: close`
ครั้งเดียวเสมอ, ไม่เติม Host ถ้าหน้าใส่เอง. เทสต์ net 7 ข้อ; phs 102, phs-convert ทั้งหมดผ่าน. แปลง ERP ใหม่ (erp5): **ฟังก์ชันที่ขาด 0**.
ขอบเขต (เจ้านาย): "การช่วย dev ให้ convert php เป็น phs มันยากมาก เราช่วยแค่นี้พอ", "เรื่องส่งเมล์ เขาต้องไป set เองให้ได้":
ไม่ทำส่วนตั้งค่าของเว็บ; help ตั้ง SMTP ถ้าทำ อยู่ในคู่มือภายหลัง. บันทึกทั้งหมดใน docs/convert-blueprint.md ข้อ 0, 1, 5, 8.

## 2026-12-14 (ปิดคืนนี้): อยู่ตรงไหน และต่อจากตรงไหน (Studio's session)

เจ้านาย: "พักก่อนคืนนี้ มีอะไร ก็เขียนไว้ใน handoff". push แล้วทั้ง phai-phs (ถึง 4ac0394) และ phai-studio (ถึง 0f2bf11) ตามคำเจ้านาย.
- **สถานะ:** แปลงบัญชีไผ่ (Phai ERP) ได้โดยไม่มีฟังก์ชัน PHP ขาด (0); phai-tls TLS 1.3 + 1.2 + ตรวจการเพิกถอน; curl, socket, STARTTLS,
  http stream ผ่านหน้า ERP ที่แปลงแล้วจริง. รายละเอียดและตัวเลขทั้งหมด: docs/convert-blueprint.md ข้อ 0, 1, 5.
- **ขอบเขต (เจ้านาย):** ตัวแปลงช่วยแค่แปลงให้มากที่สุด บอกบรรทัดที่แปลงไม่ได้ เปิด Studio; ไม่ทำส่วนตั้งค่าของเว็บ (SMTP ฯลฯ).
- **ต่อไป (blueprint ข้อ 8):** 1) Pattern JSON (ข้อ 4) รอเจ้านายแก้ข้อเสนอก่อน อย่าเริ่มเอง; 2) หน้าจอ 45 หน้าที่ยังไม่เป็น `.phs`;
  3) TypeScript/Node. ของ phai-tls ที่รู้ว่ายังไม่มี: ตรวจการเพิกถอนของ CA ชั้นกลาง, X25519MLKEM768, ECH (ทำเมื่อเจ้านายสั่ง).
- **ค้างบอกคนอื่น:** session ของ phai-os เรื่อง phai-crypto (FROM-PHAI-OS.md); session ของ phai-sql เรื่องช่องว่าง 1046 และ 1235.
- **อย่าแตะ:** `Cargo.lock` ที่แก้ค้างใน phai-studio ไม่ใช่ของ session นี้ (ไม่ได้ commit ไม่ได้ push); ใน phai-phs ห้าม commit
  `phs-logos.zip` และ `crates/phs-convert/tests/dump_ast.rs`; ERP ต้นฉบับ D:\DesktopServer\www\phaierp อ่านอย่างเดียว, MySQL จริง 3306 ห้ามแตะ.
- **ของใน scratchpad (ไม่ commit, หายได้เมื่อเครื่องล้าง):** `erp4` (สำเนาที่ลองอีเมล/AI; config ชี้ฐาน 3399 และ endpoint AI เป็นของทดสอบ),
  `erp5` (แปลงล่าสุด), `net-try/standin.py` (AI + SMTP จำลอง), `net-try/drive.py` (ขับ API ของ ERP). ไม่มีเซิร์ฟเวอร์ของ session นี้ค้าง.
- **วิธีลองซ้ำ:** `PHAI_TLS_NET=1 cargo test -p phs --lib net::` (ต่อเครื่องจริง), `cargo run -p phai-tls --example get -- HOST`
  (`PHAI_TLS_DEBUG=1` เห็นชนิด record และแหล่งที่ตอบการเพิกถอน); build ด้วย `CARGO_TARGET_DIR=target/k6` เมื่อ phs.exe ของ DesktopServer ถือ target/debug.

## 2026-12-14 (ดึก): ไอคอนของแปลงโค้ดไผ่ (Studio's session)

เจ้านาย: "อยากได้ icon phs converter", "ไปดู phs logo". ไอคอนทำจากโลโก้ของภาษาไผ่ที่เจ้านายใช้ (docs/brand/logo, วงรีแดง ขอบเขียว
"phs" เขียวขอบขาว; ไม่ใช่ร่าง phs-mark.svg สีส้ม): วงรีอยู่ล่าง, หน้าโค้ดสีเทา "<?" มุมซ้ายบน, ลูกศรเขียวขอบขาวพาเข้าวงรี.
`docs/brand/logo/phai-converter-logo.svg` (+ .png 256) → `apps/phai-converter/phai-converter.ico` ด้วย `phai-icon ico` (9 ขนาด 16-256),
ชื่อใน Cargo.toml `[package.metadata.phai] icon`. ดูแล้ว: ไอคอนของ exe ใน Explorer และมุมหน้าต่างขึ้นถูก, 16/32/48 อ่านได้บนพื้นขาวและดำ.
Studio ได้ skewX/skewY ใน phai-icon (ตัวอักษรเอียงของโลโก้) จากงานนี้.

## 2026-12-15: งานโค้ดจากข้อตัดสิน "ตามเสนอ" (Studio's session จดไว้)

เจ้านายตอบ "ตามเสนอ" ต่อ blueprint-conflicts.md ข้อ 21-25 blueprint.md, convert-blueprint.md และ decisions.md แก้ตามแล้ว **ต้องทำ (งานโค้ด):**
- **ทิ้งสำเนา phai-tls, phai-ssh, phai-http ของ repo นี้** ใช้ของ phai-os ผ่าน path dependency (`../phai-os/crates/...`) ลำดับ: รอให้ phai-os
  ยก TLS 1.2 ฝั่งขอจาก `crates/phai-tls/src/client.rs` ของที่นี่เข้า phai-tls ของมันก่อน (งานของ phai-os, docs/status.md ท้ายไฟล์)
  แล้วจึงสลับ; ส่วนที่ phai-os ยังไม่มี (revoke.rs, roots.rs, ฝั่งขอของ phai-http ที่ curl ใช้ ...) ยกไปที่นั่นพร้อมเทสต์ก่อนสลับ
  เสร็จเมื่อ `crates/phai-tls`, `crates/phai-ssh`, `crates/phai-http` ไม่อยู่ใน repo นี้ และเทสต์ net ของ phs ผ่านกับของ phai-os
- **`apps/phai-converter` ใช้ฟอร์มของ Studio** (`phai-studio/apps/studio/src/php_convert.phf` และโค้ดของมัน) แทน `main_window.phf` ของตัวเอง
  ถ้าฟอร์มของ Studio ขาดอะไรที่หน้าต่างนี้มี (ช่องเลือกแพลตฟอร์ม, ปุ่มเพิ่ม pattern) เพิ่มที่ Studio (ลูกแก้แม่) แล้วจึงลบหน้าต่างของที่นี่
- ERP ที่แปลงแล้วไปอยู่ใน repository ใหม่ `phai-erp` เมื่อเจ้านายสั่งเริ่ม ยังไม่สร้าง

## 2026-12-15: where the load test's 503 went (Studio's session, at the owner's word; stopped partway, the owner: "unfinished is fine")

Found (load test `crates/phs/examples/load.rs`, 10,000 keep-alive connections, run again today at commit 0e4d86d,
level 10,000 alone: 9,940 connections, 9,940 answers 200, 0 counted 503, 60 refused at connect, p99 8.3 s; the server's
log said "refused 503 the lobby is full" about 2,500 times):
1. **The lobby's 503s went to kept connections with nothing asked.** At 10,000 the client finished only one round in
   the 2 s (each connection asked once, 9,940 = 9,940); after its answer each kept connection went to the lobby (at most
   `queue` = 2,816), the rest were "the lobby is full": a 503 written to a connection whose client had not asked again
   and never did within the level, so nothing could count it. An unasked 503 is also wrong in itself (a client reads it as
   the answer to its next request).
2. **The closer lost 503s under a flood.** `closer()` was one thread taking turned-away connections one at a time,
   blocking on each (write, then read up to 200 ms waiting for the visitor to close, up to 1 s); its queue held 256.
   A flood filled it within a second and `try_send` failed silently: the connection was dropped with its request
   unread, which is a reset, and a reset throws away the 503 the visitor had not read yet.
3. **The refused connects (os error 10061) and the long p99** are not in the turn-away path: std's `TcpListener`
   listens with a backlog of 128, so 10,000 connecting at once overflow it (Windows retries SYN, then 10061), and
   load.rs writes each request right after its connect, then connects the rest of its share before reading, so a
   request's measured time includes the later connects' waits. Left: a larger backlog (needs the socket made before
   `listen`, no crate: FFI or phai-sys) and load.rs connecting all, then writing, then reading.

Done, **not committed** (crates/phs/src/server.rs, builds; `cargo test -p phs --test server -- a_full_queue keep_alive
kept_connection`: 5 passed in 1.09 s):
- `closer()` rewritten: one thread holding turned-away connections without blocking (`Closing`: the 503/429 with
  Retry-After written at once, `shutdown(Write)`, then reads until the visitor closes, 64 KB or 1 s), at most 4,096
  (`CLOSING_MOST`, its queue as long; past it the oldest let go), napping 1-10 ms by `recv_timeout`.
- `turn_away(closer, conn, status)` for every hand-off (accept, lobby, refused uploads); the closer's queue full, it
  answers on the spot without waiting (`turn_away_at_once`) instead of dropping.
- the lobby full: a kept connection with nothing asked (`count > 0`, `pre` empty) is closed gently, no 503 (logged
  status 0 "a kept connection closed: the lobby is full"); one whose request is coming still gets the 503.

Left, in order:
1. The test (≤10 s) in crates/phs/tests/server.rs: `threads: 1, queue: 1`, `/hold` held, then e.g. 300 clients from
   one thread each send a request (some with a body never read) and only then read: each must get 503 with
   `Retry-After` (300 > the old 256, so it fails on the old closer).
2. `cargo run -p phs --example load -- 2 --levels 200,10000` (rows to docs/load-history.csv), compare with the rows
   of 15:46: 503 counted, p99. Expect the 10,000 level's 503s still 0 while one round outlasts 2 s (point 1): say so.
3. The phs crate's whole suite once, its time written; commit server.rs and the test by name
   "(Studio's session, at the owner's word)"; docs/status.md's load section updated.
4. Points in 3 above (backlog, load.rs measuring) when the owner says.

### 2026-12-15 (later): finished (Studio's session, at the owner's word: "ก็แก้ไปสิให้จบๆ")

Committed what the section above left, and its point 4:
- crates/phs/src/server.rs: the non-blocking closer, `turn_away`, the lobby's gentle close (as above); `Config::backlog`
  (4,096; `--backlog N`, 0: std's 128), bound through `phai_sys::listen::bind`; at start, Linux's `somaxconn` below it
  is said.
- crates/phai-sys/src/listen.rs (new): a listener with a chosen backlog. Unix: std binds, `listen(2)` again with the
  backlog. Windows: `WSASocketW`, `bind`, `listen(SOMAXCONN_HINT)` (200-65,535), handed to `TcpListener`. Tests: 600
  connect while nobody accepts (std's listener refused connection 128, checked), a taken address says `AddrInUse`,
  IPv6, 0 = std's. phai-os has its own phai-sys: it may take this file when its session wants it.
- crates/phs/examples/load.rs: every connection made and asked once before the clock starts (not counted).
- crates/phs/tests/server.rs: `a_flood_turned_away_reads_its_503` (threads 1, queue 1, 300 POSTs with bodies the server
  never reads, read only after all: each 503 with Retry-After; 0.08 s; on the old server.rs it failed at connection 257
  with os error 10053 after 52 s) and `a_full_lobby_closes_a_quiet_kept_connection_without_a_503` (old: got the unasked
  503). `/gate` with its own `GATE`.
- Suites: phs 156 passed in 16 s (34 s with the build); phai-sys 39 passed.
- Numbers (docs/load-history.csv, rows of 16:01; docs/status.md's table): at 10,000, refused at connect 245 to 0,
  503 counted 0 to 6,246, p99 20,175 ms to 1,867 ms, 748 to 4,199 req/s.

Left: the lobby holds `queue` connections, so 10,000 kept visitors cannot all stay kept (about 3,200 do here); a room
for quiet kept connections of its own (and its limit against open files) when the owner wants it.

## 2026-12-16: ใบรับรองของตัวรัน PHS (Studio's session, at the owner's word "ทำใบรับรองให้ phai-sql, phai-phs ด้วยสิ")

ตัวรันของ PHS เป็นประตู (blueprint-conflicts.md 4ข) จึงต้องมีใบรับรองแบบเดียวกับ phai-os (`phai-os/docs/cert/README.md`):
- `docs/cert/phs.md` ใหม่: สเปก (RFC 9112, FastCGI 1.0, RFC 7578, RFC 3986, RFC 6265, Fetch Metadata, CSP) โยงกับ test ที่มีอยู่แล้ว,
  เวลาคงที่, เพดาน 17 ข้อพร้อม test, และ fuzz
- `crates/phs/tests/no_unsafe.rs`: ล้มเมื่อ crate ใดที่ข้อมูลของผู้เข้าชมไปถึงเอา `#![forbid(unsafe_code)]` ออก (บทเรียน 2 ใน status.md) และพบว่า
  phs-db ยังไม่มี จึงเพิ่มให้แล้ว (ไม่มี `unsafe` ในนั้น) status.md เขียนว่า phai-crypto เป็น forbid แต่จริงเป็น `deny` แบบมีที่ยกเว้นที่เดียว แก้แล้ว
- ใบยังไม่ครบ ยังขาด: fuzz อย่างละ 2 ชั่วโมงบนโค้ดล่าสุด, งบหน่วยความจำต่อคำขอ และการย้ายไปใช้ชุดเดียวของ phai-os (phai-http,
  phai-tls, phai-crypto, phai-ssh ของ PHS แยกทางไปแล้ว ดู docs/cert/phs.md "ที่ยังขาด" ข้อ 3) ซึ่งรอเจ้าของสั่ง


## 2026-12-16: phs 0.2.0 on the VPS (phai-sql's session, at the owner's word "ไปดู phs ซิว่ามี update อะไรไหม ถ้ามี ก็ compile ใหม่ ใส่ version ใหม่")

- The VPS ran /usr/bin/phs of 2026-12-13 17:52 (0.1.0); 52 commits to the runtime came after it. Version 0.2.0
  (workspace and phs-db), CHANGELOG `## 0.2.0 | รุ่นทดสอบ` with 14-16 Dec (the site reads its version from there).
- Built: phs.exe (Windows, 5.5 MB), x86_64-unknown-linux-musl (6.1 MB, sha256 2792d869...0edd1446c) and, new,
  aarch64-unknown-linux-musl (5.8 MB). Note: `-p phs` is the library, the program is `-p phs-cli`.
- Tests: phs 157 pass (release); phs-cli 39 + 2 pass; gate and serve pass in debug (their test site runs only
  under debug_assertions: they fail in --release, which is not a bug). **from_phai_os fails**: phai-os changed
  phai-http (tests), phai-crypto (af, argon2), phai-sys (acl, home, listen), phai-tar, phai-ssh (auth, server)
  after they were copied. Not taken here: `sh crates/from-phai-os.sh`, the tests, FROM-PHAI-OS.md is the next job of
  this repository's session (and the certificate's "one copy in phai-os" waits on the owner).
- VPS: old program kept as /usr/bin/phs.0.1.0, the new one installed, `systemctl restart phs`: active, 0.2.0.
  The website by `phs deploy` (build 752712b469d4, 27 pages checked before the swap, 48 s); the page says 0.2.0,
  `phs status` clean. website/src/phs_site.rs and website/Cargo.lock are what that build wrote.
- Left alone: crates/phs-convert/tests/dump_ast.rs (another session's, untracked).

## 2026-12-16: งบหน่วยความจำต่อคำขอ (Studio's session, sub-agent)

ปิดช่องที่ 2 ของใบรับรองตัวรัน (docs/cert/phs.md, บทเรียน 4 ใน docs/status.md): หน้าเดียวกินหน่วยความจำทั้งเครื่องไม่ได้แล้ว
- `crates/phai-alloc`: `Counted<A>` ห่อ allocator ใดก็ได้ นับไบต์ของ thread ที่ `arm` ไว้ (thread-local ไม่มี destructor) และ `Watch`
  ให้ watch ของ server อ่านจาก thread อื่น ทำไมแบบนี้: allocator โยน panic ไม่ได้ (UB) และตอบว่าจองไม่ได้ก็ปิดทั้ง process บน stable
  จึงมีสองเส้น: เกินเส้นอ่อน (`--max-memory`, 256 MB) ยังจองให้แต่ทำเครื่องหมาย จุดปลอดภัย (`Out` ทุกการเขียน, `Answer::page`, `Answer::reply`)
  คืน error ธรรมดา หน้าจบ ตอบ 500 thread เดิมทำงานต่อ; การจองที่จะเกินเส้นแข็ง (1.5 เท่า) ไม่ถูกจอง thread หลับถาวรใน allocator
  (`thread::sleep` ไม่จองหน่วยความจำ) watch ตอบ 500 และเริ่ม thread ใหม่แทนภายในครึ่งวินาที; thread ที่หลับครบเท่าจำนวน thread หรือหลับแล้ว
  เริ่ม thread แทนไม่ได้ (อาจถือ lock อยู่): process ปิดตัวเอง status 70 ให้ `phs serve` เปิดใหม่
- `crates/phs`: global allocator เป็น `Counted<Shards>` บน musl และ `Counted<System>` ที่อื่น (phai-alloc จึงเป็น dependency ทุกระบบ);
  `Config::max_memory`, `--max-memory MB` (0: ไม่มีงบ); นับเฉพาะตอนหน้าเว็บรัน; `phs serve` ส่ง `max_memory` จาก phs.toml
- tests: `a_page_past_its_memory_budget_is_stopped_at_a_write` (8 MB, 500 ใน 0.04 s, thread เดิมตอบ `/` และ `/big` 10,000 แถวได้),
  `a_page_that_grows_without_writing_is_frozen_and_replaced` (500 ภายใน 0.6 s, แทน 1 ตัว, คำขอถัดไป 200),
  `frozen_threads_end_the_process_before_they_add_up` (lib), `the_budget_counts_an_armed_thread` (phai-alloc)
- ชุดเต็ม (debug, ผลเก็บใน out/test-*-2026-12-16-memory.txt): phs 160 ผ่าน (lib 103, server 44, more 5, sapi 4, preg 2, cli 1, no_unsafe 1),
  phai-alloc 5, phs-cli 39 + from_studio 2 + gate 1 + serve 1 ผ่าน; `from_phai_os` ตกเหมือนก่อนงานนี้ (สำเนาของ phai-os ตามหลัง: ดูหัวข้อ phs 0.2.0)
- ที่ยังไม่นับ: thread ที่หน้าเว็บเริ่มเอง (โค้ดของเจ้าของเว็บ) เขียนไว้ใน docs/cert/phs.md
- fuzz อย่างละ 2 ชั่วโมง เริ่มแล้วต่อจากนี้ ทีละตัว: `sh out/fuzz-2h/run.sh` ผลที่ `out/fuzz-2h/<ตัวอ่าน>.txt`, input ที่เจอที่ `out/fuzz-2h/found`
  ผล 2026-12-17 (docs/cert/phs.md ข้อ 4): http, fastcgi, multipart, path, escape, compile ครบ 2 ชั่วโมง ไม่เจอในตัวอ่าน; "ค้าง" 1 ครั้งที่ http เป็นของเครื่องมือ
  fuzz (ล้าง %TEMP% ระหว่างจับเวลา) แก้แล้วใน c9d2d1a; toml 350,280,000 และ phsa 440,000 จบ 13:21 ไม่เจอ: fuzz 2 ชั่วโมงครบ 8 ตัว (Studio's session)
- ไม่แตะ: crates/phs-convert/src/out.rs (มีคนแก้ค้างไว้ ไม่ใช่งานนี้) และ crates/phs-convert/tests/dump_ast.rs

## phai-studio.monrak.net converted (2026-12-16, Studio's session, sub-agent)

phai-studio's `site/` (PHP: index.php, board.php) converted into `phai-studio/site-phs` (its README: build, run, the
comparison, a deploy proposal; nothing deployed). Found and fixed here: b289d29 `fopen` on files, `flock`, `ftruncate`,
`fseek`, `ftell`, `rewind`, `fflush`, `getenv`, `strtr` (tests/php/files.php against php 8.2); 9454623 phs convert: a site
without PDO built `phs_db::pdo::ready()` (did not build), and the front controller's top level is the global scope
(`global $x` in a function reads it: code::write_entry; run_site covers it). 23 of 36 requests byte-identical with php -S.
**Left for phai-phs:** (1) the board: PDO through phs-db to phai-sql's in-process MySQL server never answers its first
`CREATE TABLE IF NOT EXISTS topics (... INTEGER PRIMARY KEY ...)` (fresh file too; PHS_DB_LOG=1 shows it sent; with or
without `PRAGMA journal_mode = WAL`): the page times out, 503; (2) `public/help/` is not served as `help/index.html`
(phs answers 308 to `/help`, then the front controller); (3) phs sets `phs_csrf` on pages whose `CSRF = false`. Not
changed: crates/phs's server files (the memory-budget work was under way).

## 2026-12-17: phs-form อ่าน request ได้ และ set_chart / set_tooltip (phai-phs's session, ตามคำขอของ phai-os)

คำขอของ session phai-os (เจ้านาย: "ส่งคำขอให้ phai-phs"): แดชบอร์ดของ Phai Server เป็น PHS site (`phs new --form`) ที่ phaid ส่งต่อ
`/phai/dash...` มาพร้อม `Phai-Session: <token>` และเว็บต้องอ่าน token นั้นใน `load` เพื่อถาม phaid ต่อ; และกราฟกับ ToolTip ชื่อเดียวกับฟอร์มบน Windows/Phai OS
- `crates/phs-form`: `Ui::for_request(form, req)` (show/post ใช้ตัวนี้) คัดลอก header และ query ลง `Ui`: **`Ui::header(name)`** (ชื่อตัวเล็กใหญ่ก็ได้)
  และ **`Ui::query(name)`** อ่านได้ทั้งใน `load` และ method ของปุ่ม; ทางนี้ไม่ต้องแก้ตัวเขียน `_ui.rs` ของ Studio (`load(&mut self, ui, db)` เดิม)
  ฟอร์ม phs ที่มีอยู่จึงไม่ต้อง `--gen` ใหม่ ถ้าคิดไว้: ไม่เกิน `MAX_HEADERS` (100) ตัว ชื่อไม่เกิน 64 ไบต์ ค่าไม่เกิน `MAX_HEADER` (8 KB) ตัวที่เกินไม่ถูก
  คัดลอก (อ่านได้ None ไม่ตัดครึ่ง); `Cookie` ไม่ให้อ่าน (session เป็นของ phs); ไม่ถูกเก็บใน state ใน session และไม่เขียนลงหน้า; `Ui::new` ที่ทำเองอ่านไม่ได้อะไร
- **`Ui::set_chart(id, Chart)`**, `Ui::chart_mut(id)`, **`Ui::set_tooltip(id, words)`** (คำว่าง: เอาออก; เป็น `title=` ในหน้า), `Ui::tooltip(id)`;
  `phs_form::Chart` คือ `phai_chart::Chart` ที่ `load` ใส่ใส่ใหม่ทุก request; ที่ method ของปุ่มใส่ตามไปถึงหน้าหลัง 303: ToolTip อยู่ใน state
  (บรรทัด `p`, คำไม่เกิน 1 KB, ทั้งชุดแทนของ `load` แบบ hidden/off) กราฟอยู่ในหน่วยความจำของ process ภายใต้ชื่อสุ่ม 32 ตัวที่ state ถือไว้ (บรรทัด `g`)
  หน้าเอาไปได้ครั้งเดียว ไม่เกิน `CARRY_CELLS` (2,000,000 ช่อง: ป้ายและค่า) ทั้งหมด เก่าสุดถูกปล่อยก่อน อยู่ได้ `CARRY_FOR` (10 นาที);
  เซิร์ฟเวอร์เริ่มใหม่ กราฟนั้นหาย หน้าแสดงที่ `load` วาด
- `crates/phs`: `Request::headers()`; สำหรับเทสต์นอก phs: `Request::with_sessions(store)` และ `Request::fields_set()` (doc(hidden))
- Studio 698bffb (children change the mother): `phai-form/src/phs.rs` รับ `chart` บนฟอร์มเว็บแล้ว (เดิมอ่านฟอร์มไม่ผ่าน ทั้งที่ `phai_surface::html` วาดเป็น SVG ได้แล้ว)
  และ `PLAIN_CSS` มี `.phai-chart { display: block; max-width: 100%; height: auto; }` (หดตามจอโทรศัพท์ได้ เพราะ SVG มี viewBox); docs/phaiform.md บอก method ใหม่
- เทสต์ (`crates/phs-form/src/tests.rs`): `load_reads_the_request` (header/query, ขีดจำกัด, ไม่มี Cookie, ไม่อยู่ใน state ไม่อยู่ในหน้า),
  `charts_and_tooltips_survive_the_button` (GET → POST กดปุ่ม → 303 → GET ด้วย session จริง: กราฟของ load และของปุ่มอยู่ทั้งคู่, ToolTip ของปุ่มทับของ load,
  แสดงครั้งเดียว), `charts_kept_for_the_page_are_bounded` (ที่เก็บของตัวเอง ไม่ชนเทสต์อื่น); phs-form ทั้งชุด 11 ผ่าน
- ชุดเต็มของ phs (มีเมธอดเพิ่ม 3 ตัว): lib 103, server 44, more 5, sapi 4, preg 2, cli 1, no_unsafe 1 ผ่าน; ระหว่างนั้นเจอ `a_forged_upload_keeps_no_file`
  ตกหนึ่งครั้ง (รันเดี่ยวผ่าน): มันนับไฟล์ชั่วคราวทันทีหลัง 403 แต่ไฟล์หายหลังคำตอบออกไปแล้ว แก้ให้รอด้วย `soon(...)` เหมือนเทสต์ข้างบน; server 44 ผ่านอีกรอบ

## 2026-12-17: ประตูชุดเดียว: PHS ใช้ crate ของ phai-os (Studio's session, sub-agent)

ตามคำสั่งของเจ้านาย (blueprint-conflicts.md 4ก/4ข: ประตูแต่ละตัวมีชุดเดียว อยู่ที่ phai-os) และ "ถ้าคนที่โหลด phs ไปติดตั้งเองล่ะ
ซึ่งไม่ใช่ phai-os", "อาจจะบน windows หรือ linux":

- **ที่อยู่ของ crate:** phai-http, phai-tls, phai-crypto, phai-ssh, phai-sys, phai-beneath, phai-box, phai-tar และ phai-fw อ่านจาก
  `../phai-os/crates` ด้วย path (Cargo.toml ของ apps/phs, crates/phs, phs-db, phs-form, apps/phs-fuzz) สำเนาใน `crates/` ลบแล้ว พร้อม
  `crates/FROM-PHAI-OS.md`, `TO-PHAI-OS.patch`, `from-phai-os.sh` และ `apps/phs/tests/from_phai_os.rs` ที่ใช้คุมสำเนา phai-gzip และ
  phai-alloc ยังเป็นของ PHS เอง (phai-gzip ตัวหลักตอนนี้อยู่ที่ phai-studio และแยกทางกันแล้ว: ยังไม่ได้รวม)
- **ยกไป phai-os ก่อน (phai-os 9025334):** ของที่ PHS ทำเพิ่มในสำเนาทั้งหมด รวมแบบ 3 ทาง พร้อม test: การล้างความลับของ phai-crypto
  ที่ไม่ใช้ `unsafe` (`forbid` ทั้ง crate), RSA `from_pkcs8` และลายเซ็นที่ตรงกับ OpenSSL, `aes::cbc_decrypt`, `pbkdf2` SHA-384,
  `des`/`rc2` ถอดอย่างเดียวสำหรับ PKCS #12 รุ่นเก่า (ข้อยกเว้นเขียนใน phai-os docs/security.md 5), TLS client เป็น `phai_tls::client`,
  `phai_sys::listen` และ `signal`, การแก้ความปลอดภัยของ phai-beneath และ phai-box, keep-alive ของ phai-http
  ที่ไม่ยกไป: `mac::sha1`/`mac::pbkdf2` ของ PHS (phai-os มี `md::sha1` และ `pbkdf2` อยู่แล้ว: `openssl.rs` เปลี่ยนไปใช้),
  การลบแบบ volatile ที่ต้องใช้ `unsafe`, ECDH ผ่าน twin ที่เวลาไม่คงที่ (ใช้ p256/p384 ของ phai-os), การปฏิเสธ INTEGER 0 ใน DER
- **HTTPS ที่ PHS ถือเอง:** ใบรับรอง ECDSA P-256 จาก Let's Encrypt (blueprint ข้อ 5 "ต่อจากนั้น", decisions.md 2026-12-17)
  RSA ยังอยู่สำหรับลงลายเซ็น e-Tax และตรวจลายเซ็น
- **ติดตั้งโดยไม่มี phai-os:** `phs` ที่ติดตั้งเป็นไฟล์เดียว (crate อยู่ข้างในแล้ว); ชุดซอร์สทำด้วย `tools/package.sh` ที่พา crate ของ phai-os
  มาใน `vendor/phai-os/crates` (เขียน `[workspace.package]` ของ phai-os ลงไป, LICENSE ของ phai-os ไปด้วย, Cargo.toml ของชุดชี้ไป vendor/)
  `PHS_PACKAGE_BUILD=1` แกะในโฟลเดอร์ว่างแล้ว build เองด้วย `.cargo/config.toml` ตั้ง `+crt-static` ให้ Windows: `phs.exe` ไม่ต้องมี VCRUNTIME
  ผลแต่ละ OS อยู่ใน docs/cert/phs.md ข้อที่ยังขาด 3 (ปิดแล้ว): Linux x86_64 รันจริงบน Alpine (ผู้ใช้ธรรมดา, ตอบหน้าใน 2 วินาที), Linux ARM64
  ใต้ qemu-aarch64 (`phs --version` และโปรแกรมของเว็บตอบหน้า; `phs serve` เต็มรูปต้องเครื่อง ARM จริง), Windows x86_64 จากโฟลเดอร์ว่าง,
  ชุดซอร์ส build ได้บน Windows และจากชุดนั้นได้ `phs` ทั้งสาม target
- **พบและแก้:** `phs serve --state` แบบ path สัมพัทธ์ไม่เคยเริ่มเว็บบน Linux (ENOENT): Engine ทำ path เต็มก่อน + test;
  `proc.rs` เตือน unused_mut ใน build ของ Linux; phai-fw ของ phai-os ไม่เปิด IPP 631 ที่ firewall.conf บน CD เปิด (แก้ใน phai-os)
- **Test** (Windows, debug): workspace 319 ผ่าน 0 ตก 2 ข้าม (26 ชุด, หลังแก้สองข้อข้างบน); phs-db 9, phs-form 11, phs-convert-db 2 จาก 3
  (`a_server_made_a_file` ต้องมี MySQL ที่ 127.0.0.1:3306 ซึ่งไม่ได้เปิด), phs-fuzz build ได้; phai-os ทั้ง workspace 1,840 ผ่าน
  (constant_time control ล้มเพราะเครื่องไม่นิ่ง เหมือนที่ HEAD เดิม)
- **ยังเหลือ:**
  1. รุ่นบน GitHub: เมื่อ `kirati-ai/phai-os` เปิดให้ทุกคน Cargo.toml เปลี่ยนเป็น git dependency ตรึงที่ tag ของ phai-os
     (`phai-crypto = { git = "https://github.com/kirati-ai/phai-os", tag = "..." }`) ระหว่างนี้ชุดซอร์สของ `tools/package.sh` คือทางของคนที่ไม่มี phai-os
  2. build ชุดซอร์สบน Linux เอง (ต้องลง Rust ในเครื่องทดสอบ = โหลด: รอเจ้านาย) และ `phs serve` บนเครื่อง ARM64 จริง
  3. phai-tls มี client สองทาง (`Tls` เดิมของ phai-os และ `client::connect` ที่ยกจาก PHS): ควรรวมเป็นทางเดียวใน phai-os
  4. phs-db ใช้ phai-ssh ของ phai-os ตรง ๆ: phai-data ของ Studio มี feature `ssh` ของมันเองแล้ว อาจใช้ทางนั้นแทน

## 2026-12-17: ลายเซ็นของ PHS ท้ายทุกหน้า และใบอนุญาตไผ่ 1.0, รุ่น 0.3.0 (Studio's session, sub-agent)

เจ้านาย: "ใครที่รันด้วย phs มันจะมีลายเซ็นท้ายไฟล์ และลิ้งมาที่ https://phai-phs.monrak.net ด้วยทุกครั้ง", "มันเป็น license ของ phs
ถ้าไม่อยากได้ ก้ไปหาวิธีอื่นเอา คลิกมาตรงนี้ https://phai-phs.monrak.net/speed", "เอาตามนี้", "เอาไว้ตรงกลางนะ ตาม theme ของเว้บนั้นๆ",
"ทำให้เล็กๆ ไม่ขวางหูขวางตา" แล้ว "เอาเป็น เวอร์ชั่นใหม่ไปเลย" (decisions.md 2026-12-17 สองแถว, blueprint ข้อ 3.5)

- **บรรทัด** (`crates/phs/src/sign.rs`): `<link rel="stylesheet" href="/__phs/sign.css?v=1"><p class="phs-sign" align="center"><small>หน้านี้ PHS
  สร้างใน <b>0.44</b> มิลลิวินาที · <a href="https://phai-phs.monrak.net/speed">วัดอย่างไร</a></small></p>` (หน้าที่ `<html lang>` ไม่ใช่ th:
  "This page was made by PHS in <b>X</b> ms · how it is measured") ก่อน `</body>` ตัวสุดท้าย X เป็นเวลาจริงตั้งแต่คำขอพร้อม
  (`Wire::began`) ถึงตอนเขียนบรรทัด หน้าตาจาก `/__phs/sign.css` ที่ทุกเว็บส่งเอง (0.8rem, opacity .65, กลาง, position static, ไม่ตั้งสี)
- **ปิดไม่ได้ สามชั้น:** phs-compile ใส่ `Node::Sign` → `out.sign()?;` ก่อน `</body>` ตัวสุดท้ายของหน้าและ layout ที่เป็นเอกสาร (ไม่มีก็ท้ายไฟล์;
  part และชิ้นส่วนไม่มี) และเขียน `sign: phs::sign::Seal { scheme, documents, signed }` ลง `SITE`; `phs::serve` ไม่รันเว็บที่ Seal ขาด
  หรือ scheme ไม่ตรง (ข้อความไทยและอังกฤษ); `Out::finish` และ `send_reply` ใส่ให้เองเมื่อเอกสารทั้งหน้าไม่มี (โค้ดที่ compile ถูกแก้, `Reply::html`,
  หน้า PHP ที่แปลง, 404/403 ของ phs) `phs::Site` จึงมี field ใหม่ `sign` (เว็บที่เขียนในโค้ดใช้ `Seal::CODE`)
- **ไม่ใส่:** ไม่ใช่ text/html, 1xx/204/205/206/3xx/304, `Content-Disposition: attachment`, body บีบอัด, ไฟล์ใน `public/` (รวม .html: ส่งตามที่เป็น
  ตัดสินแล้ว), HEAD (ไม่มี body), ชิ้นส่วนที่ไม่ใช่เอกสาร (ตัดสินจากเนื้อคำตอบ ไม่ใช่ header HX-Request หรือ Sec-Fetch-Dest: hx-boost ได้หน้าเต็มจึงมีลายเซ็น)
- **ใบอนุญาต:** LICENSE เป็น "ใบอนุญาตไผ่ 1.0 · Phai License 1.0" (ไทยก่อน อังกฤษตาม ไม่อิงข้อความ GPL: ใช้ฟรี; แก้และแบ่งปันได้ฟรีโดยคงลิขสิทธิ์ ใบอนุญาต ชื่อโครงการ และลายเซ็นท้ายหน้า; ของที่สร้างขายได้ฟรี รวม runtime ในตัว; ขายตัว PHS เองหรือเปลี่ยนชื่อแล้วขายต้องมีหนังสือที่ กีรติ กิจติคุณ ลงนาม; ไม่รับประกัน), NOTICE, Cargo.toml ทุก crate ของ PHS ใช้ `license-file`
  (crate ของ phai-os ไม่เปลี่ยน), README, หน้าเว็บ (ท้ายหน้า "สิทธิ์") ; บรรทัด "หน้านี้ phs สร้างใน" เดิมของเว็บ (foot.phs + speed.js) เอาออก ใช้ของ engine แทน
- **รุ่น 0.3.0:** workspace และ phs-db เป็น 0.3.0, CHANGELOG (หน้า "ความเปลี่ยนแปลง" อ่านจากไฟล์นี้), blueprint 3.5 เลขรุ่นเขียนใหม่ตามที่ใช้จริง
- **ไฟล์ที่ phs เขียน** ของ website, website/examples/*, examples/raan-phai และ bench/phs-mem build ใหม่ด้วย phs 0.3.0 (มี `out.sign()` และ Seal)
- **Test** (Windows, debug, CARGO_TARGET_DIR=out/sig-target): workspace 341 ผ่าน 0 ตก 2 ข้าม (ใหม่: phs-compile 3, sign.rs 9, out.rs 4, tests/sign.rs 6:
  ทุกหน้าเต็มมีครั้งเดียวในภาษาของหน้า, เวลาจริง (หน้า 30 ms บอก ≥ 30 ms), JSON/ไฟล์/redirect/HEAD/304/download/htmx ไม่มี, CSP `style-src 'self'`,
  หน้า 16 MB แบบ chunked มีที่ท้าย, Seal ขาดหรือ scheme อื่นไม่รัน) ; หน้า 20 MB ใน Out ถือไว้ไม่เกิน 64 KiB
- **ภาพ:** เว็บ phai-phs (ธีมมืด ไทย/อังกฤษ) และร้านไผ่ (ธีมสว่าง) จาก build ใน out/sig-sites ในเบราว์เซอร์ของแอป: บรรทัดเล็ก กลาง จาง ลิงก์สีของเว็บ
- **ยังเหลือ:** ลงนามตัว `phs` ที่ออก (docs/release.md ข้อ 6): ใช้ phai-update ของ phai-os ได้เมื่อ ป4 ส่วนสุดท้ายเสร็จ, Authenticode บน Windows ยังไม่มี;
  CSS ของเว็บที่ตั้งใจซ่อน `.phs-sign` ซ่อนได้ทางเทคนิค ใบอนุญาตห้าม (บอกใน LICENSE); เว็บจริงบน VPS ยังเป็นรุ่นเดิมจนเจ้านายสั่ง deploy

## 2026-12-17: ชุดติดตั้ง PHS 0.3.0 (Studio's session, sub-agent)

เจ้านาย: "commit แล้วทำติดตั้งเลย"

- `sh tools/installers.sh` → `out/package/` (ไม่ commit, ไบต์เดิมทุกครั้ง: เวลาและเจ้าของในไฟล์ตายตัว), build release `--offline` ที่ `out/release-target`:
  - `phs-0.3.0-linux-x86_64.tar.gz` 2,537,956 ไบต์ sha256 `1a0b19a1d3fae014a8c9886e6f3daf15cdc4f5398e98723b28e61c66deb1aef7`
  - `phs-0.3.0-linux-aarch64.tar.gz` 2,426,926 ไบต์ sha256 `24aa658686eabe18f7c1ab1508bf832f080d8cdb93c8ff05d8c3d541a54b5ed1`
  - `phs-0.3.0-windows-x86_64.zip` 2,384,132 ไบต์ sha256 `81074fc519e90af87c0b4717a56478f54547e37298031baae8afced001fc97f4`
  - `SHA256SUMS`; ชุด Linux: `phs` static (musl), `install.sh`, `phs.service`, `phs.openrc`, `phs.toml`, `sites/example.toml`, nginx/Apache, LICENSE, NOTICE, README
- `packaging/install.sh` เขียนใหม่จากสคริปต์ยุค VPS: root → `/usr/local/bin/phs` (เครื่องที่มี `/usr/bin/phs` เดิมอัปเกรดที่เดิม), ผู้ใช้ `phs` (useradd หรือ adduser
  ของ busybox), `/etc/phs` 0755 + `sites` 0750, `/var/lib/phs` (`run` 0711), `/var/log/phs` 0750, บริการ systemd หรือ OpenRC (ไม่มีทั้งสอง: บอกวิธีเริ่มเอง),
  ตัวอย่างใน `/etc/phs/examples`, ค่าตั้งที่มีอยู่ไม่ถูกเขียนทับ (ของใหม่เป็น `.new`), บันทึกสิ่งที่ใส่ใน `/var/lib/phs/.installed`;
  `--uninstall` เอาออกเฉพาะที่มันใส่ `--purge` เอาเว็บ ข้อมูล และผู้ใช้ออกด้วย; ไม่ใช่ root → `~/.local/bin/phs`; `DESTDIR` วางไฟล์อย่างเดียว
- **Test:** `sh tools/test-install.sh` ผ่าน (ติดตั้ง, อัปเกรดค่าตั้งคงอยู่, `/usr/bin` คงที่เดิม, uninstall, purge, ผู้ใช้คนเดียว; ใน DESTDIR ชั่วคราว ไม่ใช่ root);
  ไฟล์ในชุดเป็น LF ทั้งหมด, `sha256sum -c` ผ่าน, ไฟล์ x86_64 static-pie และ aarch64 static; Windows: แตก zip ในโฟลเดอร์ว่าง `phs.exe --version` = `phs 0.3.0`
  และ `phs.exe build` ของ website/examples/shop จากตัวนั้น แล้วหน้าแรกมีลายเซ็น (0.71 ms) `/__phs/sign.css` 200
- **ยังเหลือ:** setup.exe ของ Windows (PATH, Start menu "ภาษาไผ่ · PHS" เปิดคู่มือ) รอ Studio: phai-studio docs/requests.md "จาก phai-phs: ตัวติดตั้งของโปรแกรม
  บรรทัดคำสั่ง" (apps/setup และ phai-pack มีงานของ session อื่นค้าง); ทดสอบ install.sh บนเครื่องจริงตาม docs/release.md ข้อ 8 (VM ว่างเมื่อไร); ลงนามตัว phs (ข้อ 6);
  ไม่ tag ไม่ push

## 2026-12-17: PHS 0.3.0 on the VPS (the owner: "deploy PHS 0.3.0 ขึ้น VPS เอาเลย")

- `/usr/bin/phs` 0.2.0 -> 0.3.0 by `packaging/install.sh` from phs-0.3.0-linux-x86_64.tar.gz (SHA-256 checked); phs.service unchanged;
  the old binary kept as `/usr/bin/phs.0.2.0`, the old unit as `phs.service.before-0.3.0`.
- The website: build dfb3b1d56af6 by `phs deploy` with phs 0.3.0, 27 pages checked before the swap, 148 s.
- Checked over HTTPS: 28 pages 200, each with exactly one centred signature (12 px, opacity 0.65), `/__phs/sign.css` 200 text/css, Thai and English.

## 2026-12-18: Cargo.toml [profile.dev] debug = "line-tables-only" (Phai Studio's session)

กติกาของ Studio (phai-studio docs/decisions.md 2026-12-18, เจ้านายสั่ง "ทำเลย"): build แบบ debug เก็บเลขบรรทัด ไม่เก็บตัวแปรทุกตัว target เล็กลงราวครึ่ง
F5 ใน Studio ยัง build โปรแกรมที่รันพร้อมตัวแปร; ต้องการตัวแปรใน debugger อื่น: `cargo build --config 'profile.dev.package."NAME".debug="full"'`
เปลี่ยน profile แล้ว build ครั้งถัดไป compile ใหม่ทั้งหมดครั้งเดียว; ของเก่า Studio กวาดเองหลังหนึ่งวัน (phai-studio check)

## 2026-12-18: ตรวจว่าพร้อมให้คนใช้หรือยัง, README, phai-gzip ชุดเดียว, ชุดซอร์ส (phai-phs's session)

เจ้านาย: "ตรวจดู project พร้อมจะให้คนใช้หรือยัง", "keep-alive ... มีแล้ว ไปตรวจดูเลย ใช้ curl ได้แล้ว", "มีอะไรหลายๆ อย่างเปลี่ยน แก้ไข readme ด้วย"

- **keep-alive ลองด้วย curl:** ตัวอย่าง shop (build 2026-12-17) บน 127.0.0.1: สามคำขอบนการเชื่อมต่อเดียว `Server: phs` (`Reusing existing ... connection`)
  ส่วน phai-phs.monrak.net ตอบ keep-alive เช่นกัน แต่ที่นั่นเป็น nginx ข้างหน้า
- **README ไทยและอังกฤษ:** ข้อ 8 สถานะเขียนใหม่ (2026-12-18: keep-alive, อัปโหลดไหลลงดิสก์, งบหน่วยความจำ, ใบรับรอง, ชุดติดตั้ง, ตัวแปลง PHP, TLS ออก;
  ยังไม่มี: .deb/.apk/.rpm, setup.exe, HTTPS ฝั่งรับ, กำแพงบน Windows, rlimit, ลงนามตัว phs, install.sh บนเครื่องจริง), 6.4 fuzz 2 ชั่วโมงและใบรับรอง,
  6.5 ข้อจำกัด, 3.3 ตัวเลข keep-alive, แถว unsafe; docs/status.md แถว keep-alive และอัปโหลดของ ร3 ตรงกับโค้ดแล้ว
- **พบและแก้ 1: `no_unsafe` ล้ม** เพราะ phai-os cbf76e2 (วันนี้) ให้ phai-crypto ใช้ AES-NI เป็น `deny(unsafe_code)` มี `unsafe` เฉพาะ `aes_ni.rs`
  เทสต์ของ PHS ตรวจกฎใหม่นั้นแทน: deny ต้องอยู่ และไม่มีไฟล์อื่นใน phai-crypto ยอมให้ `unsafe`
- **พบและแก้ 2: phai-gzip สองชุด** phai-os 0f41c9f (วันนี้) ให้ phai-http และ phai-tls อ่าน phai-gzip ของ Studio (`../phai-studio/crates/phai-gzip`, ย้ายไปที่นั่นตามคำเจ้านาย)
  ขณะที่ PHS ยังมีสำเนาของตัวเอง: `phs` จึงมี gzip สองชุด และชุดซอร์สมีสองแพ็กเกจชื่อเดียวกัน (cargo ไม่ยอม) ตอนนี้ `crates/phs` อ่านของ Studio
  (API เดียวกัน: deflate, deflate_level, inflate, InflateReader, crc32, gzip, gunzip, Error::Short; ของ Studio มี brotli/zstd เพิ่ม, forbid(unsafe)) และ `crates/phai-gzip` ของ PHS ลบออกจาก git
- **พบและแก้ 3: `tools/package.sh` ใช้ไม่ได้** (1) phai-os เปลี่ยนเป็น `license-file` (ใบอนุญาตไผ่) สคริปต์หยุดที่ "has no license" (2) ไม่พา crate ของ Studio มา
  ตอนนี้: `license-file` ของ crate ที่พามาชี้ `../../LICENSE` ของเจ้าของ; crate ของ Studio ที่ PHS หรือ phai-os อ่านไปอยู่ `vendor/phai-studio/crates` (ทางเดิมของ phai-os ใช้ได้โดยไม่แก้)
  พร้อม LICENSE/NOTICE ของ Studio และ `phai-studio <commit>` ใน PACKAGE-VERSION; `PHAI_STUDIO` ตั้งที่อยู่อื่นได้
- **Studio check** (`phai-studio.exe check Phai.phw`): ของ phai-phs มีแค่คำขอ setup.exe ที่รอ Studio; เรื่องของ project อื่น (phai-desk ปักรุ่น phai-ui, phai-rak LICENSE) บอกเจ้านายแล้ว
- ไฟล์ที่ไม่ได้ commit และไม่ใช่ของ session นี้: `crates/phs-convert/tests/dump_ast.rs` (เขียนว่า throwaway, ก4 survey) ปล่อยไว้

### 2026-12-18 (ต่อ): "วัดอย่างไร" เปิดแท็บใหม่พร้อมเวลา, เครื่องของผู้ชมบนหน้า /speed (phai-phs's session)

เจ้านาย: "คลิกที่ วัดอย่างไร ต้องส่งค่ามาวัด แบบ _blank จะได้ไหม และตรวจเครื่อง user ด้วยว่า ใช้ cpu, ram, ... แบบนี้ ทำได้ไหม"
- `crates/phs/src/sign.rs`: ลิงก์ `https://phai-phs.monrak.net/speed?ms=X&amp;lang=th|en` `target="_blank" rel="noopener"`; เทสต์ใน sign.rs และ tests/sign.rs ตามนั้น
- เว็บ: `came_from(req)` / `site_of` ใน website/src/site.rs (ms เป็นตัวเลข 0-600,000 เท่านั้น, เว็บจาก origin ใน Referer: ตัวอักษร ตัวเลข จุด ขีด; เทสต์ `the_site_a_visitor_came_from`);
  speed.phs แสดง "หน้าที่คุณเพิ่งเปิด บน <เว็บ> PHS สร้างใน X มิลลิวินาที" และกล่อง "เครื่องของคุณ"; speed.js อ่าน hardwareConcurrency, deviceMemory (Chrome/Edge, ≥ 8 = "8 GB ขึ้นไป"),
  ระบบ/เบราว์เซอร์จาก userAgent และ userAgentData (Windows 11 แยกจาก 10, ARM/x86), หน้าจอ, network effectiveType; ไม่ส่งไปที่ไหน
- ลองในเบราว์เซอร์ของแอป (127.0.0.1:18088): ไทยและอังกฤษ, ไม่มี error ใน console; `<script>`, `1e300` ใน ms ไม่แสดง; Referer แปลกไม่แสดงชื่อเว็บ
- CHANGELOG: สองบรรทัดของ 2026-12-13 ไม่มีชนิด ทำให้ `the_changelog_reads_whole` ของเว็บล้ม: ใส่ "ใหม่:" และ "แก้บั๊ก:"
- ชุดซอร์สที่แก้ในรอบก่อนลองแล้ว: แกะในโฟลเดอร์ที่ไม่มี repository อื่นข้าง ๆ `cargo build --offline -p phs-cli` ผ่าน `phs 0.3.0`
- **ขึ้น VPS แล้ว** (เจ้านาย: "Deploy ขึ้น VPS"): `cd website && phs deploy` รุ่นเว็บ 87bb1aec32a5, ตรวจ 27 หน้าก่อนสลับ, 61 วินาที; engine `/usr/bin/phs` ไม่ต้องเปลี่ยน
  (ลายเซ็นอยู่ในโปรแกรมของเว็บ) ตรวจทาง HTTPS: ลิงก์ท้ายหน้า `speed?ms=..&amp;lang=th` `target="_blank" rel="noopener"`, `/speed?ms=11.2` กับ Referer
  phai-os.monrak.net ขึ้น "หน้าที่คุณเพิ่งเปิด บน phai-os.monrak.net", กล่องเครื่องของผู้ชมมีทั้งไทยและอังกฤษ, /changes 200
- **เว็บอื่นที่รันด้วย PHS** (เช่น phai-os.monrak.net) จะมีลิงก์แบบใหม่เมื่อ session ของเว็บนั้น build ด้วย phs ล่าสุดและ deploy ใหม่: ไม่ได้ทำในนี้
- SECURITY.md: เจ้านายให้ปล่อยไว้ตามเดิม (2026-12-18, "ปล่อยมัน"); เวลาในนั้นยังเป็นร่าง, private vulnerability reporting ใน GitHub เจ้านายเปิดเอง

- **ระบบปฏิบัติการไผ่ · Phai OS ในคอลัมน์ตระกูลไผ่ท้ายเว็บ** (8baa2e5; phai-os's session ขอแทนเจ้านาย ที่ให้ใส่ Phai OS ในแถบตระกูลไผ่ของทุกเว็บพี่น้อง,
  Phai Suite คงไว้ตามเดิม): `FAMILY` ใน website/src/site.rs ตัวแรก ลิงก์ https://phai-os.monrak.net/ ("Phai OS" ในหน้าอังกฤษ),
  โลโก้ public/family/phai-os.svg จาก logo.svg ของ phai-os.monrak.net. ขึ้นเว็บไปพร้อมรุ่น 87bb1aec32a5 ข้างบน (deploy จากต้นไม้หลักหลัง 8baa2e5);
  curl จากนอก: หน้าไทยและ ?lang=en มีลิงก์, /family/phai-os.svg 200. ตอนนั้นอีก session กำลังเปลี่ยนเป็นใบอนุญาต 1.1 (LICENSE, website/parts/foot.phs,
  crates/phs/src/sign.rs ยังไม่ commit): ยังไม่ขึ้นเว็บ (หน้าเว็บยังเขียน 1.0) ไม่ได้แตะ. `phs` ใน PATH (~/.local/bin, 0.3.0) build เว็บนี้ไม่ได้แล้ว
  (ไม่รู้จัก `<?sign`): ใช้ phs ของ repository นี้ (phai-phs's session)

## 2026-12-18: Phai License 1.1 (Studio's session)

เจ้านายแก้ข้อ 2 ของใบอนุญาตไผ่ (2026-12-18: "ฉันให้มาดู source code ไม่ใช่ให้ เอาไปแก้ไขและ compile แจกจ่าย"): ซอร์สโค้ดเปิดให้อ่านและเรียน
การแก้ตัวโครงการแล้ว compile หรือแจกฉบับที่แก้ ต้องมีหนังสือที่ กีรติ กิจติคุณ ลงนาม ฉบับที่ไผ่ปล่อยเอง (ไฟล์ติดตั้ง ไฟล์ release) แจกต่อได้ฟรีโดยไม่แก้
ลายเซ็นของ PHS ท้ายทุกหน้ายังคงอยู่ ข้อ 3 (ของที่สร้างด้วย PHS ขายได้) ไม่เปลี่ยน
- `LICENSE` เป็นสำเนาไบต์ต่อไบต์ของ phai-studio `LICENSES/Phai-License-1.1.md`; NOTICE: 1.1 ตั้งแต่ 2026-12-18, ที่ออกไปภายใต้ 1.0
  (2026-12-17 ถึง 18 รวมรุ่น 0.3.0) คง 1.0; help.css/help.js ของคู่มือที่ยกจาก Studio: NOTICE เคยบอกว่าเป็น PolyForm Perimeter ของ Studio
  (Studio ใช้ใบอนุญาตไผ่แล้วตั้งแต่ 2026-12-17) แก้ให้ตรง
- 1.0 -> 1.1 ใน sign.rs (หัวไฟล์, CSS, ข้อความ error ที่ไม่ยอมรันเว็บที่ไม่มีลายเซ็น และเทสต์ของมัน), tests/sign.rs, Cargo.toml, README(.en),
  docs/blueprint.md (ข้อ 3.3, 3.5, 5.2; แถวรุ่น 0.3.0 ในตารางรุ่นคงไว้เป็นประวัติ), docs/release.md, tools/package.sh; CHANGELOG บรรทัดใหม่ 2026-12-18
- เว็บ: website/parts/foot.phs เขียนใหม่ (ไม่ "ต่อยอดได้" แล้ว: "ซอร์สโค้ดเปิดให้อ่านและเรียน") และ foot_part.rs เขียนด้วย `phs build`
  (target/debug/phs.exe) ในสำเนาของ website/ ใน scratch, `CARGO=true` เพื่อไม่ build จริง แล้วยกเฉพาะ foot_part.rs มา (ตรวจก่อนว่าสำเนากับ
  foot.phs เดิมให้ foot_part.rs ตรงกับที่ commit ไว้ทุกไบต์) เพราะ `phs build` ในต้นไม้จริงจะเขียน phs_site.rs ด้วย ยังไม่ขึ้นเว็บ: deploy เป็นคำเจ้านาย
- AGENTS.md: ข้อ "Phai Studio's licence is PolyForm Perimeter 1.0.1" ที่เก่าแล้ว แทนด้วยข้อ "One licence for every Phai project" ตาม phai-studio
- เทสต์: `cargo test -p phs --test sign` 6 passed 0 failed; `cargo test -p phs --lib sign::` 9 passed 0 failed (debug) เทสต์ของเว็บ
  (`the_changelog_reads_whole`) ไม่ได้รันตอนนั้น (อีก session ทำงานใน website/) บรรทัดใหม่ของ CHANGELOG มีชนิด "ใหม่:" ตามรูปแบบ
- ไม่ได้แตะ: crates/phs/src/fastcgi.rs, out.rs, server.rs, tests/server.rs (อีก session แก้ค้างไว้)
- **ใบอนุญาตไผ่ 1.1 ขึ้นเว็บแล้ว** (เจ้านาย: "รอก่อน อัพเดท phs อีกทีก่อน"): build จากสำเนาสะอาดของ efee189 (git worktree ใน scratchpad มี junction ไป phai-os,
  phai-studio, phai-sql ข้าง ๆ) เพราะต้นไม้หลักมีงานที่ยังไม่ commit ของอีก session ใน crates/phs (fastcgi.rs, out.rs, server.rs, tests/server.rs) ซึ่งเว็บ link อยู่:
  ไม่ได้ขึ้นไปด้วย. phs ของ efee189 เอง `phs deploy` รุ่นเว็บ d46df3a76ea6, ตรวจ 27 หน้าก่อนสลับ, 142 วินาที. curl จากนอก: ไทย "ใบอนุญาตไผ่ 1.1" อังกฤษ
  "Phai License 1.1", ลิงก์ Phai OS อยู่ทั้งสองภาษา, ลายเซ็นหนึ่งอันต่อหน้า, /speed /changes /manual/install /family/phai-os.svg 200.
  `phs` ใน PATH (~/.local/bin 0.3.0) ไม่ได้เปลี่ยน (ยัง build เว็บนี้ไม่ได้: ไม่รู้จัก `<?sign`). อย่าตั้ง CARGO_TARGET_DIR ตอน `phs deploy`: มันหา .phsa ที่ ./target/deploy (phai-phs's session)

## 2026-12-18 (ต่อ): หน้าความเร็ววัดเว็บนั้นจากเครื่องผู้ชม, ดาวน์โหลด/อัปโหลด (phai-phs's session)

เจ้านาย: "แสดงการคำนวนของ เครื่องนั้นๆ กับเว็บนั้นๆ เลยได้ไหม ไม่ต้อง เอา เครื่องอื่นทั้งหน้า", "วัดความเร็วอินเตอร์เน็ตได้ด้วยยิ่งดี",
"ถ้า หน้า speed วัด download/upload ไปด้วยเลย จะดีมาก"
- crates/phs: `out::TIMING_ORIGIN` (`https://phai-phs.monrak.net`) ส่งเป็น `Timing-Allow-Origin` คู่กับ `Server-Timing` ทุกคำตอบ (HTTP ใน server.rs head_of,
  FastCGI ใน fastcgi.rs) ให้หน้าความเร็วอ่าน `serverTiming` ของเว็บอื่นได้ origin เดียว ไม่ใช่ `*`; เวลานี้อยู่ในหัวคำตอบให้ทุกคนเห็นอยู่แล้ว
  เทสต์ใน tests/server.rs (HTTP และ FastCGI). **เว็บ PHS แต่ละเว็บต้อง build ใหม่ด้วย PHS นี้** จึงส่งหัวนี้ (มัน compile อยู่ในโปรแกรมของเว็บ)
- website: pages/speed.rs (ใหม่) `load()` อ่าน `came_from`, เลือกเป้า (`Came::target`: เว็บ https อื่น, เว็บนี้เอง `/`, หรือว่างเมื่อเป็น http
  ซึ่งหน้า https ขอไม่ได้) และเปิด CSP `connect-src 'self' https:` (`site::speed_csp`) เฉพาะเมื่อวัดเว็บอื่น ต้องตั้งใน load เพราะหัวของหน้าออกไปก่อนแม่แบบรัน
  (`req.set_header` ในแม่แบบสายไป). `phs audit` เห็นที่เดียวนี้ว่าเปิดเอง
- pages/speed-bytes.rs (ใหม่): GET ?n= ไบต์สุ่มที่บีบไม่ได้ (256 KiB ถ้าอ่านไม่ได้, ไม่เกิน 8 MiB), POST ตอบจำนวนไบต์ที่มาถึงแล้วทิ้ง ผ่าน CSRF
  เหมือนฟอร์ม (`X-CSRF-Token`, ไม่มีได้ 403) ชิ้นละ 1,000,000 ไบต์ ใต้ 1 MiB ของ phs และ nginx จึงไม่ต้องขยายขีดจำกัดใด
- speed.js `measure()`: ขอเป้า 20 ครั้ง (เว็บอื่น: no-cors, ไม่ส่ง cookie, ไม่ส่ง Referer, อ่านแค่เวลาจาก Resource Timing), แล้วดาวน์โหลด (ชิ้นใหญ่ขึ้น x4
  จนเกิน 2 วินาทีหรือถึง 8 MiB, เอาค่าเร็วสุด), แล้วอัปโหลด (ไม่เกิน 4 ชิ้น หรือ 3 วินาที) กดซ้ำได้หลังพัก 5 วินาที. ดาวน์โหลด/อัปโหลดวัดกับ phai-phs.monrak.net
  (เขียนไว้ในหน้า) เพราะเว็บอื่นไม่มีที่ให้ส่งไบต์
- speed.phs: มาจากลายเซ็นของเว็บไหน แสดงเวลาหน้านั้น, ปุ่มวัด, ผล, เครื่องของผู้ชม; แถบเทียบ 100 แถว/ฐานข้อมูล และตารางเครื่องวัด (Xeon 4 core)
  แสดงเฉพาะเมื่อเข้ามาตรง ๆ ไม่ได้มาจากเว็บไหน
- ตรวจ: ในเบราว์เซอร์ของแอป ที่ 127.0.0.1:18088 ไทยและอังกฤษ 375 px ปุ่มบรรทัดเดียว ไม่มี error: เวลาสร้างหน้า 0.65 ms, ไปกลับ 9-11 ms, ดาวน์โหลด
  192-253 Mbps, อัปโหลด 104-108 Mbps (เครื่องเดียวกัน); no-cors ไป https://phai-os.monrak.net/ และ phai-phs.monrak.net จากหน้าที่ไม่มี CSP ได้เวลาไปกลับ
  ~130 ms, serverTiming ว่าง (เว็บจริงยังเป็น PHS เก่า); curl: CSP เปิด connect-src เฉพาะเมื่อ Referer เป็นเว็บ https อื่น, POST ไม่มี token 403
- เทสต์: website 8 passed; phs --test server 44 passed เมื่อรันเดี่ยว; `cargo test -p phs --no-fail-fast` 178 passed 1 failed 1 ignored: ล้มทีละเทสต์
  ไม่ซ้ำตัว (`one_address_cannot_hold_the_threads` รอบหนึ่ง, `a_sender_that_stops_mid_file_leaves_nothing` อีกรอบ, ก่อนหน้านั้น 7 ตัวตอน session อื่น
  compile อยู่ 15 ตัว) และผ่านเมื่อรันเดี่ยว: **ช่องโหว่ของเทสต์** เทสต์ที่วัดเวลาเหล่านี้ล้มเมื่อเครื่องหนัก ยังไม่ได้แก้ (ตัวที่ 2 ล็อก FOLDER และโฟลเดอร์
  แยกต่อ process อยู่แล้ว เหตุน่าจะเป็นเวลา 10 วินาทีของ `soon` ขณะเครื่องหนัก)
- ยังไม่ขึ้นเว็บ: deploy เป็นคำเจ้านาย
- **ขึ้นเว็บแล้วเป็นรุ่น 0.3.1** (เจ้านาย: "Deploy ขึ้น VPS", "เป็นเวอร์ชั่น 0.3.1"): ba5b938 ขึ้นก่อน (build 5497e590d88e, เลขยัง 0.3.0) แล้ว a74f406 เปลี่ยนเลขเป็น
  0.3.1 (Cargo.toml, phs-db, CHANGELOG แยก 0.3.1 = 2026-12-18 / 0.3.0 = 2026-12-17, README ข้อ 8, ตารางเลขรุ่นใน blueprint, decisions) ขึ้นอีกรอบ build
  6d051bb7eab4 ตรวจ 27 หน้า 63 วินาที. ตรวจทาง HTTPS: ป้าย "รุ่นทดสอบ 0.3.1" / "Test 0.3.1", /changes มี 0.3.1, ท้ายหน้า "ใบอนุญาตไผ่ 1.1",
  `Timing-Allow-Origin: https://phai-phs.monrak.net` คู่ Server-Timing, Referer phai-os -> CSP `connect-src 'self' https:` และเป้า https://phai-os.monrak.net/,
  /speed-bytes 1,000,000 ไบต์ 200, POST ไม่มี token 403. ในเบราว์เซอร์ของแอป: จาก phai-os.monrak.net ตามลิงก์ "วัดอย่างไร": ไปกลับ 60.0 ms, "ยังไม่ให้อ่าน"
  (phai-os ยังเป็น PHS เก่า), ดาวน์โหลด 64.4 / อัปโหลด 41.3 Mbps, ไม่มีแถบเทียบ; เข้าตรง: สร้างหน้า 0.37 ms, ไปกลับ 20.5 ms, 77.0 / 57.5 Mbps, แถบเทียบแสดง
- ยังไม่ได้ทำของ 0.3.1: ชุดติดตั้ง (`sh tools/installers.sh`, docs/release.md) ยังเป็น 0.3.0, ไม่มี tag v0.3.1, ยังไม่ push; เว็บพี่น้อง (phai-os และอื่น ๆ)
  ต้อง build ใหม่ด้วย PHS นี้ หน้าความเร็วจึงอ่านเวลาสร้างหน้าของเว็บนั้นได้: เป็นงานของ session ของแต่ละโปรเจกต์

## 2026-12-18 (ต่อ): ชุดติดตั้ง 0.3.1 และหน้าดาวน์โหลด (phai-phs's session)

เจ้านาย: "ทำชุดติดตั้ง 0.3.1"; และ "พรุ่งนี้ ฉันจะ post phs จะไหวไหม" (โพสต์ Phai Studio เมื่อวานได้เสียงตอบรับดี)
- **เจอก่อนออก:** `phs new` เขียน `CARGO_MANIFEST_DIR` ของเครื่องที่ build phs (D:/Project.Rust/phai-phs/crates/phs) ลงใน Cargo.toml ของเว็บใหม่: phs ที่ดาวน์โหลดไป
  สร้างเว็บที่ build ไม่ได้บนเครื่องคนอื่น (0.3.0 ก็เป็น) และเว็บไม่มีที่ให้ดาวน์โหลดเลย (/download 404, คู่มือบอกให้ build จากต้นฉบับที่ไม่มีให้)
- แก้: `src_root` ใน apps/phs (PHS_SRC, `src/` ข้าง phs.exe, `../share/phs/src` ข้าง bin/, แล้วที่ build) มีเทสต์; tools/installers.sh รัน package.sh แล้วใส่ต้นฉบับ
  (ที่ commit แล้ว, crate ของ phai-os และ Studio ใน vendor/) ลง `src/` ของทุกชุด และให้ชุดต้นฉบับแยก; install.sh ใส่ที่ share/phs/src (แทนทั้งก้อน, ถอนแล้วหาย)
- เจอบน Alpine-Phai (ข้อ 8): phs.openrc `checkpath -m 0755` ทุกครั้งที่เริ่ม ทับโหมด 0711/0750 ของ install.sh: แก้แล้ว test-install.sh ตรวจ
- ชุด (out/package, ไม่ commit; ใน website/public/download/ ซึ่ง .gitignore ไว้ ห่อไปกับ .phsa ตอน deploy):
  - `phs-0.3.1-linux-x86_64.tar.gz` 9,373,028 ไบต์ sha256 `04c75826f72c19be4bc6157248a60d876609ab029f251e622c0f1be8b9b8ec1c`
  - `phs-0.3.1-linux-aarch64.tar.gz` 9,264,495 ไบต์ sha256 `29f128e5190c42dc1f7088c574bda96ae8e366a66a9858b9947da875f1b47cbc`
  - `phs-0.3.1-windows-x86_64.zip` 9,376,754 ไบต์ sha256 `613814a856740f39f8b9b716fe092bd8f324eee2bf56065f4a1bd1c5b8b0c9be`
  - `phai-phs-0.3.1-src.tar.gz` 6,645,825 ไบต์ sha256 `34ea9d0e715209ea40f2c589e4b3553829322f22a3cf242ac93ae5b323ea4b04` (phai-phs fc0b7a1cb7df, phai-os c6e64d834d5b)
- ตรวจตาม docs/release.md: ข้อ 4 audit ร้านไผ่และ website/examples ทั้ง 3 ผ่าน 0 ที่; ข้อ 5 diff ของ crates/phs และ phs-compile ตั้งแต่ 96f20e3 (0.3.0) อ่านแล้ว:
  Timing-Allow-Origin origin เดียว, `<?sign ?>` ไม่รับค่าจากคนนอก ไม่พบช่องโหว่; ข้อ 6 `--test sign` 6 passed; ข้อ 7-8 `sha256sum -c` ผ่าน, test-install.sh ผ่าน,
  **Windows:** แตก zip ในโฟลเดอร์ว่าง (scratchpad) phs.exe 0.3.1 `phs new shop` ชี้ src ใน zip, `phs build` 26-31 วินาที ไม่ต่อเน็ต, หน้าแรกมีลายเซ็น 0.18-0.28 ms;
  **Alpine-Phai** (VirtualBox, เปิดเองแล้วปิด): root install -> /usr/local/bin/phs 0.3.1, rc-service started, ผู้ใช้ phs, โหมดหลังรีสตาร์ต 750/711/750,
  /usr/local/share/phs/src; shop.phsa ลงนาม (`phs pack --target x86_64-unknown-linux-musl --sign`) รันเป็นผู้ใช้ phs ลายเซ็นตรวจผ่าน หน้าแรก 0.04 ms ลายเซ็นครั้งเดียว;
  --uninstall (เว็บอยู่) แล้ว --purge (หมด รวมผู้ใช้) ไฟล์ทดสอบใน /root ลบแล้ว
- ยังไม่ได้: ข้อ 1 เทสต์บน Alpine, ข้อ 2 fuzz 10 นาที, ข้อ 8.3 อัปเกรดระหว่างยิง bench, ข้อ 8.5 ไม่ใช้ root บนเครื่องจริง (test-install ครอบ), Phai Server ใน QEMU
  (phai-os ไม่มีดิสก์ใน server/out ตอนนี้); ลงนามตัว phs (ข้อ 6); setup.exe; **ฐานข้อมูลจากชุดดาวน์โหลด**: phai-sql (มี crate จาก crates.io) และ phs-db
  (phai-data ของ Studio) ไม่อยู่ในชุด เว็บที่สร้างจากชุดดาวน์โหลดไม่มีฐานข้อมูล หน้าฐานข้อมูลในคู่มือบอกไว้ (parts/dbpick.phs); ไม่ tag ไม่ push
- เว็บ: หน้า /download (pages/download.phs ไทยและอังกฤษ ไฟล์ สำหรับอะไร ขั้นติดตั้ง ใบอนุญาต), ปุ่ม "ดาวน์โหลด 0.3.1" หน้าแรก, ขั้นติดตั้งหน้าแรกและคู่มือ
  (ข้อ 2, 4) ใช้ชุดดาวน์โหลด /usr/local/bin; ตรวจในเบราว์เซอร์ 375 px และ desktop ไทยอังกฤษ ปุ่มบรรทัดเดียว ไม่มี error; ไฟล์ดาวน์โหลดจากเว็บในเครื่อง sha256 ตรง
  ยังไม่ขึ้นเว็บจริง: รอคำเจ้านาย (เอาไฟล์ขึ้นให้คนทั่วไปดาวน์โหลด, .phsa ราว 37 MB)
- **ขึ้นเว็บแล้ว** (เจ้านาย: "Deploy ขึ้น VPS"): build 4d6b8647e176 ตรวจ 28 หน้า 14 วินาที. จากนอกทาง HTTPS: /download 200 มีลิงก์ครบ 5 ไฟล์, ดาวน์โหลดทั้ง 5 ได้ 200
  (zip 9,376,754 ไบต์ 0.88 วินาที) และ `sha256sum -c` ผ่านทุกไฟล์ (ไบต์เดียวกับที่ทดสอบบน Windows และ Alpine), ปุ่ม "Download 0.3.1" หน้าแรก,
  คู่มือติดตั้งชี้ชุด 0.3.1, หน้าฐานข้อมูลบอกว่าชุดดาวน์โหลดยังไม่มีฐานข้อมูล. ไม่ tag ไม่ push

## 2026-12-18 (ค่ำ): ข้อที่ค้างของ docs/release.md สำหรับ 0.3.1 และสิ่งที่เจอ (phai-phs's session)

เจ้านาย: "อ่าน handoff แล้วทำต่อ"; ระหว่างทาง (เรื่อง linker): "จะไปหาทำไม แค่ phs ไม่รัน . อื่นก็จบแล้ว" = ไม่ต้องค้นไฟล์ config
- **ข้อ 1 เทสต์บน Alpine-Phai** (เปิด VM เองแล้วปิด): phs lib 120, server 44, more 5, sapi 4, preg 2, sign 6, wall 1, cli 1, no_unsafe 1 ผ่านทั้งหมด
  (วิธีวางต้นฉบับให้เทสต์ที่อ่านไฟล์: docs/release.md ข้อ 1). Windows: `cargo test -p phs -p phs-cli` 15 ตัวรัน 0 ล้ม
- **พบและแก้ 1: `glob()` บน Linux** ที่อยู่เต็ม `/tmp/a/*` ไม่เจออะไรเลย (ส่วนแรกว่างของ `/` ถูกทิ้งว่าไม่ใช่โฟลเดอร์; Windows มี `C:` จึงไม่เห็น)
  crates/phs/src/php/file.rs; เทสต์ `files_in_the_site_folder` ของ more.rs จับได้บน Alpine
- **พบและแก้ 2: เทสต์อัปโหลดล้มสุ่ม** (ช่องโหว่ของเทสต์ที่รอบก่อนจดไว้): `a_get_keeps_no_upload_and_old_ones_are_swept` เขียนไฟล์ลงโฟลเดอร์อัปโหลดโดยไม่ถือ
  `FOLDER` เทสต์ข้าง ๆ นับไฟล์นั้นใน `before` แล้วนับไม่ตรงอีกเลย: ใส่ล็อกแล้ว ลองรันพร้อมกัน 4 ชุด 24 รอบไม่ล้มอีก ที่ล้มที่เหลือในการลองนั้นเป็น
  10048 AddrInUse ทั้งหมด (พอร์ตของ Windows หมดเพราะการเชื่อมต่อของ client ค้าง TIME_WAIT 44,000 ตัวจากการรันพร้อมกันหลายชุด ไม่ใช่เครื่องหนัก)
- **พบและแก้ 3: `phs pack --target x86_64-unknown-linux-musl` / `phs deploy` บน Windows** ใช้ไม่ได้กับเว็บที่ `phs new` สร้างนอก phai-phs
  ("linker cc not found": `.cargo/config.toml` ที่ตั้ง rust-lld มีแค่ใน repository นี้) คนที่ดาวน์โหลด 0.3.1 ไปจะเจอ: ตอนนี้เมื่อ phs ไม่ได้รันบน Linux
  และเป้าเป็น `*-linux-musl` ตั้ง `CARGO_TARGET_<T>_LINKER=rust-lld` ให้ (เว้นเมื่อคนตั้งตัวแปรนั้นเอง) apps/phs/src/main.rs `musl_linker` มีเทสต์;
  ลองแล้ว: เว็บใหม่ในโฟลเดอร์ว่าง pack ได้ ELF static 11.0 MB
- **พบและแก้ 4: `install.sh --purge`** ไม่มี `--uninstall` กลับติดตั้งใหม่ (เจอใน VM): ตอนนี้ `--purge` คือเอาออกหมด, tools/test-install.sh ตรวจแล้ว ผ่าน
- **ข้อ 8.3 อัปเกรดระหว่างยิง bench** (0.3.0 -> 0.3.1, เว็บ shop ไม่ลงนาม, 4 การเชื่อมต่อ 30 วินาที): **ผิด 7 จาก 4,734** เพราะ `rc-service phs restart`
  หยุดทุกเว็บแล้วเริ่มใหม่ (การสลับ `.phsa` ของเว็บเองไม่ตัดใคร แต่การอัปเกรดตัว phs ตัด) แก้ความใน install.sh ที่เคยบอกว่าไม่ตัดใคร;
  **ยังไม่แก้ตัว engine:** ทางที่เสนอ: install.sh เขียนเครื่องหมาย "กำลังอัปเกรด" ก่อน restart, engine ที่หยุดเห็นแล้วไม่หยุดเว็บ, engine ใหม่รับเว็บที่รันอยู่จาก
  pid ของ run/ (ตรวจว่ายังอยู่ด้วย kill 0 เพราะไม่ใช่ลูกของมัน) แล้วลบเครื่องหมาย: รอเจ้านายตัดสิน
  (รอบแรกได้ผิด 0 แต่ไม่นับ: `| head` ใน shell ของผู้ช่วยฆ่า install.sh กลาง restart บริการค้างที่ stopped)
- **ข้อ 2 fuzz 10 นาทีต่อตัว** (`out/fuzz-0.3.1/fuzz.log`, release, ต้นไม้ที่ de2859b): 0 found ทั้ง 8 ตัว: http 120,540,000 ครั้ง, fastcgi 58,940,000,
  multipart 740,000, path 6,960,000, escape 27,940,000, compile 13,140,000, toml 28,420,000, phsa 20,000 (ตัวละ 10-12 นาที)
- ชุดดาวน์โหลด 0.3.1 ที่ขึ้นเว็บแล้วยังมีบั๊ก 1, 3, 4: ทำชุดใหม่ (0.3.2 หรือแทน 0.3.1) เป็นคำเจ้านาย ไม่ tag ไม่ push

## 2026-12-19: อัปเกรดตัว phs โดยเว็บไม่หยุด (phai-phs's session)

เจ้านาย: "แก้ engine เลย" (ข้อ 8.3 ของรอบก่อน: ผิด 7 จาก 4,734)
- `phs serve upgrade` (Linux; apps/phs/src/handover.rs): install.sh วาง phs ใหม่แล้วเขียน `<state>/upgrade`; engine ลอง `phs --version` ของตัวใหม่, จดเว็บลง
  `run/.handover` (pid, ท่อ log), แล้ว `execve` เป็นตัวใหม่ใน process เดิม: pid ของบริการไม่เปลี่ยน เว็บยังเป็นลูก log ไม่ขาด. ตัวใหม่ใช้ไม่ได้: ปฏิเสธ ตัวเก่าทำต่อ.
  engine จดใน `run/.engine` ว่ารับช่วงต่อได้ (0.3.1 และก่อนหน้าไม่มี: install.sh รีสตาร์ตแบบเดิม จึงหลุดได้อีกครั้งเดียว). เหตุผลที่ไม่ใช้วิธี pid: docs/decisions.md
- `crates/phs-keep` (ใหม่): `unsafe` ของเรื่องนี้ทั้งหมด (fcntl, waitpid, kill) ใน crate เล็กตัวเดียว
- **วัดบน Alpine-Phai** ด้วย install.sh กับบริการ OpenRC, 4 การเชื่อมต่อ รอบละ 20 วินาที 3 รอบ: 2,788 + 4,605 + 1,725 = 9,118 คำขอ **ผิด 0**, pid ของเว็บเดิมทุกรอบ;
  0.3.1 -> ใหม่ รีสตาร์ตตามที่ตั้งใจ, stop/start/purge ใช้ได้
- เทสต์: apps/phs/tests/upgrade.rs (Linux: อัปเกรดต่อกันขณะถูกถาม, ตัวใหม่ที่พัง, เว็บตายหลังอัปเกรด, รุ่นใหม่, ตั้งค่าเปลี่ยน, ไฟล์เปิดไม่เพิ่ม) ผ่าน 3 รอบ, phs-keep 2,
  serve.rs รันบน Linux ครั้งแรก ผ่าน (`PHS_TEST_BIN`); Windows: phs, phs-cli, phs-keep ไม่ล้ม; test-install.sh ok
- **ยังไม่ได้ลอง:** systemd จริง (ไม่มีเครื่อง), aarch64. ช่องเล็ก: SIGTERM ที่มาในชั่วขณะ execve จบ engine โดยไม่บอกเว็บ (เริ่มใหม่แล้วบอกเอง); บรรทัด log ที่กำลังอ่านตอนนั้นอาจหาย
- **พบ (แก้แล้วในรอบถัดไป): สลับ `.phsa` บน Linux หลุดได้** serve.rs บน Alpine: ไม่ได้ตอบ 18 จาก 1,418 (debug) เพราะรุ่นเก่าปิดพอร์ตก่อนรุ่นใหม่เปิดได้ (`--bind-wait`)
  แต่ README, docs/start.md และเว็บบอกว่าไม่หลุด. ทางที่เสนอ: engine ถือพอร์ตไว้เองแล้วส่งให้เว็บทาง stdin (ทุกรุ่นใช้พอร์ตเดียวกัน คนที่มาระหว่างสลับรอในคิว);
  เว็บที่ build ด้วย PHS รุ่นก่อนไม่รู้จักวิธีนี้ ต้องคงวิธีเดิมให้มัน
- VM รีเซ็ตเองหนึ่งครั้งตอนเครื่องหลัก build release เต็มทุกคอร์ ไม่รู้สาเหตุแน่ ไม่มีอะไรของเราค้าง ปิดคืนแล้ว

## 2026-12-19: สลับ `.phsa` บน Linux ไม่ตัดใคร, ชุดดาวน์โหลดทำเว็บลากวางได้, เว็บแนะนำสตูดิโอไผ่

**สลับเว็บ** ("แก้เรื่องสลับ .phsa บน Linux ต่อเลย"): engine ถือพอร์ตของเว็บแล้วส่งให้ทุกรุ่นทาง stdin (docs/decisions.md); รุ่นที่ถูกสั่งหยุดตอบคำขอที่มาครึ่งทางให้จบก่อน;
พอร์ตไม่ปิดเมื่อตั้งค่าเปลี่ยน, เว็บล้มหนึ่งครั้ง หรืออัปเกรด phs
- **วัดบน Alpine-Phai** (install.sh, OpenRC, 8 การเชื่อมต่อ รอบละ 20 วินาที): เดิม -> เดิม ผิด 40 จาก 12,729; เดิม -> ใหม่ 12 จาก 8,548 (ครั้งสุดท้าย); **ใหม่ -> ใหม่ 0 จาก 15,363 (3 รอบ)**;
  อัปเกรด phs ระหว่างนั้น 0 จาก 1,738; เปลี่ยนค่าตั้ง 0 จาก 2,492; เว็บถูก SIGKILL 2 จาก 7,297 (คำขอที่กำลังตอบ); กลับไปรุ่นที่ build ด้วย PHS เก่า 9 จาก 3,113
- ความเร็วเท่าเดิม: สลับวัดเก่า/ใหม่ 7 รอบ 339-463 ต่อวินาทีทั้งสองฝั่ง p50 4.3-5.9 ms; หยุดบริการแล้วพอร์ตปฏิเสธทันที
- เทสต์: Windows ทั้งชุดของ phs, phs-cli, phs-keep ผ่าน; Alpine: phs-cli 47, upgrade.rs, serve.rs (ไม่ได้ตอบ 0), phs-keep 3. **ยังไม่ได้ลอง:** systemd จริง, aarch64, ชุดของ phs (lib/server/wall) บน Linux หลังการแก้นี้

**ชุดดาวน์โหลด:** `phs new --form` ของชุด 0.3.1 ตอบ "ไม่พบ phs-form" จึงสร้างเว็บฟอร์มไผ่จาก Studio ไม่ได้ และ `phs new` ได้เว็บไม่มีฐานข้อมูล.
`tools/package.sh` พา phs-db, phs-form, phai-sql และ crate ของ Studio มาใน `vendor/` แล้ว (ไม่เอาเทสต์ของ Studio)

**เว็บ:** หน้าแรกมีส่วน "ลากวางเป็นหน้าเว็บ ได้ออกมาเป็น PHS", คู่มือมีหน้า `/manual/studio` (สองภาษา); รูปจาก Studio 0.2.28 และหน้าเว็บจริง 4 รูป เลื่อนเองทุก 5 วินาที คลิกเปิดหน้าต่างรูปใหญ่ (`parts/shots.phs`, `public/shots.js`; เจ้านาย: "ทำรูปเลื่อนๆ สิแบบ phai-os", "ย่อรูปให้เล็กลง คลิกเปิด modal ดู"), ใบอนุญาตบอกครั้งเดียวที่ท้ายหน้า.
ตัวแปลง PHP เขียนว่า "กำลังพัฒนา" ทั้งสองที่. ขึ้นพร้อมชุด 0.3.2 (เจ้านาย 2026-12-19: "อัพเว็บก่อน ดีไหม ฉันรีบ", "ก็ออกชุดไม่ไปเลย ไม่ต้องรอ test ผ่าน vm")
- **พบ ยังไม่แก้:** `phs convert` ของเว็บ PHP แบบไฟล์ละหน้า (index.php + inc/) ได้โค้ด Rust แต่ไม่มีหน้าที่เปิดได้ (`/` เป็นหน้าบอกว่ารอขั้นถัดไป, `/index.php` 404); คู่มือบอกไว้
- **ของ Studio:** ผืนออกแบบเว็บฟอร์มใน 0.2.28 (และที่ build วันนี้) เป็นสีมืดของ Phai OS แม้เว็บมี theme.css และตารางที่ผูกไว้ไม่แสดงบนผืน

## 2026-12-19: ออก 0.3.2 และขึ้นเว็บ (เจ้านาย: "อัพเว็บก่อน ดีไหม ฉันรีบ", "ก็ออกชุดไม่ไปเลย ไม่ต้องรอ test ผ่าน vm")

- ชุดดาวน์โหลด 0.3.2 (Linux x86_64, aarch64, Windows x86_64, ต้นฉบับ) ขึ้น phai-phs.monrak.net พร้อมเว็บ build 4c27605a3801, 29 หน้า, 139 วินาที. จากนอกทาง HTTPS: ทั้ง 5 ไฟล์ 200, sha256 ตรงทุกไฟล์, รูปเลื่อนและหน้าต่างรูปใหญ่ทำงาน. ไฟล์ 0.3.1 เอาออกจากเว็บแล้ว (404; ยังอยู่ใน out/package)
- เทสต์ Linux (Alpine-Phai) ครบแล้ว ("รันต่อเลย"): phs lib 120, server 45, more 5, sapi 4, preg 2, sign 6, cli 1, wall 1; phs-cli 47, gate 1, serve 1, upgrade 1, sign_scheme 1; phs-keep 3: ไม่มีตัวไหนตก. รอบแรกที่ตกเป็นเพราะไม่มี cases.json ใน VM (ตัวเทสต์อ่านที่อยู่ Windows: สร้างโฟลเดอร์ชื่อ `D:\Project.Rust\phai-phs\crates\phs` ใต้ที่รันแล้วแตก tests/ ลงไป) และเครื่องหนัก
- เทสต์ server ที่ตกเมื่อเครื่องหนัก: โควตาเติมคืน 1 ครั้งต่อวินาทีระหว่างเทสต์ และเส้น 500 ms. แก้เป็น 0.001 ต่อวินาที และ 10 วินาที (หน้าที่ค้างอยู่ 30). Windows 45 ผ่าน; รอบ Linux ข้างบนเป็นเทสต์ก่อนแก้
- ชุด 0.3.2 จริงบน Alpine (OpenRC): test-install.sh ok; ติดตั้ง 0.3.1, อัปเกรดเป็น 0.3.2, เว็บยังตอบ; สลับ .phsa 2 ครั้ง และติดตั้ง 0.3.2 ทับขณะมีคนใช้ 0 ตกจาก 5,333 คำขอ; --purge เอาออกหมด
- เว็บแบบลากวางจาก zip 0.3.2 จริงบน Windows (phs new --form, Studio --gen, phs build ราว 7 นาทีครึ่งขณะอีก session build อยู่): หน้าตอบ 200 มีปุ่มของฟอร์ม. ยังไม่ได้ลอง: aarch64, systemd
- push main แล้ว และ tag v0.3.2 ที่ 3254ec0 ซึ่งเป็นต้นฉบับที่ทำชุดบนเว็บ (เจ้านาย: "push และ tag"). tag นี้ไม่เริ่ม packages.yml เพราะไฟล์นั้นเข้ามาทีหลัง (1bf53e8)

## 2026-12-19: repository เป็น public แล้ว ลิงก์ซอร์สโค้ดบนเว็บ (เจ้านาย: "ฉันเปิด public แล้ว ใส่ใน web ด้วย")

- ลิงก์ https://github.com/kirati-ai/phai-phs (`SOURCE` ใน website/src/site.rs): ปุ่มหน้าแรก, หน้าดาวน์โหลด, ท้ายทุกหน้า. ขึ้นเว็บ build 7124651ca1ec, 29 หน้า
- พบและแก้: ตระกูลไผ่ท้ายหน้ายังลิงก์ phai-suite.monrak.net ที่ลบไปแล้ว: เอาออก
- ค้นประวัติ git ทั้งหมดหา private key และ token: มีแค่กุญแจเทสต์ใน crates/phs/tests/data และโค้ดที่อ่าน/เขียนรูปแบบกุญแจ
- ช่อง Report a vulnerability บน GitHub (README และ SECURITY.md ชี้ไป) เปิดใช้แล้ว (เจ้านาย: "เปิดเลย")
- เปิดอยู่: Dependabot 5 เรื่องเป็นเรื่องเดียวกัน: crate `rsa` (Marvin Attack, medium) มากับ phai-data, phai-sql, rustls-rustcrypto ของเว็บที่มีฐานข้อมูล

## 2026-12-19: แบบของ PHP framework และ TypeScript (session ของ Studio; เจ้านาย: "เขียนแบบเลย")

- docs/convert-blueprint.md ข้อ 9 (PHP framework, PHS-ฟ1 ถึง ฟ6) และข้อ 10 (TypeScript/Node, PHS-ท1 ถึง ท7) ใหม่ ลำดับงานในข้อ 8. เป็นแบบอย่างเดียว **ยังไม่มีโค้ดของทั้งสองเรื่อง** รอเจ้านายแก้แบบก่อนลงมือ
- พบและแก้: `Platform::ready()` บอกว่า Yii มีชั้นแล้ว ทั้งที่ตัวแปลงไม่มีโค้ดของ Yii เลย (แปลงแบบ pure) `phs convert` และหน้าต่างจึงไม่เตือนคนที่แปลงเว็บ Yii; ตอนนี้จริงเฉพาะ `pure`

## 2026-12-19: เจ้านายรับแบบแล้ว ("ใช้ตามแบบ") งานแรกคือ Pattern JSON; พักไว้ก่อนเขียนโค้ด (session ของ Studio)

เจ้านาย: "เขียนไว้ก่อน ai weekly ใกล้จะหมดแล้ว". **ยังไม่มีโค้ดของ Pattern JSON** มีแต่อ่านตัวแปลงแล้วและวิธีที่จะทำ (ข้อเสนอของ session นี้ ยังไม่ได้ลอง):

**วิธีทำ:** `crates/phs-convert/src/patterns.rs` เปลี่ยน AST ก่อนเขียนโค้ด ไม่แก้ใน `code.rs` ทีละกรณี
- ใส่หลัง `parse::parse` สองที่ ให้ตัวตรวจกับตัวเขียนเห็นตรงกัน: `lib.rs` `read_file` (ก่อน `Look`) และ `out.rs` `write_site` (ก่อน `index.learn`). pattern ของเว็บมาก่อนของตัวแปลง ตัวแรกที่ตรงได้ใช้
- อ่าน `when` และ `then` ด้วย `parse::parse_expr`; `$ชื่อ` ใน `when` คือช่อง (ชื่อซ้ำต้องได้โค้ดเดียวกัน), `...$rest` คืออาร์กิวเมนต์ที่เหลือ. ตัวบนสุดของ `when` ต้องเป็นการเรียก, `new` หรือค่าคงที่; pattern ระดับ statement (`while (list() = each())`) ยังไม่รับ
- เดินจากบนลงล่าง ผลที่แทนแล้วไม่จับซ้ำ (ไม่วน). AST ยังไม่มีตัวเดินแบบแก้ได้ ต้องเขียน
- ช่องที่ `then` ใช้ซ้ำ ไม่ใช้ หรือสลับลำดับ: แทนเฉพาะเมื่อค่านั้นไม่มีผลข้างเคียง (ตัวแปร, ค่าคงที่) ไม่อย่างนั้นโค้ดทำงานซ้ำหรือหาย
- ชื่อฟังก์ชันไม่สนตัวพิมพ์และ `\` นำหน้า; ฟังก์ชันที่เว็บประกาศเองชื่อเดียวกัน ไม่แทน
- `then` ที่เป็น Rust ต้องมี `Expr` ชนิดใหม่ใน ast.rs (code.rs, view.rs รับด้วย): ทำหลังแบบ PHP เสร็จ
- JSON ผิด, key ไม่รู้จัก, `then` ว่าง: บอกไฟล์และบรรทัด ไม่ข้ามเงียบ
- ร่าง pattern ใน `CONVERT.md` จาก `SiteOut.code_missing` (ตอนนี้เก็บแค่ชื่อกับจำนวน ต้องเก็บจำนวนอาร์กิวเมนต์และบรรทัดเพิ่ม)
- ปุ่มเพิ่ม pattern อยู่ในฟอร์มของ Studio (`phai-studio/apps/studio/src/php_convert.phf`) แก้ผ่าน Studio

**รายการแรกที่น่าใส่:** ฟังก์ชันเก่าที่ phs::php ไม่มีชื่อ และเขียนด้วยตัวที่ PHP 8.2 มีได้ เช่น `ereg` `eregi` `ereg_replace` `split` `is_real` `get_magic_quotes_gpc` `mcrypt_create_iv`.
รายชื่อนี้มาจากการค้นข้อความใน `crates/phs/src/php` เท่านั้น (ค้นแบบนี้พลาดได้: `print_r` ก็ขึ้นว่าไม่มี) ให้ถาม `f::rust_path`, `f::knows` และ `rt::own_function` ก่อนใส่

**เทสต์:** แบบ `tests/run_php.rs` ใช้ target เดียวกันได้ (`CARGO_TARGET_TMPDIR/run_php/target`): แปลง `example` ทุกรายการ รัน เทียบผล และต้องเป็นรายการนั้นเองที่จับได้.
PHP จริงอยู่ที่ `D:\DesktopServer\php56`, `php74`, `php82`, `php84`: ใช้ตัวเก่าตรวจผลของฟังก์ชันที่ PHP 8 เอาออกแล้ว

**ต่อจากนั้น:** ลำดับใน docs/convert-blueprint.md ข้อ 8

## 2026-12-21: crate ที่ Phai OS ใช้ เป็นใบอนุญาตไผ่ 1.1 หรือ GPL-2.0-only (session ของ phai-os)

เจ้านายให้ Phai OS เป็น GPL-2.0-only (phai-os docs/decisions.md 2026-12-21) หน้าภาพรวมของ Phai Server (server/sites/phai-admin)
compile phs, phs-db, phs-form, phs-keep และ phai-alloc เข้าไป crate เหล่านี้จึงบอก `license = "LicenseRef-Phai-1.1 OR GPL-2.0-only"`
NOTICE ให้สิทธิ์ไว้ ข้อความ GPL อยู่ที่ LICENSES/GPL-2.0-only.txt ส่วนอื่นของ PHS ยังเป็น 1.1 AGENTS.md มีข้อยกเว้นเหมือน
D:\Project.Rust\CLAUDE.md ข้อควรรู้: ภายใต้ GPL ลายเซ็นท้ายหน้า (sign.rs) บังคับผู้รับที่เลือก GPL ไม่ได้ (GPL ห้ามเพิ่มเงื่อนไข) ให้เจ้านายตัดสิน

## 2026-12-21: PHS ทั้งที่เก็บเป็น GPL-2.0-only พร้อมข้อยกเว้นตัวรัน (session ของ phai-os ตามคำเจ้านาย)

เจ้านาย: "phai-phs ทั้ง repo เปลี่ยนเป็น GPL-2" (docs/decisions.md 2026-12-21). LICENSE เป็นข้อความ GPL-2.0 ไบต์ต่อไบต์ของ phai-os
(เท่ากับ LICENSES/GPL-2.0-only.txt); LICENSES/ มี PHS-runtime-exception.txt (ใหม่), Phai-License-1.1.md, Phai-License-1.0.md, MIT.txt
(ของรุ่นที่ออกไปก่อน); NOTICE เขียนใหม่ (ลายเซ็นเจ้าของ, GPL + ข้อยกเว้น, ลายเซ็นท้ายหน้าเป็นค่าตั้งต้น, ชื่อ, รุ่นก่อน, crate ของครอบครัว);
ทุก Cargo.toml `license = "GPL-2.0-only"` (workspace ใช้ `license.workspace = true`); README ทั้งสองภาษา, blueprint, status, release,
เว็บ (parts/foot.phs กับ foot_part.rs เขียนตรงกันมือ, public/help.css/js), tools/package.sh (vendor/phai-studio พา GPL ไปด้วย),
tools/installers.sh, packaging/install.sh, tools/test-install.sh พา PHS-runtime-exception.txt ไปในชุดติดตั้ง
Studio: phai-3d และ phai-javascript เป็น 1.1 หรือ GPL-2.0-only (phai-studio e80bdff) ครบทุก crate ของ Studio ที่ PHS ใช้
**ค้าง:** (1) ลายเซ็นท้ายหน้ายังปิดไม่ได้และ Seal::check ไม่รันเว็บที่ไม่มีมัน ข้อความ error/เทสต์ใน crates/phs/src/sign.rs และ
tests/sign.rs ยังพูดว่า "Phai License 1.1" ไม่ได้แก้ (สั่งไว้ว่าอย่าแก้โค้ดที่บังคับ) งานต่อ: ค่าตั้งของเว็บที่ปิดได้ ผ่าน Seal และ Out
(2) ข้อยกเว้นนับ crate ของ phai-os (phai-http, phai-tls...) ที่เป็น GPL-2.0-only เข้าไปด้วย NOTICE ของ phai-os ควรมีบรรทัดชี้มาที่นี่
(3) CHANGELOG ยังไม่มีบรรทัด รอรุ่นถัดไป

## 2026-12-21: ปิดบรรทัดท้ายหน้าได้ `signature = false` (session ของ phai-os ตามที่เจ้านายอนุมัติ)

ทำข้อค้าง (1) ของหัวข้อก่อน: บรรทัดท้ายหน้าเป็นค่าตั้งต้น เว็บปิดใน `Cargo.toml` `[package.metadata.phs] signature = false` (docs/decisions.md 2026-12-21)
- phs-compile: `site::signature_setting` อ่านค่า (ค่าอื่นนอกจาก true/false เป็น error ตอน scan), `Site.no_signature`, `SITE.sign` มี `on`
- phs: `Seal { scheme, documents, signed, on }`, `Seal::OFF` สำหรับเว็บที่เขียนเป็นโค้ด; `Wire::signs()` (HttpWire, FcgiWire `.signing()`) ให้ `Out` และ
  `send_reply` ไม่ใส่บรรทัดเมื่อปิด (`out.sign()` ไม่เขียน); `Seal::check` ปฏิเสธเฉพาะ scheme อื่น ไม่อ้างใบอนุญาต; ข้อความใน sign.rs, out.rs, server.rs, CSS ไม่พูดถึงใบอนุญาต
- `src/phs_site.rs` ของ website, website/examples/shop*, bench/phs-mem, examples/raan-phai เขียนใหม่ด้วย `phs build` (`phs check` ผ่านทุกตัว)
  cargo build ของ website ไม่ผ่านบนเครื่องนี้ตอนนี้เพราะ lockfile เห็น phai-gzip สองที่ (D:\Project.Rust\phai-os\vendor\phai-studio ที่ยังไม่ commit ของ phai-os)
  ไม่เกี่ยวกับงานนี้
- เทสต์: tests/sign.rs `a_site_that_switched_it_off_runs_without_it`, `only_another_scheme_is_refused`; sign.rs `the_seal`, `a_whole_body`;
  fastcgi.rs `a_page_signed_or_not_as_the_site_says`; phs-compile site.rs `the_signature_is_the_site_s_own_setting`
- เอกสาร: NOTICE, README ทั้งสองภาษา, blueprint, docs/phs.md, คู่มือเว็บ manual/start.phs (หัวข้อ "บรรทัดท้ายหน้า")
- CHANGELOG ยังไม่มีบรรทัด: ไม่มีหมวดรุ่นที่ยังไม่ออก ใส่ตอนออกรุ่นถัดไป
- ผลเทสต์ (debug, 2026-12-21): phs lib 117/117, tests/sign 7/7, phs-compile 63/63 ผ่าน. ชุดเต็มของ `cargo test -p phs` (tests/server.rs และอื่น ๆ)
  รันไม่ได้หลังจากนั้น: ตอน 15:27 session อื่นใน phai-os ย้าย phai-http และ crate อื่นไปอ่าน phai-gzip จาก `phai-os/vendor/phai-studio`
  (ยังไม่ commit, tools/vendor-sync.sh) PHS อ่าน phai-gzip จาก ../phai-studio และอ่าน phai-http ของ phai-os ด้วย path cargo จึงหยุดที่
  "package collision in the lockfile" ทั้ง workspace: งานต่อ ให้ PHS อ่าน phai-gzip ที่เดียวกับ phai-os (หรือ phai-os คง path เดิม) แล้วรันชุดเต็มอีกครั้ง

## 2026-12-21: GPL-2.0-or-later (phai-os's session, vendor agent)

dd87105: the whole of PHS is GPL-2.0-or-later (was GPL-2.0-only), the PHS Runtime Exception kept, its words changed to match;
every Cargo.toml, NOTICE (with the earlier GPL-2.0-only stretch written as history), READMEs, sign.rs's comment, tools/package.sh,
the website's help files, the blueprint and status lines, AGENTS.md; docs/decisions.md says why (Phai OS's gpu build under GPLv3).
`cargo build --offline --locked`: done; `cargo test -p phs --test server`: 45 passed (before the change, same manifests' paths).
phai-os keeps a copy of phs, phs-db, phs-form, phs-keep, phai-alloc and LICENSES/PHS-runtime-exception.txt in its vendor/.
