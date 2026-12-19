# SNAPR-006 สัมภาษณ์: ขึ้น Microsoft Store และ Thaiware แบบที่ทำกับ PhitPup (2026-11-24)

ต้นแบบ (อ่านอย่างเดียว ไม่แก้): `C:\Users\Intity01\Documents\Pitpup` —
`microsoft-store.md`, `microsoft-store-listing.md`, `thaiware-submission.md`, `signpath-application.md`,
`msix/AppxManifest.xml`, `installer/phitpup.iss`, `.github/workflows/release.yml`, `xtask/src/main.rs` (msix),
`site/privacy.html`, `site/signing.html`

## คำตอบที่ตัดสินแล้วใน session แม่ (2026-11-24)

| เรื่อง | คำตอบ |
|---|---|
| เริ่มเมื่อไร | เริ่มเลย ไฟล์ที่ไม่แตะของ SNAPR-004 ทำตอนนี้ โค้ดแอปทำหลัง 004 รวมเข้า main รุ่นแรกมีงาน SNAPR-002 + 004 |
| repo | เปิด snapr เป็น public (เหมือน PhitPup) → GitHub Releases + เว็บ และสมัคร SignPath ได้ เจ้าของงานกดเปลี่ยนเอง หลังดูรายงานตรวจประวัติ git และตอบ "ใช่" ตอนนั้น |
| นอก Store | Setup.exe ด้วย Inno Setup แบบ PhitPup: ติดตั้งต่อผู้ใช้ ไม่ต้อง admin มีใน Start ถอนจาก Settings มีช่อง "เปิดพร้อม Windows" (แทนคำตอบ "ไม่ทำ installer" ของ SNAPR-003 Q-S7/S8) |
| อัปเดตนอก Store | ตัวอัปเดตแยก แบบ phitpup-update.exe ออกเน็ตเฉพาะตอนผู้ใช้กด "เช็กอัปเดต" โหลดจาก GitHub Releases ตรวจ SHA-256 แล้วติดตั้ง snapr.exe ยังไม่ส่งอะไรออกเน็ต รุ่น Store ซ่อนตัวอัปเดต ให้ Store อัปเดต |
| เซ็นโค้ด | สมัคร SignPath Foundation แบบ PhitPup ผมร่างคำตอบและหน้า code signing policy เจ้าของงานสมัครเอง ระหว่างนี้ไม่เซ็น แต่มี SHA-256 |
| Store | บัญชี Partner Center เดียวกับ PhitPup, publisher display name `sukudone.team-dev`, ชื่อแอป `snapr` (สำรอง "snapr screenshot") เจ้าของงานจองชื่อแล้วส่ง Product identity 3 ค่า (ใส่เป็น GitHub Variables ไม่ใช่ secrets) |
| Thaiware | ผมร่างเอกสารแบบ PhitPup เจ้าของงานวางในฟอร์มติดต่อ https://www.thaiware.co.th/contact/ หัวข้อ "ติดต่อผู้ดูแลเว็บไซต์ Thaiware.com" แล้วส่งเอง |

## คำตอบรอบนี้ (2026-11-24 กดเลือกจากตัวเลือก 4 ชุด)

