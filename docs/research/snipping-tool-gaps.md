# Where the Windows Snipping Tool falls short

Collected 2026-11-22 from Microsoft's own forums, Q&A and press coverage. Most sources are user
reports, not confirmed by Microsoft, so each item says how strong the evidence is. These are the
problems snapr is built to avoid.

## Speed

- **Slow clipboard copy.** Users report two to three seconds between taking a snip and it being
  on the clipboard; one pasted the wrong screenshot to a customer because of it. A reply notes
  that switching the PrintScreen handler back to the built-in screen snipping removed the delay.
  ([Tech Community](https://techcommunity.microsoft.com/discussions/windows11/copy-to-clipboard-very-slow-with-the-snipping-tool/4392277/replies/4392826),
  [workaround](https://techcommunity.microsoft.com/discussions/windows11/copy-to-clipboard-very-slow-with-the-snipping-tool/4392277/replies/4453607))
- **Slow overlay.** About three seconds after Win+Shift+S before the overlay and toolbar appear,
  which earlier Windows versions did not have.
  ([Microsoft Q&A](https://learn.microsoft.com/en-us/answers/a/1982788))
- **General sluggishness and crashes** after the Windows 11 22H2 update.
  ([Tech Community](https://techcommunity.microsoft.com/t5/windows-11/windows-11-22-h2-snipping-tool/m-p/3653565))

Measured on one machine with `snapr-bench` (1920×1080 at 144 Hz, Windows 11, Snipping Tool from
the Microsoft Store): hotkey to overlay 412.8 ms, mouse release to clipboard 54.6 ms (median of
20).
That machine did not show the multi-second delay, but it was still about 100× slower to show the
overlay than snapr.

## Multiple monitors and scaling

- **Mixed scaling breaks selection.** With monitors at different scale factors, only part of the
  larger screens can be selected; the smallest monitor's resolution limits the selectable area.
  The reported workaround is setting every display to 100 %, which is unusable on high-DPI
  screens. (Strong: long thread with many reports.)
  ([Microsoft Q&A](https://learn.microsoft.com/en-us/answers/questions/4268420/windows-11-snipping-tool-issue-with-multiple-monit))
- **Captured area differs from the selected area.**
  ([Microsoft Q&A, 2026](https://learn.microsoft.com/en-us/answers/questions/5674804/in-windows-11-when-capturing-a-specific-screen-reg))
- **Ultrawide screens** produce wrong snips.
  ([Tech Community](https://techcommunity.microsoft.com/t5/windows-11/screenshots-or-snippets-are-not-working-properly-on-ultrawide/m-p/3652927))

## HDR

- **Over-exposed screenshots with HDR on**, because the HDR image is not tone-mapped to SDR. A
  later "HDR screenshot color corrector" setting exists; Xbox Game Bar captures avoid it by
  saving both versions.
  ([Microsoft Q&A](https://learn.microsoft.com/en-us/answers/questions/4350523/over-exposure-in-screenshots-and-recordings-with-h),
  [PC Gamer](https://www.pcgamer.com/better-hdr-screen-capture-is-finally-coming-to-windows-thanks-to-an-updated-snipping-tool))

## Missing features

- **No scrolling capture**: it only captures what fits on screen.
- **Few annotation tools**: pen, highlighter, eraser, shapes and crop; no numbered steps,
  callouts, magnifier or blur presets.
  ([TweakTown](https://www.tweaktown.com/guides/11627/snipping-tool-handles-most-of-my-screenshots-but-this-open-source-app-still-does-the-jobs-it-cant/index.html),
  [ShareX comparison](https://getsharex.com/compare/sharex-vs-snipping-tool/), which is written
  by a competitor)

## What snapr does about it

| Problem | snapr |
| --- | --- |
| Slow overlay | Pre-built hidden window and renderer; overlay shown before capture starts (excluded from capture). |
| Slow clipboard | Only the selected pixels leave the GPU; written once, straight into clipboard memory as `CF_DIBV5`. |
| Mixed-DPI monitors | Per-monitor DPI aware v2; one overlay in physical pixels; unit tests for 100 % + 150 %, negative coordinates and holes. |
| HDR | Planned. |
| Scrolling capture, annotation | Planned. |
