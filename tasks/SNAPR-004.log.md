# SNAPR-004 decision log

## 2026-11-23 R10: pen_stall measured drags, not strokes
Since R4 a press on a shape grabs it. The old stroke layout of `examples/pen_stall.rs` started
strokes on earlier strokes and on the selection's handles, so 9 of 20 "strokes" were move/resize
drags. The example now draws new strokes on empty rows and times drags in their own phase.
Evidence: tasks/SNAPR-004.evidence/pen-stall.txt §1.

## 2026-11-23 R10: area repaint for changed shapes
Moving or resizing a shape took 17–25 ms of work per frame: the whole canvas was rendered and
uploaded again. `Canvas::update` now renders again only the area of the shapes that changed,
in a full-size scratch pixmap at real coordinates. A shifted, area-sized pixmap was tried first.
It is cheaper, but tiny-skia's anti-aliasing depends on position (3 bytes off by 5 in the test),
and the canvas promises pixels equal to a full render. Cost: one more full-size pixmap
(about 8 MB for 1920×1080) while a shape is being changed in the editor.

## 2026-11-23 R10: tiles stay 512 px
egui-directx11 0.8 creates a new texture for every whole-texture set and new buffers for
every mesh every frame. 256/128/64 px tiles cut upload bytes but cost more per frame (measured,
evidence §2). Removing the upload cost needs our own canvas texture with partial updates.
That is not in R10 and is left as a follow-up.

## 2026-11-23 R10: remaining stroke misses
Same binary: 0, 1, 8 and 20 misses in 60 strokes depending on machine load. The misses are
inside Present, not in snapr's work. The cause is not proven yet, so no fix was made for it
(owner decision pending).

## 2026-11-23 R10: owner's decision on the remaining stall
On a quiet machine (snapr and Brave stopped), the remaining misses come from one stall every
2.616 s inside Present, while the CPU keeps running (evidence §4). Still running at the time:
Soud.exe and AMD Radeon Software. The owner chose not to stop them ("one is the driver that
ships with the machine anyway") and to go on with the rest of the task. R10 stands as: misses
from snapr's own work removed (drags fixed); the periodic stall is outside snapr and not fixed.
The bench's pen-gap check can still fail when it lands on that stall; see the R7 run.

## 2026-11-24 R12: snapr took 1.2 s to quit and ended in a fail-fast
The first A/B run stopped at pair 2 with "snapr exited at startup". Timed with WM_CLOSE and no
input: SNAPR-001 and this build both took ~1.2 s to quit and exited with 0xC0000409, no panic
message (also in the debug build, which unwinds). The bench waits 1 s, then kills without waiting,
so the next snapr found the single-instance mutex still held and quit. Cause, by test: the App
was dropped by the thread-local destructor at process exit; dropping it at the end of
`host::run` instead makes the debug build quit in 40 ms and the release build in 35 ms, code 0.
The bench now also waits for the process after kill (SNAPR-001 still takes 1.2 s).

## 2026-11-24 R12: the ~1 ms behind SNAPR-001 is hiding the toast
A/B, 5 pairs (after the quit fix): hotkey → overlay visible 3.78 ms for SNAPR-001, 5.01 ms now
(every pair slower by 1.2–1.7 ms); first frame composited 10.28 vs 9.80 ms (not slower). The
overlay code is unchanged since SNAPR-001; the extra time is before ShowWindow. Timed with a
temporary print, 20 captures: `App::begin` hid the previous capture's toast before showing the
overlay, and hiding a visible toast took 0.71–1.41 ms (19 of 20 presses; 0.075 ms when no toast
was up). SNAPR-001 has no toast. It is outside snapr's own hotkey→overlay timing, which starts
after it. Fix: hide the toast right after the overlay is shown.

## 2026-11-24 R7/R10: with real input, every pen stroke has a ~100 ms periodic Present stall
The R7 run passes every check but the pen gap (34.82 ms). With the bench's SendInput, slow
Presents come every 14-16 frames (~100 ms), 10-32 ms each, with no texture upload and work
<= 2.6 ms (evidence pen-stall.txt §5). pen_stall (posted messages) never shows it. Cause not
proven; no fix made. Owner decision needed.

## 2026-11-24 R12: owner's decision on the composited check
After the toast fix: visible 3.845 vs 3.824 ms (passes); composited 10.656 vs 10.377 ms, with
pairs both ways (+0.44, +0.13, -0.05, -0.72, +0.46) and SNAPR-001 alone at 10.22-10.84 ms. The
toast is hidden after DwmFlush, outside that interval. The owner chose a +0.3 ms margin for the
composited check, the same as the visible check; tasks/overlay_ab.py and R12 changed to match.

## 2026-11-24 R10: the stall with real input is DWM switching the editor's flip mode
ETW trace (wpr GPU + DesktopComposition, run by the owner as admin) of 10 real strokes in
pen_stall --real: of 756 Presents, 639 were composed by DWM and 117 went by independent flip or
a hardware overlay plane; the swap chain switched between the two every few frames, and the
long Presents (59 over 9 ms) came right after a switch. Posted input never showed this.
Not proven: why a real button-held drag makes DWM switch. Proven by test, same machine:
  flip discard, real: 10 of 10 strokes over 10.41 ms (21-35 ms); flip sequential: 10 of 10
  blt (DXGI_SWAP_EFFECT_DISCARD), real: 0 of 30 (max 9.76 ms); posted: 0 of 30 (max 9.17 ms)
A blt-model window is always composed, never promoted, so it cannot switch. Cost: one copy of
the back buffer per frame. The editor swap chain is now blt model. pen_stall has --real, and
the bench JSON lists every stroke's gap (pen_gaps_ms).

## 2026-11-24 R10: owner's decision after the blt fix
With the blt swap chain, the bench's worst stroke is 13-15 ms (was 35 ms): about half the strokes
skip one refresh, because Present can land just after DWM's cutoff (evidence §8). pen_stall
--real shows almost none of this; the difference is not found. The owner accepted this and chose
to move on. R10 stands as: stalls from flip-mode switching removed; one-refresh skips remain in
the bench, so its pen-gap check still fails.

## 2026-11-24 R7: frame work while zooming and panning
The bench has no zoom scenario; pen_stall now ends with one (posted input: Space + drag in a
circle while Ctrl+wheel zooms 4 notches in and 4 out). Ctrl comes from the shared key state
(AttachThreadInput + SetKeyboardState), so no real key is pressed. 10 rounds, zoom 64-800%:
max work per frame 0.75 ms, no gap over 10.41 ms (evidence zoom-pan.txt). Panning and zooming
only move the tiles; nothing is rendered or uploaded again.
