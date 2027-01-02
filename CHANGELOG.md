# Changelog

All notable changes to this project are documented here.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.5.0] - 2027-01-02

### Added

- Capture a region as an ellipse, a circle or with rounded corners: **Shape** on the capture bar,
  or S. Outside the shape the picture is see-through.
- Hold a region to 1:1 or 16:9: **Ratio** on the capture bar, or R. Shift while dragging gives 1:1.
- In the editor, Crop has the same shapes and ratios, and **Spotlight** keeps the whole picture and
  darkens everything outside the shape.
- Turn a picture by 90° in the editor (Ctrl+R, Ctrl+Shift+R), with the drawings on it.

## [0.4.3] - 2026-12-22

### Security

- SnaprKaps no longer starts a `SnaprKaps-update.exe` that lies beside it. It never checked who made
  that file, and no release came with one. The **Check for updates** button, which showed only when
  the file was there, is gone too.

## [0.4.2] - 2026-12-22

### Fixed

- In a window recording the mouse pointer stays still on a window being dragged; it used to shake.
- Maximising or resizing a recorded window no longer shows a picture or two with part of the old
  window in it.

## [0.4.1] - 2026-12-21

### Changed

- **MP4 files follow the picture**: a screen that stands still takes a fraction of the space, small
  text is sharper, and a very busy picture stays within the size limit of before. This needs a
  graphics card with a video encoder; without one the files are as they were.
- Colours in MP4 files match the screen: greens and reds used to come out slightly off in HD.
- Recording, and GIF most of all, takes less processor time. Frames that did not change are no
  longer converted again, and the graphics card does the colour conversion of MP4 files while
  nothing is drawn on the screen and the clip is not made smaller.

### Fixed

- A recording that fails half-way keeps what it had, and the bar says so. It also says when the PC
  sound or the microphone could not be recorded; the clip used to be silent without a word.
- The second click of a double click on **Stop** no longer presses a button of the bar that follows.
- Buttons of the recording bar are not cut off while the bar grows from GIF to MP4.
- Recording a window is sharp whatever its size. A window an odd number of pixels wide or high used
  to come out slightly blurred.
- A window that grows while it is recorded is shown whole at once. Part of it used to be missing
  until something in the window moved.
- Changing the Frame options in the editor no longer flashes white bands over the picture.
- Cards in the library keep their tops level, and the cards stay in place when a message shows.

## [0.4.0] - 2026-12-19

### Added

- **Installer** (`SnaprKaps-Setup.exe`): installs for your Windows account without administrator
  rights, in English or Thai, can start SnaprKaps with Windows, closes a running copy first, and is
  removed in Windows Settings. Your settings stay.
- **Microsoft Store package**, and a workflow that builds every release from its version tag.

### Changed

- The editor has the glass look: its tools, colours, zoom, Save and Copy sit on floating bars over
  the picture, the Frame options are a floating panel, and the window has its own title band.
- **Settings → About** calls the version outside the Store a desktop app, and its links point to the
  new project address.

### Fixed

- Text placed on a picture is as large and as wide as it was while typing; its letters used to shrink inside their spacing.
- With **Select**, the colour and width buttons show those of the chosen shape.
- The picture in the editor has no pale line along its right and bottom edges.
- The editor window keeps a smallest size at which every button can be reached.

## [0.3.1] - 2026-12-18

### Fixed

- The **Undo and Redo** buttons in the editor showed each other's arrow.

## [0.3.0] - 2026-12-18

### Added

- **Settings → Record**: size and frame rate, a clips folder of its own (default
  `Videos\SnaprKaps`), which sound is on at the start, the countdown (off, 3 or 5 seconds) and
  what a click on the "saved" notice opens.
- **Local log** at `%LOCALAPPDATA%\SnaprKaps\logs\snaprkaps.log` (three files of at most 1 MB):
  start, exit, warnings, errors and crashes. Event text only; it never leaves the PC.
