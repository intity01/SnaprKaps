---
date: 2026-12-15
task: SNAPR-017
tags: [egui, ui]
---

egui on an sRGB render target blends low-alpha white in linear light, so a 5-9% white plate is nearly invisible; composite such colours to solid ones

**Why:** unit tests pass while the plate cannot be seen
