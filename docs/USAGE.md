# Using SnaprKaps

Every feature in detail. The short version is in the [README](../README.md).

## First run

The first start opens a short setup: the capture shortcut (with a **Try** button that checks
the key reaches SnaprKaps), apps to pin on the capture bar, the frame, then auto-save and **Start
SnaprKaps with Windows**. Closing it part way keeps the defaults and it does not open again;
**Settings → About** can run it again.

## Capture

- **Ctrl+Alt+S** (or your own shortcut): start a capture.
- **Drag** to select a region. The selection can span monitors.
- **Click without dragging** to capture the window under the pointer. While you point, that
  window is highlighted. Over the desktop background, a click takes the whole monitor.
- **Esc** or **right click**: cancel. The clipboard is left untouched.
- **Tray icon**: left click captures, right click shows Capture, Settings and Exit.

| Shortcut (works anywhere) | Action |
| --- | --- |
| Ctrl+Alt+S | Start a capture |
| Ctrl+Alt+F | Capture the screen under the pointer at once |
| Ctrl+Alt+R | Capture the same region again |
| Ctrl+Alt+E | Open the last capture in the editor |
| Ctrl+Alt+V | Start or stop screen recording |

The image goes to the clipboard first. Then a thumbnail appears in the bottom-right corner of
that monitor for 4 seconds (it stays while the pointer is on it). It never takes focus and is
left out of later captures. **Click** it to open the editor. While the pointer is on it, a
**✕** in its corner closes it; a **right click** does too.

Clicking a window on the overlay captures that window directly via `Windows.Graphics.Capture`
(`HWND`) so overlapping windows stay out of the shot (falling back cleanly to the screen-canvas
crop if the window cannot be grabbed individually).

## Replace the Windows capture keys

Turn on **Print Screen opens SnaprKaps** in setup, or **Print Screen also opens the capture
bar** in **Settings → Shortcuts** (off by default):

| Key | With the switch on |
| --- | --- |
| PrintScreen, Win+Shift+S | Opens SnaprKaps's capture bar |
| Alt+PrintScreen | Captures the window in front |
| Win+PrintScreen | Captures every screen to the clipboard and to a file in the auto-save folder (`Pictures\SnaprKaps` unless changed), even with auto-save off |

SnaprKaps's own shortcuts keep working: one you set to one of these keys still does what you set it
to do. It reads these keys with a low-level keyboard hook, on a
thread that does nothing else; no other key is kept or recorded, and no Windows setting is
changed, so quitting SnaprKaps or clearing the box gives the keys back at once. While a window
running as administrator is in front, the keys stay Windows'. This has not been tested on the
Microsoft Store version.

## Capture bar

While a capture is open, a small bar at the top of the screen offers, as icons with a name on
hover:

- **Region, Window, Full screen** (keys 1, 2, 3).
- **Screen buttons**, one per monitor and one for all of them. They have no key until you set
  one in **Settings → Shortcuts** (screens 1–4 and all screens).
- **App buttons** (keys 4–9), off by default (turn them on in **Settings → Capture**): pinned apps first, then the others from the front window back. A click captures
  that app's window even when other windows cover it. Right click an app with several windows
  to pick one; apps that do not fit are in the **more** list.
- **Shape** (key S): the next drag is cut to a rectangle, rounded corners, an ellipse or a circle.
  What is outside the shape is see-through in PNG and WebP, and white where that is not possible
  (JPG, PDF and apps that paste a plain bitmap). The editor still has the whole rectangle, so the
  shape can be changed there.
- **Ratio** (key R): holds the drag to 1:1 or 16:9. Holding **Shift** while dragging gives 1:1.
  Both keys can be changed or cleared in **Settings → Shortcuts**, and both choices start again
  as a plain rectangle with the next capture.
- **Record MP4 / GIF** (`Ctrl+Alt+V`) and **Copy text (OCR)**: toggle screen recording mode or
  1-step offline OCR straight to the clipboard from any selected region, window, or app button.
- **Close**.

**Tab** hides or shows the bar for the current capture. **Settings → Capture** sets the
hint line under the bar (off by default), fading it until the pointer is on it, one screen button instead of
one per monitor, no app buttons (the default) or 4 or 6, top or bottom, and the short animations.

A protected window (for example video with DRM) may come out black; Windows decides that.

## Screen Recording

Press **Ctrl+Alt+V** (or toggle the **Record MP4 / GIF** button on the Capture Bar, or press
**Ctrl+Alt+V** while the bar is open) to pick what to record:

