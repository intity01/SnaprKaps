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
