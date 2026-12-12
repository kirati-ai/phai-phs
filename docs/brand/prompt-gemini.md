# prompt สำหรับให้ Gemini วาด logo ภาษาไผ่ · PHS (2026-12-12)

เจ้านาย: "เขียน promt มาซิฉันจะเอาไปให้ gemini สร้างให้"
ภาพร่างที่ใช้แนบไปด้วยได้: `phs-pi.svg` (ร่างที่ 3) หรือ `phs-pi-preview.png`

## prompt หลัก (ภาษาอังกฤษ: โมเดลภาพเข้าใจรายละเอียดได้แม่นกว่า)

```
Create a square app logo, 1024 x 1024 pixels, on a plain pure white background, centered with generous empty margin.

The logo is the Greek letter pi (π), built from two materials:

1. THE TOP BAR of the π is one real bamboo culm lying horizontally, photorealistic.
   - Fresh green bamboo, round, about one quarter as thick as the whole logo is tall, lit softly from the upper left: a bright
     highlight running along the top, deep green shading toward the bottom.
   - Two natural nodes along it (about one third and two thirds of its length): each a slightly raised ring, a thin dark line where
     the sheath grew, and a faint white waxy powder just beside it, as real bamboo has.
   - Fine lengthwise grain and tiny natural color variation in the skin. No cartoon outline.
   - BOTH ENDS ARE FRESHLY CUT ON A SLIGHT DIAGONAL, cut cleanly with a saw, and both cut faces are visible and as realistic as
     possible: a thin dark-green outer skin ring, then a thick pale cream-yellow wood wall with tiny darker fibre dots, and in the
     middle the dark hollow interior with soft shadow inside it.
   - One small twig with two or three slender, fresh bamboo leaves grows up from the right-hand node.

2. THE TWO LEGS of the π hang down from under the bamboo, both exactly the SAME rust-orange color (#C24E18), smooth and solid with
   a subtle soft highlight - like the legs of a classic serif π: the left leg curves slightly inward toward the bottom, the right
   leg goes straight down and curls outward at its foot. They are clean shapes, not bamboo, not wood, no texture.

Style: premium modern app icon, realistic bamboo on top, clean flat-ish legs below, soft natural shadow under the bamboo only.
No circle, no ring, no frame, no background shape, no text, no letters other than the π itself, no watermark.
It must still read clearly as π when shrunk to 32 x 32 pixels.
```

## ขอแบบอื่นต่อ (ใส่ทีละข้อ หลังได้ภาพแรก)

- พื้นโปร่งใส: `Same logo, transparent background (PNG with alpha).`
- พื้นมืด: `Same logo on a dark charcoal background (#1E1E1E), keep every color the same.`
- ไอคอนเล็ก: `A simplified version for a 16-32 pixel icon: thicker bamboo, nodes and cut ends kept but simpler, no leaves, same colors.`
- รอยตัดชัดกว่าเดิม: `Make the two cut ends larger and more detailed: the cream wood wall and the dark hollow must be clearly visible at both ends.`
- ขาสีเดียวกัน: `Both legs must be exactly the same rust-orange (#C24E18), the same lighting, the same thickness.`

## สิ่งที่ห้ามมีในภาพ (เหตุผล)

- **ไม่มีวงกลมล้อม π:** Pi Network จด logo π ในวงกลมเป็นเครื่องหมายการค้าในหมวดซอฟต์แวร์ (US serial 97762898)
- **ไม่มีวงเล็บโค้ด `< >` รอบ π:** แบบนี้มีขายเป็น logo สำเร็จรูปอยู่แล้ว
- **ไม่มีตัวอักษรอื่นในภาพ:** ชื่อ `ภาษาไผ่ · PHS` ใส่ทีหลังด้วยฟอนต์ของไผ่ จะได้แสดงภาษาไทยถูก

## เมื่อได้ภาพแล้ว

1. ให้ผมดูและวัดที่ 16, 32, 64 และ 256 px บนพื้นขาวและพื้นมืด
2. เก็บภาพต้นฉบับไว้ใน `docs/brand/`
3. ทำ `.ico` และ PNG ทุกขนาด
4. วาด SVG ตามภาพที่ได้ (logo ของครอบครัวไผ่เป็น SVG ทั้งหมด)
5. ค้นเครื่องหมายการค้าในไทยและ WIPO ก่อนประกาศใช้
