---
date: 2026-11-29
task: SNAPR-004
tags: [directx11, dwm, timing]
---

A flip-model swap chain can stall Present during a real mouse drag when DWM switches planes; a blt-model chain (DXGI_SWAP_EFFECT_DISCARD) is always composed. Posted input does not show it, so test with real input

**Why:** strokes took 21-35 ms before the switch and 9.8 ms after
