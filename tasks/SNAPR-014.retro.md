# SNAPR-014 retro

## What went wrong
- A rename (snapr -> SnaprKaps) shipped with no migration: the old Run entry and process lived on. Caught by
  the owner after a reboot, not by any test. Lesson: a rename is a data migration (registry, folders, mutex,
  process names), and needs its own checklist item.
- Start-with-Windows "Enabled" only checked that the value exists, not where it points. Caught by the
  independent verifier, not by me. Fix: installed copy repoints a dev-build entry; pure rule
  `run_command_is_dev_build` has a test.
- Inserting a `mod` line between `#[cfg(windows)]` and its module silently moved the attribute. Caught by the
  verifier. Proposed gate: a test that every `mod` in `snaprkaps-app/src/main.rs` (except the stub) has
  `#[cfg(windows)]` on the line above.
- `check_not_running.py` fails on the owner's copies from another checkout, though a worktree build uses its
  own `target\`. Proposed: match only exes under this repo's `target\`.

## Left open (nits from the verifier)
- `ask_async` has no single-box guard; a second notice can stack.
- `legacy_proc` reads at most 2048 pids, and waits up to 2 s per process on the UI thread.
- Tray tooltip label is not refreshed after a successful shortcut retry.
- "Old version holds the keys" is said whenever any key failed and `snapr.exe` runs.
- Panic hook appends while the writer thread may rotate.
- Not seen on screen: "(dev)" in the tray tooltip and caption, greyed start-up toggle (unit tests only).
- Owner reboot test (DoD 8) pending.