| ข้อ | คำตอบ |
|---|---|
| Q1 เลขรุ่นแรก | **0.1.0** (Cargo.toml เป็น 0.1.0 อยู่แล้ว ยังไม่เคยออกรุ่นไหน) → MSIX `0.1.0.0` |
| Q2 หมวด Store | **Utilities + tools** |
| Q3 ประเทศ | **ทุกประเทศ** ราคาฟรี |
| Q4 สถาปัตยกรรม | **x64 อย่างเดียว** |
| Q5 Windows ต่ำสุด | **Windows 11 (10.0.22000) ขึ้นไป** |
| Q6 ที่ตั้งเว็บ | **`site/` ใน repo snapr + GitHub Pages** (`https://intity01.github.io/snapr/`) แทน "repo แยก" ใน SNAPR-005 รอบ 1; SNAPR-005 ยังเป็นคนออกแบบหน้าเว็บ |
| Q7 privacy policy | **แกนหลัก + เรื่อง clipboard ของ Windows** (ภาพใน clipboard อาจอยู่ในประวัติ Win+V หรือ sync ข้ามเครื่องถ้าเปิดไว้ เป็นของ Windows) |
| Q8 ตรวจประวัติ git | **ทั้งสี่เรื่อง**: secret/token/key, อีเมลและชื่อจริง, path ส่วนตัวและชื่อเครื่อง, ภาพหน้าจอและไฟล์ใหญ่ — รายงานอย่างเดียว ไม่แก้ประวัติ |
| Q9 ข้อความหน้า Store | **ผมร่าง** ไทย + อังกฤษ ชื่อ **"snapr"** ทั้งสองภาษา |
| Q10 ภาพหน้าจอ | **ทั้งสี่ภาพ**: ลากเลือกบน overlay, toast หลังจับ, editor ที่มีลูกศร/เลขขั้น/เบลอ, Save แล้ว toast บอกชื่อไฟล์ |
| Q11 ชื่อผู้พัฒนาใน Setup/exe | **sakudone.studio** (เหมือน phitpup.iss; ส่วนชื่อใต้แอปใน Store ยังเป็น `sukudone.team-dev` ตามบัญชี) |
| Q12 กรอบเหลืองในรุ่น Store | **ขออนุญาตครั้งแรกตอนเปิด** ถ้าลองแล้วพบว่าต้องขอจริง (บอกเหตุผลก่อนถาม ถ้าไม่ยอมก็ยังจับได้แต่มีกรอบ) รุ่น Setup.exe ไม่ต้องถาม |
| Q13 ไฟล์ใน Release | **snapr-setup.exe + snapr.exe** แต่ละไฟล์มี `.sha256` |
| Q14 เปิดพร้อม Windows | **เปิดไว้เป็นค่าเริ่มต้น** (ช่องติ๊กใน Setup และ StartupTask ของ Store) แทนคำตอบ "ปิดไว้" ของ SNAPR-003 |
| Q15 ที่อยู่ของปุ่มในรุ่นแรก | **เมนู tray**: เปิดพร้อม Windows ✓, เช็กอัปเดต… (รุ่น Store: เปิด Store), เกี่ยวกับ snapr; ย้ายไปหน้าตั้งค่าตอน SNAPR-003 |
| Q16 ตัวอัปเดต | **กดเองเท่านั้น** ไม่มีการเตือน |

## ข้อเท็จจริงที่ตรวจแล้ว (อ่านเมื่อ 2026-11-24)

