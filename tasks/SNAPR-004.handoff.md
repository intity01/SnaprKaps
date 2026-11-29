# SNAPR-004 handoff (for agy / Antigravity)

Written 2026-11-29. Repo: `C:\Users\Intity01\Documents\GitHub\snapr`, branch `snapr-004-editor-v2`
(3 commits ahead of `fb9b7d0`, **not pushed**). Contract: `tasks/SNAPR-004.yaml`. Log: `tasks/SNAPR-004.log.md`.

## Done (verified, this session)

- R9 docs: README results tables, `tasks/check_docs.py`, CHANGELOG, `docs/ARCHITECTURE.md`
  (commits `6dcb11a`, `424ad30`, `0cdb719`).
- DoD that passed: `check_not_running`, `cargo fmt --check`, `clippy -D warnings`,
  `cargo test --workspace`, `cargo build --workspace --release`, `check_phantom`, `check_repo`, `check_docs`.

## Not done

1. **Bench**: `cargo run --release -p snapr-bench -- --runs 20 --scenario all --json tasks/SNAPR-004.evidence/bench.json --assert`
   - One run was made while the owner was using the PC: it failed 3 checks (2 editor rounds, bench pen
     input gap 13.65 ms, pen frame gap 15.9 ms) and probably wrote `bench.json` (git shows no change,
     so it is untracked/ignored or identical: not checked). That run is noisy; do not cite it.
     Rerun with nobody touching the PC.
   - Expected, accepted by the owner (log, "R10: owner's decision after the blt fix"): pen-gap check and
     editor-rounds check may still fail. Report the real result; do not change limits to pass.
2. **Overlay A/B**: `python tasks/overlay_ab.py --pairs 5 --assert`
   - It stopped on `git worktree add ... snapr-overlay-ab\old` ("missing but already registered").
     `git worktree prune` may or may not have run; `%TEMP%\snapr-overlay-ab\old` exists now.
     Check `git worktree list`; if `snapr-overlay-ab/old` is listed but broken, run `git worktree prune`
     (only that stale entry) and retry. Do not touch the `.claude/worktrees/*` entries.
   - Last recorded result (`SNAPR-004.evidence/overlay-ab-docs.json`): visible_ok true, composited_ok false
     (10.656 vs 10.377 ms; limit is old + 0.3 ms by the owner's decision).
3. **CI**: `python tasks/check_ci.py` needs a push. Owner said: do not push yet. Ask first.
4. **Owner's hand test** (yaml DoD, second last item): owner only. Do not attest for them.
5. After 1–2, the README table may need a refresh only if `bench-docs.json` is regenerated; then run
   `python tasks/check_docs.py`.

## Rules for running the benches

- They move the real mouse and press keys (`SendInput`) and need the visible desktop. The owner must not
  touch the PC, and other windows must stay out of the way. Not possible in the background or in a VM.
- `python tasks/check_not_running.py` must say OK before starting (no `snapr.exe` running).
- Windows 11, PowerShell. Rust toolchain is pinned by `rust-toolchain.toml`.

## Project rules

- Ask the owner detailed questions before any new task; interview first, contract in `tasks/<ID>.yaml`.
- Evidence over opinion: report what was run and what it printed; mark anything unverified.
- No `unwrap`/panic outside tests; every `.rs` file at most 300 lines; `phantom-kit` folder is read-only.
- Commit messages end with the line `Co-Authored-By: <the model that wrote it> <noreply@anthropic.com>`.
- Never push or open a PR without the owner's yes. Never `--no-verify`.
- Do not send repo contents to outside services beyond what the owner already agreed to.

## Finish

Write `tasks/SNAPR-004.retro.md` (what went wrong, real cause, which layer caught it, what to turn into a
test/CI gate). Candidate already known: `overlay_ab.py` leaves a registered worktree behind when
interrupted (it should `git worktree prune` itself first).
