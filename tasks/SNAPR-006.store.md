# SnaprKaps บน Microsoft Store: ข้อความสำหรับ Partner Center

วางได้เลยทีละช่อง ลำดับขั้นอยู่ใน [SNAPR-006.checklist.md](SNAPR-006.checklist.md)
ขีดจำกัดของ Microsoft: Description 10,000 ตัวอักษร, What's new 1,500, Features 20 ข้อ ข้อละ 200, Short description 1,000
(`python tasks/check_listing.py` ตรวจให้)

## Submission

| ส่วน | ใส่ |
| --- | --- |
| Markets | ทุกประเทศ |
| Pricing | Free |
| Category | Utilities + tools (ไม่เลือกหมวดย่อย) |
| Does this product access, collect, or transmit personal information? | Yes (อ่านหน้าจอ และใช้ไมโครโฟนเมื่อผู้ใช้เปิด แม้ไม่ส่งออก) |
| Privacy policy URL | https://intity01.github.io/SnaprKaps/privacy.html |
| Website | https://intity01.github.io/SnaprKaps/ |
| Support contact | https://github.com/intity01/SnaprKaps/issues |
| Age rating | แบบสอบถาม IARC: ไม่มีความรุนแรง ไม่มีแชต ไม่มีการซื้อในแอป ไม่แชร์ตำแหน่ง |
| Packages | `SnaprKaps.msix` จาก artifact `SnaprKaps-msix` |
| Device family | Windows Desktop เท่านั้น |

### Submission options → runFullTrust

```
SnaprKaps is a Win32 desktop app written in Rust (open source, MIT OR Apache-2.0: https://github.com/intity01/SnaprKaps). It needs full trust because it registers global shortcuts, draws a selection overlay across all monitors, captures windows with Windows.Graphics.Capture, and puts images and files on the clipboard as a normal desktop program. It reads the keyboard with a low-level hook in two cases only: while a shortcut box in Settings waits for a key, and, if the user turns it on (it is off by default), to let Print Screen and Win+Shift+S open SnaprKaps. Other keys are passed on and never stored. It does not ask for administrator rights and has no networking code.
```

### Notes for certification

```
SnaprKaps has no main window. After it starts, its icon is in the notification area next to the clock (it may be behind the arrow). The first start opens a short setup; you can close it.

To test a capture: press Ctrl+Alt+S, drag over any area and let go. The image is on the clipboard: paste it into Paint. Click the thumbnail in the bottom right corner to open the editor.
To test recording: press Ctrl+Alt+V, drag an area, choose Record, then Stop. The video is in Videos\SnaprKaps.

The microphone is used only while recording and only after the user turns Mic on in the recording bar. It is off by default.
graphicsCaptureWithoutBorder is used for a setting that hides the yellow capture border.
The app has no account, no ads, no purchases and no network access.
```

### ภาพหน้าจอ (PNG อย่างน้อย 1366×768)

ถ่ายจากแอปจริงของรุ่นที่ส่ง ห้ามมีข้อมูลส่วนตัวในภาพ

| ภาพ | คำบรรยายไทย | English caption |
| --- | --- | --- |
| 1. กำลังลากเลือกบริเวณ | ลาก แล้วปล่อย ภาพอยู่ใน clipboard ทันที | Drag, let go, and the image is on the clipboard |
| 2. ภาพย่อมุมจอหลังจับ | คลิกภาพย่อเพื่อแก้ไขต่อ | Click the thumbnail to edit |
| 3. Editor ที่มีลูกศร เลขขั้น และเบลอ | ใส่ลูกศร เลขขั้น และเบลอข้อมูล | Add arrows, numbered steps and blur |
| 4. ข้อความหลังบันทึก บอกชื่อไฟล์ | บันทึกแล้วบอกชื่อไฟล์และโฟลเดอร์ | Saved, with the file name and folder |

---

## ไทย (th-TH)

แพ็กเกจประกาศแค่ภาษาอังกฤษ เพราะเมนูในแอปเป็นอังกฤษล้วน หน้า Store ภาษาไทยจึงต้องเพิ่มเองที่
Store listings → Manage languages

### Product name

```
SnaprKaps
```

### Description

