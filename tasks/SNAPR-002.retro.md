# SNAPR-002 retrospective (2026-11-23)

Task: thumbnail toast, annotation editor, settings file, auto-save, click-to-capture a window.
Outcome: DoD 8/8 automated checks pass on the final code (`dod-20261123-194910.json`), the
owner's hand test is recorded (`manual-8.json`), CI green. One part of R10 is not met and was
moved to SNAPR-004 by the owner: the gap between pen frames (13.9–35.2 ms against a 6.94 ms
refresh) while each frame's work passes (2.0–3.2 ms).

## What went wrong

| # | What | Real cause | Caught at | Fix |
| --- | --- | --- | --- | --- |
| 1 | snapr exited silently after the first editor stroke in the bench | egui-directx11 0.8 `update_partial` handles only the font atlas and hits `unreachable!` for colour images; release has `panic = "abort"` | bench (every round is checked), not unit tests | canvas as 512-px tiles, whole-texture updates only |
| 2 | Pen check first failed at 14.8 ms, then passed after the timer excluded `Present` | the author narrowed R10 ("no frame over the refresh interval") to frame work without asking the owner | blind verifier round 1 (D1) | owner decided: report both, gap moved to SNAPR-004 with a measurable criterion |
| 3 | The bench could never show a frame gap under 6.94 ms | it sent a pen move every `sleep(8 ms)`, already slower than the refresh, and `sleep` rounds up | investigating D1 | moves paced by the clock at 1 ms; the bench now reports its own input gap |
| 4 | Docs numbers did not match the evidence | docs were written from one bench run; every `run-dod` rewrites `bench.json` | blind verifier round 1 (D2) | docs cite a frozen `bench-docs.json` |
| 5 | Stale claims in docs (exe "about 220 KB", device 205 ms) | numbers carried over from SNAPR-001 and never re-measured; no evidence file | blind verifier round 1 (D3) | re-measured, evidence files added |
| 6 | First CI run failed on `Stroke::new(1.0, ..)` | CI uses stable (rustc 1.100), local was 1.96: a future-incompat warning became an error only on CI | CI | `_f32` suffix |
| 7 | `run-dod` failed (release build "Access is denied", bench refused) | snapr was still running; the author's own check had shown it and was ignored | run-dod | quit from the tray, rerun |
| 8 | Stroke trace line was `{{...}}` (invalid JSON) | `{{{{` inside `concat!` within `format!`; the test only used `contains` | blind verifier (D5) | exact-string test |
| 9 | ~260 MB private memory kept after closing editors | Direct3D 11 frees released resources lazily | author's check of a bench number | `ClearState` + `Flush` when the last window closes (~172 MB) |

## Proposals that turn these into checks (not more rules in a file)

1. **Test:** a workspace test that fails if `set_partial` appears in `crates/snapr-editor` (the
   dependency aborts on it). Cheap, catches a regression the bench would only catch indirectly.
2. **Toolchain pin:** `rust-toolchain.toml` with the same version CI uses, so local clippy and CI
   clippy are the same check. Bump it on purpose.
3. **Docs gate:** `tasks/check_docs.py` in the DoD that reads `bench-docs.json` and checks every
   number in the README's results table (rounded as printed). Turns item "docs match evidence"
   from a manual check into a command.
4. **Bench self-check:** the bench fails if its own input gap is above half the refresh interval,
   so a measurement that cannot meet its criterion is rejected before it is reported.
5. **Preflight for run-dod:** a first DoD step that fails fast when `snapr.exe` is running,
   before the 20-second build and before any input is sent.
6. **Trace format:** parse every trace line with a JSON parser in the bench's tests instead of
   substring checks.

## Template proposals (task-contract kit)

- **Owner decisions inside the contract.** The blind packet excludes the decision log, so an
  owner's ruling that changes a requirement (here R10) must live in the contract, e.g. an
  `amendments:` list with date and text. It was added as a YAML comment this time.
- **Measurement definitions.** A performance requirement should name the exact metric
  (e.g. "frame gap, start to start, with input at ≥ 1000 Hz") in the contract, not only the limit.
- **Frozen evidence for docs.** The template could suggest a `docs_evidence:` file that run-dod
  does not overwrite.

## What went well

- The bench checking every round turned a silent abort into a clear signal within minutes.
- Measuring before deciding: the "input pacing" hypothesis was disproved in one run, and two
  plausible fixes (waitable swap chain, thread priority) were measured and reverted instead of kept.
- The blind verifier found real defects the author had not seen (docs drift, invalid JSON, the
  narrowed R10 reading).