- **Size button** on the recording bar: Auto, 1080p, 720p or Full. Auto records MP4 at up to 1080p
  when the PC has a graphics-card video encoder (else 720p) and GIF at up to 720p; never enlarges.
  Format, frame rate and size are remembered after a restart. The log notes the size, frame rate and
  encoder used for each recording.
- `tools/install-local.ps1` installs a release build to `%LOCALAPPDATA%\Programs\SnaprKaps` as the
  everyday copy.
- **Version number** that moves: every release gets its own, and every build shows its build number
  and commit in Settings → About, in the log and in the exe's Properties → Details.

### Changed

- MP4 recording starts about 1.2 s sooner (about 0.4 s instead of 1.6 s on the test PC), so less
  of the beginning is lost.
- The recording bar's picks are also kept when SnaprKaps is closed while the bar is open.
- If Windows cannot start the recording thread, the recording now ends with an error instead of
  leaving the bar stuck.
- **New look for the capture bar and the recording bar**: one clear piece of glass with line icons,
  a light key on the chosen mode, and names with their shortcut. Solid when Windows transparency
  effects are off; no movement when Windows animations are off.
- On the capture bar, **Record** and **Copy text** stay lit after a press, and the hint says
  what to do next, for example "Drag over the area to record".
- **Recording bar**: size and frame rate share one list, the countdown has "Cancel" and "Start now"
  with the number in the middle of the area, and a sound meter runs while recording.
- **After a recording** the bar itself says "Clip saved", with the first frame, Open folder and
  Open, and goes away after 8 seconds. When saving fails it says what to do and stays until closed.
- **Copy text / OCR** keeps the layout of the picture (SNAPR-019): lines of one paragraph are joined,
  paragraphs are separated by a blank line, a page in columns is read column by column (left first),
  and each bullet or numbered item is on its own line with its wrapped lines joined. Japanese (and
  other languages written without spaces) get no spaces added. A page that mixes full-width
  paragraphs, columns and lists keeps each paragraph and list whole. Still plain text on the
  clipboard.
- **Settings** has six tabs along the top (Capture, Record, Editor, Shortcuts, General, About), each
  setting in one place, and no Save button: a change applies at once. Old settings files still read.
  Reset all shortcuts can be undone until you set another shortcut or close the window.
- **Settings → Capture** shows a live picture of the bar beside its settings. Pinned apps stand there
  with their own names and icons, a switch each, and arrows for their order on the bar.
- **Settings → Editor** (was Files) has the frame with a live picture; its controls show only while
  the frame is on. The yellow border, auto-save and the screenshots folder are on **General**.
- **Settings → Shortcuts** shows each shortcut as key caps. The keys of the capture bar and of the
  editor are in two folds; a fold that is closed says in red how many of its keys need fixing.
- Clips have a folder apart from screenshots; the Library shows both. If you had picked your own
  auto-save folder, clips stay there until you change it in Settings → Record.
- Clicking the notice after saving a picture opens the picture instead of its folder (Settings →
  Record changes it back).
- The app is in English on every Windows language.
- Messages about a shortcut another app uses, and recording errors, say what to do next.
- At start, the old `snapr` start-with-Windows entry left from the rename is removed, and old
  settings are copied over when SnaprKaps has none yet. This stops the "settings were not used"
  box that appeared after every restart.
- The start-up box now says what happened, why, and what to do, with a Yes button: close the old
  `snapr.exe` and take the shortcuts back, or open Settings > Shortcuts.
- A build run from cargo's `target\` folder is a separate **dev** copy: its own settings folder,
  its own single-instance lock, "(dev)" in the tray tooltip, and no start-with-Windows.
- The tray tooltip is in Thai on a Thai Windows.
- **Smoother recordings**: frames are taken at the screen's full refresh rate and placed on an
  exact time grid, so 60 fps MP4s no longer repeat every fifth frame and 30 fps ones no longer
  judder. Sound stays in step through pauses.
- **Better GIFs**: they play at the right speed (15 fps was about 10% fast), shrink by averaging
  instead of skipping pixels so text stays readable, and keep exact colours in flat areas.
- **Copy text** reads small pictures at twice their size, which gets small text and list numbers
  right far more often.
