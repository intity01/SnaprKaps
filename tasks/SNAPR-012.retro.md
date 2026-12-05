# Retrospective — SNAPR-012

## Summary

Delivered Phase 3 Screen Recording closure, `rustybuzz` Thai OpenType shaping (`snaprkaps-annotate`), 100% offline Windows OCR (`snaprkaps-editor`), WASAPI audio device selection + live mic mute/RMS meter (`snaprkaps-record` & `snaprkaps-app`), documentation sync (`README.md`, `docs/ARCHITECTURE.md`, `CHANGELOG.md`), `task-contract` v0.5.0 Spec Kit layer (`init-constitution`, `specify`, `plan`, disjoint `swarm_slices`), and `INK-Q/agy-fast` v0.3.4 security audit + local installation.

## What Failed or Tripped Gates Along the Way

1. **Unquoted/comment placeholder false positives in Spec/Constitution (`tc.py validate`):**
   - **Root Cause:** `tc.py validate` matches `PLACEHOLDER = re.compile(r"<[^<>]+>")`, so literal HTML comments like `<!-- results: ... -->` inside `tasks/CONSTITUTION.md` and `tasks/SNAPR-012.plan.md` triggered placeholder failures.
   - **Fix:** Replaced literal `<!-- results: ... -->` prose mentions with descriptive wording ("frozen benchmark evidence tables").
2. **Contract self-reference in `tc.py check-packet`:**
   - **Root Cause:** Listing plain substrings (`SNAPR-012.log.md`, `secrets/`) in `verification.packet_forbid` caused `check-packet` to flag `tasks/SNAPR-012.yaml` itself inside `diff.patch`.
   - **Fix:** Moved `tasks/SNAPR-012.log.md` and `tasks/SNAPR-012.yaml` into `verification.packet_exclude` (`verifier` reads `tasks/SNAPR-012.yaml` directly).
3. **Mid-flight shared test dependency discovered by `rec-audio`:**
   - **Root Cause:** Adding `audio_devices: AudioDeviceSelection` to `RecordConfig` touched the struct literal in `crates/snaprkaps-record/tests/live_record.rs`, outside `rec-audio`'s initial file list.
   - **Fix:** Coordinator approved adding `crates/snaprkaps-record/tests/live_record.rs` to `rec-audio`'s exclusive slice and updated `tasks/SNAPR-012.yaml` + `tasks/SNAPR-012.plan.md` before `check-scope`.
4. **Old `snapr.exe` process left running (`PID 7020`):**
   - **Root Cause:** `tasks/check_not_running.py` rejects both `snaprkaps.exe` and legacy `snapr.exe` so benchmark/DoD runs do not collide on hotkeys.
   - **Fix:** User quit the process cleanly before final DoD; `check_not_running.py` passed (exit 0).

## Promotions to Rules / Tests / CI Gates

- **Rule promoted into `tasks/CONSTITUTION.md` & `SNAPR-012.yaml`:** Lock shared `Cargo.toml` / `Cargo.lock` dependency additions on the branch *before* spawning parallel `workspace:"share"` swarm workers (`fc3f5c4`).
- **Tests promoted into workspace:**
  - `thai_stacked_tone_mark_shifts_above_upper_vowel` & `complex_thai_phrases_cover_pixels_within_measured_bounds` (`snaprkaps-annotate`)
  - `ocr::tests::{invalid_inputs_return_clear_errors, premultiplies_straight_alpha_only_when_needed, blank_buffer_returns_empty_or_no_pack_error, works_when_called_from_sta_thread, recognizes_rendered_hello_2026}` (`snaprkaps-editor`)
  - `audio::tests::rms_and_muted_silence_work_cleanly` & `audio_devices::tests::*` (`snaprkaps-record`)
  - `bar_draw::tests::setup_device_tag_and_live_mic_mute_button_layout` (`snaprkaps-app`)
