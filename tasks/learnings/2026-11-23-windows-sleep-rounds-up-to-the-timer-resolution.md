---
date: 2026-11-23
task: SNAPR-002
tags: [bench, windows, timing]
---

Windows sleep() rounds up to the timer resolution (~15.6 ms by default); synthetic input for frame-timing tests must be paced by the clock (spin until Instant), and the test should report its own input gap

**Why:** an input rate below the display rate makes frame-gap limits impossible to meet
