---
date: 2026-11-29
task: SNAPR-004
tags: [bench, windows, testing]
---

Do not run SendInput-based GUI benchmarks from a sandboxed shell: its desktop is not WinSta0\Default, input never arrives, and every round fails as overlay never appeared

**Why:** 60 rounds failed silently until the owner ran it on the real desktop
