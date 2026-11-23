# SNAPR-002 decision log

## 2026-11-23 — milestone 1: crate `snapr-annotate` (platform-free model)

สถานะ: `cargo fmt --check`, `cargo clippy --workspace --all-targets -D warnings`, `cargo test --workspace` ผ่าน (annotate 29 tests)

- session ก่อนเขียน `doc`, `shape`, `effects`, `image` ไว้แล้วแต่ยังไม่มี `export`, `png`, `text` (crate compile ไม่ผ่าน) รอบนี้เพิ่มทั้ง 3 module
- **render ด้วย tiny-skia 0.11 (CPU)** ไม่ใช้ egui painter: export ต้องได้ pixel ที่ test ได้โดยไม่มีหน้าต่าง (R6) และ editor จะแสดงภาพจากฟังก์ชัน `render` ตัวเดียวกัน ภาพที่เห็นจึงเป็นภาพที่ export
  ยังไม่รู้: ต้อง render ใหม่ทั้งภาพทุกเฟรมขณะลากปากกาหรือไม่ (R10 frame time) — ถ้าช้า ให้ egui วาดเฉพาะรูปทรงที่กำลังลากทับ texture ที่ render ไว้แล้ว
- **ข้อความ: ab_glyph + chain ฟอนต์ (Segoe UI → Leelawadee UI → Segoe UI Emoji) ไม่มี shaping**
  สระ/วรรณยุกต์ไทยเป็น glyph advance 0 จึงซ้อนบนพยัญชนะได้ แต่ตำแหน่งวรรณยุกต์ซ้อนสระบน (เช่น "ที่") อาจชนกัน
  ถ้าเจ้าของงานเห็นว่าไม่พอ ทางเลือกคือ rustybuzz (shaper) — เพิ่ม dependency ต้องถามก่อน
- **PNG: RGB 8-bit, Compression::Fast** ภาพจับหน้าจอทึบเสมอ ตัด alpha ให้ไฟล์เล็กและเร็วขึ้น ยังไม่ได้วัดเวลา 1920×1080 (assumption ข้อ 3 ของสัญญา) — วัดใน snapr-bench รอบ editor
- **step badge:** ตัวเลขสีขาว ยกเว้นพื้นสีสว่าง (luminance > 170) ใช้สีดำ
- **แก้ test เดิม `blur_flattens_fine_detail_and_stays_inside`:** เดิมกำหนดค่าทุก pixel ต้องอยู่ 110..145 แต่ใกล้ขอบ region ค่าเพี้ยนไปทางสีขอบ (clamp) ได้ 91 ซึ่งยังอ่านไม่ออก
  เปลี่ยนเป็นตรวจคุณสมบัติที่ต้องการจริง: pixel ข้างกันต่างกันไม่เกิน 16 ระดับ (เดิมลายต่างกัน 255) = รายละเอียดหายแล้ว
- test ข้อความ/ตัวเลขข้ามเงียบ ๆ ถ้าไม่มีฟอนต์ Windows (CI เป็น Windows จึงรันจริง)

## 2026-11-23 — milestone 2a: spike ตรวจ assumption ข้อ 2 (editor เฟรมแรก ≤ 150 ms)

ผล: **assumption เป็นจริง ไม่ต้องอุ่น editor ไว้ล่วงหน้า (lazy ตามคำตอบเดิมได้)**
หลักฐาน: `tasks/SNAPR-002.evidence/spike-cold-frame.txt` (release, หน้าต่าง 1600×900, texture 1920×1080, 10 รอบต่อโหมด, แต่ละรอบเป็น process ใหม่)

| สถานะ process | editor แรก median / max | editor ที่สอง median / max |
|---|---|---|
| มีแค่ D3D11 device | 104 / 111 ms | 25 / 30 ms |
| มี device + swap chain อยู่แล้ว (แบบ snapr ที่ overlay อุ่นไว้) | **34 / 42 ms** | 24 / 27 ms |

- ไม่นับเวลาสร้าง D3D11 device (~200 ms) เพราะ snapr อุ่นไว้ตลอดตามคำตอบ SNAPR-001
- ต้นทุนใหญ่ของ editor แรกคือ swap chain แรกใน process (~63 ms) ซึ่ง snapr จ่ายไปแล้วตอนเริ่มโปรแกรม
  เวลาที่เหลือส่วนใหญ่คือ Present + DwmFlush (รอ vsync) ส่วน egui context + theme + ฟอนต์ไทย + layout ใช้ไม่ถึง 5 ms
- ยังไม่ใช่ตัวเลขของ DoD: ต้องวัดซ้ำใน snapr-bench กับแอปจริง (คลิก toast → เฟรมแรก)
- **เลือก renderer: Win32 window ของเราเอง + `egui-directx11` 0.8** (MIT/Apache, รุ่นสุดท้ายที่รองรับ egui 0.31)
  ไม่ใช้ eframe/winit เพราะ snapr มี message loop ของ Win32 อยู่แล้ว และ winit ต้องการ event loop ของตัวเอง
  ไม่ใช้ glow (OpenGL) เพราะต้องสร้าง context ใหม่ ไม่ได้ใช้ device D3D11 ที่อุ่นไว้
- ผลข้างเคียง: `egui-directx11` 0.8 ใช้ `windows` 0.61 แต่ workspace ใช้ 0.62 → crate `snapr-editor` ใช้ 0.61 เฉพาะส่วน Direct3D
  การส่ง device ที่อุ่นไว้ข้ามเวอร์ชันต้องแปลงผ่าน raw COM pointer (`from_raw` + AddRef) = `unsafe` 1 จุด จะเขียน SAFETY comment ไว้ตรงนั้น
- `python tasks/check_phantom.py` ผ่านแล้ว (phantom-kit เป็น git dependency ที่ล็อก rev a0edd06)
