# Implementation Plan: SNAPR-012

- **Spec:** `tasks/SNAPR-012.spec.md`
- **Constitution:** `tasks/CONSTITUTION.md`

## Architecture

- Shared dependencies (`rustybuzz = "0.20"` in `snaprkaps-annotate` plus Windows WinRT/Audio Property features in root `Cargo.toml`) are locked and committed upfront (`fc3f5c4`) so parallel workspace-isolated workers have zero manifest contention.
- Feature tracks execute concurrently in four `workspace:"share"` worktrees with disjoint file ownership:
  1. **Thai OpenType Shaping (`snaprkaps-annotate`):** Keep raw font bytes inside `Fonts`, split lines into font-matched base+combining runs, shape via `rustybuzz` GSUB/GPOS, and render positioned glyphs via `ab_glyph` under `#![forbid(unsafe_code)]`.
  2. **Offline Windows OCR (`snaprkaps-editor`):** Wrap `Windows.Media.Ocr` (`OcrEngine` + `SoftwareBitmap` + `DataWriter`) behind an isolated `ocr.rs` module and wire a non-blocking toolbar button that writes recognized text to `snaprkaps_clipboard::copy_text`.
  3. **WASAPI Device Enumeration & Live Mic Mute (`snaprkaps-record` + `snaprkaps-app`):** Keep `AudioConfig` `Copy`-compatible (`app.rs` untouched) and pass optional `AudioDeviceSelection` IDs through `RecordConfig`/`SetupParams`/`RecordController`; enumerate active `IMMDeviceEnumerator` endpoints via `IPropertyStore`; add atomic live `mic_muted` flag + RMS level (`0..=1000`) to `Recorder` and `BarViewState` with quiet level bar.
  4. **Documentation Sync:** Update `README.md`, `docs/ARCHITECTURE.md`, and `CHANGELOG.md` without modifying frozen benchmark evidence tables or removing `check_repo.py` keywords.

## Swarm Non-Colliding File Ownership Map

Each worker owns disjoint paths; mirror these slices in `swarm_slices:` inside `tasks/SNAPR-012.yaml`.

| Worker | Owned Paths (Exclusive) | Must Not Touch | Handoff / Interface |
| --- | --- | --- | --- |
| thai-text | `crates/snaprkaps-annotate/src/text.rs`, `crates/snaprkaps-annotate/src/thai_shape.rs` | `Cargo.toml`, `crates/snaprkaps-editor/**`, `crates/snaprkaps-record/**`, `crates/snaprkaps-app/**`, `README.md` | Preserves `Fonts::system/from_bytes/line_height/measure/rasterize` signatures |
| offline-ocr | `crates/snaprkaps-editor/src/ocr.rs`, `crates/snaprkaps-editor/src/lib.rs`, `crates/snaprkaps-editor/src/toolbar.rs`, `crates/snaprkaps-editor/src/toolbar_action.rs`, `crates/snaprkaps-editor/src/ui.rs`, `crates/snaprkaps-editor/src/output.rs` | `Cargo.toml`, `crates/snaprkaps-annotate/**`, `crates/snaprkaps-record/**`, `crates/snaprkaps-app/**`, `README.md` | Consumes `snaprkaps_clipboard::copy_text` and existing `Editor` canvas/cropped buffer |
| rec-audio | `crates/snaprkaps-record/src/lib.rs`, `crates/snaprkaps-record/src/model.rs`, `crates/snaprkaps-record/src/audio.rs`, `crates/snaprkaps-record/src/audio_devices.rs`, `crates/snaprkaps-record/src/session.rs`, `crates/snaprkaps-app/src/rec/bar_cmd.rs`, `crates/snaprkaps-app/src/rec/bar_layout.rs`, `crates/snaprkaps-app/src/rec/bar_draw.rs`, `crates/snaprkaps-app/src/rec/bar_proc.rs`, `crates/snaprkaps-app/src/rec/bar_preview_tests.rs`, `crates/snaprkaps-app/src/rec/mod.rs`, `crates/snaprkaps-app/src/rec/controller_cmd.rs`, `crates/snaprkaps-app/src/app/record.rs` | `Cargo.toml`, `crates/snaprkaps-app/src/app.rs`, `crates/snaprkaps-annotate/**`, `crates/snaprkaps-editor/**`, `README.md` | Keeps `AudioConfig` `Copy`; exposes `AudioDeviceSelection`, `set_mic_muted`, `RecordStats.mic_muted/mic_level_milli` |
| docs-writer | `README.md`, `docs/ARCHITECTURE.md`, `CHANGELOG.md` | `crates/**`, `Cargo.toml`, `README.md` frozen benchmark tables | Documents shipped Phase 3 + SNAPR-012 capabilities verified by `check_docs.py` and `check_repo.py` |

## Dependencies

- Commit `fc3f5c4` (`rustybuzz 0.20.1` and `windows 0.62` OCR/audio property features) is already landed on `feat/phase3-screen-recording`.
- Python repo gates (`tasks/check_not_running.py`, `tasks/check_offline.py`, `tasks/check_repo.py`, `tasks/check_phantom.py`, `tasks/check_docs.py`) and `SnaprKaps.exe` not running prior to release DoD.

## Verification Plan

- Automated per-crate tests (`snaprkaps-annotate` Thai shaping GPOS/bounds, `snaprkaps-editor` OCR blank & synthetic image, `snaprkaps-record` audio mute/RMS/device-selection + `live_record`, `snaprkaps-app` recording UI previews), workspace `fmt`, `clippy -D warnings`, `line_limit <= 300`, `cargo build --workspace --release`, offline negative control, and blind `verifier` review producing `VERDICT: ACCEPT`.

## Rollback

- Revert local commits on `feat/phase3-screen-recording` (`git reset --hard 70f8091` or `fc3f5c4`). Branch is never merged to `main` or pushed without explicit owner sign-off.
