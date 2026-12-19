# SNAPR-003 Handoff (for Claude Code)

Written `2026-11-30`. Repo: `C:\Users\Intity01\Documents\GitHub\snapr`, branch `snapr-003-setup-settings`,
HEAD `f6ea379` (6 commits ahead of tag `snapr-004-done` / `d34be82`, **NOT pushed**).

- **Contract:** `tasks/SNAPR-003.yaml`
- **Interview / Decisions:** `tasks/SNAPR-003.interview.md` (rounds 1–6)
- **WGC Spike:** `tasks/SNAPR-003.spike-wgc.md`
- **Design Tokens:** `tasks/SNAPR-005.tokens.json` (A2 palette: `#7AA7FF` accent on graphite)
- **Learnings:** `tasks/learnings/` (includes D3D11 lazy cleanup, flip-vs-blt present stall, `SendInput` WinSta0 rule)

---

## Commits on `snapr-003-setup-settings` (since `snapr-004-done`)

- `70036be` `chore(tasks): SNAPR-003 contract setup, A2 tokens, and check_offline gate`
- `d9fbcec` `feat(settings): SNAPR-003 schema, shortcut rules, comment-preserving writer, startup logic`
- `0011b12` `feat(snapr-003): checkpoint 1 — setup wizard, settings window, shortcut manager, startup, update button`
- `c4c7cd5` `feat(snapr-003): checkpoint 2 — mode bar, WGC app capture, pinned apps, overlay A/B`
- `20c36b5` `fix(bench): detect SendInput UIPI block fast and isolate settings in overlay_ab.py`
- `f6ea379` `perf(overlay): cache offscreen Mode Bar bitmaps, warm DirectWrite at startup, and share font factory`

---

## Done & Verified (Checkpoints 1 & 2)

### Checkpoint 1 (`R1`, `R2`, `R3*`, `R4`, `R5`, `R13`)

- **`crates/snapr-settings/`** (`#![forbid(unsafe_code)]`):
  - `schema.rs`: 45-key `SCHEMA_KEYS` (`hotkey*`, `palette`, `width`, `autosave*`, `pinned_apps`, `bar_keys.*`, `editor_keys.*`, `frame.*`), `BarShortcuts`, `EditorShortcuts`, `FrameSettings`, `FrameBg`, `FrameAspect`, 7 procedural `GRADIENT_PRESETS` (default `slate_dusk`).
  - `shortcut_rules.rs`, `writer.rs`, `writer_tests.rs`, `startup.rs`: shortcut validation (Windows-reserved keys, single-key allowlist, scope conflict checks), comment-preserving `toml_edit` writer + temp-rename + fingerprint conflict detection (`ExternalChange`), and startup strategy selection (Inno `HKCU\...\Run` `"snapr"` vs MSIX `StartupTask` `"snaprStartup"`).
- **`crates/snapr-app/`**:
  - `startup_win.rs`, `hotkey.rs` (atomic `rebind_all`, `probe_hotkey`, temporary `[Try]` mode), `tray.rs`, `prefs_rpc.rs`, `app/actions.rs` (`begin_fullscreen`, `begin_repeat`, `open_last_in_editor`).
- **`crates/snapr-editor/`**:
  - Lazy Setup Wizard (4 steps: `setup_ui.rs`) + 6-tab Settings window (`prefs_win.rs`, `prefs_ui.rs`, `prefs_tabs.rs`, `prefs_widgets.rs`, `prefs_keys.rs`, `prefs_key_state.rs`, `prefs_slots.rs`, `prefs_bridge.rs`, `dialogs.rs`, `frame_preview.rs`, `tokens.rs`) + D3D11 `all_closed` cleanup (`runner.rs`).
- **Carry-over from Checkpoint 1 (`*R3`/`R4`):**
  - `settings.editor_keys` is parsed, edited, validated, and saved in `settings.toml`, **but not yet wired into `snapr_editor::Config` or editor window key dispatch** (`crates/snapr-editor/src/lib.rs`, `ui.rs`, `nav.rs`, `keys.rs`). Wire this in Checkpoint 3.

### Checkpoint 2 (`R6`, `R7`, `R8`, `R12`)

