# Architecture

SnaprKaps's main job: hotkey → overlay → drag or click → image on the clipboard, faster and more
reliably than the Windows Snipping Tool. Every design choice below serves latency, stability or
small idle footprint, in that order. The editor, settings and auto-save are built around that
path and must never slow it down.

## The capture path

```
WM_HOTKEY (Ctrl+Alt+S)
  │ list monitors (physical px + DPI)
  ▼
overlay.show()  — draw dim frame, ShowWindow(SW_SHOWNA),
                  DwmFlush                                   ~9 ms*  ← user sees the overlay
  │
CaptureJob::start() — one Windows.Graphics.Capture session
                      per monitor, all in parallel
  │   (UI thread keeps handling input; frames arrive on a
  │    system thread, which posts WM_FRAMES)                 ~85 ms* ← overlay freezes, takes focus
  │ list visible top-level windows (z-order, DWM frame
  │ bounds) for click-to-capture
  ▼
hover highlights the window a click would pick;
drag … (Direct2D frame work < 2 ms per frame)
  ▼
WM_LBUTTONUP
  │ hide overlay
  │ copy *only the selected region* GPU → staging → CPU
  │ write CF_DIBV5 straight into the clipboard's memory       ~7 ms*  ← image is on the clipboard
  │ (only now) copy the pixels out for the thumbnail toast,
  │ and queue them for auto-save when it is on
  ▼
(a watchdog cancels the capture if a monitor's frame never arrives within 1.5 s)
  ▼
clear the overlay frame, trim the working set
```

\* ~9 ms: SnaprKaps's own trace, hotkey to the first overlay frame composited (median 9.4 ms in
`tasks/SNAPR-002.evidence/bench-docs.json`). ~7 ms: release to clipboard seen from outside
(median 6.7 ms, same file). ~85 ms: measured in SNAPR-001 (`tasks/SNAPR-001.log.md`), the first
capture's startup cost if it ran in front of the overlay, which is why the overlay goes up first.

Idle cost of being instant: the Direct3D device and the overlay's swap chain and Direct2D
context stay alive between captures. The working set is trimmed to ~3 MB, but the private
commit is ~133 MB, mostly GPU driver allocations. Creating them on demand instead would
add the device creation to a capture: about 191 ms for the first device in a process
(`tasks/SNAPR-002.evidence/device-time.txt`).

Two decisions make the overlay instant:

1. **The overlay is excluded from capture** (`SetWindowDisplayAffinity(WDA_EXCLUDEFROMCAPTURE)`),
   so it can go up *before* the capture starts without the dim ending up in the screenshot.
2. **The overlay never blocks on the capture.** Until all monitors' frames arrive it shows the
   live desktop dimmed; it does not take focus until then either, so an open menu or tooltip
   stays open long enough to be captured.

The swap chain, Direct2D context and the hidden overlay window are built once at startup, so
the first hotkey press is as fast as the hundredth.

The Direct3D device is created on the adapter Windows names for the primary display
(`snaprkaps-capture::gpu`), not on the default one. On a laptop whose screen hangs off the
integrated chip, the default can be the discrete one; an overlay drawn there and shown on the
other chip's screen made the whole screen flash each time it opened (2026-12-01, AMD Radeon +
GeForce RTX 2050; the flash stopped when the device moved to the screen's chip). The edge of
the selection is a bear-yellow (`#FFC93C`) frame inside the rectangle with a 1 px dark
(`#1F1F23`) outer halo (`Rect::inner_frame`), so it stays visible on all four sides against any
background, even when a window or monitor fills the display.

## After the capture: toast and editor

```
image on the clipboard
  │ toast: plain GDI popup on the UI thread, WS_EX_NOACTIVATE, excluded from capture,
  │        thumbnail with StretchDIBits (HALFTONE), hides after 4 s unless hovered
  ▼ click
first click only: start the editor thread
  │ its own D3D11 device (a second device in the process: ~17 ms, see below),
  │ system fonts for export, window class
  ▼
one Win32 window per capture on that thread
  │ blt-model swap chain (see below), sRGB render target view
  │ egui 0.31 + phantom-kit theme, drawn by egui-directx11 0.8
  ▼
Ctrl+C → export → PNG + CF_DIBV5 on the clipboard
Ctrl+S → save dialog (PNG, JPG, PDF, WebP) → file written → window closes → toast
```

**Lazy loading.** Nothing of the editor exists until the first thumbnail click: no thread,
no device, no egui context. The toast itself is GDI only. This keeps the capture path and the
idle footprint as they were.

