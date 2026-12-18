# SNAPR-018A retrospective

| What went wrong | Real cause | Caught by | Fix |
|---|---|---|---|
| Everything on the recording bar was dark on the real screen | Direct2D's MIN blend ignores a clear brush, so the shadow was never cut out under the glass. The offline pictures draw the shadow under the glass, where it hardly shows | Looking at the picture of the live capture test | COPY blend, and the test `glass_look_shadow_falls_around_the_glass_and_never_on_it` |
| The clock of a long GIF did not read over a white page (3.0:1) | Colour taken from the mock-up, which shows that state over a photo only | `glass_contrast_recording_bar_reads_over_every_backdrop` | White words on red |
| 48 MB for the bar, limit 25 | The bar made a graphics device of its own; the spike had measured on a shared one | The live cost test, written late | It shares the app's device: 22.1 to 22.8 MB |
| The bar was drawn about 75 times a second under a moving mouse | One drawing for every mouse report | The same test, by accident, when a pointer crossed the bar | At most one drawing in 16 ms, with a test |
| The panel's shadow dulled the Stop button | Window order set in one place and undone in another | Looking at the live picture, twice | One place sets the order, the bar last |
| Builds failed for lack of memory | Two sessions compiled at the same time | The compiler | One job, and waiting for free memory |
| A late result of a discarded recording could close the bar of the next one | One slot for results, and no check of which recording it came from | The independent review | Results wait in order, and a discarded one touches no bar. Test `saved_bar_hears_of_every_recording_in_order` covers the order, not the choice of bar |
| A failed save vanished when the capture hotkey was pressed | "Close the old bar" was written with the saved state in mind only | The independent review | A failed save stays until it is closed |
| A bar pushed in by a screen edge never went back to its centre | A fix for the first review wrote the limited place over the wanted one | The second review, as a side remark | Two separate values, with a test |
| The capture check failed now and then | It compared the whole test picture, and the taskbar put its previews over the edge | The full check run, then 25 repeats with the pictures kept | Compare only where the app's windows stand |
| Record and Copy text showed nothing when pressed; the owner found it by hand | The mock-up shows the bar at rest only, and no test pressed them | The owner's hand test | An "on" look and a hint, with tests that draw both states |

## For next time

- A window made of several layers needs a capture of the real screen in the first round. Pictures drawn into memory cannot show the order of windows.
- Measure cost with the same objects the app uses, in round one. The spike was right about the method and silent about the device.
- A test that counts drawings must know where the mouse is. `measured` in `rec/live_tests.rs` repeats a run that the pointer disturbed.
- The contrast test took the best pixel of a whole part, so a weak second line could hide behind a strong first one. Measure each line alone.
- Compare every state a button has in the old code, not only the states the mock-up shows.

## Suggested for the contract template

- For a live window: ask for one screen capture with protection switched off as evidence of every round, not only as the control at the end.
