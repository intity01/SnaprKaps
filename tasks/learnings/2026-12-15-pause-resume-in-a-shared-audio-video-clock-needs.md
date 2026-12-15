---
date: 2026-12-15
task: SNAPR-015
tags: [recording, clock, testing]
---

Pause/resume in a shared audio-video clock needs a test that resumes and reaches the next slot; tests that only pause miss frozen-clock bugs.

**Why:** A peek-based wait froze recording after resume and passed every existing test