**The model is separate from the window.** `snaprkaps-annotate` holds the shapes, tools, undo
history (500 steps), rendering and export with `tiny-skia`, and has no `unsafe` and no
window. Every tool, undo/redo and the exported pixels are unit tested without a window. The
editor window only turns input into model calls and shows the rendered canvas.

**Drawing.** The canvas is rendered on the CPU only when the document changes, and when
shapes are only added on top, only the new shapes are drawn onto the cached pixels. While a
shape is being dragged, egui draws a live preview on top of the last canvas instead. On the
GPU the canvas is 512-pixel tiles, each its own texture with a 1-pixel border from its
neighbours (no seams with bilinear filtering); a change replaces only the tiles it touches.
`egui-directx11` 0.8 cannot update part of a colour texture (its partial path handles only
the font atlas and hits `unreachable!`, which aborts SnaprKaps; source excerpt in
`tasks/SNAPR-002.evidence/egui-directx11-update-partial.txt`), so whole tiles are replaced
instead. When the last editor closes, the device context is cleared and flushed so the driver
frees the closed windows' textures and swap chains at once.

**Thai OpenType text shaping (`snaprkaps-annotate`).** Text layout keeps raw font bytes in
`Fonts` (`Segoe UI` → `Leelawadee UI` → `Segoe UI Emoji`), splits lines into font-matched
base-plus-combining runs, shapes each run with `rustybuzz` (applying GSUB/GPOS positioning while
staying `#![forbid(unsafe_code)]`), and rasterizes positioned glyphs with `ab_glyph`. That keeps
stacked Thai vowels, tone marks, and mixed Latin/Thai runs aligned inside measured bounds both in
live editing and on export.