- **`crates/snapr-core/`** (`#![forbid(unsafe_code)]`): `CaptureMode` (`selection.rs`), `apps_list::group_and_order` (`apps_list.rs`), pure Mode Bar layout/hit-test/overflow/DPI (`bar.rs`, `bar_items.rs`, `bar_tests.rs`).
- **`crates/snapr-capture/`**: z-order top-level window enumeration (`apps.rs`), off-critical-path HICON→BGRA extraction (`icons.rs`), per-window WGC capture (`window_capture.rs`).
- **`crates/snapr-overlay/`**: Direct2D/DirectWrite Mode Bar (`bar_draw.rs`, `bar_res.rs` using `DWRITE_FACTORY_TYPE_SHARED` + incremental `icons` map with `icons_gen` & `has_icon`), 2-slot offscreen `ID2D1Bitmap1` cache + startup glyph/shader warmup (`bar_cache.rs`, `bar_cache_tests.rs`), `render.rs` (blits cached bar bitmap in `ALIASED` pass), `window.rs` (physical-key `VK` + `OverBar` cursor).
- **`crates/snapr-app/`**: Mode Bar flow & keyboard/right-click handling (`app/bar_flow.rs`), async icon loading & WGC app capture + toast notices on failure (`app/app_capture.rs`), cached `thai_ui()` (`host.rs`), startup `initial_bar` warmup & cache (`app.rs`), toast notice support (`toast.rs`, `toast_draw.rs`), `bar_in_first_frame` trace (`trace.rs`).
- **`crates/snapr-bench/` & `tasks/overlay_ab.py`**: `SendInput` UIPI block fast-fail (`input.rs`, `run.rs`), `bar_in_first_frame` reporting (`report.rs`, `snapr.rs`), and `overlay_ab.py --base --out` (isolates settings when `--base != f15969b`).

### Verified Checks at `f6ea379`

- `cargo fmt --all -- --check` — PASS
- `cargo clippy --workspace --all-targets -- -D warnings` — PASS
- `cargo test --workspace` (incl. `line_limit <= 300`, `bar_cache_tests`) — PASS
- `cargo build --workspace --release` — PASS
- `python tasks/check_offline.py` — PASS (`OK: snapr-app dependency tree has no network crates or Windows networking features`)
- `python C:\Users\Intity01\.agents\skills\task-contract\scripts\tc.py check-scope tasks/SNAPR-003.yaml --base snapr-004-done` — PASS (`73 file(s) changed, 0 out of scope`)
- `python tasks/check_not_running.py` — PASS
- **Desktop `R12` A/B (`tasks/SNAPR-003.evidence/overlay-ab.json`, 5 pairs × 20 runs, `--base snapr-004-done`):**
  - `key_to_visible_median_ms`: `snapr-004-done 4.544 ms` vs `now 4.602 ms` (`+0.058 ms <= +0.3 ms` — **PASS**)
  - `internal_overlay_median_ms`: `snapr-004-done 13.040 ms` vs `now 12.343 ms` (`-0.697 ms <= +0.3 ms` — **PASS**)
  - `bar_in_first_frame`: `True` across all 5 pairs (**PASS**)
  - `max_frame_ms`: `1.677–2.249 ms` across all 5 pairs (`<= 6.944 ms` — **PASS**)
  - `idle_working_set_mb`: `2.957–3.027 MB` (`<= 15 MB` — **PASS**)
  - `idle_private_mb`: `132.047–134.875 MB` (vs `snapr-004-done` `128.809–133.473 MB`) — **watch for `R11` (`<= 130 MB`)**.

---

## Not Done — Checkpoint 3 (`R9`, `R10`, `R11`, `R14`, `R15`, `R16`) & Closeout

1. **Optional owner Checkpoint 2 hand-test**
   - Ask the owner whether they want to hand-test Checkpoint 2 (Mode Bar, `1/2/3`, `4–9` on TH/EN keyboard, monitor buttons, occluded/multi-window/minimized Brave capture, pinned apps, Borderless request) before or together with Checkpoint 3.

2. **Wire `EditorShortcuts` into `snapr-editor` (`R3` / `R4` carry-over)**
   - Add `pub editor_keys: EditorShortcuts` to `snapr_editor::Config` (`crates/snapr-editor/src/lib.rs`, default `EditorShortcuts::default()`).
   - Pass `settings.editor_keys.clone()` in `crates/snapr-app/src/config.rs::editor_config(...)` so `Editors::update_config(...)` applies live key changes immediately.
   - Update editor input dispatch (`crates/snapr-editor/src/ui.rs`, `nav.rs`, `keys.rs`) to match against `config.editor_keys` instead of hardcoded shortcuts.

