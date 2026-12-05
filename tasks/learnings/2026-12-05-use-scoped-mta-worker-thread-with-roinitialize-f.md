---
date: 2026-12-05
task: SNAPR-012
tags: [winrt, ocr, threading]
---

Use scoped MTA worker thread with RoInitialize for WinRT Windows.Media.Ocr calls from STA UI threads

**Why:** Prevents WinRT async .get() failures or UI hangs on STA editor threads
