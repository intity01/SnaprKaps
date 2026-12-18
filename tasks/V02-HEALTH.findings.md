# v0.2 health pass — audit findings and owner decisions (2026-12-14)

Source: owner report (startup popup, choppy recordings, unoptimised GIF, unclear UX) + code audit on
`feat/v0.2-craft-ui` @ d9f5c5f. Work happens on `fix/v0.2-health` in its own worktree; the owner's
12 uncommitted files in the main checkout are not touched.

## Owner decisions (interview)

| Question | Answer |
| --- | --- |
| Scope | A startup + log, B recording + GIF, C1 clear UX fixes, C2 settings restructure — all four |
| Glass / transparency | Mock-ups first (HTML canvas), no app code until the owner picks |
| Uncommitted files | Separate worktree |
| Dev vs installed | Split: dev builds get their own identity and never register start-with-Windows |
| Log file | Bounded local log in `%LOCALAPPDATA%\SnaprKaps\logs` (3 x 1 MB), no pixels or clipboard; amend CONSTITUTION |
| Order | One part at a time in this session: A -> B -> glass + settings mock-ups -> C1/C2, one contract each |
| Recording size | Resolution and fps become settings; default 1080p 30 fps, or a level suggested for this PC |
| Stutter proof | Automated timing test + ffprobe on a real file + owner watches before/after |

## Contracts

| ID | Part | Status |
| --- | --- | --- |
| SNAPR-014 | A: clean startup, rename migration, local log, dev/installed split | done (b140d22); owner reboot check passed |
| SNAPR-015 | B: real frame timestamps, GIF timing/palette, size setting (encode stays on the capture thread, see its log) | implemented; DoD and review pending |
| SNAPR-016 | Glass + settings-structure mock-ups (design canvas, apple-design liquid-glass rules) | done: owner picked Dusk & Frost (round 3), see SNAPR-016.direction.md + tokens.json |
| SNAPR-017 | C1/C2: UX fixes and settings restructure in the picked look (settings window only) | built on fix/snapr-017-settings; owner checks the real window |
| SNAPR-018 | Glass on the recording bar and capture toolbar (DWM Acrylic / D2D blur) | to write after 017 |

## A — startup popup (confirmed on the owner's PC)

- HKCU Run has two values: `snapr` -> `target\release\snapr.exe` (pre-rename build) and `SnaprKaps` ->
  `target\release\SnaprKaps.exe`. Both run at login; the old one takes the capture shortcut first, so
  `register_initial` (`crates/snaprkaps-app/src/hotkey.rs:105`) reports "another app uses key" in the
  "Some settings in settings.toml were not used" box (`host.rs:74-83`).
- Single-instance mutex is `Local\SnaprKaps.single-instance` (`host.rs:56`); the old build used another
  name, so both run.
- No rename migration anywhere (no code removes `snapr` Run value or reads `%APPDATA%\snapr`).
- No persistent log, no panic hook; only `--trace`.
- Startup messages name no culprit and offer no next step.

## B — recording (confirmed in code)

1. MP4 timestamps from a frame counter, not capture time (`crates/snaprkaps-record/src/session.rs:210`);
   late loops emit bursts of duplicate frames then a jump; audio uses wall clock -> A/V drift.
2. Own timer beats against WGC vsync delivery (`session.rs:235-239`, `source.rs:71-74`).
3. GPU readback `CopySubresourceRegion` then immediate `Map` on one staging texture
   (`source_d3d.rs:141-145`) stalls the capture thread.
4. Per-frame CPU work on the capture thread: BGRA->NV12 scalar (`nv12.rs:13-42`), new MF buffer + memcpy
   (`mp4.rs:130-135`), synchronous `WriteSample` (`mp4.rs:153`).
5. Hardware encoder requested without a D3D manager; silent software fallback (`mp4.rs:68-69,177`).
6. Audio: 200 ms WASAPI buffer drained once per video loop (`audio.rs:84`); stateless truncating resample
   (`audio_mix.rs:57`).
7. GIF delay `100/fps` truncates (`gif.rs:43`): 15 fps plays ~11% fast; idle > 5 s cut (`gif.rs:67-70,89-91`);
   exact-equality diff; new palette per frame; no dither; nearest-neighbour downscale; encode on capture thread.

8. Found while fixing (SNAPR-015): WGC's default `MinUpdateInterval` capped capture at 48 Hz on the 144 Hz
   screen — the main cause of 60 fps duplicates. The GIF palette rounded colours to 5-bit bucket centres.

## C — UX (inventory)

- Duplicated settings: start-with-Windows in 3 places, frame in 3, replace-Windows-keys in 2, pinned apps
  and auto-save folder in 2; labels differ between copies.
- No recording settings; recordings go to the auto-save folder even when auto-save is off
  (`crates/snaprkaps-app/src/config.rs:95-100`).
