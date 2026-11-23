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
