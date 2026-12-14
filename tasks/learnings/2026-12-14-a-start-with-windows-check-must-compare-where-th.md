---
date: 2026-12-14
task: SNAPR-014
tags: [startup, registry, migration]
---

A start-with-Windows check must compare where the Run value points with the running exe, not only that the value exists; a stale entry to another build reads as on

**Why:** after a rename or a move from a dev build, reboot starts the wrong copy while Settings says all is well
