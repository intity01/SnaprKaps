# SNAPR-016 decision log

## 2026-12-15 — start

- Branch `design/snapr-016-glass` from `fix/v0.2-health` (8f0db7c). Carried the uncommitted `.gitignore` line
  (`.claude/relay/`) over and merged it with the branch's `.verify/` line.
- Interview (2 rounds, clickable): glass on recording bar, capture toolbar, settings window AND editor/library;
  settings grouped by job; navigation: show all three models; follow Windows for reduced transparency; instant apply;
  Record section gets size+fps, own clips folder, default audio, countdown, toast-click target; private artifact;
  drawn backdrops. Saved to memory `snapr-016-glass-settings.md`.
- Base kept fixed for every direction: A2 graphite (`crates/snaprkaps-core/src/a2.rs`) and bear yellow `#FFC93C`
  (the code's accent since d37baf0; the older blue `#7AA7FF` in memory is superseded). Owner rejected new concepts
  on 2026-12-01, so the directions differ only in glass material and settings structure.

## What the app can really do (read from code)

- Recording bar: Win32 layered window drawn with GDI (`crates/snaprkaps-app/src/rec/bar_*.rs`). Real blur needs DWM:
  `DWMWA_SYSTEMBACKDROP_TYPE` = transient (Acrylic) on a non-layered popup, or keep layered and fake the lens.
- Capture toolbar: D2D in the overlay (`crates/snaprkaps-overlay/src/bar_*.rs`) over the frozen screenshot. The app
  owns the pixels behind it, so a true blur/lens is possible without DWM.
- Settings and editor/library: egui on DX11 (`crates/snaprkaps-editor/src/prefs_*.rs`, `library_*.rs`); window
  backdrop = Mica via DWM, controls painted as fake-lens layers.

## Divergence pass

Category default for "glass toolbar on Windows": a frosted grey capsule (Fluent Acrylic) everywhere.
Ideas sorted into categories, then one direction per category:

| Direction | Category | Material | Settings nav |
|---|---|---|---|
| A เลนส์ควัน (Smoked acrylic) | the OS standard at full craft | thin smoked lens, capsules, top-left rim | left sidebar |
| B ช่องมองภาพ (Viewfinder) | optical instrument (A2 crop marks) | clear lens, labels on dark plates, yellow corner marks, square corners | top tabs |
| C กระจกฝ้า (Frosted slab) | heavy physical object | thick milky slab, bevel, solid keycap buttons, least see-through | one page + search |

## Checks design

- Contrast bound: a blurred backdrop is a mix of backdrop pixels, so the worst cases are pure white and pure black.
  The probe composites backdrop extreme (after the glass's `brightness()`, taken as linear-light to stay
  conservative) → glass fill → sheen → nested fills → text colour, and needs 4.5:1 (icons 3:1).
- "Bigger is thicker": for any two glass pieces in a row, if one has more than twice the area, its blur must not be
  smaller.

## Round 1 verdict and round 2 (2026-12-15)
- Owner did not pick one. Likes A (smoked lens) and C (frosted slab); wants several creative, new, inviting, mass-market mixes of the two, logical for users.
- Too much text: icons (with tooltips) where a symbol is enough. English only, app and canvas.
- Settings: Apple-style top toolbar of icon tabs (owner sent a macOS prefs reference: icon+label tabs, right-aligned "Label:" rows, pop-ups, live preview left). Windows caption buttons stay on the right.
- No alternate themes.
- Contract amended to match: R1 (three A+C mixes), R5 (top icon toolbar in every option, no three-nav comparison), R6 (English, icon-first, no Thai on the page).
- Round 2 directions: 1 Dusk & Frost (thin smoked bars, frosted windows), 2 Pebbles (each control group its own frosted pebble, round yellow Record), 3 Lens (smoked core in frosted bezel, shutter Record, yellow focus ring).
