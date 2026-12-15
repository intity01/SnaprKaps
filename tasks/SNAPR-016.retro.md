# SNAPR-016 retro: glass and settings mock-ups

Result: three rounds, owner picked "Dusk & Frost" (refined) on 2026-12-15. Direction contract, tokens and
the SNAPR-017 draft are committed; no Rust code changed.

## What went wrong, why, where it was caught, fix

| What | Root cause | Caught by | Fix |
| --- | --- | --- | --- |
| Round 1 rejected: too much text, Thai, sidebar/search settings | Interview did not ask about text density, UI language or a reference picture | Owner verdict | Ask those three before round 1 (proposed as interview questions below) |
| Negative control "NOT caught" though its reasons said "contrast …" | tc.py matches the reason as an exact element of `reasons`, not a substring | First probe run | Check script prepends category tags ("contrast", "wording") |
| Bad fixture also failed on 404 logo loads | Fixture in tasks/fixtures used relative paths; new img sources resolved against it | Reading the control output line by line | `<base href>` in the fixture; fixture lang set to en |
| Settings rows clipped by the window | Fixed window height; content grew in round 2 | Pane JS: scrollHeight > clientHeight | Taller window and stage; worth a probe rule (below) |
| Files gate failed on a code file this branch never touched | Compared with the base tip, which another session moved | Gate output named bar_win.rs | Compare with `git merge-base HEAD base` |
| 390 px headless screenshot looked broken | Edge headless has a minimum window width | Checked in the pane at 375 | Mobile checks in the pane, not headless |

## Promote to rules, not prose

- Probe rule: fail when any `.content`/window body has scrollHeight > clientHeight + 2 (clipping).
- check-scope and file gates: always diff from the merge-base when the base is a shared branch
  (template update for tc.py `check-scope --base`).
- Interview template for design work: add "UI language", "words or icons on floating bars" and
  "send a reference picture" to round 1.

## Cost

Three rounds instead of one; round 2 and 3 were small because the canvas generator, probe and
contrast checks carried over unchanged.
