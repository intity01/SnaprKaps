# Changelog

All notable changes to this project are documented here.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/).

## [Unreleased]

### Known issues

- In the benchmark, some pen strokes still miss one refresh (13–15 ms between two frames on this
  144 Hz display, 6.9 ms per refresh: 2 of 20 strokes in the 2026-11-29 run, 11 of 17 in an
  earlier 2026-11-24 run); each frame's work is under 1 ms. The benchmark's pen-gap check
  therefore still fails. It does not show in `pen_stall --real`; the difference is not found
  (`tasks/SNAPR-004.log.md`).
- In an earlier 2026-11-24 benchmark run, 3 of 20 toast clicks opened no editor; 0 of 20 failed in
  the next 30 rounds and in the 2026-11-29 run, and the earlier cause is not found.
- In the 2026-11-29 five-pair overlay A/B run (`tasks/SNAPR-004.evidence/overlay-ab-docs.json`),
  medians exceeded the `+0.3 ms` assert margin (`+0.345 ms` visible, `+0.483 ms` composited)
  amid run-to-run variance.

### Changed (SNAPR-004)

- The editor's swap chain is blt model (`DXGI_SWAP_EFFECT_DISCARD`) instead of flip model.
  During a real mouse drag, Windows switched the flip-model window between composition and
  overlay planes, and each switch stalled `Present` (35 ms strokes before; proven with an
  ETW trace, `tasks/SNAPR-004.log.md`). A blt window is always composed. Cost: one copy of the
  back buffer per frame.
- The window title bar follows the dark theme; an image that fits the work area opens at 100%
  with the window fitted to it, and a larger one opens fitted to the window.
- Hiding the previous capture's toast now happens after the overlay is shown, not before
  (it took 0.7–1.4 ms and delayed the overlay).
- snapr drops its app at the end of `host::run`, so quitting takes about 35 ms and exits with
  code 0 (it took 1.2 s and ended in a fail-fast).

### Added (SNAPR-004)

- Zoom 10%–800%: Ctrl+wheel about the pointer, Ctrl+0 fit, Ctrl+1 100%, buttons and a
  percentage on the toolbar. Pan with the wheel, Shift+wheel, Space+drag, middle- or
  right-button drag. Zoom never changes the exported image.
- Save as PNG, JPG (quality 90), PDF (one page, lossless, page size of the image at 96 DPI)
  or WebP (lossless); every encoder is Rust. After a successful save the window closes and a
  toast shows the thumbnail, file name and folder; clicking it opens Explorer with the file
  selected. Copy does not close the window. Auto-save stays PNG.
- Click a shape with any tool to select and move it; handles resize it (box, blur, pixelate,
  crop) or move an arrow's end. Delete removes it, Esc deselects.
- Toolbar with icons and short labels in separated groups.
- `tasks/check_docs.py` checks the numbers in the README tables against the benchmark's JSON.
- `snapr-editor/examples/pen_stall.rs` times zooming and panning too, and has `--real`.

### Added

- Cargo workspace split by responsibility: `snapr-core`, `snapr-capture`, `snapr-overlay`,
  `snapr-clipboard`, `snapr-app`, `snapr-bench`.
- Region capture: global hotkey, full-screen overlay across monitors with different DPI,
  drag to select, image copied to the clipboard on mouse release.
- `snapr-bench`, which measures hotkey-to-overlay and release-to-clipboard latency for snapr
  and for the Windows Snipping Tool with the same method.
- A test that keeps every Rust file at or under 300 lines.
- Click without dragging captures the window under the pointer (highlighted while you point);
  over the desktop it captures the monitor.
- Thumbnail toast after each capture (4 s, held while hovered, never takes focus, excluded
  from capture); clicking it opens the editor.
- Annotation editor: arrow, rectangle, pen, highlighter, text, numbered steps, blur, pixelate
  and crop; shapes stay selectable and editable; undo/redo (500 steps); Ctrl+C copies PNG and
  bitmap, Ctrl+S saves a PNG; several editor windows at once. Loaded only on first use.
- `%APPDATA%\snapr\settings.toml` (read only): hotkey, editor palette, starting width,
  auto-save and its folder. Bad settings fall back one by one with a single warning.
- Auto-save of captures and edited images to a folder, on a background thread, never
  overwriting files.
- `snapr-bench --scenario autosave|editor|all`: release to toast, toast click to the first
  editor frame (first and later windows), pen frame times, memory after closing the editor,
  and captures with auto-save on. `snapr --settings <file>` reads another settings file.
- The working set is trimmed when the last editor window closes, after the Direct3D context
  is flushed so the closed windows' GPU memory is freed.
- The editor canvas is drawn incrementally (only new shapes) and kept on the GPU as 512-px
  tiles; a stroke replaces only the tiles it touches.
- `snapr-editor/examples/cycles.rs`: opens and closes editors without input, printing first
  frame times and memory.