- Library empty state "Open Settings" lands on Shortcuts, not Auto-save (`library_cards.rs:41`).
- Toast click opens the editor after a capture but Explorer after a recording.
- Vague messages: "already in use", "another app uses {key}", raw Media Foundation / OS strings.
- English-only strings in the Thai UI (tray tooltip, "Saved {name}", "Local", "Auto"); `pick()` argument
  order differs between app (th, en) and editor (en, th).
- Jargon: "Borderless Window Capture Permission", "Global Hotkeys", "shortcut pill", Radius/Padding.
- No Mica/Acrylic anywhere; dark-only A2 tokens in `crates/snaprkaps-core/src/a2.rs`.

## 9. Recording starts about 1.6 s late (found 2026-12-14, SNAPR-015)

An 8 s bench run gives a 6.4 s file, both at baseline and after SNAPR-015. The time goes between
`Recorder::start` and the first frame: opening capture, waiting for the first WGC frame, and the
Media Foundation writer. Whatever the user does in that window is lost. Measure where it goes, and
either open things sooner or show "starting…" on the bar until the first frame.

**Fixed 2026-12-18.** About 1.4 s of it was Media Foundation opening the hardware encoder without a
graphics device. `mp4_d3d.rs` now hands it one; the old way stays as the fallback. First frame after
402-433 ms (4 runs) instead of 1564-1665 ms. The device must be on the first card that has an
encoder, not the first encoder Windows lists: on this PC that list starts with AMD, whose file was
7 times larger than NVIDIA's for the same frames. With the right card the decoded frames are
identical to the old path (90 synthetic frames, PSNR inf). Only this PC was tested. About 0.4 s
remains: capture, first frame, and the encoder.

## 10. MP4 60 at 720p skips a few frames early on (found 2026-12-15, SNAPR-015 owner test)

The owner's 8.2 s MP4 at 1052x720 60 fps logged 10 dropped slots of 491 (2%). ffprobe shows ten
single 33 ms gaps, seven of them in the first 2.4 s. The same session's 25 s MP4 at 30 fps had none,
and the DoD MP4 60 bench (no downscale) passed. Suspects: hardware encoder warm-up or the scale to
720p. Measure with the stutter bench at 720p 60 fps before changing anything.

**Not reproduced 2026-12-18, still open.** 1576x1078 to 1052x720 at 60 fps dropped 0 slots in every
bench run, with the old encoder opening and with the new one. The screen was mostly still and the PC
idle, unlike the owner's recording, so this does not show that the drops are gone.

**Found and fixed 2026-12-18.** It needs a busy processor. 1576x1078 to 1052x720 at 60 fps, 6 s, a
moving page, 12 cores: 0 dropped when idle, 0-1 with six cores busy, 51-57 of about 361 with all
twelve busy; without the shrink 1. Shrinking on the recording thread leaves too little time when that
thread waits for a processor. The thread now joins Windows' "Capture" multimedia class (MP4 only):
0 dropped in 2 runs of 6 s and 6 of 1 s under the same load, against 55-57 and 0-5 for the old build.
Not shown: that the owner's ten drops had this cause.

## 11. Recorder thread spawn failure leaves the bar stuck (found 2026-12-15, pre-existing)

`crates/snaprkaps-record/src/session.rs` (`Recorder::start`): if the OS refuses to start the
recording thread, `on_done` is dropped inside the failed closure and never called, so the controller
stays in Recording with no result. The comment there trails off ("…wait:"). Build `on_done` so the
error path can still call it (for example keep it in an `Arc<Mutex<Option<_>>>`), and add a test.

**Fixed 2026-12-18** in `session_spawn.rs`; a test asks for a stack Windows refuses to give.

## 12. "exit" never reached the log (found 2026-12-18, while testing the combined v0.2 build)

`applog` writes on its own thread and the process ended without waiting for it, so the last lines
("exit", or an error while closing) were lost. Seen twice in two normal closes.

**Fixed 2026-12-18**: `main` calls `applog::flush()` after `host::run`; it waits at most 1 s. A test
checks that every line sent before the flush is in the file, and the rebuilt app logged "exit".

## 13. Copy text could crash the app at the second press (found 2026-12-18, pre-existing)

`recognize_bgra` closed the Windows runtime after each read. When the read ended before a picture was
recognised (picture over the size limit, or no OCR language, where the languages are listed), Windows
unloaded the OCR library while the `windows` crate kept a pointer into it, and the next read died with
0xC0000005. Found because `ocr_reads_small_text_and_list_numbers` crashed 6 of 6 times when run alone.
Fixed: the runtime stays loaded until the app ends. `tests/ocr_again.rs` crashes on the old code and
passes on the new. The path without an OCR language was not run on such a PC.