| ข้อ | ที่มา |
|---|---|
| MSIX: Store เซ็นให้เอง ("will automatically re-sign your MSIX/AppX packages") และอัปเดตให้ | https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/app-package-requirements |
| ทาง MSI/EXE: ต้องเซ็น Authenticode เอง โฮสต์เอง ("hosted on your own infrastructure or CDN") — ไม่เลือก | หน้าเดียวกัน และ https://learn.microsoft.com/en-us/windows/apps/distribute-through-store/how-to-distribute-your-win32-app-through-microsoft-store |
| เลขรุ่น MSIX: หลักที่สี่ต้องเป็น 0; เอกสารบอกว่าหลักแรกห้ามเป็น 0 แต่ PhitPup 0.4.x.0 ขึ้น Store ได้ (`store-upload/0.4.3`–`0.4.7`) จึงใช้ 0.1.0.0 ตามต้นแบบ ถ้า Partner Center ปฏิเสธ ให้เปลี่ยนเป็น 1.0.0 | app-package-requirements |
| ภาพหน้าจอ desktop: PNG ≥ 1366×768, อย่างน้อย 1 ภาพ สูงสุด 10, คำบรรยาย ≤ 200 ตัวอักษร | https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/screenshots-and-images |
| หมวด: "Utilities + tools" (หมวดย่อย Backup + manage, File managers — ไม่เลือก), เลือกหมวดย่อยได้ไม่เกินหนึ่ง | https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/categories-and-subcategories |
| ข้อจำกัดช่อง listing: Description ≤ 10,000, What's new ≤ 1,500, Product features ≤ 20 ข้อ ข้อละ ≤ 200, Short description ≤ 1,000 (แนะนำ ≤ 270) | https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/add-and-edit-store-listing-info |
| Privacy policy URL ต้องมีถ้าแอป "accesses, collects, or transmits personal information" และ Microsoft อาจขอตาม capability | https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/enter-app-properties |
| StartupTask `Enabled="true"` มีผลตอนเปิดแอปครั้งแรก ไม่ใช่ตอนติดตั้ง | https://learn.microsoft.com/en-us/uwp/schemas/appxpackage/uapmanifestschema/element-desktop-startuptask |
| ปิดกรอบเหลือง (IsBorderRequired = false) ในแอปแบบ package ต้องประกาศ `uap11:Capability graphicsCaptureWithoutBorder` และเรียก `RequestAccessAsync(Borderless)` ซึ่งขึ้นหน้าต่างถามผู้ใช้; ถ้าผู้ใช้ไม่ยอม ตั้งค่าได้แต่กรอบยังขึ้น; IsBorderRequired มีตั้งแต่ 10.0.20348 | https://learn.microsoft.com/en-us/uwp/api/windows.graphics.capture.graphicscapturesession.isborderrequired , https://learn.microsoft.com/en-us/uwp/api/windows.graphics.capture.graphicscaptureaccess.requestaccessasync |
| namespace ของ uap11 = `http://schemas.microsoft.com/appx/manifest/uap/windows10/11`; ค่า Name ได้แค่ graphicsCaptureProgrammatic / graphicsCaptureWithoutBorder | https://learn.microsoft.com/en-us/uwp/schemas/appxpackage/uapmanifestschema/element-uap11-capability |
| `graphicsCaptureProgrammatic` จำเป็นสำหรับสร้าง item จาก WindowId/DisplayId; เอกสารไม่ได้พูดถึงทาง interop (CreateForMonitor/CreateForWindow ที่ snapr ใช้) | https://learn.microsoft.com/en-us/uwp/api/windows.graphics.capture.graphicscaptureitem.trycreatefromwindowid |
| Clipboard history เก็บ Text, HTML, Bitmap ≤ 4 MB ต่อรายการ 25 รายการ; หน้า support ไม่ได้บอกชัดว่า sync ภาพด้วย | https://support.microsoft.com/en-us/windows/clipboard-in-windows-c436501e-985d-1c8d-97ea-fe46ddf338c6 |
| แอปกันภาพไม่ให้เข้า history/sync ได้ด้วย format `ExcludeClipboardContentFromMonitorProcessing` / `CanIncludeInClipboardHistory` / `CanUploadToCloudClipboard` (ไม่อยู่ในงานนี้ บันทึกไว้เป็นไอเดีย) | https://learn.microsoft.com/en-us/windows/win32/dataxchg/clipboard-formats |
| SignPath: license OSI ไม่มี dual-licence เชิงพาณิชย์, ต้อง "already released", MFA ทุกคน, policy page บนหน้าแรก + คำว่า "Code signing policy" บนหน้าแรกและหน้าดาวน์โหลด, build อัตโนมัติจาก source, ต้องมีวิธีถอนการติดตั้ง, ทุก release ต้องอนุมัติเอง | https://signpath.org/terms |
| SignPath ไม่ได้เขียนว่า repo ต้อง public (แต่ต้อง "verifiable" จาก source) ; ฟอร์ม https://signpath.org/apply อ่านจากที่นี่ไม่ได้ (JavaScript) | https://signpath.org/terms , https://signpath.org/apply |
| Thaiware: หน้า contact มีหัวข้อ "ติดต่อผู้ดูแลเว็บไซต์ Thaiware.com" ช่อง ชื่อ-นามสกุล / อีเมล / โทรศัพท์ / บริษัท (ไม่บังคับ) / รายละเอียด; ไม่มีหน้าส่งโปรแกรมโดยเฉพาะ | https://www.thaiware.co.th/contact/ |
| Runner `windows-latest` = Windows Server 2025 มี InnoSetup 6.7.1 และ Windows SDK 10.0.26100 (ไม่ได้บอกว่า makeappx อยู่ใน PATH → สคริปต์หาเองใน Windows Kits) | https://github.com/actions/runner-images (README, images/windows/Windows2025-VS2026-Readme.md) |
| เครื่องนี้: makeappx 10.0.26100.8249 ใน Windows Kits, Inno Setup 6.7.3 ที่ `%LOCALAPPDATA%\Programs\Inno Setup 6` (มี Thai.isl) | ตรวจบนเครื่อง 2026-11-24 |

