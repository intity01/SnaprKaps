# SnaprKaps: ขั้นตอนที่เจ้าของงานต้องทำเอง (2026-12-18)

ทำเรียงจากบนลงล่าง ข้อที่มี 🤖 คือให้ Claude ทำ แค่บอกเลขข้อ ที่เหลือต้องใช้บัญชีของคุณ

## ก. ก่อนเปิด repo เป็นสาธารณะ

- [x] 1. อ่าน[ผลตรวจประวัติ git](#ผลตรวจประวัติ-git-2026-12-18) ท้ายหน้านี้ แล้วตัดสินว่ารับได้
      เปิดแล้วคนอื่นอาจก๊อปไปทันที ปิดกลับทีหลังไม่ช่วย
      ตัดสินแล้ว (2026-12-19): เก็บประวัติไว้ตามเดิม ไม่ล้าง
- [ ] 2. อ่านหน้าเว็บ `site/index.html`, `site/privacy.html`, `site/signing.html` (เปิดไฟล์ในเบราว์เซอร์ได้เลย)
      อ่านแล้วบอก Claude ให้เอาแถบ "ฉบับร่าง" ออก 🤖
- [x] 3. อนุมัติไฟล์ `.github/workflows/pages.yml` สำหรับเอา `site/` ขึ้นเว็บ 🤖
      GitHub Pages เลือกโฟลเดอร์ได้แค่ `/` กับ `/docs` โฟลเดอร์ `site/` จึงต้องใช้ workflow แบบเดียวกับ PhitPup
      อนุมัติแล้ว (2026-12-19) ระหว่าง repo ยังเป็นส่วนตัว workflow จะข้ามตัวเอง ไม่มีอะไรขึ้นเว็บ
- [x] 4. รวม branch งานนี้เข้า `integrate/v0.2` แล้วเข้า `main` และ push 🤖

## ข. GitHub

- [ ] 5. เปลี่ยนชื่อ repo: Settings → General → Repository name → `SnaprKaps`
      ลิงก์ในแอปและหน้าเว็บชี้ไปชื่อใหม่แล้ว ลิงก์ repo เก่าจะเด้งไปชื่อใหม่เอง แต่ที่อยู่เว็บ Pages ไม่เด้ง จึงต้องเปลี่ยนก่อนเปิดเว็บ
- [ ] 6. เปิดสาธารณะ: Settings → General → Danger Zone → Change visibility → Public
- [ ] 7. เปิดรับแจ้งช่องโหว่: Settings → Advanced Security → Private vulnerability reporting → Enable
      (`SECURITY.md` บอกให้คนแจ้งทางนี้)
- [ ] 8. เปิดเว็บ: Settings → Pages → Source → **GitHub Actions** จากนั้น Actions → **Website** → Run workflow แล้วเช็กว่า
      https://intity01.github.io/SnaprKaps/privacy.html เปิดได้ (Store ต้องใช้ลิงก์นี้)
- [ ] 9. เช็กว่าบัญชี GitHub เปิดยืนยันตัวตนสองขั้นแล้ว (SignPath บังคับ)

## ค. Partner Center (ก่อนออกรุ่น)

- [ ] 10. **จองชื่อก่อนข้ออื่นได้เลย** ไม่ต้องรอข้อ ก–ข: Partner Center → Apps and games → New product →
      MSIX or PWA app → `SnaprKaps`
- [ ] 11. เปิด Product identity แล้วใส่ 3 ค่านี้ที่ GitHub: Settings → Secrets and variables → Actions → **Variables**
      (ไม่ใช่ Secrets)

| Partner Center | ชื่อ Variable |
| --- | --- |
| Package/Identity/Name | `SNAPRKAPS_STORE_NAME` |
| Package/Identity/Publisher (`CN=...`) | `SNAPRKAPS_STORE_PUBLISHER` |
| Package/Properties/PublisherDisplayName | `SNAPRKAPS_STORE_PUBLISHER_NAME` |

## ง. ออกรุ่น 1.0.0

- [ ] 12. ลองรุ่น Store บนเครื่องจริงก่อน ต้องเปิด Developer Mode ของ Windows (วิธีอยู่ใน `docs/RELEASING.md`)
      ยังไม่เคยลอง ต้องดู: จับภาพด้วย Ctrl+Alt+S, ปิดกรอบเหลืองได้, อัดเสียงไมโครโฟน, เปิดพร้อม Windows,
      และไฟล์ตั้งค่าอยู่ตรงกับที่หน้า About บอก
- [ ] 13. บอก Claude ให้ออกรุ่น 1.0.0 🤖 ซึ่งจะทำ: `python tools/version.py bump major`, commit,
      เพิ่มส่วน "ติดตั้ง" ใน README, เปลี่ยนลิงก์ความเป็นส่วนตัวในแอปไปหน้าเว็บ, รอ CI ผ่าน แล้ว push แท็ก `v1.0.0`
      (Microsoft ระบุว่าเลขแรกของแพ็กเกจ Store ห้ามเป็น 0 จึงออกเป็น 1.0.0)
- [ ] 14. GitHub → Releases → เปิด **draft** ที่ workflow สร้างไว้ โหลด Setup.exe มาติดตั้ง ลองจับภาพหนึ่งครั้ง
      แล้วกด **Publish release**
- [ ] 15. ใส่ลิงก์ดาวน์โหลดใน `site/site.js` และแก้ข้อความ "ใกล้พร้อมแล้ว" 🤖

## จ. ส่งให้คนอื่น

- [ ] 16. **Microsoft Store**: โหลด artifact `SnaprKaps-msix` จากหน้า Actions แล้ววางข้อความจาก
      [SNAPR-006.store.md](SNAPR-006.store.md) ต้องมีภาพหน้าจอจริงขนาดอย่างน้อย 1366×768
- [ ] 17. **SignPath** (เซ็นไฟล์ฟรีสำหรับโอเพนซอร์ส): สมัครด้วยคำตอบใน [SNAPR-006.signpath.md](SNAPR-006.signpath.md)
      ต้องออกรุ่นแรกแล้วก่อนสมัคร
- [ ] 18. **Thaiware**: ส่งข้อความใน [SNAPR-006.thaiware.md](SNAPR-006.thaiware.md)
      ถ้ารอให้ SignPath อนุมัติก่อน คนโหลดจะไม่เจอหน้าเตือนของ Windows
- [ ] 19. SignPath อนุมัติแล้ว: ให้ Claude เพิ่มขั้นเซ็นใน `release.yml` และแก้หน้า Code signing policy 🤖

## ผลตรวจประวัติ git (2026-12-18)

ค้นทุก branch และแท็กที่อยู่ในเครื่อง (2,013 ไฟล์และ commit) ไม่ได้แก้อะไร

| เรื่อง | ผล |
| --- | --- |
| รหัสลับ, token, private key | ไม่พบ |
| อีเมลส่วนตัว | ไม่พบ commit ใช้ที่อยู่ noreply ของ GitHub; ในข้อความ commit มีแค่ noreply ของ Google และ support ของ GitHub |
| ชื่อเครื่อง | ไม่พบ |
| ไฟล์ใหญ่เกิน 1 MB | ไม่มี |
| ภาพ | 3 ชื่อไฟล์: ไอคอนแอป และหน้า About กับ Record ของแอป (เปิดดูแล้ว ไม่มีข้อมูลส่วนตัว) |
| path ในเครื่อง | ไฟล์ปัจจุบันแก้เป็น path กลางแล้ว (2026-12-19) ประวัติยังมีชื่อบัญชี Windows ใน path อยู่ 10 ไฟล์ใต้ `tasks/` (26 รุ่นของไฟล์) เป็นชื่อเดียวกับบัญชี GitHub ซึ่งเปิดเผยอยู่แล้ว |
| บันทึกงาน | โฟลเดอร์ `tasks/` ทั้งหมดจะเปิดสาธารณะด้วย: แผน คำถามคำตอบ และบันทึกข้อผิดพลาดของทุกงาน |

PR และ issue บน GitHub (4 รายการ ไม่มีความเห็น) ค้นเมื่อ 2026-12-19 แล้ว ไม่พบ path ในเครื่อง ชื่อเครื่อง หรืออีเมลส่วนตัว
