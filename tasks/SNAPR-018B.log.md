# SNAPR-018B decision log

- 2026-12-16: owner confirmed the contract and three open points: the yellow border stays a button that asks Windows (an app cannot take the permission back, so a switch could not be turned off); pinned apps keep their order with two small arrows before the switch; app names come from the program file, and closed apps are found through Windows' App Paths list (read only).
- 2026-12-16: the Editor tab keeps the four kinds of background (Image, Gradient, Color, Blur) as a segmented choice with the swatches under it; the mock-up shows four plain swatches. Nothing that exists today is dropped, as BUILD.md asks.
- 2026-12-16: sliders and colour swatches on the Editor tab are egui's own controls painted over in the mock-up's look, so keys, dragging, typing a number and the colour pop-up keep working.
- 2026-12-16: on Shortcuts, "Try" stays as a quiet text button at the end of each global row; a key that may be empty gets "None" beside "Press keys" while it is recorded (was a small x). A fold counts its keys to fix in red on its header, open or closed. A duplicate now names the other key on both rows; before, both rows named the same one.
- 2026-12-16: the folder's Change button keeps its folder icon, the same as on Record.
- 2026-12-16: `library_cards.rs` is outside the allowed paths, so its button still says "Open Files settings" although it opens General. Owner to decide.
- 2026-12-16: the workspace build ran out of memory twice (other programs held it), so the DoD was run with CARGO_BUILD_JOBS=1 and debug info off through environment variables; no file changed for it.
- 2026-12-16, after the independent check: leaving Shortcuts now ends recording and trying a key (it used to go on out of sight and hold back saving; older than this task, fixed because the folds already do the same).
- 2026-12-16, kept on purpose: an unpinned app that is closed keeps its row, switched off, until Refresh or the window opens again, so a slip can be taken back (the map says "remove"); the bar picture shows every pinned app, open or not, while the real bar shows open ones only.
