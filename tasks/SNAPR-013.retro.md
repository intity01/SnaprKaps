# SNAPR-013 retrospective — v0.2 craft-ui closure

Result: DoD 10/10 PASS (dod-20261207-004611), blind verifier ACCEPT on round 3 of 3. Commits 324d23e, 6514f78, 859267b on feat/v0.2-craft-ui (not pushed).

## What failed, why, where it was caught, fix

| # | What failed | Root cause | Caught by | Fix |
|---|---|---|---|---|
| 1 | R4 was "proved" by the docs gate, which never looked at a v0.2 section | Contract author mapped R4 to an existing check without asking what it tests | Author self-review after the first DoD run | `tasks/check_changelog.py` + negative-control fixture; CHANGELOG then failed until v0.2 was written |
| 2 | New check script and fixture outside `allowed_paths` | Scope written before the R4 fix added files | Verifier r1 | Added both paths to the contract |
| 3 | Absolute user paths in `docs/store-showcase/review-queue.*` | Queue generator writes absolute paths | Verifier r1 | Made repo-relative |
| 4 | `.verify/` (old verifier output) showed up in the task diff | Untracked working folder never ignored | Verifier r2 | Owner chose to gitignore `.verify/` |
| 5 | `live_record` test timed out 3 times, DoD FAIL | Live WGC screen-recording test needs an active display; owner was on Remote Control (cause not proven) | `run-dod` + kill switch (same failure 3x) | Stopped, re-ran with owner at the screen: PASS |
| 6 | Verifier r1/r2 said ACCEPT_WITH_FIXES while all R passed | Prompt did not separate blocking from advisory findings | Author on reading r2 | r3 prompt required BLOCKING vs ADVISORY |

## Promote to rule (not prose)

- **test:** mark `records_live_wgc_monitor_region_to_mp4_and_gif` `#[ignore]` with a reason, or skip it when no interactive desktop is present, and run it in a separate DoD item that states "owner at screen". A flaky required gate wastes verifier rounds.
- **template_update:** task-contract verifier prompt should always ask for BLOCKING vs ADVISORY and reserve ACCEPT_WITH_FIXES for blocking findings.
- **ci_gate:** the R5 store-asset check runs a script outside the repo; vendor `verify_store_assets.py` into `tools/` (or drop the check) so anyone can rerun it, and add a negative control.
- **template_update:** add `.verify/` style working folders to the project ignore list when the independent-verifier skill is first used.

## Still open (owner's call)

- `docs/store-showcase/**` is not committed; the Figma file key in the review-queue files should go if the docs become public; source PNGs not checked for personal content.
- R6 rests on the owner's chat confirmation, no screenshot.
