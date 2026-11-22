# SNAPR-002 interview: annotation editor

Owner answers, 2026-11-22. Decisions carried from SNAPR-001 are in `tasks/QUESTIONS.md`.

## Goal

After a capture, the user can mark up the image (arrows, text, blur, ...) and copy or save it,
without slowing down the plain capture-to-clipboard path.

## Answers

| Topic | Answer |
| --- | --- |
| Opening the editor | Capture goes to the clipboard as now; a toast with a thumbnail appears; clicking it opens the editor |
| Tools (all required) | Arrow, box, pen; text, step numbers; blur / pixelate; crop, highlighter |
| Window | Normal window with a toolbar, sized to the image, movable and resizable, several can be open |
| UI kit | egui + phantom-kit used as is (dependency, no changes to phantom-kit) |
| Saving | Ctrl+C copies the edited image; Ctrl+S opens a save dialog (PNG); **and** an auto-save folder |
| Speed | Toast ≤ 50 ms after release; editor open ≤ 150 ms after click; drawing never drops a frame at 144 Hz; capture path unchanged (overlay ≤ 50 ms, clipboard ≤ 30 ms) |
| Process | Same process, editor (egui) loaded lazily on first open; idle memory and capture path unchanged until then |
| Also in scope | Undo / redo; settings file (hotkey, colors, save folder); select, move and restyle shapes after drawing; PNG on the clipboard when copying from the editor |
| Hotkey | Keep Ctrl+Alt+S, configurable through the settings file |
| Idle memory | Keep the GPU warm (fast overlay) |

## Still to answer before the contract

1. Auto-save: on by default or off? Default folder (`Pictures\snapr`?) and file name pattern.
2. Auto-save applies to every capture, or only to images edited in the editor?
3. Click without drag: keep whole monitor, window under the pointer, or cancel?
4. SNAPR-001 hand test (DoD item 7) result.
5. Toast: how long it stays, where on screen, and does it steal focus (proposal: bottom right,
   4 s, never takes focus).
6. Budget/approval: same as SNAPR-001 (no time limit, approval only for push)?
