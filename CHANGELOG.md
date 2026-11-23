# Changelog

All notable changes to this project are documented here.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/).

## [Unreleased]

### Known issues

- While drawing with the pen, a frame now and then misses a display refresh: the longest gap
  between frames was 15–35 ms on a 144 Hz display (6.9 ms per refresh) although each frame's
  work is at most 3.2 ms. The cause is not found yet; it is tracked in SNAPR-004.
- If the editor's Direct3D device or window cannot be created, clicking the thumbnail does
  nothing and shows no message (SNAPR-004).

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
