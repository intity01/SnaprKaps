# Benchmark results

Measured with `snaprkaps-bench` on one 1920×1080, 144 Hz laptop (median of 20 runs each, same
synthetic keypress and drag for both tools):

<p align="center">
  <img src="../assets/race.svg" width="860"
       alt="Hotkey to overlay: SnaprKaps 4.3 ms, Snipping Tool 412.8 ms. Release to clipboard: SnaprKaps 7.4 ms, Snipping Tool 54.6 ms.">
</p>

SnaprKaps's overlay reaches its first composited frame in about 11 ms (a stricter inside view),
and everything, the editor's egui and tiny-skia included, is linked into one `SnaprKaps.exe`.

Memory while idle: the working set is about 3 MB because SnaprKaps trims it after each capture,
and after moving the Direct3D device onto the primary display's adapter, the
private memory is about 50 MB (down from ~133 MB). That keeps the Direct3D device and
overlay renderer ready so the overlay appears in milliseconds instead of over 100 ms.

The overlay is detected differently for the two tools (SnaprKaps by its window class, the
Snipping Tool as the full-screen window that takes the foreground), which is why SnaprKaps's own
"first frame composited" time is shown too. Your numbers will differ. Run the benchmark
yourself (see below).

The race above was measured before the editor was added. On the current build
(`--scenario all`, 20 runs, 2026-11-30, `docs/benchmarks/2026-11-30-all.json`):

<!-- results: docs/benchmarks/2026-11-30-all.json -->
| | |
| --- | --- |
| Hotkey to overlay visible (median) | 4.4 ms <!-- snapr/key_to_visible_median_ms --> |
| Hotkey to first overlay frame composited, SnaprKaps's own trace (median) | 11.4 ms <!-- snapr/internal_overlay_median_ms --> |
| Release to clipboard (median) | 6.7 ms <!-- snapr/up_to_clipboard_median_ms --> |
| Release to thumbnail toast (median) | 9.2 ms <!-- snapr/up_to_toast_median_ms --> |
| With the frame on, 1920×1080: release to clipboard, gradient / blurred background (median) | 30 ms / 42 ms <!-- snapr-frame/up_to_clipboard_median_ms snapr-frame-blur/up_to_clipboard_median_ms --> |
| App button click to clipboard, covered 1280×800 window, frame off / on (median) | 66 ms / 74 ms <!-- snapr-app-button/up_to_clipboard_median_ms snapr-app-button-frame/up_to_clipboard_median_ms --> |
| Click on Settings in the tray menu to the window on screen: first / later (median) | 128 ms / 93 ms <!-- snapr-settings/settings/cold_first_frame_ms snapr-settings/settings/warm_first_frame_median_ms --> |
| Toast click to editor: first window of the process (one sample per run) / later windows (median) | 98 ms / 59 ms <!-- snapr/editor/cold_first_frame_ms snapr/editor/warm_first_frame_median_ms --> |
| Pen stroke on a 1920×1080 image: slowest frame's work | 1.0 ms <!-- snapr/editor/pen_max_frame_ms --> |
| Pen stroke: longest gap between frames (worst stroke); strokes over 1.5 refreshes | 15.0 ms; 18 of 20 <!-- snapr/editor/pen_max_gap_ms snapr/editor/pen_gaps_ms#over=10.417 snapr/editor/pen_gaps_ms#count --> |
| Editor rounds that failed | 0 of 20 <!-- snapr/editor/failures snapr/editor/rounds --> |
| Working set idle / after closing every editor / after closing the settings window | 2.9 MB / 1.2 MB / 0.8 MB <!-- snapr/idle_working_set_mb snapr/editor/after_close_working_set_mb snapr-settings/settings/after_close_working_set_mb --> |
| Private memory idle / after an editor was opened and closed | 132 MB / 262 MB <!-- snapr/idle_private_mb snapr/editor/after_close_private_mb --> |
| With auto-save on: release to clipboard (median); files written | 6.8 ms; 20 of 20 <!-- snapr-autosave/up_to_clipboard_median_ms snapr-autosave/autosave_files snapr-autosave/autosave_copied --> |
<!-- /results -->

<!-- results: docs/benchmarks/primary-adapter.json -->
| On the primary display's adapter (20 runs) | |
| --- | --- |
| Hotkey to overlay visible / release to clipboard (median) | 4.4 ms / 7.8 ms <!-- snapr/key_to_visible_median_ms snapr/up_to_clipboard_median_ms --> |
| Working set idle / private memory idle | 2.9 MB / 49.7 MB <!-- snapr/idle_working_set_mb snapr/idle_private_mb --> |
<!-- /results -->

`python tasks/check_docs.py` checks every number in these tables against the JSON files in this
folder. SNAPR-nnn is an internal task number; SNAPR-004 is the build before the capture bar.

**Known issues.**

- While drawing with the pen in the benchmark, some strokes miss one refresh (up to 15.0 ms
  between two frames on this 144 Hz display, 6.9 ms per refresh; 18 of 20 strokes in this run),
  although each frame's work is about 1 ms, so the benchmark's pen-gap check fails. In an
  earlier run on the same day, SNAPR-004's build did the same when run in turn with that day's
  build (5–7 of 20 strokes over the limit, against 6–8). The cause is not found.
- A program whose executable has no icon of its own (for example one hosted by
  `ApplicationFrameHost`) shows its initial on the capture bar.

Against SNAPR-004, built from its commit and measured with the same benchmark, five pairs in
turn (`tasks/overlay_ab.py`, `docs/benchmarks/2026-11-30-overlay-ab.json`):

The table is the latest run. The first composited frame includes the wait for the compositor,
which varies by more than the 0.3 ms limit between runs: an earlier run the same day, on a
slightly older build, measured 10.92 ms against 11.41 ms and failed that limit.

<!-- results: docs/benchmarks/2026-11-30-overlay-ab.json -->
| | SNAPR-004 | With the capture bar |
| --- | --- | --- |
| Hotkey to overlay visible (median of the pairs' medians) | 4.43 ms | 4.47 ms <!-- median/old/key_to_visible_median_ms median/new/key_to_visible_median_ms --> |
| First overlay frame composited (median of medians) | 9.77 ms | 9.28 ms <!-- median/old/internal_overlay_median_ms median/new/internal_overlay_median_ms --> |
<!-- /results -->

## Run it yourself

`snaprkaps-bench` moves the mouse and presses keys, so leave the mouse alone while it runs. Quit
any running SnaprKaps first.

```powershell
cargo build --release --workspace
.\target\release\snaprkaps-bench.exe --runs 20                        # SnaprKaps, with pass/fail targets
.\target\release\snaprkaps-bench.exe --runs 20 --scenario all         # + auto-save, toast and editor
.\target\release\snaprkaps-bench.exe --runs 5 --target snippingtool   # the Windows Snipping Tool
```

`--scenario frame`, `app` and `settings` measure framed captures, the capture bar's app
button (on test windows of the benchmark's own) and the settings window from the tray menu.

`--scenario autosave` runs the captures a second time with auto-save on, into a temporary
folder, and checks that every capture was written. `--scenario editor` then opens the editor
from the toast in each run, draws one pen stroke and closes it. SnaprKaps runs with its own
temporary settings file (`SnaprKaps --settings`), so your `settings.toml` is not used or changed,
and everything the benchmark writes is deleted when it ends.