## ยังไม่ได้ตรวจ (ต้องลองตอนรอบหลัง 004)

- แอป full-trust แบบ package (snapr) ต้องขออนุญาต Borderless จริงไหม หรือ `SetIsBorderRequired(false)` ใช้ได้เลยแบบแอปที่ไม่ได้ทำ package; และ CreateForMonitor ต้องใช้ `graphicsCaptureProgrammatic` ไหม → ต้องติดตั้ง MSIX บนเครื่อง (`Add-AppxPackage -Register` ต้องเปิด Developer Mode — เจ้าของงานตัดสิน)
- RegisterHotKey (Ctrl+Alt+S) ในแอปแบบ package: ไม่พบเอกสารที่บอกว่าต้องมี capability เพิ่ม → ลองตอนติดตั้งจริง
- Partner Center จะรับเลข 0.1.0.0 ไหม (เอกสารขัดกับสิ่งที่ PhitPup ทำได้)
- Windows sync ภาพใน clipboard ข้ามเครื่องไหม (privacy เขียนแบบ "อาจ")

## สิ่งที่ผมตัดสินเอง (บอกเหตุผลไว้ เปลี่ยนได้)

1. **สคริปต์สร้าง MSIX เป็น PowerShell (`msix/build-msix.ps1`) ไม่ใช่ xtask**: ไม่ต้องเพิ่ม crate (workspace รวม `crates/*` ซึ่งเป็นของ 004) ทดสอบได้ตอนนี้ด้วย makeappx ในเครื่อง โดยใช้ exe แทนชั่วคราว ไม่ต้อง build snapr
2. **ชื่อไฟล์**: `snapr-setup.exe`, `snapr.exe`, `snapr.msix`; Variables `SNAPR_STORE_NAME`, `SNAPR_STORE_PUBLISHER`, `SNAPR_STORE_PUBLISHER_NAME`
3. **ตัวติดตั้งปิด snapr ที่รันอยู่ด้วย WM_CLOSE ไปที่หน้าต่าง `snapr.main`** (DefWindowProc → DestroyWindow → WM_DESTROY → PostQuitMessage ใน `crates/snapr-app/src/host.rs`) ไม่ต้องแก้โค้ดแอป; ถ้ามีหน้าต่าง editor (`snapr-editor`) เปิดอยู่ ถามให้ผู้ใช้บันทึกและปิดก่อน เพื่อไม่ให้งานที่ยังไม่บันทึกหาย
4. **ไม่มีหน้ายอมรับ license ในตัวติดตั้ง**: MIT/Apache-2.0 ไม่ต้องยอมรับก่อนใช้ ติดตั้งไฟล์ LICENSE ทั้งสองไว้ในโฟลเดอร์โปรแกรม
5. **ถอนการติดตั้งเก็บ `%APPDATA%\snapr` ไว้** (เหมือน PhitPup) ลบเฉพาะค่า Run ที่ชี้มาที่สำเนานี้
6. **release.yml ใช้ `actions/checkout@v7`** ตามที่ `main` ใช้แล้ว (2e4c728, CI ผ่าน) และยังเป็น draft; MSIX เป็น artifact ของ run ไม่ใช่ไฟล์ใน release (ยังไม่เซ็น)
7. **เอกสารหน้าเว็บ (privacy, code signing policy) เขียนเป็นเนื้อหาใน `tasks/SNAPR-006.*.md`** แล้ว SNAPR-005 ทำเป็นหน้า `site/privacy.html`, `site/signing.html` ในดีไซน์ของมัน
8. **ตรวจประวัติ git ด้วยสคริปต์ที่ไม่พิมพ์ค่าส่วนตัวลงรายงาน**: อีเมลของเจ้าของงาน, ชื่อเครื่อง และคำที่เจ้าของงานเพิ่ม (เช่นชื่อจริง) ใช้เป็นคำค้นจากไฟล์นอก repo รายงานบอกแค่ "เจอ/ไม่เจอ ที่ไหน" และ token แสดงแค่ 4 ตัวแรก + ความยาว

