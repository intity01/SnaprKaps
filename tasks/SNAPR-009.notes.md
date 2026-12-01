# SNAPR-009 (บันทึกก่อนสัมภาษณ์): ปิดตัวจับภาพของ Windows ตามที่ผู้ใช้เลือก

ยังไม่ใช่สัญญางาน ทำหลัง SNAPR-003 ต้องสัมภาษณ์และเขียนสัญญาก่อน

## คำขอและคำตัดสิน (เจ้าของงาน 2026-11-30)

- คำขอ: บังคับปิดตัวจับภาพของ Windows ด้วยสิทธิ์ admin ไม่ให้มีอะไรขึ้นมาทับ จนกว่าจะลบ snapr แล้วคืนของเดิม
- ตัดสิน: **ช่องติ๊กใน setup ปิดไว้ก่อน** บอกชัดว่าจะแก้อะไร ขอ admin เฉพาะส่วนที่ต้องใช้ จำค่าเดิมและคืนเมื่อเอาติ๊กออกหรือถอนการติดตั้ง
- ไม่รัน snapr ทั้งโปรแกรมด้วยสิทธิ์ admin (ข้อเสนอของผู้ช่วย ยังไม่ได้ถามเจ้าของงานแยก)

## หลักฐานที่ตรวจแล้ว (2026-11-30)

- Microsoft Store Policies 7.20 ข้อ 10.2.8: ต้องใช้วิธีที่รองรับและได้ความยินยอมจากผู้ใช้ก่อนแก้ค่า Windows
  <https://learn.microsoft.com/en-us/windows/apps/publish/store-policies>
- policy `DisableSnippingTool`: key `SOFTWARE\Policies\Microsoft\TabletPC`, มีทั้งระดับผู้ใช้และระดับเครื่อง, รวม IoT Enterprise LTSC
  <https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-admx-tabletshell>
- เครื่องเจ้าของงาน (อ่านอย่างเดียว): `Get-AppxPackage` ของผู้ใช้ปัจจุบันไม่พบ `Microsoft.ScreenSketch` และ `Microsoft.XboxGamingOverlay`,
  ไม่มี `System32\SnippingTool.exe`, มี protocol `ms-screenclip` ลงทะเบียนไว้,
  `GameDVR AppCaptureEnabled = 0` และ `GameDVR_Enabled = 0` อยู่แล้ว,
  ยังไม่ได้ตั้ง `PrintScreenKeyForSnippingEnabled`, `DisabledHotkeys`, `DisableSnippingTool`

## ยังไม่ได้ตรวจ

- policy ข้างบนบล็อก Snipping Tool แอปใหม่ของ Windows 11 ได้จริงไหม (มีรายงานใน Microsoft Q&A ว่า Snip & Sketch ยังทำงาน)
- `PrintScreenKeyForSnippingEnabled` (HKCU `Control Panel\Keyboard`) มีแค่แหล่งรอง; `DisabledHotkeys` สำหรับ Win+Shift+S ไม่พบหลักฐาน
- รุ่น Store (MSIX): คืนค่าตอนถอนการติดตั้งได้หรือไม่ และการเขียน registry ถูกพาไปที่ส่วนตัวของ package หรือไม่
  (ความรู้ผู้ช่วย: MSIX ไม่มีขั้นตอนรันโค้ดตอนถอน — ยังไม่ได้ตรวจ) ถ้าจริง รุ่น Store ควรมีแค่ปุ่มเปิดหน้าตั้งค่าของ Windows
- อะไรกันแน่ที่ "ขึ้นมาทับ" บนเครื่องเจ้าของงาน (ปุ่มไหน โปรแกรมไหน)
- งาน installer / uninstaller เป็นของ SNAPR-006

## แทนที่แล้ว (2026-11-30)

สัมภาษณ์และร่างสัญญาแล้ว: `SNAPR-009.interview.md`, `SNAPR-009.yaml`. เจ้าของงานเลือกตัวดักแป้นพิมพ์แทนการแก้ค่า Windows และไม่ใช้สิทธิ์ admin ข้อตัดสินเรื่อง registry/admin ข้างบนจึงไม่ใช้แล้ว