- The pictures in Settings → Capture and Settings → Record show the bars as they look now.

### Fixed

- The Settings, Library and image editor windows could stay white and keep one processor core busy
  on a slow build.
- The Library's button for turning auto-save on names the tab it opens: General.
- **Recordings on a busy PC** no longer skip frames: at 720p and 60 fps with every processor core
  busy, about 55 of 360 frames were lost; now none.
- **GIFs** keep a still picture for its real time instead of cutting it to 5 seconds.
- **Copy text** could close the app when pressed again after a picture too large to read, or on a
  PC without a Windows OCR language (Thai has none).
- The log's last lines, "exit" among them, are written before the app closes.

## [0.2.0] - 2026-12-09

### Added

- **Library Hub**: an offline window, opened from the tray, for browsing captures saved in your
  capture folder. Open, copy, or reveal a file, and move it to the Recycle Bin in two steps
  (nothing outside the capture folder can be deleted). Thumbnails load off the UI thread.
- Clickable full-resolution **Output Preview** in the Frame Studio panel.
- Quick **OCR** button on the capture bar.

### Changed

- **Icon-first UI** across the editor, Frame Studio panel, and recording bar, following the A2
  direction (`#18181B` ground, `#FFC93C` accent).
- The frame panel now defaults to a **desktop wallpaper** frame, with a quieter viewfinder and subtle
  motion.
- Overlay open and close **fade** is longer, and the capture bar now fades out when you cancel.

### Removed

- Unused `windows-core` dependency from `snaprkaps-editor`, and the unused `Overlay::draw`
  forwarding wrapper.

### Internal

- Deduplicated frame, toast, swatch, and overlay helpers; simplified helper signatures and dropped
  redundant `clippy` allows.

## [0.1.0] - 2026-12-06

### Added

- Optional compile-time `--features record-demo` owner demo mode (`SnaprKaps [DEMO]`) to allow
  capturing SnaprKaps's own overlay, capture bar, toast, and recording HUD in screencasts without
  weakening `WDA_EXCLUDEFROMCAPTURE` in release builds.

- **Phase 3 Screen Recording (`snaprkaps-record`, `Ctrl+Alt+V` or Capture Bar)**:
  - Region, window-locked (tracks moves/resizes via `DWMWA_EXTENDED_FRAME_BOUNDS` and hides when
    minimized), and monitor-inset fullscreen selection.
  - Interactive Setup border handles to resize or move a Region selection before starting, plus a
    target badge to reselect.
  - Streaming **MP4** (Windows Media Foundation `IMFSinkWriter` H.264 with optional 48 kHz stereo
    AAC audio at 30/60 fps) and pure Rust **GIF89a** (15/20 fps, automatic downscaling above 1280 px
    width, median-cut quantization, LZW, and delta patches).
  - Live **Draw** tools (`Pen`, `Arrow`, `Rect`, fading `Laser`, 5 colors, `Undo`, `Clear`)
    composited into the recorded video frames while keeping the bar and border excluded from
    capture.
  - `Pause` / `Resume`, `Stop`, automatic `CF_HDROP` clipboard file copy, and thumbnail toast.
- **Audio device cycling and live Mic mute**:
  - Enumerates active WASAPI playback and capture endpoints (`IMMDeviceEnumerator` +
    `IPropertyStore`); right-click `Desktop` or `Mic` in the MP4 Setup bar to cycle devices, with
    clean fallback to the default endpoint if disconnected.
  - Live `Mic` mute toggle with a subtle RMS activity bar during recording while continuing to
    drain WASAPI packets so audio and video remain synchronized.
- **Offline Windows OCR (`snaprkaps-editor` & Capture Bar)**:
  - Quick **Copy text (OCR)** toggle button on the Capture Bar extracts text in 1 step from any
    selected region, clicked window, or app button straight to the clipboard (`copy_text`) with a
    status toast, without opening the editor.
  - Still-image window clicks on the overlay now lock onto the hovered `HWND` via
    `Windows.Graphics.Capture` (excluding covering windows) with automatic screen-canvas fallback.
  - Editor toolbar **OCR** button extracts text 100% offline using `Windows.Media.Ocr` on the
    current or cropped image (without beautify frame padding) and copies recognized text to the
    clipboard, with non-blocking notices when no text is found or no OCR language pack is
    installed.
