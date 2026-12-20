# SnaprKaps

A fast screenshot and screen recording tool for Windows 11, written in Rust.

Press **Ctrl+Alt+S**, drag over any part of any monitor (or click a window), let go, and the
image is already on the clipboard. Everything happens on your PC: SnaprKaps has no network code
and no telemetry.

<p align="center">
  <img src="docs/assets/editor.png" width="860"
       alt="The editor: a screenshot with an arrow, a box, a note, a numbered step and two names made unreadable">
</p>

<p align="center">
  <img src="docs/assets/settings-capture.png" width="49%" alt="Settings, Capture tab: a live picture of the capture bar, its options and the pinned apps">
  <img src="docs/assets/settings-record.png" width="49%" alt="Settings, Record tab: clip size, frame rates, countdown, sound and the clips folder">
</p>

## Features

- **Capture** a region, a window or a whole screen, across monitors with different scaling.
- **Edit**: arrows, boxes, pen, highlighter, text, numbered steps, blur, pixelate and crop. Every
  shape stays editable.
- **Record** MP4 (30 or 60 fps, with computer sound and microphone) or GIF, and draw on the screen
  while recording.
- **Copy text** from a picture with the OCR that comes with Windows, offline.
- **Frame** a capture with a background, rounded corners and a shadow.
- **Save** as PNG, JPG, WebP or PDF, or let auto-save keep every capture.
- **Thai** vowels and tone marks are placed correctly while typing and in the saved file.

Not there yet: scrolling capture.

## Speed

<p align="center">
  <img src="docs/assets/race.svg" width="860"
       alt="Hotkey to overlay: SnaprKaps 4.3 ms, Snipping Tool 412.8 ms. Release to clipboard: SnaprKaps 7.4 ms, Snipping Tool 54.6 ms.">
</p>

Median of 20 runs each on one 1920×1080, 144 Hz laptop. All numbers, how they were measured and the
known issues are in [docs/benchmarks](docs/benchmarks/README.md).

## Install

There is no public release yet. Build it from source:

1. Install [Rust](https://rustup.rs) (MSVC toolchain) and the Visual Studio Build Tools with
   "Desktop development with C++". Windows 11 x64 is needed.
2. Build and start it:

```powershell
cargo build --release
.\target\release\SnaprKaps.exe
```

## Use

| Shortcut (works anywhere) | Action |
| --- | --- |
| Ctrl+Alt+S | Start a capture |
| Ctrl+Alt+F | Capture the screen under the pointer at once |
| Ctrl+Alt+R | Capture the same region again |
| Ctrl+Alt+E | Open the last capture in the editor |
| Ctrl+Alt+V | Start or stop screen recording |

Click the thumbnail that appears after a capture to edit it. Right click the tray icon for
**Settings**, where every shortcut can be changed. The full guide is in
[docs/USAGE.md](docs/USAGE.md).

## Develop

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --workspace --release
```

- [CONTRIBUTING.md](CONTRIBUTING.md): the rules for a change
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md): how it works, and what each crate does
- [docs/RELEASING.md](docs/RELEASING.md) and [docs/VERSIONING.md](docs/VERSIONING.md): releases
- [SECURITY.md](SECURITY.md): how to report a security problem

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
