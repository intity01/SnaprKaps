---
date: 2026-11-23
task: SNAPR-002
tags: [directx11, memory]
---

Direct3D 11 destroys released textures and swap chains lazily; call ClearState and Flush on the immediate context after closing windows to return memory

**Why:** private commit stayed ~260 MB after closing editors; flush brought it to ~172 MB