- Yellow bear `SnaprKaps` application icon holding an app window with crop marks
  (16–256 px, with pixel-grid drawings at 16–32 px), embedded into `SnaprKaps.exe`, the tray
  icon, editor windows, and the About page.
- Standard About tab for `sakudone.studio` with the app icon, version + commit hash and
  one-click diagnostic copy, 100% offline privacy statement, GitHub/Issue/Privacy links,
  and an expandable list of third-party open-source notices.

### Fixed

- **Thai OpenType text shaping (`snaprkaps-annotate`)**: text annotations now shape character
  runs with `rustybuzz` (GSUB/GPOS) before `ab_glyph` rasterization across the system font
  fallback chain under `#![forbid(unsafe_code)]`, so stacked Thai vowels, tone marks, and
  combining characters align cleanly both live and on export.

### Changed

- Unified the app accent color across the editor, settings, Capture Bar, and selection frame
  to bear yellow (`#FFC93C`, with dark `#1A1A1C` text/icons on active pills and a 1 px
  `#1F1F23` outer halo on the selection frame) to match the yellow bear icon.
- Renamed the product, executable (`SnaprKaps.exe`), settings directory
  (`%APPDATA%\SnaprKaps\settings.toml`), auto-save folder (`Pictures\SnaprKaps`), startup
  entries, window classes, and workspace crates (`snaprkaps-*`) from `snapr` to `SnaprKaps`.

### Fixed (SNAPR-011)

- The frame round what a capture will take is blue, 3 px wide and drawn inside the edge, so it
  shows on all four sides when a window or screen fills the display (it used to be a thin white
  line drawn outside, and only its bottom edge showed above the taskbar).
- On a laptop with two graphics chips, SnaprKaps now draws on the chip that drives the screen. It
  used the other one, and the whole screen flashed each time the capture bar opened.

### Added (SNAPR-009)

- An option, off by default, to replace the Windows capture keys: PrintScreen and Win+Shift+S
  open the capture bar, Alt+PrintScreen captures the window in front, and Win+PrintScreen saves
  every screen to a file. A key set as one of SnaprKaps's own shortcuts keeps that job. Done with
  a keyboard hook; no Windows setting is changed. While a window running as administrator is
  in front, the keys stay Windows'. Not tested on the Microsoft Store version.

### Added (SNAPR-003)

- A close button on every thumbnail and warning, shown while the pointer is on it.
- First-run setup and a settings window (opened from the tray, loaded only then) with a
  shortcut manager: record keys, warnings for reserved, taken and duplicate keys, Try, reset.
- Shortcuts for the whole screen, the same region again and the last capture in the editor,
  and optional capture-bar keys for the screen buttons.
- The capture bar: icon buttons with names on hover for modes, screens and open apps, a hint
  line, Tab to hide it, and options for position, fading, size and animation.
- Capturing an app's window from the bar even when it is covered.
- Frames (gradient, colour, picture or blur background; padding, corners, shadow, aspect,
  window bar) for captures and in the editor.
- Start with Windows, for both the installer and the Store version.
- `snaprkaps-bench --scenario frame|app|settings`, and a check of idle private memory.

### Changed (SNAPR-003)

- While a shortcut is being recorded, a low-level keyboard hook reads the keys, so SnaprKaps can
  say that Windows or another app already holds them.

- SnaprKaps now writes `settings.toml` (from setup and the settings window), keeping comments, and
  applies changes without a restart.
- App icons are read from each executable instead of through the Windows shell, and the last
  capture is held in memory once. Idle private memory is about 133 MB (limit 135 MB).

### Fixed (SNAPR-003)

- The tray menu could be dismissed as soon as it opened, every other time.
- A failed app capture shows a warning thumbnail instead of a dialog, and a settings file that
  cannot be written when setup is closed is reported.

