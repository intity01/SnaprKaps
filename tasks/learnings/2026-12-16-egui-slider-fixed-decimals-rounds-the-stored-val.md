---
date: 2026-12-16
task: SNAPR-018B
tags: [egui, ui, settings]
---

egui Slider fixed_decimals rounds the stored value when the slider is merely drawn; use max_decimals with SliderClamping::Edits and test that drawing a settings page changes nothing

**Why:** Opening a page could silently change a hand-written setting
