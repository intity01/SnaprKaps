---
date: 2026-12-18
task: SNAPR-019
tags: [worktree, dod, evidence]
---

check_docs.py fails in a fresh git worktree: the benchmark evidence JSON it compares (tasks/SNAPR-003.evidence/*.json, tasks/SNAPR-011.evidence/bench.json) is git-ignored; copy them from the main checkout before the DoD

**Why:** otherwise the docs check fails for reasons unrelated to the change
