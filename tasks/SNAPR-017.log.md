# SNAPR-017 decision log

- 2026-12-15: owner confirmed the draft ("Confirm SNAPR-017"). Branch fix/snapr-017-settings from fix/v0.2-health @ 1215898 with design/snapr-016-glass merged in.
- 2026-12-15: English UI by switch (owner picked 'สวิตช์เป็นอังกฤษ' over stripping 423 Thai lines in 63 files): host_ui::thai_ui and place::thai_ui return false; R5 amended; strip of dead Thai strings is a follow-up.
- Settings gain a [record] table (clips_folder, notice_click, countdown 0/3/5, system_audio, mic); old files read as defaults. Size and fps stay in record_picks.txt (the bar edits them too) and the Record tab edits that file; the recorder has ONE output size for MP4 and GIF, so the tab shows one "Size" row instead of the mock's separate MP4/GIF sizes.
- Clips default to Videos\SnaprKaps (not the screenshots auto-save folder); the Library scans both folders so clips stay visible; trash picks the matching root.
- Countdown length is a process-wide atomic set by the app at start and on every settings save (avoids growing rec/mod.rs past 300 lines). Scope widened to app.rs, prefs_rpc.rs, rec/countdown*.rs, rec/mod.rs for this.
- Scope widened again: rec/picks.rs (R3, size and fps picks), hotkey.rs (R4 names the two shortcut messages that live there), editor/fields.rs (R2's one-control-per-key test lives there).
- The notice after saving a screenshot now follows "Clicking the notice" too (R4), so by default it opens the picture instead of showing it in Explorer.
- Mica uses DwmEnableBlurBehindWindow with an empty region for per-pixel alpha: no new Cargo feature (Cargo.toml is forbidden). Windows replaces Mica with a solid colour itself when transparency is off.
- Offscreen pictures of every tab (ignored test settings_pictures) showed what unit tests missed: the 9% plate vanished under linear blending, so plate and hover are solid colours.
- Mica checked on a real window (temporary test, removed): title bar and body share one colour; the body takes a faint tint from the wallpaper at 86% fill, as in the tokens.
- Deviation: the window keeps Windows 11's own corner radius (8), not 14. 14 would need a custom frame, which loses the native caption buttons and snap layouts.
- The Record tab has the direction's live preview (size, frame rate, countdown). The mini bar in it was left out: the glass bar is SNAPR-018.
- Cleanup (/ai-code-cleanup): no dead code or unused dependency; merged three duplicates this task had made (folder row, numbered choices, on/off keys). Older duplicates (window paint loops, Thai strings) left for their own task.