```
กด Ctrl+Alt+S ลาก แล้วปล่อย ภาพอยู่ใน clipboard แล้ว วางในแชต อีเมล หรือเอกสารได้ทันที

จับภาพ
• ลากเลือกบริเวณ ข้ามหลายจอก็ได้
• คลิกหน้าต่างเพื่อจับทั้งหน้าต่าง แม้มีหน้าต่างอื่นบังอยู่
• จับทั้งจอ หรือจับบริเวณเดิมซ้ำด้วยปุ่มเดียว
• ให้ปุ่ม Print Screen เปิด SnaprKaps แทนได้

แก้ไข
• ลูกศร กรอบ ปากกา ไฮไลต์ ข้อความ และเลขขั้นที่นับให้เอง
• เบลอหรือทำโมเสกบริเวณที่เลือก ซึ่งเขียนทับลงในภาพที่ส่งออก
• ขยับและแก้ทุกอย่างได้ แม้คัดลอกภาพไปแล้ว
• บันทึกเป็น PNG, JPG, PDF หรือ WebP
• ใส่กรอบพื้นหลังไล่สี สีเดียว ภาพของคุณ หรือพื้นเบลอ

อัดหน้าจอ
• อัดบริเวณ หน้าต่าง หรือทั้งจอ เป็น MP4 หรือ GIF
• เลือกอัดเสียงเครื่องและไมโครโฟนได้
• วาดบนจอระหว่างอัดได้

คัดลอกข้อความจากภาพ
• อ่านข้อความในภาพด้วยระบบที่มากับ Windows ในเครื่องของคุณ ภาษาที่อ่านได้ขึ้นอยู่กับชุดภาษาที่ติดตั้งไว้

อยู่ในเครื่องของคุณ
SnaprKaps ไม่มีโค้ดที่ใช้เครือข่าย ไม่มีบัญชี ไม่มีโฆษณา และไม่เก็บสถิติการใช้งาน

ฟรีและเปิดซอร์ส (MIT หรือ Apache-2.0): github.com/intity01/SnaprKaps
ต้องใช้ Windows 11 แบบ 64 บิต เมนูในแอปเป็นภาษาอังกฤษ
```

### What's new in this version

```
รุ่นแรกบน Microsoft Store
```

### Product features

```
จับภาพเข้า clipboard ทันทีที่ปล่อยเมาส์
จับบริเวณ หน้าต่าง ทั้งจอ หรือข้ามหลายจอ
ลูกศร กรอบ ปากกา ไฮไลต์ ข้อความ และเลขขั้น
เบลอและโมเสกที่เขียนลงในไฟล์ที่ส่งออก
อัดหน้าจอเป็น MP4 หรือ GIF
อัดเสียงเครื่องและไมโครโฟนได้ ไมโครโฟนปิดไว้ก่อน
คัดลอกข้อความจากภาพโดยไม่ต่ออินเทอร์เน็ต
บันทึกเป็น PNG, JPG, PDF หรือ WebP
ใส่กรอบและพื้นหลังให้ภาพ
ตั้งปุ่มลัดเองได้ทุกปุ่ม
พิมพ์ข้อความไทยบนภาพได้ถูกตำแหน่ง
ฟรีและเปิดซอร์ส
```

### Short description

```
จับภาพหน้าจอเข้า clipboard ทันทีที่ปล่อยเมาส์ ใส่ลูกศร เลขขั้น หรือเบลอ และอัดหน้าจอเป็น MP4 หรือ GIF ทำงานในเครื่อง ไม่ใช้อินเทอร์เน็ต ฟรีและเปิดซอร์ส
```

---

## English (en-US)

### Product name

```
SnaprKaps
```

### Description

```
Press Ctrl+Alt+S, drag, let go. The image is on the clipboard, ready to paste into a chat, an email or a document.

Capture
• Drag over any area, across several monitors if you like
• Click a window to capture all of it, even when other windows cover it
• Capture a whole screen, or the same area again with one shortcut
• Let the Print Screen key open SnaprKaps instead

Edit
• Arrows, boxes, pen, highlighter, text, and numbered steps that count by themselves
• Blur or pixelate an area; it is baked into the image you export
• Move and change everything, also after you copied the image
• Save as PNG, JPG, PDF or WebP
• Put the image on a gradient, a plain colour, your own picture or a blurred background

Record
• Record an area, a window or a screen as MP4 or GIF
• Add the sound of the computer and your microphone
• Draw on the screen while you record

Copy text from an image
• Uses the text recognition built into Windows, on your computer. The languages depend on the language packs you have.

Stays on your computer
SnaprKaps has no network code, no account, no ads and no usage tracking.

Free and open source (MIT or Apache-2.0): github.com/intity01/SnaprKaps
Needs 64-bit Windows 11.
```

### What's new in this version

```
First version on the Microsoft Store.
```

### Product features

```
On the clipboard the moment you let go
Capture an area, a window, a screen or several monitors
Arrows, boxes, pen, highlighter, text and numbered steps
Blur and pixelation baked into the exported file
Record the screen as MP4 or GIF
Record computer sound and microphone; the microphone starts off
Copy text from an image without the internet
Save as PNG, JPG, PDF or WebP
Frames and backgrounds for your images
Change every shortcut
Thai text on images, with every mark in its place
Free and open source
```

### Short description

```
A screenshot on your clipboard the moment you let go. Add arrows, numbered steps or blur, or record the screen as MP4 or GIF. Works on your computer, without the internet. Free and open source.
```