- **Region**: drag any rectangle (at least 16 × 16 pixels; rounded to even dimensions). Before
  clicking **Record**, drag the frame's edges or corners to resize it, or drag the border ring to
  move it.
- **Window lock**: click a window (or pick an app from the Capture Bar) to lock onto that window;
  the recording border and canvas follow moves and resizes and hide if the window is minimized.
- **Fullscreen**: pick a monitor or the all-screens button in Record mode to select the monitor
  with the border inset inside the screen edges.

The floating **Setup** bar lets you pick:

- **Format & FPS**: `MP4` (H.264 + optional AAC audio at `30` or `60` fps) or `GIF` (animated
  GIF89a at `15` or `20` fps; wider captures are scaled down to 1280 px wide).
- **Audio** (`MP4` only): toggle `Desktop` (WASAPI loopback) and `Mic`. When multiple active
  devices exist, **right-click** `Desktop` or `Mic` to cycle through them.
- Click the target badge on the left to reselect, or **×** / `Ctrl+Alt+V` to cancel.

While recording, the bar shows elapsed time, **Draw**, **Pause** / **Resume**, **Stop** (or
press `Ctrl+Alt+V`), and—when recording `MP4` with `Mic` enabled—a live **Mic** mute toggle with
an activity meter bar:

- **Draw**: toggle live annotation mode to sketch directly on screen with **Pen**, **Arrow**,
  **Rect**, and a fading **Laser** pointer in 5 colours, plus **Undo** and **Clear**. Strokes are
  composited into the recorded frames without capturing the floating bar or border frame.
- **Delivery**: recordings are saved to your clips folder (`Videos\SnaprKaps` unless changed in
  **Settings → Record**) as `SnaprKaps_YYYY-MM-DD_HH-MM-SS.mp4` / `.gif`, copied to
  the clipboard as a file drop (`CF_HDROP`) for direct pasting, and shown in a thumbnail toast.
  A click opens the clip or its folder, as set in **Settings → Record**.

## Frame

A frame puts the capture on a background with padding, rounded corners and a shadow:
gradients made by SnaprKaps, a solid colour, your own picture, or a blur of the capture itself;
free, 16:9, 1:1 or 4:3; and an optional window bar with three dots. It is **off** by default.
When on, the clipboard, the thumbnail and auto-save all get the framed picture. The editor
opens the capture without the frame, has a **Frame** panel with a live preview for that image,
and adds the frame on Copy and Save.

## Editor

Each capture opens in its own window; several can be open at once. An image that fits the work
area opens at 100% (one image pixel = one screen pixel) with the window fitted to it; a larger
image opens fitted to the window. The toolbar shows icons with short labels
in separated groups, with prominent **Copy** and **Save** buttons
at the top right.

| Key | Tool |
| --- | --- |
| V | Select: click any shape (with any tool) to select, drag to move, drag handles to resize or move arrow ends, Delete or Backspace to remove |
| A | Arrow |
| R | Rectangle |
| P | Pen |
| H | Highlighter (see-through) |
| T | Text (Enter or a click outside finishes, Shift+Enter adds a line) |
| N | Numbered step (counts up by itself) |
| B | Blur |
| M | Pixelate |
| C | Crop: pick its shape and ratio on the bar, or **Spotlight** to keep the whole picture and darken the rest |
| Ctrl+R, Ctrl+Shift+R | Turn the picture 90° right or left |

| Key | Action |
| --- | --- |
| Ctrl+Z | Undo |
| Ctrl+Y or Ctrl+Shift+Z | Redo |
| Ctrl+wheel | Zoom 10%–800% about the pointer (also toolbar zoom buttons and percentage) |
| Ctrl+0 / Ctrl+1 | Fit image to window / zoom to 100% |
| Wheel / Shift+wheel / Space+drag / middle or right drag | Pan across the image |
| Ctrl+C | Copy the edited image (PNG and bitmap); keeps the window open |
| Ctrl+S | Save as PNG, JPG (quality 90), PDF (one page, lossless at 96 DPI), or WebP (lossless) |
| Esc | Deselect |

These are the defaults; **Settings → Shortcuts** changes any of them.

Every shape stays editable (move, recolour, change width, retype text), also after you copy:
click an existing shape with any tool to select and move or resize it, or drag on empty space to
draw a new shape. Zooming never changes the exported image. Saving remembers the last chosen
format while SnaprKaps is running; on a successful save the editor window closes and a toast shows
the thumbnail, file name and folder (click to open Explorer with the file selected). Failed saves
keep the window open and show the reason. Blur and pixelate are saved into the exported
picture and cannot be taken off. Short text under them can sometimes be guessed, so crop a password
out instead of blurring it.

