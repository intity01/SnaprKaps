# SNAPR-001 — คำตอบสัมภาษณ์เจ้าของงาน (2026-11-22)

เอกสารนี้คือการตัดสินใจของเจ้าของงาน ตัวตรวจอิสระอ่านได้

| หัวข้อ | คำตอบ |
| --- | --- |
| ภาษา | Rust เป็นแกน + C/C++ เฉพาะ hot path ที่ benchmark พิสูจน์แล้วว่าคุ้ม (ไม่ใช้ assembly เขียนมือ) |
| ฟีเจอร์ที่อยากได้ในภาพรวม | capture เร็ว + clipboard ทันที, editor annotate, scrolling capture, OCR / pin / อัดจอ |
| งานแรก (สัญญานี้) | repo มาตรฐาน + โครง workspace + hotkey → overlay → เลือกพื้นที่ → clipboard; ฟีเจอร์อื่นเป็นสัญญาถัดไป |
| OS | Windows 11 เท่านั้น |
| บรรทัดต่อไฟล์ | สูงสุด 300 บรรทัด บังคับด้วย test/CI |
| UI | ผสม: overlay เป็น Win32 + Direct2D ล้วน (ทางด่วน), editor/ตั้งค่าใช้ egui + phantom-kit (งานถัดไป) |
| Raven (oscar-soirey/Raven) | ไม่ใช้ |
| License | MIT OR Apache-2.0 |
| GitHub | repo private ก่อน เปิด public ทีหลัง |
| เป้าความเร็ว | hotkey→overlay ≤ 50 ms, ปล่อยเมาส์→clipboard ≤ 30 ms, RAM idle ≤ 15 MB, ไม่มีเฟรมกระตุกตอนลากเลือก |
| ตัวเทียบ | Snipping Tool จาก Microsoft Store ที่เจ้าของงานใช้อยู่ |
| ที่เก็บโปรเจกต์ | Documents\GitHub\snapr |
| ชื่อ | snapr |
| งบ / อนุมัติ | ไม่จำกัดเวลา; ต้องขออนุมัติก่อน push (รวมถึงการสร้าง repo บน GitHub) |

## จุดอ่อนของ Windows Snipping Tool ที่ใช้เป็นโจทย์

- คัดลอกลง clipboard ช้า 2–3 วินาทีหลังจับภาพ
- กด Win+Shift+S แล้วรอ overlay ราว 3 วินาที
- หลายจอที่ scale ต่างกัน: เลือกพื้นที่ได้ไม่ครบ / ภาพที่ได้ไม่ตรงกับที่เลือก
- HDR: ภาพสว่างเกิน (ไม่ tone-map)
- ไม่มี scrolling capture, annotate มีน้อย
