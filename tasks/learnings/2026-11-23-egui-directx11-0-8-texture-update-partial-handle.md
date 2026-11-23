---
date: 2026-11-23
task: SNAPR-002
tags: [egui, directx11, dependency]
---

egui-directx11 0.8 Texture::update_partial handles only ImageData::Font; a partial update of a colour image hits unreachable!, which aborts a panic=abort build

**Why:** silent process exit; use whole-texture updates (tiles) instead
