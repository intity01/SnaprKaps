# SNAPR-018A decision log

- 2026-12-16 Contract confirmed by the owner. Start commit b68a518 (design/snapr-018-bars, fast-forward).
- 2026-12-16 Owner: the saved bar closes by itself after 8 s, not while the pointer is on it; a failed save stays until closed.
- 2026-12-16 Owner: more features of the `windows` crate (Windows Composition) may be switched on if the spike picks them.
- 2026-12-16 Owner: spike test windows and screen grabs may run from the agent shell. Never SnaprKaps.exe.
- Controls that the mock-up leaves out stay (audio device list, drawing tools, low disk, Original size) and open as glass panels above the bar.
- 2026-12-16 Spike done (tasks/SNAPR-018A.spike.md): recording bar = Windows Composition host backdrop; capture bar = one Direct2D blur of the frozen picture.

## Capture bar

- The mock-up's small greys fail 4.5:1 over white. One lighter colour (`NOTE`) replaces them; everything else keeps its colour.
- Lists are 40% denser than the bar (`MENU_SOLID`), so small text reads over a busy picture. App and window lists are 320 wide: window titles need it.
- The bar is solid until the frozen picture is there, then turns to glass over 120 ms. The hotkey still answers at once.
- The first frame shows the final look: no opening animation between the hotkey and the bar.
- A button lights up at once under the pointer; its name comes after 1 s, as before.
- A bar that was dragged stays there for that capture only.
- The dimming of the screen stays at 55%, as before.

## Recording bar

- One piece of glass = two windows: one exactly as large as the glass, which takes the mouse, and a click-through one over it for the shadow and the names. A single larger window would take clicks beside the bar.
- The panel over the bar (sizes, devices, drawing tools) is a second piece. Glass over glass would show a brighter patch.
- The drawing tools keep their own row over the bar while drawing is on. The mock-up shows only the pen button.
- "Change target" keeps the size or window name in its tip.
- The countdown's number stands in the middle of the area; the mouse goes through it. Clicking it used to start at once: "Start now" and Enter do that.
- With the countdown off the bar goes straight to recording, without a flash of "Get ready".
- The meter shows the louder of system sound and microphone, the last seven readings.
- The clip's picture does what Settings > Record says a click on the notice does. Opening the clip or its folder closes the bar.
- A failed save says what to do next; what Windows said is the tip of that text, cut at 120 characters, and goes to the log in full.
- The old notice stays for pictures, and for a recording whose bar is already gone.
- The bar's blur is a little softer than the mock-up's: Windows sets its strength.
- Only the Windows setting "Transparency effects" switches to solid. When Windows drops the blur for battery saving, the glass shows Windows' own fallback.
- The old GDI drawing files of the bar are gone with their tests; the new tests measure the drawn picture.
- The windows of the bar ask for a timer only while something moves. At rest there is only the 250 ms tick that reads keys, as before.

## Found on the real screen (2026-12-17)

- The soft shadow was never cut out under the glass: Direct2D's MIN blend ignores a clear brush. On the recording bar, whose shadow lies in a window above the glass, it darkened everything. Cut with COPY now, with a test.
- The panel's shadow dulled the bar under it: the bar's windows now stand over the panel's (raised last).
- The clock of a GIF near its limit was coral words, 3.0:1 over a white page. It is white on the red of "Discard?" now.
- The bar was drawn once for every report of the mouse. At most 60 times a second now; the sound meter moves 30 times a second.
- A graphics device of its own cost the bar about 20 MB. It shares the app's.
- Cost (release build, `glass_still_recording_bar_on_screen_...`, 7 runs): 22.1 to 22.8 MB more with the bar open, 0.22 to 0.74% of the machine's processor while recording with sound, no drawing at rest. One earlier run showed 25.5 MB, before the pacing of the mouse was measured apart. About 10 MB of it is Direct2D's blur effect, which makes the shadow. Not counted: 4.9 MB for Direct2D and fonts, which the capture bar has loaded by then.

## First review (2026-12-17)

Twelve findings, verdict "accept with fixes". Fixed: a late result of a discarded recording no longer takes the bar of a newer one, and no result is lost; a failed save stays open when the capture hotkey is pressed; the bar lets go of the pointer when the button is up; a window that cannot be kept out of captures is logged; failed drawing leaves the target alone; a panel beside a screen edge opens over its button; contrast is also measured on small second lines and on names. The number of the countdown was not off the middle, the picture was cut; a test says so now.

Left as they are: after the graphics device was lost the saved bar shows no first frame (it stays up 8 s); a message that arrives while the bar itself works is let go, and no case of that was found. The blur of the recording bar is softer than the contract's 16 px: for the owner to judge.

## Second review (2026-12-17)

Verdict "accept", nothing to fix. One of its remarks was taken up all the same: the fix for a panel at a screen edge had made a bar stay where a wide step pushed it. `Centre` in `rec/motion.rs` now keeps the place the bar wants apart from the place the screen allows, with the test `bar_comes_back_to_its_centre_when_it_narrows_at_an_edge`. That the number of the countdown stands in the middle is checked by the live test `bar_not_captured_`, which the plain test run leaves out.

## The capture check that failed now and then (2026-12-17)

`bar_not_captured_` failed in one full run and in 11 of 25 repeats, also before any bar was open. The saved pictures showed the taskbar's own window previews over the lower edge of the test picture, not the bar. The test now compares where the app's windows stand, and a part the previews do not reach. With the protection switched off on purpose both tests fail (141,926 and 1,064,000 pixels); with it on, 12 of 12 repeats pass. No code of the app changed.

## Owner's hand test, 2026-12-18: Record and Copy text did nothing

The owner pressed Record and Copy text on the capture bar and saw nothing happen, so no clip was recorded and the saved bar never showed. Cause: the press works, it turns the next drag into a recording or a text copy, but the new look drew those two buttons the same on and off (the old bar drew them lit), and the hint did not change. Fixed: they use the "on" look of the recording bar (yellow, on a light plate), and the hint names the next step. Tests `glass_record_and_copy_text_show_when_they_are_on` (0 pixels differed with the old drawing) and `hint_says_what_comes_next_once_record_or_copy_text_is_on`; the contrast test now includes Record turned on.

## Owner, 2026-12-18 (in this session)

The comparison pictures pass (relayed earlier by SNAPR-016). After the fix to Record and Copy text, the owner approved the other parts "for now" and asked how OCR should handle layout and pictures, and what a Word document would look like. OCR is unchanged by this task: it copies plain text, one line per recognised line. Layout and Word export would be a new task.
