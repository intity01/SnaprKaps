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
(`--scenario all`, 20 runs, 2026-11-23, `tasks/SNAPR-002.evidence/bench-docs.json`), snapr
alone:

| | |
| --- | --- |
| Hotkey to overlay visible (median) | 6.2 ms |
| Release to clipboard (median) | 6.7 ms |
| Release to thumbnail toast (median) | 8.7 ms |
| Toast click to editor: first window of the process (a single sample per benchmark run) / later windows (median) | 120 ms / 39 ms |
| Pen stroke on a 1920×1080 image: slowest frame's work / longest gap between frames | 2.0–3.2 ms / 13–35 ms (`bench-docs.json`, `bench-pen-1ms.json`, `bench.json`, `pen-stall.txt`) |
| Working set after closing every editor | 0.8 MB |

**Known issue:** while drawing with the pen, frames sometimes arrive 13–35 ms apart, up to
about five refreshes of this 144 Hz display (6.9 ms each), although each frame's work is at
most 3.2 ms. In the benchmark that time is spent in `Present`, but a waitable swap chain cut the
`Present` wait without removing the gap. It is not the benchmark's input either: with moves
paced at 1 ms, they arrived at most 1.7–2.4 ms apart and the gap was still 35 ms. The cause is
not found yet; fixing it is part of SNAPR-004 (`tasks/SNAPR-002.evidence/pen-stall.txt`).

Against SNAPR-001, measured with the same benchmark binary, five runs each in turn
(`tasks/SNAPR-002.evidence/overlay-ab/`): the overlay window is reported visible about 0.7 ms
later (4.6–4.7 ms then, 5.2–5.6 ms now), but its first frame reaches the screen at the same
time (9.6–10.0 ms then, 9.3–9.9 ms now) and release to clipboard is unchanged (7.3–7.7 ms
then, 7.1–8.0 ms now).

With auto-save on, capture times stay the same (release to clipboard 6.2 ms) and all 20
files are written. After an editor has been opened, snapr keeps about 285 MB of private
memory (the editor's Direct3D device, driver caches and fonts), against about 130 MB before.
Opening and closing the editor 20 times in a row in a test program with no capture device or
overlay (`snapr-editor/examples/cycles.rs`, `tasks/SNAPR-002.evidence/cycles.txt`; it starts
at 72 MB) adds about 15 MB after the first window and then grows slowly (167 → 175 MB over
the next 17 cycles).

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

Each capture opens in its own window; several can be open at once.

| Key | Tool |
| --- | --- |
| V | Select: click a shape to select, drag to move, Delete or Backspace to remove |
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
| Ctrl+C | Copy the edited image (PNG and bitmap) |
| Ctrl+S | Save as PNG |
| Esc | Deselect |

Every shape stays editable (move, recolour, change width, retype text), also after you copy
or save: only the exported copy is flattened. Blur and pixelate are baked into the exported
pixels, so the hidden content cannot be recovered from the file.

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