3. **`R9`: Recordly-style Frame Renderer (`crates/snapr-annotate`, `#![forbid(unsafe_code)]`)**
   - Define a serializable frame style struct decoupled from still images (so `SNAPR-008` video can reuse it later) aligned with `snapr_settings::{FrameSettings, FrameBg, FrameAspect, GRADIENT_PRESETS}`.
   - Implement CPU RGBA/BGRA frame compositing tested without windows:
     - **Backgrounds:** solid color, 7 procedural gradients (`GRADIENT_PRESETS`, zero asset files, zero AGPL Recordly code/assets), user image (cover/fill without stretch; if missing/unreadable fall back to default gradient `slate_dusk` and surface a once-per-path warning), blurred captured image (ensure `1920×1080` render stays well within `R11 <= 60 ms`).
     - **Geometry & effects:** configurable padding (default `64 px`), rounded corners on inner screenshot (`12 px`), soft drop shadow, aspect ratios (`auto`, `16:9`, `1:1`, `4:3` — expand background evenly, never crop or stretch capture), optional fake macOS-like window bar (3 dots).
   - Add windowless unit tests checking exact output dimensions and pixel values across every option + missing-image fallback.

4. **`R10`: Frame in Live Usage (Capture, Toast, Auto-save, Editor Panel)**
   - When `settings.frame.enabled` is true, apply the default frame **before** placing into clipboard across ALL capture paths:
     - `app.rs::finish` (Region / Window drag / Monitor / Full screen)
     - `app/app_capture.rs::capture_app_window` (Mode Bar app buttons)
     - `app/actions.rs::capture_direct` (Fullscreen & Repeat global hotkeys)
   - Ensure thumbnail toast and auto-save write the same framed image as the clipboard.
   - **Keep editor input UNFRAMED:** store raw unframed image in `App::last_image` / toast click payload so opening from toast OR `open_last_in_editor` opens the raw capture in `snapr-editor`.
   - Add a **Frame panel** in the editor window (toggle on/off + all `R9` controls + live preview; changes affect that window only). Shapes draw on the raw image, not the frame; frame is applied at Copy / Save / `_edited.png` auto-save.
   - Update `crates/snapr-editor/src/frame_preview.rs` (if beneficial) to render a code-drawn synthetic sample via `R9` rather than duplicating gradient logic — never capturing the real screen.

5. **`R11` & `R16`: Benchmark Expansion, `idle_private_mb <= 130 MB`, Robustness**
   - Expand `crates/snapr-bench` (`--runs 20 --scenario all --json tasks/SNAPR-003.evidence/bench.json --assert`) to cover all `R11` requirements:
     - Preserve all `002`/`004` capture & editor targets (`hotkey→overlay <= 50 ms`, unframed `release→clipboard <= 30 ms`, `release→toast <= 50 ms`, editor first frame `<= 150 ms`, pen frame gap `<= 1.5 × refresh`).
     - Framed `1920×1080` capture `release→clipboard <= 60 ms` (both default gradient AND blurred background).
     - Mode Bar occluded `1280×800` test-window app-button `click→clipboard <= 150 ms` (measured from click input to clipboard update, both frame off and frame on).
     - Tray → Settings window first frame `<= 300 ms` both cold (first open) and warm (subsequent open); `settings_first_frame_ms` is already emitted by `Trace`.
     - Memory: idle working set `<= 15 MB` AND **`idle_private_mb <= 130 MB`** before opening editor/settings; working set `<= 15 MB` after closing all editor/settings windows.
   - **Trim `idle_private_mb` to `<= 130 MB`:** `overlay-ab.json` showed `132.0–134.9 MB` (and warmup in `App::new()` keeps D2D/DWrite + static bar target resident). Check D3D11/D2D context flush / temporary `tmp` bitmap drop / DirectWrite/process footprint before `trim_memory()` so idle private commit reliably clears `<= 130 MB` across runs.
   - Audit `R16` robustness: non-silent warning + retryable on settings/setup/editor device/window failure; every WGC app-capture failure ends in toast without touching clipboard; zero `unwrap()`/`panic!()` outside tests.

