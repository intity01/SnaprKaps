# Architecture

snapr has one job right now: hotkey → overlay → drag → image on the clipboard, faster and more
reliably than the Windows Snipping Tool. Every design choice below serves latency, stability or
small idle footprint, in that order.

## The capture path

```
WM_HOTKEY (Ctrl+Alt+S)
  │ list monitors (physical px + DPI)                        ~0.1 ms
  ▼
overlay.show()  — draw dim frame, ShowWindow(SW_SHOWNA),
                  DwmFlush                                   ~9 ms   ← user sees the overlay
  │
CaptureJob::start() — one Windows.Graphics.Capture session
                      per monitor, all in parallel
  │   (UI thread keeps handling input; frames arrive on a
  │    system thread, which posts WM_FRAMES)                 ~85 ms  ← overlay freezes, takes focus
  ▼
drag … (Direct2D frame work < 2 ms per frame)
  ▼
WM_LBUTTONUP
  │ hide overlay
  │ copy *only the selected region* GPU → staging → CPU
  │ write CF_DIBV5 straight into the clipboard's memory       ~7 ms   ← image is on the clipboard
  ▼
(a watchdog cancels the capture if a monitor's frame never arrives within 1.5 s)
  ▼
clear the overlay frame, trim the working set
```

Idle cost of being instant: the Direct3D device and the overlay's swap chain and Direct2D
context stay alive between captures. The working set is trimmed to ~1.5 MB, but the private
commit is ~110–125 MB, mostly GPU driver allocations. Creating them on demand instead would
make every capture start in over 100 ms.

Two decisions make the overlay instant:

1. **The overlay is excluded from capture** (`SetWindowDisplayAffinity(WDA_EXCLUDEFROMCAPTURE)`),
   so it can go up *before* the capture starts without the dim ending up in the screenshot.
2. **The overlay never blocks on the capture.** Until all monitors' frames arrive it shows the
   live desktop dimmed; it does not take focus until then either, so an open menu or tooltip
   stays open long enough to be captured.

The swap chain, Direct2D context and the hidden overlay window are built once at startup, so
the first hotkey press is as fast as the hundredth.

## Crates

| Crate | Responsibility | `unsafe` |
| --- | --- | --- |
| `snapr-core` | Geometry, multi-monitor DPI mapping, the selection state machine, region cropping, DIBV5 encoding. No OS calls; builds and tests on any platform. | forbidden |
| `snapr-capture` | Direct3D 11 device, monitor enumeration, Windows.Graphics.Capture into one canvas texture, GPU readback of a region. | Win32/COM calls |
| `snapr-overlay` | The overlay window and its Direct2D + DirectComposition renderer. | Win32/COM calls |
| `snapr-clipboard` | Writing `CF_DIBV5` with a single copy. | Win32 calls |
| `snapr-app` | The `snapr` binary: single instance, global hotkey, tray icon, message loop, capture flow. | Win32 calls |
| `snapr-bench` | Measures snapr and the Snipping Tool from outside with the same synthetic input. | Win32 calls |

Rules: logic that can be pure goes in `snapr-core` and gets unit tests. Each `unsafe` block has
a `// SAFETY:` comment. No file is longer than 300 lines (enforced by
`crates/snapr-core/tests/line_limit.rs`).

## Coordinates and DPI

The process is per-monitor DPI aware (v2), so every coordinate is in **physical pixels** in
virtual-desktop space, which can be negative. The overlay is one window over the whole virtual
screen; it ignores `WM_DPICHANGED` because it places itself in physical pixels. UI sizes (the
selection edge, the drag threshold) are converted per monitor with `Monitor::px`. Areas of the
virtual screen that no monitor covers are captured as black.

## Language per job

| Job | Language | Why |
| --- | --- | --- |
| Everything today | **Rust** | Native speed with no garbage collector and no runtime, plus memory safety: no use-after-free or data race can crash a tool that sits in the tray all day. `windows-rs` gives direct access to Win32, COM and WinRT. |
| Hot loops proven too slow by a benchmark | **C or C++** via the `cc` crate | Only when `snapr-bench` shows Rust (including `std::arch` SIMD intrinsics) cannot reach the target, and the numbers go in the PR. Nothing qualifies today. |
| Hand-written **assembly** | Not used | The bottlenecks are the OS capture API, the compositor and the GPU, not CPU instructions. The only CPU-heavy step (copying the selected pixels) already takes a few milliseconds and the compiler vectorises it. Assembly would cost portability and safety for no measurable gain. |
| Future editor and settings UI | Rust + egui with `phantom-kit` | Those screens are not on the latency path, so a richer toolkit is fine there. The overlay stays raw Win32 + Direct2D. |

## Measuring

`snapr-bench` launches `snapr --trace`, presses the hotkey with `SendInput`, waits for the
overlay window, drags, and times the release until `WM_CLIPBOARDUPDATE`. It does the same for
the Snipping Tool with Win+Shift+S, so both are measured from outside in the same way. snapr's
own trace adds the time until the first overlay frame is composited and the drawing work per
frame. See the README for current numbers.

## Not done yet

HDR tone mapping, the annotation editor, scrolling capture, OCR, pinning, recording, settings,
and a configurable hotkey are planned for later work.
