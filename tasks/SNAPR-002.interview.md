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

## Round 3

| Topic | Answer |
| --- | --- |
| Auto-save default | Off; when turned on in settings: `Pictures\snapr\snapr_YYYY-MM-DD_HH-MM-SS.png` |
| Auto-save writes | Every capture; an edited image is saved again as a separate `_edited` file |
| Click without drag | Captures the window under the pointer (highlighted while hovering) |
| Toast | Bottom right of the monitor where the capture ended, 4 s (longer while hovered), never takes focus |
| SNAPR-001 hand test | Not done yet; DoD item 7 stays open |
| Budget / approval | Same as SNAPR-001: no time limit, approval only before push; independent verifier; 20-run benchmark gates |

Nothing left to ask before writing the contract.
