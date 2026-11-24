# SNAPR-005 direction: A2 — Crop marks, softened (เส้นตัดตก ฉบับนุ่มตา)

สถานะ: **เจ้าของงานเลือกแล้ว 2026-11-24** ("โอเคเอาแบบนี้แหละ" ขณะดูแถว A2 บนกระดาน), สีเน้น **#7AA7FF**
กระดาน (private): https://claude.ai/artifact/UJMneg7jR6r8LjDoxADNQZ, แถว A2 (`A2-card`, `A2-editor`, `A2-settings`, `A2-site`, `A2-icon`)
Tokens ที่โค้ดอ่าน: [SNAPR-005.tokens.json](SNAPR-005.tokens.json) · ที่มาของการตัดสิน: [SNAPR-005.interview.md](SNAPR-005.interview.md)

## Direction contract

- **THESIS:** snapr เป็นเครื่องมือที่แม่นและไม่ขวางทาง ภาพที่จับได้คือจุดสนใจเดียว รอบภาพมีแค่เครื่องหมายของโรงพิมพ์
  ที่บอกว่า "ตัดตรงนี้" ปฏิเสธหน้าตาแอป Windows ทั่วไป (ฟ้า #0078D4, การ์ดกลมมน, gradient, เงาเรือง)
  และหน้าตาแบบ dashboard
- **OWN-WORLD:** โต๊ะงานก่อนพิมพ์ (prepress): มุมตัดตก (crop marks), เครื่องหมายเล็ง (registration cross),
  ไม้บรรทัด, ตัวหนังสือสีกระดาษบนพื้นกราไฟต์ สีฟ้ามีเฉพาะจุดที่ผู้ใช้กดหรือเลือก
- **STORY:** กด Ctrl+Alt+S → ลาก → ปล่อย → ภาพอยู่ใน clipboard แล้ว เว็บเล่าด้วยตัวเลขเดียว: **6.7 ms**
  (ต้องอ่านจาก bench-docs.json ไม่เขียนตรง)
- **FIRST VIEWPORT (เว็บ):** "6.7 ms" ตัว serif ใหญ่ในมุมตัดตก, "to your clipboard." ตัวเอียง, หนึ่งประโยค,
  ปุ่ม Download สีฟ้าพร้อมเวอร์ชัน/ขนาด, ภาพแอปในกรอบมุมตัดตกทางขวา; ใต้นั้นไม้บรรทัดแข่ง
  snapr 4.3 ms กับ Snipping Tool 412.8 ms; มุมขวาบนสวิตช์ EN / ไทย
- **FORM:** พื้นเข้มสี่ชั้น (well < ground < raised < plate/control), เส้น 1 px, มุม 2/4/6/8, กลุ่มปุ่มบนแผ่นยกขึ้น,
  ไม้บรรทัดบนและซ้ายใน editor, หน้าตั้งค่าใช้โครงแบบ Windows 11 (เมนูซ้าย การ์ดขวา แถบบันทึกล่าง)
- **FINISH:** icon วาดทีละพิกเซลที่ 16 และ 24 px, ตัวเลขเป็น tabular, เงามีแค่หน้าต่างและกรอบภาพแอปบนเว็บ,
  ไม่มี animation บนเส้นทางจับภาพ, ไม่มีตัวหนังสือขาวสนิทหรือพื้นดำสนิท

## DESIGN

### สี (ทั้งหมดอยู่ใน tokens.json)

| token | hex | ใช้ที่ | contrast |
| --- | --- | --- | --- |
| well | #141416 | พื้นหลังภาพใน editor | |
| ground | #18181B | พื้นหน้าต่าง, หน้าเว็บ | |
| ruler | #1C1C20 | แถบไม้บรรทัด | |
| raised | #1F1F23 | แถบชื่อ, แถบเครื่องมือ, การ์ด, toast | |
| plate | #29292E | แผ่นกลุ่มปุ่ม, เมนูที่เลือก | |
| control / control-line | #2E2E33 / #3C3C42 | ปุ่มรอง, keycap | |
| active | #3A3A40 | เครื่องมือที่เลือก | text 8.8:1 |
| line / line-strong | #2C2C31 / #36363C | เส้นคั่น / ขอบหน้าต่าง | |
| ruler-tick / ruler-label / mark | #46464C / #8E8B85 / #4A4A50 | ขีด, ตัวเลขไม้บรรทัด, เครื่องหมายเล็ง | label 5.0:1 |
| text | #E6E3DC | ตัวหนังสือหลัก | 13.8:1 |
| text-2 | #C4C1BA | เนื้อความรอง | 9.9:1 |
| muted | #9C9991 | ป้าย, คำอธิบาย | 6.2:1 (5.8:1 บน raised) |
| accent | #7AA7FF | ปุ่มหลัก, pill เครื่องมือ, pill เมนู, ขอบเขตบนไม้บรรทัด | 7.4:1 บน ground |
| on-accent | #1A1A1C | ตัวหนังสือบนปุ่มฟ้า | 7.3:1 |
| error | #FF7A66 | ข้อผิดพลาดเท่านั้น | 6.9:1 |

contrast คำนวณตามสูตร WCAG 2 บน ground เว้นแต่ระบุ (python, 2026-11-24)
ฟ้าอีกสามเฉด (#8FB8E8, #5B9CF5, #A8C7FA) เก็บไว้เป็น tweak บนกระดานเท่านั้น ไม่ใช้ในแอป

### ตัวอักษร

- แอป: Segoe UI Variable → Segoe UI → Leelawadee UI (ฟอนต์ของ Windows ไม่ฝังในแอป), ขนาด 9/11/12/13/14/24/26
- เว็บ: หัวข้อ Instrument Serif + Noto Serif Thai, เนื้อ Instrument Sans + Noto Sans Thai, ขนาด 12–18 และ 24/58/124
- ลิขสิทธิ์: ทั้งสี่ตระกูลเป็น OFL-1.1 (ตรวจ 2026-11-24 จาก GitHub license API ของ repo ต้นทางและ `ofl/<family>/OFL.txt`
  ใน google/fonts); ฟอนต์ของ towavue ไม่ได้ใช้และยังไม่ได้ตรวจ

### ระยะ มุม เส้น

- ระยะ: 4 · 8 · 12 · 16 · 24 · 32 · 48 · 64
- มุม: ภาพ 2 · ปุ่ม/keycap 4 · segmented 6 · หน้าต่าง/แผ่น/การ์ด/toast 8 · tile ของ icon 54/256
- เส้น: มุมตัดตกใน UI 1.5 px, ใน icon 14/256; ไอคอนเครื่องมือ 1.5 px บนตาราง 24

### ชิ้นส่วนและสถานะ

| ชิ้น | ปกติ | hover | กด / เลือก | อื่น ๆ |
| --- | --- | --- | --- | --- |
| ปุ่มหลัก | accent, on-accent ตัวหนา 600, มุม 4, เส้นสว่างด้านบน inset 1 px | accent-hover #8DB4FF | accent-pressed #6A98F0 | focus: ขอบ 2 px accent ห่าง 2 px; disabled: control + muted |
| ปุ่มรอง | control + control-line | plate | active | |
| ปุ่มเครื่องมือ | โปร่ง, ป้าย muted | plate | active + pill accent 16×3 ด้านล่าง, ป้าย text | ป้ายชื่อใต้ไอคอน |
| keycap | control, ขอบล่าง 2 px | | | ชนกับ Windows: ขอบ error + ข้อความ error |
| เมนูตั้งค่า | ตัว text-2 | plate | plate + แถบ accent 3×16 ทางซ้าย | |
| สวิตช์ EN/ไทย | raised + line, มุม 6 | | ตัวที่เลือก control | `aria-current` |
| รูปทรงที่เลือกบนภาพ | มุมตัดตกสองสี (กระดาษ + ขอบ ground) | | | อ่านออกบนภาพทุกสี |
| toast | raised, มุม 8, thumbnail มีมุมตัดตก | | | |

hover และ pressed ของปุ่มหลักเป็นค่าที่เสนอ ยังไม่ได้วาดบนกระดาน

### Motion

- เส้นทางจับภาพ (overlay, clipboard, toast): ไม่มี animation ปรากฏในเฟรมแรก
- hover / กด 120 ms ease-out; toast จาง 120 ms
- เว็บ: มีแค่ hover, เคารพ `prefers-reduced-motion`

### Icon

- โลโก้ (256): tile #1F1F23 มุม 54 ขอบ #3C3C42, มุมตัดตกสี่มุมสี text เส้น 14, วงกลมเล็งรัศมี 20 + กากบาท เส้น 7
  (SVG อยู่บนบอร์ด `A2-icon` และใน interview.md)
- tray 16 px: มุม L สี่มุม (5×2 และ 2×5) + จุดกลาง 2×2, วาดทีละพิกเซล; 24 px สำหรับสเกล 150%: มุม 8×3 / 3×8 จุด 2×2
- tray สลับตามธีม taskbar: ขาว #FFFFFF บนมืด, #1C1C1C บนสว่าง; exe และ taskbar ใช้โลโก้เต็ม
- ICO ที่ต้องทำ: 16 · 20 · 24 · 32 · 40 · 48 · 64 · 256 (ขนาดเล็กวาดมือ ไม่ย่อจาก 256)

### ทำ / ไม่ทำ

- ทำ: ใช้ฟ้าเฉพาะสิ่งที่กดหรือเลือกได้ · ให้ภาพเป็นจุดสนใจ · มุมตัดตกเป็นลายเซ็นเดียว · ตัวเลขจริงจาก bench
- ไม่ทำ: ฟ้า Windows #0078D4 หรือฟ้าอ่อนของ dark mode Windows · gradient ม่วง-น้ำเงิน · นีออน · พาสเทลหวาน ·
  ดำสนิทกับขาวสนิท · ฟ้าเป็นของตกแต่ง · มุมกลมเกิน 8 · ตัวเลขความเร็วที่ไม่ได้วัด

### หน้าเว็บ (หน้าเดียว)

1. **01 — SPEED** hero + แถบแข่ง (บอร์ด `A2-site`)
2. แผงฟีเจอร์ สลับซ้ายขวา (บอร์ด `A2-features`) แผงละ: เลขหัวข้อ, หัวข้อ serif, หนึ่งย่อหน้า, keycap, บรรทัดข้อเท็จจริงสั้น,
   ภาพในกรอบมุมตัดตก
   - **02 — CAPTURE** "Drag, let go, paste." / "ลาก ปล่อย แล้ววางได้เลย" · Ctrl + Alt + S · overlay ตอนลาก + ภาพย่อ
   - **03 — EDIT** "Arrows, boxes, numbered steps." · A R N T H · หน้าต่าง editor
   - **04 — HIDE** "Blur that stays blurred." · B M · ภาพขยายแถบที่อีเมลถูก pixelate
   - **05 — KEEP** "Every capture saved. Nothing sent." · `autosave = true` · รายการไฟล์ในโฟลเดอร์
3. ส่วนท้าย (ดาวน์โหลดซ้ำ, FAQ): ยังไม่ได้วาด

กฎของแผง: ใส่เฉพาะสิ่งที่ README บอกว่าใช้ได้แล้ว ทุกข้อความมีทั้ง EN และไทย ตัวเลขมาจาก bench-docs.json
ภาพทุกแผงเป็น mockup จนกว่าจะมีภาพจริงจากแอปที่เปลี่ยนหน้าตาแล้ว; โค้ดตัวอย่างใช้ Cascadia Mono / Consolas (ฟอนต์ของ Windows)

## ส่งต่อให้ 003 / 004 (คำขอ ไม่ใช่โค้ดของ 005)

1. **จุด token เดียว:** snapr มีโมดูล token ของตัวเอง (สร้างจาก tokens.json) ที่ทับชื่อของ `phantom_kit::theme`
   ไม่แก้ phantom-kit เอง เพราะเป็น crate ที่แชร์และตรึง git rev ไว้ (`crates/snapr-editor/Cargo.toml:16`)
   ตารางจับคู่ที่เสนอ (อยู่ใน tokens.json `phantom_kit_map` ด้วย):
   `BG_WINDOW`→ground · `BG_CARD`→raised · `BG_CARD_HOVER`→plate · `BORDER_LIGHT`→control-line ·
   `TEXT_PRIMARY`→text · `TEXT_SECONDARY`→text-2 · `TEXT_TERTIARY`→muted · `ACCENT`→accent · `ACCENT_TOP`→accent-hover
2. **สีที่เขียนตรงในโค้ด:** `crates/snapr-editor/src/ui.rs:47` rgb(18,18,21) พื้นหลังภาพ → well;
   `crates/snapr-editor/src/paint.rs:257` rgba(24,24,27,235) ป้ายข้อความล่างภาพ → raised alpha 235
3. **ไม้บรรทัดพิกเซล (คำขอเปลี่ยน layout ถึง 004):** แถบ 20 px บนและซ้ายของพื้นที่ภาพ, ขีดทุก 10 px,
   ตัวเลขทุก 100 px ของภาพ (ตามซูม), แถบ accent 4 px บอกขอบเขตของรูปทรงที่เลือก, เครื่องหมายเล็งที่มุมภาพ
4. **tray icon:** แทน `IDI_APPLICATION` ที่ `crates/snapr-app/src/host.rs:135` ด้วย glyph 16/24 และสลับตามธีม taskbar
   (ค่า registry ที่ใช้ตัดสินธีม taskbar ยังไม่ได้ตรวจจากเอกสารต้นทาง)
5. **หน้าตาการเลือกรูปทรง:** มุมตัดตกสองสีแทนเส้นประ `dashed_rect` ที่ `paint.rs:102`

## ยังเปิดอยู่

- โดเมนเว็บ (ตอนนี้สมมติ github.io); repo สาธารณะของเว็บและ GitHub Pages ต้องได้คำ "ใช่" จากเจ้าของงานก่อน
- คลิปบนเว็บ: เจ้าของงานอัดเองหลัง editor ของ 004 เสร็จ
- ฟอนต์แอป: ใช้ฟอนต์ของ Windows ตามค่าแนะนำ เจ้าของงานยังไม่ได้ยืนยันโดยตรง
- hover / pressed ของปุ่มหลัก และหน้าตาธีมสว่าง (ยังไม่มี) ยังไม่ได้วาด
- หัวข้อไทยบนบอร์ด `A2-features` (Tweaks → th) แสดงเป็นฟอนต์สำรองแบบไม่มีหัว ไม่ใช่ Noto Serif Thai ที่มีหัว
  (เทียบกับหน้า specimen ของ Google Fonts 2026-11-24) ทั้งที่ระบุชื่อฟอนต์ไว้และฟอนต์อยู่ในรายการของกระดาน
  ยังหาสาเหตุไม่เจอ; เว็บจริงจะโหลดฟอนต์เอง ต้องตรวจอีกครั้งตอนสร้างเว็บ

## รอบสร้างต่อไป (ทีละรอบ เทียบกับกระดานด้วยภาพจริง)

1. tokens → โมดูล token ของ snapr (หลัง 003/004 มีจุด token แล้ว)
2. editor: แถบเครื่องมือ แผ่นกลุ่มปุ่ม ปุ่มหลัก ไม้บรรทัด
3. หน้าตั้งค่า
4. ชุด icon: SVG → ICO หลายขนาด + glyph tray สองธีม
5. เว็บใน repo สาธารณะแยก (ต้องขออนุมัติก่อน)
