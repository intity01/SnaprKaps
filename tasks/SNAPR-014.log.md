# SNAPR-014 decision log

- 2026-12-14 Root cause of the reboot box: HKCU Run held both `snapr` (old exe) and `SnaprKaps`; the old process
  took the shortcuts first. Different mutex names let both run. Fix at the source (remove the legacy entry), plus a
  notice that names the cause and offers to close only `snapr.exe`.
- Dev channel decided from the exe path (`target\debug|release`), not a build flag, so `cargo run` and the
  release build in `target\` are both dev; only an installed copy registers start-up.
- `StartupState::NotForThisBuild` added instead of reusing `Unavailable`, so Settings shows the reason, not
  "could not read startup status".
- Log writes on its own thread through a channel; the panic hook writes directly (abort follows).
- `request_borderless_access` moved from `startup_win.rs` to `borderless_access.rs` to keep the file under 300 lines.
- Frozen evidence files for SNAPR-003/011 copied from the main checkout so `check_docs.py` passes in the worktree.
- Hand test: the owner pressed Yes on the notice; the log shows 1 `snapr.exe` ended and all shortcuts registered.
- Verifier round 1 (ACCEPT_WITH_FIXES): an installed copy kept a Run entry that pointed at a `target\` build.
  Now the installed copy repoints it at start (registry installs only). Also fixed: `#[cfg(windows)]` placement,
  "(dev)" in the message box caption, Thai button names. Rejected: "Shortcuts tab not opened" (it is the default).
