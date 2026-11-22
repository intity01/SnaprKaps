# SNAPR-001 retrospective

## What went wrong, why, where it was caught, and the fix

| # | What failed | Root cause | Caught by | Fix |
| --- | --- | --- | --- | --- |
| 1 | Overlay took 76–91 ms (target 50) | Overlay shown only after Windows.Graphics.Capture started (~85 ms) | First `snapr-bench` run | Exclude overlay from capture, show it first |
| 2 | First capture after launch took 114 ms | Swap chain and Direct2D built on the first hotkey | Raw trace lines (median hid it) | Build the renderer at startup |
| 3 | Frame-time check failed (7.15 > 6.94 ms) for the wrong reason | Metric timed `Present(1)`, which always waits one vblank | Benchmark check + reading the number | Measure drawing work only |
| 4 | UI froze for ~85 ms if a drag started early | `finish()` blocked the UI thread on the capture | Reading the trace (`overlay_to_frozen_ms`) | Frames post `WM_FRAMES`; UI polls |
| 5 | DoD bench run: 20/20 rounds timed out waiting for the clipboard | Unknown; did not reproduce in 4 later runs (direct, via Python, via `cargo run`, via `tc.py`) | `run-dod` | Bench now says which step failed and flags uncopied captures; not root-caused |
| 6 | Watchdog missing: overlay could stay up unfocused forever | Async path had no timeout; a failed `TryGetNextFrame` was swallowed | Independent verifier (round 1) | 1.5 s `WM_TIMER` watchdog; errors propagate |
| 7 | Canvas could contain stale GPU memory; sessions leaked on error; clear waited a vblank before the copy | Edge cases not considered | Independent verifier | Always clear; build job before sessions; reset after copy |
| 8 | Idle private memory ~126 MB was invisible | Contract metric was working set, which snapr trims | Adding a commit metric after the verifier questioned the working-set number | Report both; owner to decide the trade-off |
| 9 | Docs quoted older 5-run numbers | Docs written before the final 20-run evidence | Independent verifier | Docs updated from the evidence files |

## Turn into rules (not prose)

- **Benchmark both memory numbers and gate on private commit too.** Add an
  `idle private commit` check to `snapr-bench --assert` once the owner picks a limit
  (template update: a memory requirement should name the metric, e.g. "private commit").
- **Docs numbers come from evidence.** A test (or a `check_repo.py` rule) could compare the README
  table with the newest `bench.json`; cheaper alternative: generate the table from `bench.json`.
- **Bench logs every failing step** (done) so a flake like #5 is diagnosable next time.
- **Contract template:** add "every async path has a timeout" to the default constraints for
  UI-on-top-of-screen tasks; it was found by review, not by a check.
- **Contract template:** say which build cache state the DoD runs in; R5 "builds" was proven only
  by a cached no-op build. CI on a clean runner closes this once pushed.

## Still open

- R8/R9 hand test by the owner (multi-monitor, Esc, plug/unplug), R11 CI (needs approval to push).
- Owner decisions: default hotkey (AltGr+S conflict), idle memory trade-off, PNG wording in R2.
