# snapr

A fast, stable screenshot tool for Windows 11, written in Rust.

Press **Ctrl+Alt+S**, drag over any part of any monitor, let go, and the image is already on
the clipboard.

> Status: early. Region capture to the clipboard works. The editor, scrolling capture, OCR,
> pinning and recording are planned.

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
`snapr.exe` is about 220 KB.

Memory while idle: the working set is about 1.5 MB because snapr trims it after each capture,
but the private memory is about 110–125 MB. Almost all of that is the Direct3D device and
overlay renderer, which snapr keeps ready so the overlay appears in milliseconds instead of
over 100 ms.

The overlay is detected differently for the two tools (snapr by its window class, the
Snipping Tool as the full-screen window that takes the foreground), which is why snapr's own
"first frame composited" time is shown too. Your numbers will differ. Run the benchmark
yourself (see below).

## Use

- **Ctrl+Alt+S**: start a capture. Drag to select; a click without dragging takes the whole
  monitor under the pointer.
- **Esc** or **right click**: cancel. The clipboard is left untouched.
- **Tray icon**: left click captures, right click shows the menu.

Captures stay in memory and on the clipboard. snapr never writes them to disk on its own and
never uses the network.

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
.\target\release\snapr-bench.exe --runs 5 --target snippingtool   # the Windows Snipping Tool
```

## How it works

The overlay window and its Direct2D renderer are built at startup. On the hotkey the overlay
goes up first (it is excluded from screen capture), Windows.Graphics.Capture grabs every
monitor in parallel behind it, and on release only the selected pixels are copied from the GPU
straight into clipboard memory. See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

```
crates/
  snapr-core       pure logic: geometry, DPI, selection, DIB encoding (no unsafe)
  snapr-capture    D3D11 device, monitors, Windows.Graphics.Capture, readback
  snapr-overlay    overlay window, Direct2D + DirectComposition
  snapr-clipboard  CF_DIBV5 in one copy
  snapr-app        the snapr binary: hotkey, tray, capture flow
  snapr-bench      latency benchmark for snapr and the Snipping Tool
```

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). In short: `cargo fmt`, `cargo clippy -- -D warnings`
and `cargo test` must be clean, no file over 300 lines, and performance claims need benchmark
numbers.

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
