# SNAPR-008 สัมภาษณ์ (ร่าง): อัดวิดีโอหน้าจอ (2026-11-24)

สถานะ: **ร่าง ยังไม่ใช่สัญญา** ไม่มีโค้ดในงานนี้

ที่มา: เจ้าของงานตัดสินใน session ของ SNAPR-005 (2026-11-24):
ปุ่ม Record บนแถบจับภาพ **ซ่อนไว้จนกว่าการอัดจะใช้ได้จริง**, **ไม่ทำ Freeform**, และให้เริ่มสัมภาษณ์เรื่องอัดวิดีโอเป็นงานของตัวเอง

รหัสงาน: session research (branch `claude/research-ocr-recording-37aa69`) ร่าง `tasks/SNAPR-008.yaml` ชื่อ "อัดจอเป็น MP4" ไว้แล้ว
(ยังไม่ commit) ไฟล์นี้จึงใช้รหัสเดียวกัน (คำตอบรอบที่ 1)

## คำตอบที่บันทึกไว้แล้วก่อนงานนี้ (ไม่ถามซ้ำ)

จาก `docs/research/2026-11-24-recording.md` (branch `claude/research-ocr-recording-37aa69`, commit 5e70070):

| ข้อ | คำตอบ |
| --- | --- |
| ไฟล์ | **MP4 ก่อน, GIF ทีหลัง** |
| ยาวสุด | **สั้น ไม่เกิน 30 วิ** |
| เสียง | **ไม่อัดในรอบแรก** |
| ไฟล์ไปไหน | **โฟลเดอร์ auto-save**, **copy ไฟล์ลง clipboard**, **ถามที่บันทึกทุกครั้ง** |
| fps | **30 และตั้งเป็น 60 ได้** |
| พื้นที่อัด | **ทั้งจออย่างเดียว** |

## คำตอบรอบที่ 1 (2026-11-24, กดเลือกจากตัวเลือก)

| ข้อ | คำตอบ |
| --- | --- |
| รหัสงาน | **SNAPR-008 ร่วมกับ research** (ไฟล์นี้คู่กับ `SNAPR-008.yaml` ของ session research) |
| ความถี่ | **สัปดาห์ละไม่กี่ครั้ง** → สร้างตัวอัดตอนกดเท่านั้น หน่วยความจำ idle ไม่เพิ่ม (เป้าเดียวกับ 003) |
| ใช้ทำอะไร | **ทุกข้อ**: ส่งในแชท (แจ้งบัก/ถามงาน), คลิปบนเว็บ snapr / README, สอน/สาธิตขั้นตอน, เก็บไว้ดูเอง และ **เจ้าของงานเพิ่มเอง: "อัดไว้ใช้แทน OBS บางส่วนที่ไม่อยากเข้า"** |
| เริ่มอัด | **Ctrl+Alt+R เริ่มทันที** กดซ้ำ = หยุด |

ผลต่อการออกแบบ:
- "แทน OBS บางส่วน" อาจขัดกับ "ไม่เกิน 30 วิ" และ "ไม่มีเสียง" ที่ตอบไว้ก่อน → ถามต่อในรอบที่ 2
- คลิปบนเว็บต้องการคุณภาพสูง ส่วนแชทต้องการไฟล์เล็ก → ค่าเริ่มต้นและตัวเลือกคุณภาพถามในรอบถัดไป

## หลักฐานที่ตรวจแล้ว (2026-11-24)

- **ปุ่มลัด** (ลงทะเบียนด้วย `RegisterHotKey` แล้วปล่อยทันที ไม่ได้กดคีย์ ตอนที่ snapr ไม่ได้รันอยู่):
  ว่าง: Ctrl+Alt+R, Ctrl+Alt+Shift+R, Ctrl+Shift+R, Alt+F9, Shift+PrintScreen, Ctrl+PrintScreen
  ถูกจอง (error 1409 = จองแล้ว): **Win+Shift+R**, **Win+Alt+R** (ปุ่มอัดของ Xbox Game Bar ตามความรู้ของผม **ยังไม่ได้ตรวจว่าเป็นของ Game Bar**)
  "ว่าง" ตอนนี้ไม่ได้แปลว่าแอปที่ใช้ keyboard hook (เช่น overlay ของการ์ดจอ) จะไม่ใช้ปุ่มนั้น **ยังไม่ได้ตรวจ**
- **ซ่อนแถบควบคุมจากวิดีโอได้**: `SetWindowDisplayAffinity(WDA_EXCLUDEFROMCAPTURE)` "The window is displayed only on a monitor. Everywhere else, the window does not appear at all."
  ต้องเป็น Windows 10 2004 ขึ้นไป ใช้ได้เฉพาะหน้าต่าง top-level ของโปรเซสเอง และเฉพาะตอน DWM วาดจอ
  ([SetWindowDisplayAffinity](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowdisplayaffinity))
  ว่า WGC ของเราไม่เห็นหน้าต่างนั้นจริงบนเครื่องนี้ **ยังไม่ได้ตรวจ**
- **กรอบเหลืองตอนอัด**: การปิดกรอบ (`IsBorderRequired = false`) ต้องขอสิทธิ์ผู้ใช้ผ่าน `GraphicsCaptureAccess.RequestAccessAsync(Borderless)`
  และ "you must declare the graphicsCaptureWithoutBorder capability in your app's package manifest"; ถ้าผู้ใช้ไม่อนุญาต ค่าจะถูกเมิน
  ([IsBorderRequired](https://learn.microsoft.com/en-us/uwp/api/windows.graphics.capture.graphicscapturesession.isborderrequired?view=winrt-26100))
  → snapr.exe ที่ไม่ได้เป็น package **น่าจะมีกรอบเหลืองรอบจอตลอดที่อัด** (**ยังไม่ได้ตรวจด้วยตา**; spike ของ 003 แค่เห็นว่า `SetIsBorderRequired(false)` ไม่ error)
  ถ้า SNAPR-006 ทำ MSIX อาจปิดได้ (**ยังไม่ได้ตรวจ**)
- **หยุดชั่วคราว**: Sink Writer มี `IMFSinkWriter::SendStreamTick` ที่ "Indicates a gap in an input stream"
  ([SendStreamTick](https://learn.microsoft.com/en-us/windows/win32/api/mfreadwrite/nf-mfreadwrite-imfsinkwriter-sendstreamtick))
  แต่ถ้าหยุดชั่วคราวแล้วไม่อยากให้มีช่วงว่างในวิดีโอ วิธีที่ง่ายกว่าคือเลื่อน timestamp ของเฟรมหลังหยุด (การออกแบบของเรา ยังไม่ได้ลอง)
- **เสียงระบบ** (ถ้าทำทีหลัง): WASAPI loopback "can capture the audio stream that is being played by a rendering endpoint device"
  ([Loopback Recording](https://learn.microsoft.com/en-us/windows/win32/coreaudio/loopback-recording))
