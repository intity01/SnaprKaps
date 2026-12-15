# SNAPR-017 decision log

- 2026-12-15: owner confirmed the draft ("Confirm SNAPR-017"). Branch fix/snapr-017-settings from fix/v0.2-health @ 1215898 with design/snapr-016-glass merged in.
- 2026-12-15: English UI by switch (owner picked 'สวิตช์เป็นอังกฤษ' over stripping 423 Thai lines in 63 files): host_ui::thai_ui and place::thai_ui return false; R5 amended; strip of dead Thai strings is a follow-up.
- Settings gain a [record] table (clips_folder, notice_click, countdown 0/3/5, system_audio, mic); old files read as defaults. Size and fps stay in record_picks.txt (the bar edits them too) and the Record tab edits that file; the recorder has ONE output size for MP4 and GIF, so the tab shows one "Size" row instead of the mock's separate MP4/GIF sizes.
- Clips default to Videos\SnaprKaps (not the screenshots auto-save folder); the Library scans both folders so clips stay visible; trash picks the matching root.
- Countdown length is a process-wide atomic set by the app at start and on every settings save (avoids growing rec/mod.rs past 300 lines). Scope widened to app.rs, prefs_rpc.rs, rec/countdown*.rs, rec/mod.rs for this.