### Known issues

- In the benchmark, some pen strokes miss one refresh (up to 15.8 ms between two frames on a
  144 Hz display; 18 of 20 strokes, up to 15.0 ms, in the latest 2026-11-30 run) although each frame's work is
  about 1 ms; SNAPR-004's build did the same on this machine earlier that day. The pen-gap check
  therefore fails.
- The overlay comparison with SNAPR-004 is noisier than its 0.3 ms limit: one 2026-11-30 run
  measured the first composited frame 0.49 ms later (failed), two later ones 1.76 ms and 0.49 ms
  earlier (passed). Stage timers showed the spread is in the wait for the compositor.
- In an earlier 2026-11-24 benchmark run, 3 of 20 toast clicks opened no editor; 0 of 20 failed in
  the next 30 rounds and in the 2026-11-29 run, and the earlier cause is not found.
- In the 2026-11-29 five-pair overlay A/B run,
  medians exceeded the `+0.3 ms` assert margin (`+0.345 ms` visible, `+0.483 ms` composited)
  amid run-to-run variance.

### Changed (SNAPR-004)

- The editor's swap chain is blt model (`DXGI_SWAP_EFFECT_DISCARD`) instead of flip model.
  During a real mouse drag, Windows switched the flip-model window between composition and
  overlay planes, and each switch stalled `Present` (35 ms strokes before; proven with an
  ETW trace). A blt window is always composed. Cost: one copy of the
  back buffer per frame.
- The window title bar follows the dark theme; an image that fits the work area opens at 100%
  with the window fitted to it, and a larger one opens fitted to the window.
- Hiding the previous capture's toast now happens after the overlay is shown, not before
  (it took 0.7–1.4 ms and delayed the overlay).
- SnaprKaps drops its app at the end of `host::run`, so quitting takes about 35 ms and exits with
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
- `snaprkaps-editor/examples/pen_stall.rs` times zooming and panning too, and has `--real`.

### Added

- Cargo workspace split by responsibility: `snaprkaps-core`, `snaprkaps-capture`, `snaprkaps-overlay`,
  `snaprkaps-clipboard`, `snaprkaps-app`, `snaprkaps-bench`.
- Region capture: global hotkey, full-screen overlay across monitors with different DPI,
  drag to select, image copied to the clipboard on mouse release.
- `snaprkaps-bench`, which measures hotkey-to-overlay and release-to-clipboard latency for SnaprKaps
  and for the Windows Snipping Tool with the same method.
- A test that keeps every Rust file at or under 300 lines.
- Click without dragging captures the window under the pointer (highlighted while you point);
  over the desktop it captures the monitor.
- Thumbnail toast after each capture (4 s, held while hovered, never takes focus, excluded
  from capture); clicking it opens the editor.
- Annotation editor: arrow, rectangle, pen, highlighter, text, numbered steps, blur, pixelate
  and crop; shapes stay selectable and editable; undo/redo (500 steps); Ctrl+C copies PNG and
  bitmap, Ctrl+S saves a PNG; several editor windows at once. Loaded only on first use.
- `%APPDATA%\SnaprKaps\settings.toml` (read only): hotkey, editor palette, starting width,
  auto-save and its folder. Bad settings fall back one by one with a single warning.
- Auto-save of captures and edited images to a folder, on a background thread, never
  overwriting files.
- `snaprkaps-bench --scenario autosave|editor|all`: release to toast, toast click to the first
  editor frame (first and later windows), pen frame times, memory after closing the editor,
  and captures with auto-save on. `SnaprKaps --settings <file>` reads another settings file.
- The working set is trimmed when the last editor window closes, after the Direct3D context
  is flushed so the closed windows' GPU memory is freed.
- The editor canvas is drawn incrementally (only new shapes) and kept on the GPU as 512-px
  tiles; a stroke replaces only the tiles it touches.
- `snaprkaps-editor/examples/cycles.rs`: opens and closes editors without input, printing first
  frame times and memory.
