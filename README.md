# snapr

A fast, stable screenshot tool for Windows 11, written in Rust.

Press **Ctrl+Alt+S**, drag over any part of any monitor (or click a window), let go, and the
image is already on the clipboard. A thumbnail then appears in the corner; click it to draw
arrows, boxes, text, numbered steps or blur on the capture.

> Status: early. Region and window capture, the annotation editor, settings and auto-save
> work. Scrolling capture, OCR, pinning and screen recording are planned.

## Why

The built-in Snipping Tool is slow to open, slow to copy, and gets confused by monitors with
different scaling ([details and sources](docs/research/snipping-tool-gaps.md)). snapr is built
the other way round: speed first, measured on every change.

Measured with `snapr-bench` on one 1920×1080, 144 Hz laptop (median of 20 runs each, same
synthetic keypress and drag for both tools):

<p align="center">
  <img src="docs/assets/race.svg" width="860"
       alt="Hotkey to overlay: snapr 4.3 ms, Snipping Tool 412.8 ms. Release to clipboard: snapr 7.4 ms, Snipping Tool 54.6 ms.">
</p>

snapr's overlay reaches its first composited frame in 10.1 ms (a stricter inside view), and
`snapr.exe` is about 3 MB (the editor's egui and tiny-skia are linked in;
`tasks/SNAPR-002.evidence/exe-size.txt`).

Memory while idle: the working set is about 3 MB because snapr trims it after each capture,
but the private memory is about 130 MB. Almost all of that is the Direct3D device and
overlay renderer, which snapr keeps ready so the overlay appears in milliseconds instead of
over 100 ms.

The overlay is detected differently for the two tools (snapr by its window class, the
Snipping Tool as the full-screen window that takes the foreground), which is why snapr's own
"first frame composited" time is shown too. Your numbers will differ. Run the benchmark
yourself (see below).

The race above was measured before the editor was added. On the current build
(`--scenario all`, 20 runs, 2026-11-29, `tasks/SNAPR-004.evidence/bench-docs.json`):

<!-- results: tasks/SNAPR-004.evidence/bench-docs.json -->
| | |
| --- | --- |
| Hotkey to overlay visible (median) | 4.8 ms <!-- snapr/key_to_visible_median_ms --> |
| Hotkey to first overlay frame composited, snapr's own trace (median) | 10.9 ms <!-- snapr/internal_overlay_median_ms --> |
| Release to clipboard (median) | 6.9 ms <!-- snapr/up_to_clipboard_median_ms --> |
| Release to thumbnail toast (median) | 9.1 ms <!-- snapr/up_to_toast_median_ms --> |
| Toast click to editor: first window of the process (one sample per run) / later windows (median) | 81 ms / 45 ms <!-- snapr/editor/cold_first_frame_ms snapr/editor/warm_first_frame_median_ms --> |
| Pen stroke on a 1920×1080 image: slowest frame's work | 0.9 ms <!-- snapr/editor/pen_max_frame_ms --> |
| Pen stroke: longest gap between frames (worst stroke); strokes over 1.5 refreshes | 14.5 ms; 2 of 20 <!-- snapr/editor/pen_max_gap_ms snapr/editor/pen_gaps_ms#over=10.417 snapr/editor/pen_gaps_ms#count --> |
| Editor rounds that failed | 0 of 20 <!-- snapr/editor/failures snapr/editor/rounds --> |
| Working set idle / after closing every editor | 2.9 MB / 8.4 MB <!-- snapr/idle_working_set_mb snapr/editor/after_close_working_set_mb --> |
| Private memory idle / after an editor was opened and closed | 128 MB / 237 MB <!-- snapr/idle_private_mb snapr/editor/after_close_private_mb --> |
| With auto-save on: release to clipboard (median); files written | 7.2 ms; 20 of 20 <!-- snapr-autosave/up_to_clipboard_median_ms snapr-autosave/autosave_files snapr-autosave/autosave_copied --> |
<!-- /results -->

`python tasks/check_docs.py` checks every number in this table against that file.

Zooming and panning a 1920×1080 image (64% to 800%, Space + drag, Ctrl+wheel) costs at most
0.75 ms of work per frame: it only moves the canvas tiles, nothing is drawn again
(`snapr-editor/examples/pen_stall.rs`, `tasks/SNAPR-004.evidence/zoom-pan.txt`).

**Known issues.**

