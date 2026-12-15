# SNAPR-015 decision log

- 2026-12-14 Root cause of most MP4 stutter: WGC's default `MinUpdateInterval` (~16.7 ms) made capture deliver
  every third refresh of the 144 Hz screen (48 Hz). That gives 1 - 48/60 = 20% duplicates at 60 fps and the
  6/3 tick pattern. Fix: `SetMinUpdateInterval(1 ms)`. Proven with a new paint-counter strip in the luma clock
  (`source_hz` = 143.7 while capture gave 48 Hz).
- Frames are drained in the `FrameArrived` handler into a 3-frame store with their `SystemRelativeTime`; the
  writer takes the frame drawn nearest each grid slot, read 8 ms after the slot starts (`LOOKAHEAD_NS`).
- Time stamps come from a fixed grid (`FrameClock`): pts = slot x frame time, never a frame counter; slots
  the loop was too slow for are dropped and counted (`RecordOutput.dropped_frames`).
- Audio uses the same `ActiveTime` clock as video, so pauses are removed from both the same way (R3).
- Encoding stays on the capture thread. With the capture fixes CPU is within budget (MP4 60: 59.6 vs 55.1 + 15),
  so a second thread was not worth the extra copies; revisit if 4K or 120 fps is added.
- GIF: delays rounded on the running total (`gif_delay_cs`), area-average downscale (`AreaScaler`), palette
  entries are the true average of the colours they cover (the old 5-bit bucket centres rounded greys to
  steps of 8, which was visible banding and also broke the GIF gauge). PSNR 28.2 -> 41.1 dB, size 114.2 -> 112.8 KB.
- Gauge changes after the baseline: a bottom paint-counter strip and `source_hz`; the clock crop now skips the
  bottom quarter. The contract assumption "Edge rAF = 144 Hz" held; the 48 Hz limit was in WGC.
- Size setting (R5): a cycling button on the bar (Auto / 1080p / 720p / Full). Auto MP4 asks Media Foundation
  for a hardware H.264 encoder (`MFTEnumEx` HARDWARE); the encoder really used is read back from the sink
  writer (`GetTransformForStream` + `MFT_ENUM_HARDWARE_URL_Attribute`) and logged.
- Persistence deviation: the contract says settings.toml. The bar's picks are kept in a new
  `record_picks.txt` next to it instead, like the existing `record_devices.txt`: they are remembered state
  changed on the bar, not settings with a control in the settings window, and writing settings.toml from the
  recorder would race the settings window. Format and frame rate are now remembered across restarts too.
  `app/record_devices.rs` (outside allowed_paths) was left untouched; the new store is `rec/picks.rs`.
- Scaling MP4 to 720p is done on the CPU with the same area scaler: ~58-66% of one core vs ~43-47% at full
  size. The DoD CPU gate measures the default path (full size), which passes. A GPU video-processor scale is a
  possible later step.
- The stutter bench defaults to Original size so runs compare with the baseline; `SNAPR_BENCH_SIZE` picks others.
- Rust 1.100.0's cargo/rustc are missing on this PC (likely antivirus quarantine); all runs used 1.96.0.
  DoD item 1 needs the owner to restore 1.100.0.
- Verifier round 1 (ACCEPT_WITH_FIXES). Fixed: `ActiveTime` now gives the time since the last tick to the
  state seen then, so pausing no longer drops the last few ms of recording and resuming no longer adds paused
  time (test updated); the unused GIF-side `AreaScaler` in `session_out.rs` removed; shadowed `slot` renamed.
  Kept, with reasons:
  - The palette sums (`gif_quant.rs`) are allocated per changed GIF frame like the existing histogram:
    ~0.9 MB zeroed at 15 fps, and GIF CPU went down (16.8 -> 15.4% of one core). A scratch buffer would need
    an API change in the quantizer; not worth it now.
  - Auto picks 1080p from the hardware list; if that writer then fails, the software fallback stays at 1080p.
    The log names the encoder used. Rare; left.
  - Auto on 1440p/4K screens is not measured (only a 1080p screen here). Scaling there costs more CPU; frames
    that cannot keep up are dropped and counted, not stuttered.
  - A stored frame from before a window resize can cause one extra `Recreate`; harmless, left.
  - The av-clock unit test checks the shared clock, not `AudioMixer`; lip-sync is part of the owner hand test.
  - Item 14 re-recorded as fail (incomplete): restart persistence and the log line move into item 15.
  - The bar picks in `record_picks.txt` instead of settings.toml need the owner's decision (contract R5 and
    CONSTITUTION's list of disk writes).
- DoD re-run after the round-1 fixes (2026-12-14 ~20:55): items 2-7 and 9-13 pass; item 8 (MP4 60) failed with
  92% duplicates and the test page itself painting at 61.9 Hz. Two later 60 fps runs: one clean (3.6 ms, 0 dup,
  143.5 Hz), one bad again (86.6% dup, page 106.6 Hz). The bench never pauses, so the ActiveTime fix cannot be
  the cause; the recorder only samples the page and cannot change the page's paints-per-clock rate. Likely cause:
  something on screen over the region (the bench records the screen region, not the Edge window). Not proven.
  The gauge now adds a "source:" reason and `source_stalled` when the page painted below 120 Hz. The run still
  fails, so it can never pass by mistake.
- 2026-12-14 Owner decision: keep the bar picks in `record_picks.txt`. R5's text and CONSTITUTION's disk-write
  list updated to say so (the list now also names the older `record_devices.txt`).
- R5 asks for the MP4 and GIF rates to be kept separately; the first build kept one rate. Now each format keeps
  its own (`mp4_fps` / `gif_fps`), and switching format on the bar restores that format's rate.
- Verifier round 2 (2026-12-14): REJECT. Confirmed in code and fixed:
  1. Pause froze the recording. My round-1 `peek` stayed frozen after a pause, so the loop could wait
     forever on resume and the file ended at the pause. The loop now ticks the clock as running before
     it waits (`ActiveTime::wait_until`). The unit test `av_clock_resume_after_pause_reaches_the_next_slot`
     fails on the old behaviour and passes now. A real pause run was added as a DoD item, with a negative
     control.
  2. Sound captured while the encoder opened played before the first frame. Audio is now discarded just
     before the clock starts.
  3. The GIF palette allocated about 1 MB per changed frame. It now uses reused `QuantScratch` tables,
     cleared through the colours touched. The frame store's `older` Vec is usually empty; this is
     documented.
  4. Gauge: `clock_speed_error` (page clock against file show times) is now checked, so speed is no longer
     judged only against the recorder's own clock. Default limits were tightened to R1's 2%.
- Found while building the pause gauge: the recorder takes about 1.6 s from start to the first frame. It
  was the same at baseline (6.3 s file for an 8 s run), so this is not a regression. Left for later
  (V02-HEALTH finding 9). The bench now times runs from the first frame.
- Verifier round 3 (2026-12-14): ACCEPT_WITH_FIXES. Fixed all three: the first slot now polls the newest
  frame; on pause, audio is written up to the pause, then discarded again on resume; the record hotkey's
  cancel now saves the bar picks. Closing the app with the bar open still does not save them (old
  behaviour, minor). The pause audio drift has no automated gauge (the bench records no audio); the owner's
  pause + lip-sync check covers it. DoD after the fixes: every automated item passes.
