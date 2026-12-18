# SNAPR-018A spike: how to blur behind the bars (2026-12-16)

A throwaway program (source in `tasks/SNAPR-018A.evidence/spike/`, not shipped) put a 660 x 56 bar over a
1000 x 240 test picture that moved at about 60 pictures a second. Machine: 12 threads, Windows 11 LTSC 26100.
Each run 9 s after 1.5 s to settle; CPU and memory are the test program's own, GPU is all of `dwm.exe` over 4 s.

## Recording bar (live screen)

| Method | CPU, % of one core | Private memory | `dwm` GPU, two runs | Own GPU | Frames the app draws | Corners |
|---|---|---|---|---|---|---|
| No bar | 0 to 0.35 | +0.1 MB | 8.7, 9.9 % | 0 | 0 | - |
| **Windows Composition host backdrop + colour matrix** | 0 to 0.39 | +0.5 MB | 10.6, 10.4 % | 0 | 0 | 28 px, smooth |
| DWM Acrylic (`DWMSBT_TRANSIENTWINDOW`) | 0 | +0.1 MB | 9.9, 10.4 % | 0 | 0 | fixed 8 px |
| Accent Acrylic (undocumented call) | 0 | +0.1 MB | not measured | 0 | 0 | square; the window region was ignored |
| Capture the screen and blur, every frame | 5.2 to 8.0 | +85 to 90 MB | 16.8, 16.6 % | 1.3 % | 505 (0.73 ms each, p95 1.0) | 28 px, smooth |
| The same at 15 a second | 2.4 | +84 MB | not measured | 0.24 % | 128 | 28 px, smooth |
| The same, one picture at the start | 0.35 | +83 MB | not measured | 0 | 1 (8.5 ms) | 28 px, but goes stale |

Notes
- The first GPU run counted only engines named `3D` and showed 0 % for `dwm`; that was wrong (it uses
  `High Priority 3D`) and was thrown away. The table holds the two runs that count every engine.
- The memory of the capture methods includes their own GPU device and the capture pool.
- The Composition row draws the blur and tint only. The bar's own controls need a drawing surface on the app's
  GPU device; its memory is measured again in the finished build (R9).

**Stays out of captures:** with `WDA_EXCLUDEFROMCAPTURE` a grab of the area was identical to one with no bar for
Composition, Acrylic and Accent. The same bars without the flag changed exactly the bar's rectangle, so the check can fail.

**Choice: Windows Composition.** Least work for the app, real 28 px corners, the mock-up's `saturate(1.7)
brightness(.56)` as one effect, and the bar's width can be animated by Windows. It needs more features of the same
`windows` crate (allowed by the owner) and no new dependency. Its blur is a little softer than the mock-up: closest to a
30 px Gaussian instead of 16 px, and Windows fixes that number. When transparency is off or creation fails, the bar gets
the solid fill.

## Capture bar (frozen screen)

The overlay already holds the frozen picture as a Direct2D bitmap, so it blurs the piece under the bar with the exact
16 px blur and keeps the result with the cached bar. From the capture rows above: about 0.7 ms per blur, up to 8.5 ms
for the very first one (shaders are built), and nothing while the bar is still. Nothing live is needed.
