# SNAPR-015 retro

## What went wrong
- My round-1 fix for the pause wait (`peek`) froze the clock on resume: the first frame after a resume
  waited forever for a slot that never came due. Caught by the independent verifier (round 2), not by a
  test. Fix: `FrameClock::wait_until` ticks the clock; test `av_clock_resume_after_pause_reaches_the_next_slot`
  fails on the old code. Lesson: every pause/resume path needs a test that resumes, not only one that pauses.
- The first frame was taken before the encoder opened, so slot 0 was ~128 ms stale. Caught by the verifier
  (round 3); the judder gauge showed it (judder_max 128 ms) but I read it as noise. Lesson: a single large
  outlier in a timing gauge is a bug until proven otherwise.
- Audio pre-roll before t0 and audio kept across pauses pushed sound ahead of the picture. Caught by the
  verifier. Proposed gate: the stutter bench records a tone and a flash together and checks the offset.
- My first pause gauge expected the wrong length because startup takes ~1.6 s (finding 9). Fixed by timing
  from the first frame. The 1.6 s start is real and left open.
- MP4 60 once failed with 92% duplicates because the test page itself only painted at 62 Hz. Fix: the gauge
  now reports "source:" when the page is slower than 120 Hz, so a covered screen is not read as a recorder bug.
- I told the owner to test GIF at 10 fps, which the bar does not offer (15/20). Lesson: read the option list
  in code before writing a hand-test script.
- Rust 1.100's cargo.exe/rustc.exe went missing mid-task (likely antivirus); the owner reinstalled.

## Caught where
- Verifier: 6 defects over rounds 2-3 (pause freeze, pre-roll, pause drift, stale first frame, GIF alloc,
  hotkey-cancel picks). Gauges: source stall, pause length. Owner: none new; finding 10 from the owner's files.

## Left open
- Finding 9: recording starts ~1.6 s late. Fixed 2026-12-18 (now ~0.4 s).
- Finding 10: MP4 60 at 720p drops ~2% of slots early on.
- Finding 11: thread-spawn failure leaves the bar stuck (pre-existing). Fixed 2026-12-18.
- Picks are not saved when the app quits with the bar open. Fixed 2026-12-18, not hand-tested.
- Up to one 21 ms audio chunk before each pause can be dropped (bounded).

## Template
- Add a contract field for hand-test scripts that must reference real option values (or generate the
  script from code), so the hand test cannot ask for impossible settings.