## แผนเป็นสามช่วง

**ช่วง A (ตอนนี้ สัญญาฉบับนี้)**: manifest template + สคริปต์ MSIX, `installer/snapr.iss`, release.yml, เอกสาร Store/listing/Thaiware/SignPath/privacy/signing, รายงานตรวจประวัติ git

**ช่วง B (หลัง 004 รวมเข้า main — ถามเจ้าของงานก่อน แล้วแก้สัญญาเพิ่มข้อ)**:
- snapr-app: รู้ว่ารันจาก package (`GetCurrentPackageFullName`), ไฟล์ตั้งค่าใน LocalState เมื่อเป็น package, สวิตช์ StartupTask (WinRT `StartupTask`) / ค่า Run ใน HKCU เมื่อไม่ใช่ package
- เมนู tray: เปิดพร้อม Windows ✓, เช็กอัปเดต… (รุ่น Store: เปิด Store), เกี่ยวกับ snapr (รุ่น ลิขสิทธิ์ ลิงก์ privacy)
- crate `snapr-update` (exe แยก, ส่วนเดียวที่ต่อเน็ต): อ่าน `release.json` จากเว็บ → โหลด `snapr-setup.exe` จาก github.com → ตรวจ SHA-256 → รัน `/UPDATE /SILENT`; test ว่า snapr-app ไม่มี dependency ด้านเครือข่าย
- version resource ใน snapr.exe (CompanyName sakudone.studio, ProductVersion)
- รุ่น Store: ทดสอบกรอบเหลือง → ถ้าต้องขอ ทำหน้าขออนุญาตครั้งแรก (Q12)
- ไอคอนและภาพ MSIX จาก SNAPR-005, `site/` + `release.json` + Pages workflow (ร่วมกับ SNAPR-005)
- CHANGELOG `## [0.1.0]`, README ส่วนติดตั้ง, ถ่ายภาพหน้าจอ 4 ภาพ, benchmark ของ 004 ต้องไม่แย่ลง

**ช่วง C (ขั้นของเจ้าของงานเอง)**: จองชื่อ snapr + ส่ง Product identity 3 ค่า, ตั้ง GitHub Variables, ดูรายงานประวัติ git แล้วเปิด repo เป็น public, เปิด GitHub Pages, push tag `v0.1.0` แล้วกด Publish draft, อัปโหลด MSIX + ส่ง submission, สมัคร SignPath (หลัง public + ออกรุ่นแล้ว + หน้า signing ขึ้นแล้ว), ส่ง Thaiware (หลังออกรุ่น), ตรวจ VirusTotal ก่อนส่ง Thaiware

