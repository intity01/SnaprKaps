# SNAPR-009 สัมภาษณ์: ใช้ snapr แทนตัวจับภาพของ Windows (2026-11-30)

เป้าของเจ้าของงาน: "ตั้งใจทำโปรแกรมเพื่อใช้แทนของ Windows อยู่แล้ว" และจะเผยแพร่ทั้ง Microsoft Store และ Thaiware

## คำตอบ (กดเลือกจากตัวเลือก)

| ข้อ | คำตอบ |
| --- | --- |
| งานถัดไป | 009 ก่อน แล้ว 008 (อัดวิดีโอ) |
| ต้องมีก่อนเลิกใช้ของ Windows | PrintScreen ขึ้น snapr, Win+Shift+S ขึ้น snapr, อัดวิดีโอหน้าจอ (008) |
| ฐานโค้ด | แตก branch จาก SNAPR-003 (003 ยังไม่ปิด ยังไม่ merge) |
| วิธียึดปุ่ม | ตัวดักแป้นพิมพ์ระดับต่ำ (ไม่แก้ registry ไม่ใช้ admin) แทนข้อตัดสินเดิมในบันทึก 009 ที่จะแก้ค่า Windows แล้วคืนค่า |
| ปุ่มที่รับ | PrintScreen, Win+Shift+S, Alt+PrintScreen, Win+PrintScreen |
| ปุ่มเดิม Ctrl+Alt+S | ใช้ได้ต่อ ใช้ได้ทั้งหมดพร้อมกัน |
| หน้าต่าง admin อยู่หน้า | ยอมรับว่าปุ่มเป็นของ Windows และบอกผู้ใช้ข้างช่องติ๊ก; ไม่มีตัวเลือกรันแบบ admin (ตอบรอบแรกมาทั้งสองข้อ ถามซ้ำแล้วเลือกข้อนี้) |
| ที่วางช่องติ๊ก | setup (ขั้นปุ่มลัด) และหน้าตั้งค่า; ชวนเปิดพร้อม Windows; ปิดเป็นค่าเริ่มต้น |
| รุ่น | ทั้ง Store และรุ่นติดตั้งเอง (Thaiware) ถ้า Store ไม่ผ่านค่อยซ่อนเฉพาะรุ่นนั้น |

## หลักฐานที่ตรวจแล้ว (2026-11-30, เครื่องเจ้าของงาน, build 26100.9550)

- `RegisterHotKey` (ลงทะเบียนแล้วปล่อยทันที, ตอนนั้น snapr ไม่ได้รัน): PrintScreen และ Alt+PrintScreen ว่าง;
  Win+PrintScreen, Win+Shift+S, Win+Shift+R, Win+S ถูกจองแล้ว (error 1409)
- `PrintScreenKeyForSnippingEnabled` และ `DisabledHotkeys` ไม่ได้ตั้งค่า; มีลิงก์ `ms-screenclip` ลงทะเบียนไว้
- ไม่มี `SnippingTool.exe`; มี `SystemApps\MicrosoftWindows.Client.Core_cw5n1h2txyewy\ScreenClippingHost.exe`
  (ผู้ช่วยสรุปว่าเป็นตัวที่เจ้าของงานเรียกว่า snipping tool ตัวเก่า; ยังไม่ได้พิสูจน์ว่ามันคือตัวที่ขึ้นเมื่อกด Win+Shift+S)
- เอกสาร RegisterHotKey ของ Microsoft: ปุ่มที่มีปุ่ม Windows สงวนไว้ให้ระบบ
  <https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey>
- หน้า Microsoft Learn เรื่องเปิด screen snip ไม่ได้บอกวิธีให้แอปอื่นเป็นตัวรับปุ่ม
  <https://learn.microsoft.com/en-us/windows/apps/develop/launch/launch-screen-snipping>

## แหล่งรอง (ยังไม่ยืนยันกับเอกสาร Microsoft)

- `DisabledHotkeys` = `S` คืน Win+Shift+S ได้แต่ Win+S หายด้วย: <https://github.com/ShareX/ShareX/issues/7052>
- นโยบายให้แอปรับ PrintScreen ได้ (รุ่น preview 26300):
  <https://www.windowslatest.com/2026/03/02/microsoft-finally-gives-you-greater-control-over-print-screen-key-in-windows-11-including-access-to-third-party-apps/>
- allowElevation มักไม่ผ่านการอนุมัติของ Store: <https://www.advancedinstaller.com/allow-elevation-msix-packages.html>

## ยังไม่ได้ตรวจ (ต้องพิสูจน์ที่ checkpoint 1 ก่อนทำส่วนอื่น)

1. ตัวดักแป้นกลืน Win+Shift+S, Win+PrintScreen ได้ และหน้าจับภาพของ Windows ไม่ขึ้น
2. ปล่อยปุ่ม Windows แล้วเมนู Start ไม่เด้ง
3. หน้าต่าง admin อยู่หน้า: ตัวดักได้รับปุ่มหรือไม่
4. Game Bar หรือโปรแกรมอื่นยังรับปุ่มซ้อนหรือไม่
5. รุ่น Store (MSIX) ใช้ตัวดักได้ และผ่านนโยบาย 10.2.8 หรือไม่ (รู้เมื่อส่งตรวจ)

## คำตอบเพิ่ม (2026-12-01, กดเลือกจากตัวเลือก)

ถ้าปุ่มลัดของ snapr เองตั้งเป็นปุ่มเดียวกับปุ่มที่ช่องติ๊กรับ (เช่น PrintScreen = จับเต็มจอ): **ปุ่มที่ตั้งเองชนะ**
ปุ่มนั้นทำตามที่ตั้ง ปุ่มที่เหลือยังแทน Windows ตามปกติ
