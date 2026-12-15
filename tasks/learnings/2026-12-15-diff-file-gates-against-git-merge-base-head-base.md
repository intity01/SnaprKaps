---
date: 2026-12-15
task: SNAPR-016
tags: [git, scope]
---

Diff file gates against git merge-base HEAD <base>, not the base tip, when other sessions commit to the base branch.

**Why:** The base tip moves and blames this branch for others' changes
