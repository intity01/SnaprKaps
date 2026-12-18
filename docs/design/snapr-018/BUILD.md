# SNAPR-018: the picked glass bar and settings tabs

Owner's pick, 2026-12-16: "ใช้แบบนี้" for the whole mock-up (`index.html` in this folder; private canvas
https://claude.ai/artifact/MT14eLK8BgQnjQ1btXFbZZ). The mock-up is the source for looks; this file says what must hold.
Look at it as pictures beside the build: SNAPR-017 was first judged unlike its draft because it was compared with text.

## Part A: the bars (capture and recording)

- One look for both: height 56, radius 28, 40 px buttons, sharp icons (20 grid, 1.5 stroke, square corners), bear logo as grip.
- Glass: shadow (contact, near, far), frost (16 px blur of what is below), smoke (dark tint), rim (1 px, bright at the top left),
  controls. Exact values: `.glass`, `.seg`, `.pri`, `.b` in `style.css`. No glow.
- The modes and MP4 / GIF are a sunk track with a raised thumb that slides. Record and Stop are the one yellow key.
- The bar changes width between steps; new controls fade in. The rim brightens under the pointer. Discard needs a second click.
- Steps: capture, ready, countdown, recording, saved. Countdown on the bar and "Clip saved" as a bar are new; today they are a
  separate window and a notice. The saved bar never hides a failed save.
- Motion off when Windows animations are off. Solid fill, same shape, when Windows transparency is off or blur is not available.
- A still bar draws nothing new. The bars must never appear in the picture or clip they capture.
- Code: `crates/snaprkaps-overlay/src/bar_*.rs` (Direct2D, capture bar), `crates/snaprkaps-app/src/rec/` (layered window, GDI,
  recording bar), item order in `crates/snaprkaps-core/src/bar_items.rs`.
- Not proven: how to get the blur. The capture bar sits on a frozen screen, so it can blur that picture once. The recording bar
  sits on a live screen in a layered window; try it in a small spike and measure before choosing.

## Part B: the settings tabs

- Capture: live preview of the bar (position, apps, hints, one button for all screens, fade) beside its settings; pinned apps
  with real names, icons and switches, no raw `.exe` names.
- Files becomes Editor: frame with a live preview, its controls hidden while the frame is off; then line width and colours.
- Shortcuts: the five global keys, the Print Screen switch, then two folds: capture bar (16 keys) and editor (18 keys).
  Per-key Reset, Reset all and Undo reset stay.
- General: start with Windows, hide the yellow border, auto-save and the screenshots folder. Record and About do not change.
- Nothing is lost: the mock-up leaves out some controls that exist today (custom background image, colour and blur backgrounds,
  background blur, Reset colors, Add .exe, Refresh, conflict messages). Keep them, in the new places.
- The keys in `settings.toml` do not change; only where a setting is shown.
- Code: `crates/snaprkaps-editor/src/prefs_*.rs`. Pictures of the tabs come from `prefs_shots.rs`.