6. **`R15`: Documentation & DoD Gates**
   - Freeze verified bench results into `tasks/SNAPR-003.evidence/bench-docs.json`.
   - Update `README.md`, `CHANGELOG.md`, `docs/ARCHITECTURE.md` (covering setup, settings, shortcut manager, mode bar, app/monitor capture, Recordly frame, Inno/Store Start with Windows, runtime settings path, lazy egui settings, comment-preserving writer, D2D Mode Bar, per-window WGC, CPU frame renderer).
   - Run all DoD checks:
     - `python tasks/check_not_running.py`
     - `cargo fmt --all -- --check`
     - `cargo clippy --workspace --all-targets -- -D warnings`
     - `cargo test --workspace`
     - `cargo build --workspace --release`
     - `python tasks/check_repo.py`
     - `python tasks/check_phantom.py`
     - `python tasks/check_offline.py` + negative control `python tasks/check_offline.py --tree-file tasks/fixtures/offline-tree-with-ureq.txt`
     - `cargo run --release -p snapr-bench -- --runs 20 --scenario all --json tasks/SNAPR-003.evidence/bench.json --assert`
     - `python tasks/overlay_ab.py --base snapr-004-done --out tasks/SNAPR-003.evidence/overlay-ab.json --pairs 5 --assert`
     - `python tasks/check_docs.py --evidence tasks/SNAPR-003.evidence/bench-docs.json`
     - `python C:\Users\Intity01\.agents\skills\task-contract\scripts\tc.py check-scope tasks/SNAPR-003.yaml --base snapr-004-done`

7. **Closeout**
   - Write `tasks/SNAPR-003.log.md` (decision log).
   - Owner Inno hand-test (with screenshot/video if desired). Note: Store/MSIX sideload check is explicitly split/deferred in `tasks/SNAPR-003.yaml` (`constraints`) until `SNAPR-006` MSIX packaging is ready.
   - Run blind independent verifier (`tasks/SNAPR-003.yaml` section 7; `tasks/SNAPR-003.handoff.md` and `tasks/SNAPR-003.log.md` are listed in `packet_exclude`).
   - Ask owner approval before `git push` + `python tasks/check_ci.py`, then write `tasks/SNAPR-003.retro.md`.

---

## Hard Rules, Pitfalls & Bench Operating Notes

- **300-line Rust limit** (`crates/snapr-core/tests/line_limit.rs`): EVERY `.rs` file in `crates/` must stay `<= 300` lines. Watch tight files:
  - `crates/snapr-app/src/app.rs` (`280` lines)
  - `crates/snapr-app/src/app/bar_flow.rs` (`283` lines)
  - `crates/snapr-editor/src/prefs_win.rs` (`266` lines)
  - `crates/snapr-editor/src/prefs_ui.rs` (`269` lines)
- **Safety & crate constraints:** No `unwrap()` / `panic!()` outside `#[cfg(test)]`; keep `#![forbid(unsafe_code)]` in `snapr-annotate`, `snapr-core`, `snapr-settings`; do not touch `C:/Users/Intity01/Desktop/phantom-kit`; do not modify SNAPR-006 installer/MSIX/updater files; keep `snapr-app` 100% offline (`check_offline.py`).
- **Design & IP:** Use `tasks/SNAPR-005.tokens.json` (A2 `#7AA7FF` on graphite; never `#0078D4`, purple-blue gradients, neon, or sweet pastel); Recordly is AGPL-3.0 — borrow ideas only, zero copied code or assets.
- **Worktrees:** Active temp baseline worktree is `C:/Users/Intity01/AppData/Local/Temp/snapr-overlay-ab/old`. Never touch `.claude/worktrees/*`.
- **Running `SendInput` benchmarks (`snapr-bench`, `overlay_ab.py`):**
  - Must run on an unlocked, interactive desktop (`WinSta0\Default`), never in a sandboxed/background shell.
  - Run `python tasks/check_not_running.py` first (`snapr.exe` must NOT be running).
  - If `SendInput` fails with `"SendInput blocked (ERROR_ACCESS_DENIED / UIPI ...)"`, close **Roblox**, **Task Manager**, and **AnyDesk** (or focus/run from an elevated PowerShell) and do not touch mouse/keyboard while running.
- **Git hygiene:** Never `git push`, open PRs, or merge to `main` without explicit owner approval. Never `--no-verify`. End commit messages with `Co-Authored-By: <model> <noreply@anthropic.com>`.