- While drawing with the pen in the benchmark, some strokes still miss one refresh (14.1–14.5 ms
  between two frames on this 144 Hz display, 6.9 ms per refresh: 2 of 20 strokes in this run;
  an earlier 2026-11-24 run saw 11 of 17 at 13–15 ms), although each frame's work is under 1 ms
  (0.9 ms). Before SNAPR-004 the worst gap was 35 ms: during a real mouse drag Windows kept
  switching the editor window between composition and overlay planes, and each switch stalled
  `Present`. The editor now uses a swap chain that is always composed, which removed those
  stalls; why one refresh is still missed in the benchmark, but not in `pen_stall --real`, is
  not found (`tasks/SNAPR-004.log.md`, `tasks/SNAPR-004.evidence/pen-stall.txt`).
- In an earlier 2026-11-24 benchmark run, 3 of 20 toast clicks opened no editor; 0 of 20 failed in
  the next 30 rounds and in the 2026-11-29 run (`bench-docs.json`), and the earlier cause is not
  found.

Against SNAPR-001, built from its commit and measured with the same benchmark, five pairs in
turn (`tasks/overlay_ab.py`, `tasks/SNAPR-004.evidence/overlay-ab-docs.json`):

<!-- results: tasks/SNAPR-004.evidence/overlay-ab-docs.json -->
| | SNAPR-001 | Now |
| --- | --- | --- |
| Hotkey to overlay visible (median of the pairs' medians) | 4.79 ms | 5.13 ms <!-- median/old/key_to_visible_median_ms median/new/key_to_visible_median_ms --> |
| First overlay frame composited (median of medians) | 9.26 ms | 9.74 ms <!-- median/old/internal_overlay_median_ms median/new/internal_overlay_median_ms --> |
<!-- /results -->

The overlay used to appear about 1 ms later than in SNAPR-001: the thumbnail of the previous
capture was hidden before the overlay was shown, and hiding it took 0.7–1.4 ms. It is now
hidden right after. In the 2026-11-29 five-pair A/B run (`overlay-ab-docs.json`), both medians
exceeded the `+0.3 ms` assert margin (`+0.345 ms` visible, `+0.483 ms` composited) amid
run-to-run variance (SNAPR-001 alone ranged 4.63–5.35 ms visible and 8.65–9.87 ms composited
across the pairs).

After an editor has been opened, snapr keeps more private memory (the editor's Direct3D
device, driver caches and fonts; see the table). Opening and closing the editor 20 times in a
row in a test program with no capture device or overlay (`snapr-editor/examples/cycles.rs`,
`tasks/SNAPR-002.evidence/cycles.txt`; it starts at 72 MB) adds about 15 MB after the first
window and then grows slowly (167 → 175 MB over the next 17 cycles).

## Use

### Capture

- **Ctrl+Alt+S** (or the hotkey in your settings): start a capture.
- **Drag** to select a region. The selection can span monitors.
- **Click without dragging** to capture the window under the pointer. While you point, that
  window is highlighted. Over the desktop background, a click takes the whole monitor.
- **Esc** or **right click**: cancel. The clipboard is left untouched.
- **Tray icon**: left click captures, right click shows the menu.

The image goes to the clipboard first. Then a thumbnail appears in the bottom-right corner of
that monitor for 4 seconds (it stays while the pointer is on it). It never takes focus and is
left out of later captures. **Click** it to open the editor; **right click** dismisses it.

A window capture is what is on screen inside the window's frame: anything covering the window
is captured too. Rounded Windows 11 corners keep a few pixels of what is behind them.

### Editor

Each capture opens in its own window; several can be open at once. An image that fits the work
area opens at 100% (one image pixel = one screen pixel) with the window fitted to it; a larger
image opens fitted to the window. The toolbar shows icons with short labels (English or Thai
matching your Windows language) in separated groups, with prominent **Copy** and **Save** buttons
at the top right.

| Key | Tool |
| --- | --- |
| V | Select: click any shape (with any tool) to select, drag to move, drag handles to resize or move arrow ends, Delete or Backspace to remove |
| A | Arrow |
| R | Rectangle |
| P | Pen |
| H | Highlighter (see-through) |
| T | Text (Enter or a click outside finishes, Shift+Enter adds a line) |
| N | Numbered step (counts up by itself) |
| B | Blur |
| M | Pixelate |
| C | Crop |

| Key | Action |
| --- | --- |
| Ctrl+Z | Undo |
| Ctrl+Y or Ctrl+Shift+Z | Redo |
| Ctrl+wheel | Zoom 10%–800% about the pointer (also toolbar zoom buttons and percentage) |
| Ctrl+0 / Ctrl+1 | Fit image to window / zoom to 100% |
| Wheel / Shift+wheel / Space+drag / middle or right drag | Pan across the image |
| Ctrl+C | Copy the edited image (PNG and bitmap); keeps the window open |
| Ctrl+S | Save as PNG, JPG (quality 90), PDF (one page, lossless at 96 DPI), or WebP (lossless) |
| Esc | Deselect |

Every shape stays editable (move, recolour, change width, retype text), also after you copy:
click an existing shape with any tool to select and move or resize it, or drag on empty space to
draw a new shape. Zooming never changes the exported image. Saving remembers the last chosen
format while snapr is running; on a successful save the editor window closes and a toast shows
the thumbnail, file name and folder (click to open Explorer with the file selected). Failed saves
keep the window open and show the reason. Blur and pixelate are baked into the exported pixels,
so the hidden content cannot be recovered from the file.

Known limit: text is drawn without a shaping engine, so stacked Thai vowels and tone marks can
sit slightly off.

### Settings

snapr reads `%APPDATA%\snapr\settings.toml` when it starts. It never creates or changes the
file; without one, the defaults below apply. Any setting that cannot be used falls back to its
default on its own, and snapr shows one warning listing what it ignored.

```toml
hotkey = "Ctrl+Alt+S"        # Ctrl / Alt / Shift / Win + a letter, digit, F1–F24 or PrintScreen
palette = ["#FF3B30", "#FF9F0A", "#FFD60A", "#30D158", "#0A84FF", "#BF5AF2", "#000000", "#FFFFFF"]
width = 4                    # starting stroke width, 1–64
autosave = false
autosave_folder = 'D:\Shots' # optional; default is your Pictures folder + \snapr
```

A key alone (without Ctrl, Alt or Win) is only accepted for PrintScreen and F1–F24.
Win+Shift+S cannot be used: Windows keeps it for its own Snipping Tool. If the chosen hotkey
is taken by another app, snapr falls back to Ctrl+Alt+S and tells you.

Changes take effect the next time snapr starts.

### Auto-save

With `autosave = true`, every capture is also written to the folder as
`snapr_YYYY-MM-DD_HH-MM-SS.png` (local time), and every Ctrl+C or Ctrl+S in the editor writes
`..._edited.png`. Existing files are never overwritten: a name that is taken gets `_2`, `_3`
and so on. Files are written on a background thread after the clipboard copy, so capturing is
not slowed down. If a file cannot be written, snapr shows a warning and carries on.

### What snapr writes

Nothing leaves your computer: snapr never uses the network. It writes to disk only when
auto-save is on or when you press Ctrl+S in the editor.

## Build

Requirements: Windows 11 x64, [Rust stable](https://rustup.rs) (MSVC toolchain) and the Visual
Studio Build Tools ("Desktop development with C++").

```powershell
cargo build --release
.\target\release\snapr.exe
```

## Benchmark

`snapr-bench` moves the mouse and presses keys, so leave the mouse alone while it runs. Quit
any running snapr first.

```powershell
cargo build --release --workspace
.\target\release\snapr-bench.exe --runs 20                        # snapr, with pass/fail targets
.\target\release\snapr-bench.exe --runs 20 --scenario all         # + auto-save, toast and editor
.\target\release\snapr-bench.exe --runs 5 --target snippingtool   # the Windows Snipping Tool
```

`--scenario autosave` runs the captures a second time with auto-save on, into a temporary
folder, and checks that every capture was written. `--scenario editor` then opens the editor
from the toast in each run, draws one pen stroke and closes it. snapr runs with its own
temporary settings file (`snapr --settings`), so your `settings.toml` is not used or changed,
and everything the benchmark writes is deleted when it ends.

## How it works

The overlay window and its Direct2D renderer are built at startup. On the hotkey the overlay
goes up first (it is excluded from screen capture), Windows.Graphics.Capture grabs every
monitor in parallel behind it, and on release only the selected pixels are copied from the GPU
straight into clipboard memory. The editor (egui on Direct3D 11) is not started until the
first time you click a thumbnail. See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

```
crates/
  snapr-core       pure logic: geometry, DPI, selection, window picking, DIB encoding (no unsafe)
  snapr-capture    D3D11 device, monitors, window list, Windows.Graphics.Capture, readback
  snapr-overlay    overlay window, Direct2D + DirectComposition
  snapr-clipboard  CF_DIBV5 (+ PNG) in one copy
  snapr-annotate   editor model: shapes, tools, undo, render and export (no unsafe)
  snapr-editor     editor windows: Win32 + Direct3D 11 + egui with phantom-kit
  snapr-settings   settings file parser and auto-save writer (no unsafe)
  snapr-app        the snapr binary: hotkey, tray, toast, capture flow
  snapr-bench      latency benchmark for snapr and the Snipping Tool
```

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). In short: `cargo fmt`, `cargo clippy -- -D warnings`
and `cargo test` must be clean, no file over 300 lines, and performance claims need benchmark
numbers.

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