---

# รอบ 2 (2026-12-18): ทำจริงบน 0.3.1

ชื่อแอปเปลี่ยนเป็น **SnaprKaps** แล้ว ทุกที่ข้างบนที่เขียน `snapr.exe`, `snapr-setup.exe`, `snapr.msix`, `SNAPR_STORE_*`,
`%APPDATA%\snapr` ให้อ่านเป็น `SnaprKaps.exe`, `SnaprKaps-Setup.exe`, `SnaprKaps.msix`, `SNAPRKAPS_STORE_*`,
`%APPDATA%\SnaprKaps` ถ้าข้อข้างบนขัดกับตารางนี้ ใช้ตารางนี้

| เรื่อง | คำตอบของเจ้าของงาน |
| --- | --- |
| ตัวอัปเดต | **ยังไม่มีในรุ่นแรก** ปุ่มเช็กอัปเดตซ่อนอยู่ คนที่ใช้ Setup โหลดรุ่นใหม่จาก GitHub เอง |
| release.yml | อนุมัติ: ทำงานเมื่อ push แท็ก `v*` เท่านั้น สร้าง **draft** (Setup.exe, SnaprKaps.exe, SHA-256), MSIX เป็น artifact, ไม่มี secret, ไม่แตะ `ci.yml` |
| actionlint | อนุมัติให้ดาวน์โหลด 1.7.12 มาตรวจ ไม่ติดตั้งและไม่ commit |
| ชื่อ repo | เปลี่ยนเป็น `SnaprKaps` ก่อนเปิดสาธารณะ เจ้าของงานกดเอง ลิงก์ในโค้ดใช้ชื่อใหม่ตั้งแต่ตอนนี้ |
| เลขรุ่นแรก | **1.0.0** ตอนปล่อย งานนี้ยังไม่เปลี่ยนเลข |
| เจ้าของลิขสิทธิ์ | `sakudone.studio` ทั้ง LICENSE-MIT และ LICENSE-APACHE |
| เว็บ | ย้าย `site/` จาก `claude/snapr-site` มาแก้ชื่อและเนื้อหาให้ตรงแอป ไม่เปลี่ยนหน้าตา ยังไม่เผยแพร่ |
| ข้อความส่ง | ร่างครบ: Store ไทย + อังกฤษ, Thaiware, SignPath |

## สิ่งที่ตัดสินเอง (เปลี่ยนได้)

1. ป้ายในหน้า About ของรุ่นนอก Store เป็น "แอปเดสก์ท็อป นอก Microsoft Store" เพราะจริงทั้งกับ Setup และไฟล์เดี่ยว
2. สคริปต์สร้างแพ็กเกจเป็น Python (`tools/package.py`) แทน PowerShell ให้ใช้เลขรุ่นจาก `tools/version.py` ตัวเดียวกัน
3. ตัวติดตั้งปิดแอปหลังผู้ใช้กดติดตั้งแล้วเท่านั้น (กดยกเลิกแอปยังเปิดอยู่) และไม่ปิดเองถ้ามี editor หรือการอัดค้างอยู่ จะถามก่อน และไม่ยุ่งกับรุ่นที่ build ไว้ใน `target\`
4. MSIX ประกาศ `microphone` ด้วย เพราะแอปอัดเสียงไมโครโฟนได้
5. release.yml ให้ MSIX เป็น artifact เฉพาะเมื่อตั้ง Variables แล้ว แต่สร้างและตรวจทุกครั้ง

## ยังไม่ได้พิสูจน์

- ติดตั้ง Setup.exe หรือ MSIX จริง (งานนี้ห้ามติดตั้ง): กรอบเหลือง, StartupTask, ที่เก็บไฟล์ตั้งค่าของรุ่น Store
- release.yml บน GitHub จริง (ผ่าน actionlint แต่ยังไม่เคยรัน)
