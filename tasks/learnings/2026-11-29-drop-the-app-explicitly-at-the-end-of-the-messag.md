---
date: 2026-11-29
task: SNAPR-004
tags: [windows, shutdown]
---

Drop the app explicitly at the end of the message loop; relying on a thread-local destructor at process exit made quitting take 1.2 s and end in a fail-fast

**Why:** quit fell to 35 ms with exit code 0
