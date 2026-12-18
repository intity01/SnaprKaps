# SNAPR-016 direction contract: Dusk & Frost (refined)

Picked by the owner on 2026-12-15 after three rounds. Canvas: docs/design/snapr-016/index.html (row 1),
private artifact https://claude.ai/artifact/TsXxPoa63pPNkDb4M6HL5y. Tokens: tasks/SNAPR-016.tokens.json.
Code reads the tokens; this file says what they mean and what must stay true.

## PICK

Row 1 "Dusk & Frost", round 3. Owner changes on top of round 2: no yellow glow anywhere; the soft frosted
rim of "Lens" goes round every floating bar; the bear logo is the grip at the left end of every bar and the
16 px mark at the left of every window title bar; the chosen settings tab wears two small "ears"; icons are
one sharp family. Rows 2 and 3 are not kept as themes.

## THESIS

Small floating bars are a thin smoked lens inside a soft frosted rim, so the user's work shows through;
big windows are thick frosted slabs, so every word stays easy to read. It refuses the default "flat dark
panel with a blue accent" and refuses glass that costs readability.

## OWN-WORLD

Dusk light through smoked glass: graphite ground, warm bear yellow as the only accent, coral only for
"live". The bear is the maker's mark and the handle you hold the tool by, not decoration.

## STORY

Press the shortcut: a slim smoked capsule appears over your screen, bear at its left end, nothing glowing.
Record shows yellow; while recording only the time, the level meter and Stop stay bright. Settings opens
as a frosted window with icon tabs on top, like a Mac preferences window, and every change applies at once.

## FIRST VIEWPORT

The recording bar over the user's own screen: grip, area, MP4/GIF, size and fps, sound, mic, Record, close.
Icons only, words only on Record/Stop, the time and short codes (MP4, GIF, 1080p 30).

## FORM

- Floating bars: capsule, height 48, radius 999, smoked core + 3 px frosted rim + 1 px top highlight.
- Windows: radius 14, Mica-like frosted fill, 4 px inner rim, caption buttons on the right (Windows).
- Settings: top toolbar of 6 icon+label tabs (Capture, Record, Files, Shortcuts, General, About);
  right-aligned "Label:" rows; segmented choices and pop-ups; a live preview on the left of Record.
- Icons: one family on a 20 px grid, 1.5 px stroke, butt caps, mitred square corners, never filled;
  the bear logo is the only picture. No mixing icon sets.

## FINISH

No glow, no coloured shadows. Selected = yellow text/icon on a faint white plate (tabs) or a lighter
segment (bars). Motion: bars condense in 160 ms; windows never move; reduced motion = no motion.
Text contrast at least 4.5:1 and icons 3:1 over white, dark code and photo backdrops (probe-checked).

## GLASS RULES

- Glass on controls only (bars, chips, tooltips); content (preview, editor page, thumbnails) is opaque.
- Never glass on glass; nothing glass sits straight on the Mica window fill.
- One light from the top-left: inset highlights only at x,y >= 0.
- Thicker piece = more blur: bars 14-22 px, windows 30 px.
- Windows "transparency effects" off, or battery saver: every surface uses its solid colour, no
  backdrop blur, no motion (follows Windows automatically).
- Build: bars DWM Acrylic popup; capture bar D2D blur over the frozen screenshot; windows Mica + egui.

## SETTINGS

Grouped by job; each setting lives in one place; changes apply instantly (no Save/Cancel).

| Section | Settings |
| --- | --- |
| Capture | bar position, apps on the bar, one button for all screens, hints under the bar, fade until hovered, small animations, pinned apps (merged), hide the yellow border Windows adds (renamed), default frame (merged) |
| Record | MP4 size, MP4 frame rate, GIF size, GIF frame rate, clips folder, system sound at start, microphone at start, countdown, clicking the notice opens |
| Files | auto-save screenshots, screenshots folder (merged), editor line width, editor colours |
| Shortcuts | Print Screen opens SnaprKaps (merged), shortcuts anywhere, capture bar shortcuts, editor shortcuts, reset all |
| General | start with Windows (merged), open Windows startup apps |
| About | version (copy), privacy: 100% offline, report a problem, open-source licences |

All UI text is English (owner, 2026-12-15).