Text annotations use `rustybuzz` OpenType shaping (with `ab_glyph` rasterization across the system
font fallback chain), so stacked Thai vowels, tone marks, and combining characters align cleanly
both live and on export.

The toolbar **OCR** button extracts text from the current (or cropped) image 100% offline via
`Windows.Media.Ocr` and copies the recognized text directly to the clipboard, or shows a brief
status notice if no text is found or no OCR language pack is installed.

## Settings

Right click the tray icon and choose **Settings**. A change applies at once, without a Save
button. Tabs:

- **Capture**: the capture bar with a live picture of it, and the apps pinned to it.
- **Record**: size, frame rate, sound, countdown and the clips folder.
- **Editor**: the frame with a live picture of it, the line width and the colours.
- **Shortcuts**: the keys that work anywhere, then those of the capture bar and of the editor.
- **General**: start with Windows, the yellow border, auto-save and the screenshots folder.
- **About**: the version, the settings file and setup.

To change a shortcut, click its keys and press the new ones. While it is waiting and the
settings window is in front, SnaprKaps reads the keyboard with a low-level hook, so a combination
that Windows or another app holds reaches the box instead of acting; the hook is removed as soon
as a key is recorded or you click the keys again, and nothing is stored. SnaprKaps says when Windows keeps that
key for itself, when another app has it, or when it duplicates another shortcut. A shortcut
that works anywhere needs Ctrl, Alt or Win; PrintScreen, Pause and F13–F24 may be used alone.
Win+Shift+S cannot be used: Windows keeps it for its own Snipping Tool. On the capture bar,
Esc always cancels, so no other bar action can use it. A new shortcut is registered before the
old one is let go; if another app has it, or the file cannot be saved, the old one stays.

The settings live in `%APPDATA%\SnaprKaps\settings.toml`. SnaprKaps writes it when you change a setting or
finish setup (and, if you close setup part way, writes a file of commented-out defaults).
Saving keeps your comments. If the file changed on disk while the window was open, SnaprKaps asks
whether to reload it or overwrite it. A file too broken to edit is replaced only after you
confirm it, and its old text is lost. Editing the file by hand takes effect at the next start.
**About** shows the path SnaprKaps uses and opens its folder. In the Microsoft Store version Windows
may keep the file in the app's private folder instead; that has not been tested yet, and the
path shown is the `%APPDATA%` one.
Any setting that cannot be used falls back to its default on its own, and SnaprKaps shows one
warning listing what it ignored.

```toml
hotkey = "Ctrl+Alt+S"
palette = ["#FF3B30", "#FF9F0A", "#FFD60A", "#30D158", "#0A84FF", "#BF5AF2", "#000000", "#FFFFFF"]
width = 4                      # starting stroke width, 1–64
autosave = false
autosave_folder = 'D:\Shots'    # optional; default is your Pictures folder + \SnaprKaps
pinned_apps = ["brave.exe"]

[bar]
hint = false
position = "top"               # or "bottom"
max_apps = 0                   # or 4, 6 (app buttons; 0 = none)

[frame]
enabled = false
background = "slate_dusk"      # a gradient name, "#RRGGBB", "blur" or "image:C:\\path.png"
padding = 64
corner_radius = 12
shadow = 0.55
aspect = "auto"                # "16:9", "1:1" or "4:3"
window_bar = false
```

## Start with Windows

Turn it on in setup or **Settings → General**. The installer version uses your account's
startup list (`HKCU\...\Run`, value `SnaprKaps`); the Microsoft Store version uses a Windows
startup task. If you turned SnaprKaps off in Windows (Task Manager or Settings), SnaprKaps says so
and links to the Windows page.

## Auto-save

With auto-save on, every capture is also written to the folder as
`SnaprKaps_YYYY-MM-DD_HH-MM-SS.png` (local time), and every Ctrl+C or Ctrl+S in the editor writes
`..._edited.png`. Existing files are never overwritten: a name that is taken gets `_2`, `_3`
and so on. Files are written on a background thread after the clipboard copy, so capturing is
not slowed down. If a file cannot be written, SnaprKaps shows a warning and carries on.

## Updates, and what SnaprKaps writes

`SnaprKaps.exe` has no network code (`tasks/check_offline.py` checks it) and sends nothing, so it
does not look for updates: the Microsoft Store updates its version, and a new installer is on the
Releases page. SnaprKaps writes to disk only: the settings file, the local log
(`%LOCALAPPDATA%\SnaprKaps\logs`), the start-with-Windows entry when you tick it, files you save,
recordings, and auto-save files when it is on.
