# SNAPR-004 retrospective (2026-11-29)

Task: editor v2 (zoom/pan, labelled toolbar, select with any tool, Save PNG/JPG/PDF/WebP with
close + toast), plus the pen-gap (R10), overlay A/B (R12) and check-automation (R13) items.

## Outcome

- Local checks pass on the final code, with full logs in `tasks/SNAPR-004.evidence/check-*.log`:
  fmt, clippy `-D warnings`, `cargo test --workspace`, release build, `check_repo`,
  `check_phantom`, `check_docs`, `tc.py validate` and `check-scope`.
- Clean run on the real desktop, 2026-11-29 (`bench-docs.json`): capture 0 of 20 failed, editor
  0 of 20 failed, auto-save 20 of 20 files, pen input gap 2.07 ms. One bench check still fails:
  longest pen frame gap 14.5 ms (2 of 20 strokes). The owner accepted this on 2026-11-24 (R10).
- Overlay A/B (`overlay-ab-docs.json`): visible +0.345 ms, composited +0.483 ms against
  SNAPR-001, over the +0.3 ms margin. The owner accepted the variance on 2026-11-29 (R12).
- Blind verifier round 1 (`verifier-r1.md`): REJECT. Four real defects in `snapr-editor` and
  missing saved logs, all fixed (below).
- Blind verifier round 2 (`verifier-r2.md`, 367 s, `manual-verifier-r2.json`): **VERDICT: ACCEPT**
  on commit `2b3c35e`, with 0 blockers, 0 should-fix, and 4 minor nits noted for follow-up
  (`commit_text` before Save/Copy button click in `toolbar.rs`, `Style` row overflow for 12–16
  colors below 488 pt, `win::forget` on `View::open` error, `max.0` guard and `ARCHITECTURE.md`
  crate table summary).
- Still open and owner-only: DoD CI (needs a push, not approved) and the hand test
  (`SNAPR-004.handtest.md`). Nothing was pushed.

## What went wrong

| # | What | Real cause | Caught at | Fix |
| --- | --- | --- | --- | --- |
| 1 | `pen_stall` counted move/resize drags as strokes | since R4 a press on a shape grabs it | author, reading the numbers | strokes start on empty rows; drags timed apart |
| 2 | Moving a shape took 17–25 ms per frame | whole canvas rendered and uploaded again | pen_stall | repaint only the changed area |
| 3 | snapr took 1.2 s to quit and ended in a fail-fast | app dropped by a thread-local destructor at exit | A/B run stopped at pair 2 | drop it at the end of `host::run` |
| 4 | Overlay ~1 ms slower than SNAPR-001 | previous toast hidden before the overlay was shown | A/B, then a temporary print | hide it after |
| 5 | 21–35 ms `Present` stalls in a real drag | DWM switched the flip-model window between composition and overlay planes (ETW) | pen_stall `--real` | blt swap chain; 1-refresh skips remain in the bench |
| 6 | `overlay_ab.py` died on a stale worktree | `git worktree add` on a registered but missing folder | the first A/B attempt | script checks and cleans only its own worktree |
| 7 | Bench said "overlay never appeared" 60 times | run from a sandboxed shell on another desktop (`exebox-*`), so input never reached the real one | the bench itself | owner ran it on the real desktop |
| 8 | Toolbar groups in the wrong order | `bar.rs` listed History before Style; R3 says Style first | blind verifier r1 | order fixed, test added |
| 9 | Toolbar width assumed 8 palette colours | the settings allow 1–16 | blind verifier r1 | width from the real count, test added |
| 10 | Window leaked if the swap chain or renderer failed | `View::open` returned with the HWND alive | blind verifier r1 | `DestroyWindow` before returning |
| 11 | `clamp` could panic on a tiny high-DPI work area | min above max | blind verifier r1 | bounds capped, test added |
| 12 | README Editor section still described SNAPR-002 | docs were refreshed for tables only | author, before the packet | section rewritten for R9 |
| 13 | Verifier could not see that fmt/clippy/test ran | results were never saved as evidence | blind verifier r1 | `check-*.log` saved |
| 14 | Owner rulings (R10, R12) not visible to a blind verifier | they lived only in the excluded decision log | blind verifier r1 | written into the contract; handoff file excluded |

## Proposals that turn these into checks

1. Test (done): `groups_follow_r3_order` and `custom_palette_width_scales_with_color_count` in
   `bar.rs`; `tiny_high_dpi_work_area_does_not_panic` in `place.rs`.
2. Run `tc.py run-dod` (or a script) so every automated DoD item saves its log; a verifier
   cannot trust a pass it cannot read.
3. Make the bench refuse to run off the interactive desktop (check the input desktop name) and
   say so, instead of printing "overlay never appeared" 60 times.
4. `check_docs.py` could also assert that each requirement's key words (zoom, Save formats,
   handles) appear in the README sections R9 names.

## Template proposals (task-contract kit)

- An `amendments:` list in the contract for owner rulings, with date and text, because a blind
  packet leaves the decision log out.
- `tc.py diff` should leave `*.handoff.md` out by default.

## What went well

- The bench checking every round, and its own input gap, rejected a noisy run.
- The ETW trace turned a guess about the stall into a proven cause before any fix.
- The blind verifier found four real defects the author's own checks had missed.
