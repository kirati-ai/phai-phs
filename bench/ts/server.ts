// The bench's TypeScript side: ร้านไผ่'s /products on Node's own http, run as TypeScript by Node
// itself (no build step, no package). The same work per request as PHS: a CSP nonce and a CSRF
// cookie from crypto, the same security headers, every value escaped.
//   node server.ts 127.0.0.1:18088            products in memory
//   node server.ts 127.0.0.1:18089 shop.phdb  read from the database on every request (node:sqlite)
//   add "cluster" to run one process per core
import http from "node:http";
import cluster from "node:cluster";
import os from "node:os";
import { randomBytes } from "node:crypto";

interface Product { id: number; name: string; price: number; stock: number }

const names = ["ตะกร้าไผ่", "กระติ๊บข้าวเหนียว", "หมวกงอบ", "พัดไผ่", "เก้าอี้ไผ่", "โคมไฟไผ่", "แจกันไผ่", "ตะเกียบไผ่", "ชั้นวางไผ่", "แคนไม้ไผ่"];
const memory: Product[] = Array.from({ length: 100 }, (_, k) => {
  const i = k + 1;
  return { id: i, name: `${names[(i - 1) % 10]} รุ่น ${i}`, price: 49 + ((i * 37) % 900) + 0.5 * (i % 2), stock: (i * 7) % 40 };
});

const esc = (v: unknown): string =>
  String(v).replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]!);
const thai = (v: unknown): string => String(v).replace(/[0-9]/g, (d) => String.fromCharCode(0x0e50 + Number(d)));
const baht = (x: number): string => x.toLocaleString("en-US", { minimumFractionDigits: 2, maximumFractionDigits: 2 }) + " บาท";

function render(products: Product[], nonce: string): string {
  let rows = "";
  for (const p of products) {
    const inStock = p.stock > 0;
    rows += `<tr class="${inStock ? "" : "out"}">
  <td>${esc(p.id)}</td>
  <td><a href="${esc(`/product/${p.id}`)}">${esc(p.name)}</a></td>
  <td class="num">${esc(baht(p.price))}</td>
  <td class="num">${inStock ? esc(p.stock) : "หมด"}</td>
</tr>
`;
  }
  return `<!DOCTYPE html>
<html lang="th">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>สินค้าทั้งหมด · ร้านไผ่</title>
<link rel="stylesheet" href="/site.css">
</head>
<body>
<header><a class="brand" href="/">ร้านไผ่</a> <nav><a href="/products">สินค้าทั้งหมด</a></nav></header>
<main>
<h1>สินค้าทั้งหมด ${esc(thai(products.length))} รายการ</h1>
<table>
<thead><tr><th>#</th><th>สินค้า</th><th class="num">ราคา</th><th class="num">คงเหลือ</th></tr></thead>
<tbody>
${rows}</tbody>
</table>
<script nonce="${nonce}">const products = ${JSON.stringify(products.length)};</script>
</main>
<footer>ภาษาไผ่ พัฒนาด้วยภาษา Rust · หน้านี้สร้างจาก <code>.phs</code></footer>
</body>
</html>
`;
}

const [addr = "127.0.0.1:18088", ...rest] = process.argv.slice(2);
const dbFile = rest.find((a) => a !== "cluster");
const useCluster = rest.includes("cluster");

if (useCluster && cluster.isPrimary) {
  for (let i = 0; i < os.availableParallelism(); i++) cluster.fork();
} else {
  let load: () => Product[] = () => memory;
  if (dbFile) {
    const { DatabaseSync } = await import("node:sqlite");
    const db = new DatabaseSync(dbFile);
    const q = db.prepare("SELECT id, name, price, stock, about FROM product ORDER BY id LIMIT ?");
    load = () => q.all(100) as unknown as Product[];
  }
  const [host, port] = [addr.slice(0, addr.lastIndexOf(":")), Number(addr.slice(addr.lastIndexOf(":") + 1))];
  http
    .createServer((req, res) => {
      if (req.url?.split("?")[0] !== "/products") {
        res.writeHead(404).end();
        return;
      }
      const nonce = randomBytes(16).toString("hex");
      const body = render(load(), nonce);
      res.writeHead(200, {
        "Content-Type": "text/html; charset=utf-8",
        "X-Content-Type-Options": "nosniff",
        "Referrer-Policy": "strict-origin-when-cross-origin",
        "X-Frame-Options": "SAMEORIGIN",
        "Permissions-Policy": "camera=(), microphone=(), geolocation=(), payment=(), usb=(), interest-cohort=()",
        "Content-Security-Policy": `default-src 'self'; script-src 'self' 'nonce-${nonce}'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; font-src 'self' data:; object-src 'none'; base-uri 'self'; form-action 'self' https:; frame-ancestors 'self'`,
        "Set-Cookie": `phs_csrf=${randomBytes(32).toString("hex")}; Path=/; HttpOnly; SameSite=Lax`,
      });
      res.end(body);
    })
    .listen(port, host);
}
