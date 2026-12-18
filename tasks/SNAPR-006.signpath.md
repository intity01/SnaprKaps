# SignPath Foundation: คำตอบสำหรับใบสมัคร

สมัครที่ https://signpath.org/apply หลังออกรุ่น 1.0.0 แล้วเท่านั้น ช่องในฟอร์มอิงจากที่จดไว้ตอนสมัครให้ PhitPup
(31 ต.ค. 2026) ถ้าฟอร์มเปลี่ยน ใช้ข้อความที่ใกล้ที่สุด ช่องชื่อ นามสกุล และอีเมลกรอกเอง

| Field | Put in |
| --- | --- |
| Project Name | SnaprKaps |
| Repository URL | https://github.com/intity01/SnaprKaps |
| Homepage URL | https://intity01.github.io/SnaprKaps/ |
| Download URL | https://github.com/intity01/SnaprKaps/releases |
| Privacy Policy URL | https://intity01.github.io/SnaprKaps/privacy.html |
| Code signing policy | https://intity01.github.io/SnaprKaps/signing.html |
| Wikipedia URL | leave empty |
| Tagline | A fast, offline screenshot and screen recording tool for Windows 11. |
| Category | the closest to Utilities / Desktop |
| License | MIT OR Apache-2.0 (both OSI-approved). No commercial licence. |
| Third-party parts | Rust crates under permissive licences; their texts ship with the app as THIRD-PARTY-NOTICES.txt. No proprietary components. |
| Build system | GitHub Actions, `.github/workflows/release.yml`, on a pushed `v*` tag: tests, `cargo build --release --locked`, then Inno Setup |
| Files to sign | `SnaprKaps.exe`, `SnaprKaps-Setup.exe` (the exe first: the installer contains it) |
| Maintainer Type | Individual |
| Team | Intity01: author, reviewer and approver (one-person project) |

## Description

```
SnaprKaps is a free, open-source screenshot tool for Windows 11, written in Rust. Press Ctrl+Alt+S, drag, and the image is on the clipboard. An editor adds arrows, numbered steps, text, blur and pixelation, and the same shortcut bar records the screen as MP4 or GIF. The program has no networking code and no telemetry. The installer works per user, without administrator rights, and is removed in Windows Settings.
```

## Reputation

อย่าเขียนตัวเลขที่ยังไม่มีจริง เติมจำนวนรุ่นหรือลิงก์ Store ได้เมื่อมีแล้ว

```
A new, small project. Releases are built by GitHub Actions from a public tag, with published SHA-256 hashes: https://github.com/intity01/SnaprKaps/releases
The same maintainer publishes PhitPup, an open-source Thai/English typing tool: https://github.com/intity01/phitpup
```

## Why signing helps

```
Windows SmartScreen warns about every new unsigned build, so people are told that a harmless open-source program may be dangerous. A signature would let reputation build across releases.
```

## หลังอนุมัติ

ให้ Claude เพิ่มขั้นเซ็นใน `release.yml` (เซ็น exe ก่อนทำตัวติดตั้ง), แก้ `site/signing.html` ให้ระบุชื่อ SignPath
ตามข้อความที่เขากำหนด และตัดย่อหน้าเรื่อง SmartScreen ออกจากหน้า release และ Thaiware
