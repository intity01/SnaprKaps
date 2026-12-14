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
| SNAPR-014 | A: clean startup, rename migration, local log, dev/installed split | contract written |
| SNAPR-015 | B: real frame timestamps, encode off the capture thread, GIF timing/palette, resolution + fps settings | to write after 014 |
| SNAPR-016 | Glass + settings-structure mock-ups (design canvas, apple-design liquid-glass rules) | to write after 015 |
| SNAPR-017 | C1/C2: UX fixes and settings restructure from the picked mock-up | to write after 016 |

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
