# SNAPR-013 decision log

- 2026-12-07: R4 proving check replaced by tasks/check_changelog.py with a negative-control fixture; the old docs gate did not prove the v0.2 section.
- 2026-12-07: verifier r1 found check_changelog.py and its fixture outside allowed_paths; added them to the contract.
- 2026-12-07: review-queue.{csv,json,md} paths made repo-relative (they held an absolute user path).
- 2026-12-07: R4 reworded: v0.2 lives under [Unreleased] while Cargo.toml is 0.2.0 in development; a dated [0.2.0] heading is added at release.
- 2026-12-07: owner decided to gitignore .verify/ (pre-existing verifier working files, never part of this task); .gitignore added to allowed_paths for that one line.