**Offline OCR (`snaprkaps-editor`).** The editor's **OCR** button runs 100% offline via WinRT
`Windows.Media.Ocr` (`OcrEngine` for the user's profile languages, or first available engine).
The rendered (and optionally cropped) BGRA canvas pixels are written into a `SoftwareBitmap` via
`DataWriter`, recognized asynchronously on a worker without blocking the UI thread or making any
network request, and copied to the clipboard with `snaprkaps_clipboard::copy_text`
(`CF_UNICODETEXT`). Missing language packs or empty text return a non-fatal status notice without
clobbering the clipboard.

**Zoom and pan.** `snaprkaps-annotate::zoom` holds the scale (0.1–8.0 screen pixels per image
pixel; one Ctrl+wheel notch is ×1.25), the image point at the viewport's centre and a "fit"
flag. It works in physical pixels, so at 100% one image pixel is one screen pixel and the
image's corner sits on a whole pixel. The coordinate conversion has unit tests and every tool
goes through it, so shapes land correctly at any zoom. `snaprkaps-editor::nav` turns the wheel,
Space+drag and middle- or right-button drag into zoom changes. Zooming and panning only move
the canvas tiles; nothing is drawn or uploaded again (at most 0.75 ms of work per frame,
`tasks/SNAPR-004.evidence/zoom-pan.txt`). The exported image is never affected by zoom.

**File types.** `snaprkaps-annotate::formats` writes PNG, JPG (quality 90), PDF and WebP
(lossless). PNG uses the `png` crate; JPG and WebP come from the `image` crate with only those
two codecs on (the standalone `jpeg-encoder` was rejected for its IJG licence). `pdf.rs` writes
one page by hand: the image as 8-bit RGB, Flate-compressed with `miniz_oxide`, on a page the
size of the image at 96 DPI. There is no C code. Tests read each type back; PNG, WebP and PDF
return the original pixels. Auto-save and the clipboard stay PNG. A save writes a temporary
file and renames it, so a failed write leaves no half file.

**The swap chain is blt model.** With a flip-model swap chain, a real button-held drag made DWM
switch the window between composition and an overlay plane every few frames, and `Present`
stalled after each switch (ETW trace, `tasks/SNAPR-004.log.md`). Strokes took 21–35 ms at worst
in `pen_stall --real`. A blt-model window (`DXGI_SWAP_EFFECT_DISCARD`, `snaprkaps-editor/src/gfx.rs`)
is always composed, so it cannot switch; the worst stroke fell to 9.8 ms. The cost is one copy
of the back buffer per frame. The overlay keeps its own flip-sequential chain, which does not
show the problem.

### Choosing the editor's renderer

The contract set a first-frame budget of 150 ms after a toast click, with the editor loaded
lazily. A spike measured egui on our own Win32 window with `egui-directx11` (release build,
1600×900 window, 1920×1080 texture, 10 fresh processes per row;
`tasks/SNAPR-002.evidence/spike-cold-frame.txt`):

| Process state before the first editor | First editor, median / max | Second editor, median / max |
| --- | --- | --- |
| A D3D11 device only | 104 / 111 ms | 25 / 30 ms |
| A device and a swap chain already made (as in SnaprKaps) | **34 / 42 ms** | 24 / 27 ms |

The device itself was not counted there. Creating the first D3D11 device in a process takes
about 191 ms, a second one about 17 ms (medians of 8 fresh processes,
`examples/device_time.rs` in `snaprkaps-capture`, `tasks/SNAPR-002.evidence/device-time.txt`). SnaprKaps already has its capture device, so the editor's own device costs the
smaller figure. In the real app, `snaprkaps-bench --scenario all` measured the toast click to the first editor
frame (first window of the process, and later windows); the current numbers are in the README
(`tasks/SNAPR-004.evidence/bench-docs.json`); `examples/cycles.rs` in `snaprkaps-editor` opens and closes editors
without input to measure first frames and memory.

Rejected without measuring: `eframe`/`winit` (brings its own event loop; SnaprKaps already runs a
Win32 message loop) and `glow`/OpenGL (a new GL context per window, no reuse of Direct3D).
`egui-directx11` 0.8 is the last release for egui 0.31 and builds on `windows` 0.61, so
`snaprkaps-editor` uses 0.61 for its Direct3D types only.

## The capture bar

`snaprkaps-core` filters the open windows (`window_filter`), lays the bar out as plain rectangles (modes, screens, apps, popups, hint) and
answers hit tests, so all of it is unit tested without a window. `snaprkaps-overlay` draws it
with Direct2D: vector icons, a tooltip, and the bar rendered once into an offscreen bitmap
that later frames copy; fades run from a window timer only while one is in progress. The bar
is in the overlay's first frame. Listing the open windows there would delay the overlay, so
that frame shows the apps listed last (at startup, after saving settings, or by the previous
capture), pre-drawn in a bitmap; the windows are listed again right after it and the bar is
redrawn if anything changed. Their icons are read from each executable on a worker thread
(`ExtractIconExW`: the shell's lookup keeps several libraries loaded) and appear when ready.

An app button captures one window with its own Windows.Graphics.Capture session
(`snaprkaps-capture::window_capture`), which gives the window's pixels even when it is covered. A
closed, minimised or silent window ends in a warning thumbnail within a second.

## Replacing the Windows capture keys

With `replace_windows_keys` on, `snaprkaps-app::win_keys` installs a `WH_KEYBOARD_LL` hook on a
thread of its own. The hook asks `snaprkaps-core::capture_keys` (pure, unit tested) about each
event with the modifiers held at that moment; a taken combination is not passed on, and its
action is posted to the main window. A release is kept only if its press was, so no key stays
down. When the Windows key or Alt is held, an unused virtual key is sent so that releasing it
does not open the Start menu or the front window's menu. A capture key registered as one
of SnaprKaps's own shortcuts is also taken, and delivered as that hotkey: passed on, Windows' own
PrintScreen handling wins over the registration. The hook never receives input aimed at an
elevated window, and the thread ends, removing the hook, when the setting is turned off or SnaprKaps
quits. The settings window's shortcut recorder installs its own hook later, so it sees keys
first.

## Frames

`snaprkaps-annotate::frame` computes the layout and renders the background, shadow, corners and
window bar on the CPU with no `unsafe`; backgrounds are cached between captures. With the
frame on, the framed picture goes to the clipboard, the thumbnail and auto-save, while the
editor receives the capture without it and applies the frame on export.

## Settings window and setup

Both are egui pages on the editor thread, so nothing of them is loaded until opened. The app
passes in a set of functions (probe a hotkey, apply settings, startup state), which keeps the
window free of capture state. Recording a shortcut installs a `WH_KEYBOARD_LL` hook on that
thread (`record_hook`) for as long as a shortcut box waits: held and reserved combinations never
arrive as window messages. It keeps key presses only while the settings window is in front. When the last editor or settings window closes, the thread
clears and flushes its Direct3D context and trims the working set.

## Settings and auto-save

`snaprkaps-settings` parses `%APPDATA%\SnaprKaps\settings.toml` field by field. It is written only
by setup and the settings window: `toml_edit` changes the keys in place so comments survive,
the new text goes to a temporary file that is renamed over the old one, and a file changed on
disk since it was read is not overwritten without asking; one that cannot be parsed is replaced
only after a second confirmation. The values to write are found by comparing with the file as
it is at that moment. Applying settings registers the new hotkeys next to the old ones
(`snaprkaps-settings::rebind`), writes the file, and only then releases the old ones; a refused key
or a failed write releases the new ones instead, so the old keys never stop working. When reading, a bad field keeps its default and adds one line to a
single warning. The warning is a message box on its own thread, not a tray balloon, because
Windows can hide balloons from every app (Focus assist and notification settings), and the box
must not block capturing.

Auto-save hands the image to a writer thread after the clipboard copy is done. That thread
encodes the PNG and creates the file with `create_new`, adding `_2`, `_3`… when a name is
taken, so nothing is overwritten. Failures come back to the UI thread as a warning.

## Screen recording (`snaprkaps-record` & `snaprkaps-app`)

```
Ctrl+Alt+V / Capture Bar Record toggle
  │ region (even >= 16×16) / window lock (HWND) / inset monitor
  ▼
Setup overlay (snaprkaps-app::rec)
  ├─ RecFrameWin: layered border (WDA_EXCLUDEFROMCAPTURE), 8-handle resize/move for regions,
  │               inset clamping inside monitor bounds, polls DWMWA_EXTENDED_FRAME_BOUNDS
  ├─ RecInkWin:   layered UpdateLayeredWindow canvas (WDA_EXCLUDEFROMCAPTURE),
  │               toggles WS_EX_TRANSPARENT when Draw mode is active
  └─ RecBarWin:   floating bar (MP4/GIF, FPS, Desktop/Mic device cycling, Start/Pause/Stop/Draw)
  ▼ Record
snaprkaps-record::Recorder worker thread
  ├─ Video: WGC Direct3D11CaptureFramePool (monitor crop or CreateForWindow)
  │         ├─ MP4, no ink, not shrunk: two shaders make NV12 on the capturing card -> readback
  │         ├─ otherwise: D3D11 staging readback (BGRA) + InkBoard (tiny-skia) compositing
  │         ├─ MP4: NV12 (BT.709 for HD, else BT.601) -> Media Foundation IMFSinkWriter (H.264)
  │         └─ GIF: downscale > 1280 px -> 5-bit median-cut palette + LZW + delta bbox patches
  └─ Audio (MP4): WASAPI shared-mode eRender loopback + eCapture mic (selected or default endpoint)
                  -> decode F32/I16 -> linear resample 48 kHz stereo -> mic RMS + mute silence
                  -> clamped i16 mix -> IMFSinkWriter AAC (48 kHz, stereo, 192 kbps)
  ▼ Stop
finalize container -> copy file path as CF_HDROP -> thumbnail toast (click opens Explorer)
```

**Capture isolation and window tracking.** Both `RecFrameWin` and `RecInkWin` set
`SetWindowDisplayAffinity(WDA_EXCLUDEFROMCAPTURE)`, so the border and interactive canvas never
leak into the WGC feed. Live ink strokes (`Pen`, `Arrow`, `Rect`, and fading `Laser` trails) are
stored in a shared `InkBoard` and composited directly onto each BGRA video frame with `tiny-skia`.
For window targets, `RecFrameWin` and `RecInkWin` track `DWMWA_EXTENDED_FRAME_BOUNDS` on the bar's
tick timer, hiding when the window is minimized and letterboxing resized frames to the locked
output dimensions.

**Audio device selection, sync, and live mute.** `snaprkaps-record` enumerates
active WASAPI endpoints via `IMMDeviceEnumerator` and `IPropertyStore` (`PKEY_Device_FriendlyName`),
falling back to `GetDefaultAudioEndpoint` if a chosen device disconnects before start. During MP4
recording, `AudioMixer` continuously drains both WASAPI streams on the recording loop—even when
`Paused` (discarded) or live `Mic` mute is toggled (emitting silence while still computing or
zeroing RMS level `0..=1000`)—so audio packets never drift out of sync with the video clock.

**Offline Media Foundation encoding.** `Mp4Encoder` initializes Media Foundation with
`MFSTARTUP_NOSOCKET`, trying hardware transforms first and falling back to software MFTs cleanly.
A hardware encoder with quality control runs at constant quality with a key picture every 2 s, so a
still screen makes a small file; `mp4_rate.rs` lowers the quality while a busy picture stays above
the bit rate limit. Other encoders keep a fixed bit rate.
The GIF89a encoder is pure safe Rust with no external C dependencies.

## Crates

| Crate | Responsibility | `unsafe` |
| --- | --- | --- |
| `snaprkaps-core` | Geometry, multi-monitor DPI mapping, the selection state machine, region cropping, DIBV5 encoding. No OS calls; builds and tests on any platform. | forbidden |
| `snaprkaps-capture` | Direct3D 11 device, monitor enumeration, Windows.Graphics.Capture into one canvas texture, GPU readback of a region. | Win32/COM calls |
| `snaprkaps-overlay` | The overlay window and its Direct2D + DirectComposition renderer. | Win32/COM calls |
| `snaprkaps-clipboard` | Writing `CF_DIBV5` with a single copy, plus PNG and text for the editor. | Win32 calls |
| `snaprkaps-annotate` | The editor model: shapes, tools, undo/redo, `rustybuzz` Thai OpenType shaping, CPU render and export, PNG encoding, font fallback. | forbidden |
| `snaprkaps-editor` | Editor windows on their own thread: Win32, Direct3D 11 swap chains, egui + phantom-kit, offline `Windows.Media.Ocr`, copy and save. | Win32/COM calls |
| `snaprkaps-record` | Streaming MP4 (Media Foundation H.264 + AAC) and pure Rust GIF89a recording, WGC frame readback, WASAPI audio capture/mixing, live `InkBoard` compositing. | Win32/COM/MF calls |
| `snaprkaps-settings` | Settings file reader and writer, shortcut rules, start-with-Windows logic, auto-save writer thread. | forbidden |
| `snaprkaps-app` | The `SnaprKaps` binary: single instance, global hotkeys, tray icon, toast, message loop, capture and recording flow. | Win32 calls |
| `snaprkaps-bench` | Measures SnaprKaps and the Snipping Tool from outside with the same synthetic input. | Win32 calls |

Rules: logic that can be pure goes in `snaprkaps-core` and gets unit tests. Each `unsafe` block has
a `// SAFETY:` comment. No file is longer than 300 lines (enforced by
`crates/snaprkaps-core/tests/line_limit.rs`).

## Coordinates and DPI

The process is per-monitor DPI aware (v2), so every coordinate is in **physical pixels** in
virtual-desktop space, which can be negative. The overlay is one window over the whole virtual
screen; it ignores `WM_DPICHANGED` because it places itself in physical pixels. UI sizes (the
selection edge, the drag threshold) are converted per monitor with `Monitor::px`. Areas of the
virtual screen that no monitor covers are captured as black.

## Language per job

| Job | Language | Why |
| --- | --- | --- |
| Everything | **Rust** | Native speed with no garbage collector and no runtime, plus memory safety: no use-after-free or data race can crash a tool that sits in the tray all day. `windows-rs` gives direct access to Win32, COM and WinRT. |
| Hot loops proven too slow by a benchmark | **C or C++** via the `cc` crate | Only when `snaprkaps-bench` shows Rust (including `std::arch` SIMD intrinsics) cannot reach the target, and the numbers go in the PR. Nothing qualifies today. |
| Hand-written **assembly** | Not used | The bottlenecks are the OS capture API, the compositor and the GPU, not CPU instructions. The only CPU-heavy step (copying the selected pixels) already takes a few milliseconds and the compiler vectorises it. Assembly would cost portability and safety for no measurable gain. |
| Editor (and a future settings UI) | Rust + egui with `phantom-kit` | Not on the latency path, so a richer toolkit is fine there. The overlay and toast stay raw Win32. |

## Measuring

`snaprkaps-bench` launches `SnaprKaps --trace`, presses the hotkey with `SendInput`, waits for the
overlay window, drags, and times the release until `WM_CLIPBOARDUPDATE`. It does the same for
the Snipping Tool with Win+Shift+S, so both are measured from outside in the same way. SnaprKaps's
own trace adds the time until the first overlay frame is composited and the drawing work per
frame. See the README for current numbers.

With `--scenario all` it also measures, from outside, release → toast visible; and from the
trace, the toast click → first editor frame shown (the first window of the process and the
later ones apart), the slowest editor frame during a pen stroke (its work; the wait in `Present` for the display is reported apart), and the
working set after every editor window is closed (the editor thread trims it then). A second
SnaprKaps run with auto-save on into a temporary folder repeats the capture checks and counts the
files. SnaprKaps gets its own temporary settings file through `--settings`, so the user's file is
never read or touched.

## Not done yet

HDR tone mapping, scrolling capture, capture history, and pinning are planned for later work.
