---
date: 2026-12-02
task: SNAPR-011
tags: [directx, gpu, windows]
---

On a hybrid-GPU laptop, DXGI outputs cannot tell which adapter drives the screen (the discrete GPU also lists it); match the name EnumDisplayDevicesW gives the primary display to the adapter description, and confirm with nvidia-smi that the process is not on the discrete GPU

**Why:** an overlay drawn on the other GPU flashed the whole screen on every open, and moving it cut idle private memory from ~132 to ~50 MB
