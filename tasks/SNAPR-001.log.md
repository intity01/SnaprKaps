# SNAPR-001 decision log

## 2026-11-22

- **Overlay is shown before the capture starts**, made possible by
  `SetWindowDisplayAffinity(WDA_EXCLUDEFROMCAPTURE)`. Capturing first put Windows.Graphics.Capture
  startup (~85 ms on this machine) in front of the overlay: the first benchmark measured
  76–91 ms against the 50 ms target. With the overlay first it is ~9 ms.
- **The UI thread never waits for the capture.** Frames arrive on a system thread, which posts
  `WM_FRAMES`; the UI thread composes the canvas when all monitors are in. A release before then
  falls back to a blocking `finish` with a 1.5 s timeout. Without this, a drag started in the
  first ~85 ms would freeze.
- **The overlay does not take focus until the capture is done** (`SW_SHOWNA`, then
  `SetForegroundWindow`), so open menus and tooltips are not closed before they are captured.
- **Renderer built at startup.** The first capture after launch was 114 ms because the swap
  chain and Direct2D context were built on the hotkey; building them once in `App::new` brought
  it to ~13 ms.
- **Frame-time metric measures drawing work, not `Present`.** `Present(1)` waits for vblank, so
  timing it always gives about one refresh interval (7.15 ms vs a 6.94 ms limit) and says
  nothing about whether snapr could drop a frame. The metric is now BeginDraw → EndDraw.
- **No PNG on the clipboard in this task.** Offering PNG with delayed rendering would mean keeping
  a copy of the image in RAM after the capture, which conflicts with the 15 MB idle target. Only
  `CF_DIBV5` is written; Windows synthesises `CF_DIB` and `CF_BITMAP` for older apps.
- **Working set trimmed after each capture** (`SetProcessWorkingSetSize(-1, -1)`): idle ≈ 4 MB.
  The page faults this causes on the next hotkey were measured: the overlay median stays ~9 ms.
- **Default hotkey Ctrl+Alt+S**, so as not to take PrintScreen or Win+Shift+S from Windows
  (constraint). It is not configurable yet.
- **No C or C++ was added.** Every target was met in Rust; copying the selected pixels takes a
  few milliseconds and is vectorised by the compiler.
- **Benchmark detects the Snipping Tool overlay** as "the foreground window changed to one that
  covers the primary monitor". snapr's overlay is detected by its window class. Both are
  outside views; snapr additionally reports when its first frame is composited (stricter).
