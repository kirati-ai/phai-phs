// The bench's Go side: ร้านไผ่'s /products with Go's standard library only (net/http,
// html/template), its 100 products in memory, and the same work per request as PHS: a CSP nonce
// and a CSRF cookie from crypto/rand, the same security headers, the page escaped by its place.
package main

import (
	"crypto/rand"
	"encoding/hex"
	"fmt"
	"html/template"
	"net/http"
	"os"
	"strings"
)

type Product struct {
	ID    int64
	Name  string
	Price float64
	Stock int64
}

func (p Product) URL() string   { return fmt.Sprintf("/product/%d", p.ID) }
func (p Product) InStock() bool { return p.Stock > 0 }

var names = []string{"ตะกร้าไผ่", "กระติ๊บข้าวเหนียว", "หมวกงอบ", "พัดไผ่", "เก้าอี้ไผ่", "โคมไฟไผ่", "แจกันไผ่", "ตะเกียบไผ่", "ชั้นวางไผ่", "แคนไม้ไผ่"}

func thaiDigits(v any) string {
	return strings.Map(func(r rune) rune {
		if r >= '0' && r <= '9' {
			return '๐' + (r - '0')
		}
		return r
	}, fmt.Sprint(v))
}

func baht(x float64) string {
	s := int64(x*100 + 0.5)
	whole, frac := fmt.Sprint(s/100), s%100
	var b strings.Builder
	for i, c := range whole {
		if i > 0 && (len(whole)-i)%3 == 0 {
			b.WriteByte(',')
		}
		b.WriteRune(c)
	}
	return fmt.Sprintf("%s.%02d บาท", b.String(), frac)
}

const page = `<!DOCTYPE html>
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
<h1>สินค้าทั้งหมด {{thai (len .Products)}} รายการ</h1>
<table>
<thead><tr><th>#</th><th>สินค้า</th><th class="num">ราคา</th><th class="num">คงเหลือ</th></tr></thead>
<tbody>
{{range .Products}}<tr class="{{if not .InStock}}out{{end}}">
  <td>{{.ID}}</td>
  <td><a href="{{.URL}}">{{.Name}}</a></td>
  <td class="num">{{baht .Price}}</td>
  <td class="num">{{if .InStock}}{{.Stock}}{{else}}หมด{{end}}</td>
</tr>
{{end}}</tbody>
</table>
<script nonce="{{.Nonce}}">const products = {{len .Products}};</script>
</main>
<footer>ภาษาไผ่ พัฒนาด้วยภาษา Rust · หน้านี้สร้างจาก <code>.phs</code></footer>
</body>
</html>
`

var tpl = template.Must(template.New("p").Funcs(template.FuncMap{"thai": thaiDigits, "baht": baht}).Parse(page))

func token(n int) string {
	b := make([]byte, n)
	rand.Read(b)
	return hex.EncodeToString(b)
}

func main() {
	products := make([]Product, 100)
	for i := int64(1); i <= 100; i++ {
		products[i-1] = Product{i, fmt.Sprintf("%s รุ่น %d", names[(i-1)%10], i), 49 + float64(i*37%900) + 0.5*float64(i%2), i * 7 % 40}
	}
	http.HandleFunc("/products", func(w http.ResponseWriter, r *http.Request) {
		nonce := token(16)
		h := w.Header()
		h.Set("Content-Type", "text/html; charset=utf-8")
		h.Set("X-Content-Type-Options", "nosniff")
		h.Set("Referrer-Policy", "strict-origin-when-cross-origin")
		h.Set("X-Frame-Options", "SAMEORIGIN")
		h.Set("Permissions-Policy", "camera=(), microphone=(), geolocation=(), payment=(), usb=(), interest-cohort=()")
		h.Set("Content-Security-Policy", "default-src 'self'; script-src 'self' 'nonce-"+nonce+"'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; font-src 'self' data:; object-src 'none'; base-uri 'self'; form-action 'self' https:; frame-ancestors 'self'")
		h.Set("Set-Cookie", "phs_csrf="+token(32)+"; Path=/; HttpOnly; SameSite=Lax")
		tpl.Execute(w, map[string]any{"Products": products, "Nonce": nonce})
	})
	addr := "127.0.0.1:18087"
	if len(os.Args) > 1 {
		addr = os.Args[1]
	}
	http.ListenAndServe(addr, nil)
}
