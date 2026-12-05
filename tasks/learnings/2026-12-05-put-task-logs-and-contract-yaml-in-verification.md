---
date: 2026-12-05
task: SNAPR-012
tags: [task-contract, verification]
---

Put task logs and contract YAML in verification.packet_exclude when running tc.py check-packet against diff.patch

**Why:** Prevents contract metadata strings from triggering packet_forbid self-matches
