# Specification: SNAPR-012 — SnaprKaps Phase 3 Closure, Thai Shaping, Offline OCR, Audio Devices & Mute

> Technology-agnostic specification: describe **what** must happen and **why**, without naming implementation files, libraries, or internal architecture.

## What & Why

- **Problem / Need:** Three real usability gaps block daily adoption of SnaprKaps after Phase 3 screen recording: (1) Thai stacked vowels and tone marks misalign in image text annotations, (2) users still have to open another app to copy text from captured images, and (3) screen recording audio uses only Windows default endpoints with no way to switch microphones/speakers or mute the microphone mid-recording, alongside undocumented Phase 3 workflows and unverified contract closure.
- **Desired Outcome:** Users can type properly shaped Thai annotations, extract and copy text offline from any capture with one click, pick active speaker/microphone sources before recording MP4, mute/unmute their microphone live during recording with a quiet level indicator, read accurate up-to-date user/architecture documentation, and run a signed-off local release build verified blindly against saved evidence.

## User Scenarios

1. **Thai Annotation Shaping:** User opens an image in the editor, picks the Text tool, and types Thai words with stacked tone marks and vowels (such as `ปี่`, `ผู้ใหญ่`, `น้ำ`). Stacked marks sit vertically above their base characters and tone marks sit above upper vowels cleanly inside the measured text box both live and on export.
2. **Offline Text Copy (OCR):** User opens a capture in the editor, clicks the OCR button on the toolbar, waits briefly without any network request, and receives recognized text directly on the clipboard with a clear status confirmation (or a non-blocking notice when no text is found).
3. **Audio Device Selection & Live Mute:** In the recording setup bar (MP4 mode), user can cycle through active desktop playback devices and active microphone capture devices when multiple devices exist, then start recording and click a live Mic button on the floating recording bar to mute or unmute the microphone mid-clip while viewing a subtle non-blinking audio activity bar.
4. **Documentation & Release Verification:** Project docs accurately describe Phase 3 screen recording, Thai text shaping, and offline OCR without invalidating existing benchmark evidence tables; full automated DoD checks pass, and a blind independent verifier reviews the change against requirements.

## Edge Cases

- Empty, tiny, or blank images run through OCR cleanly without crashing or overwriting the clipboard on empty text; machines missing a user OCR language pack return a clear non-fatal notice.
- Previously selected audio device IDs that are disconnected before recording fall back cleanly to the active default audio endpoint.
- Muting the microphone live still drains input buffers so audio stays synced to video when unmuted later, outputting silence while muted.
- Thai combining marks attached to Latin or mixed strings follow their base font run cleanly without dropping glyphs or overflowing measured bounds.

## Explicit Non-Goals

- Cloud OCR APIs, external native C/C++ OCR binaries, or network-connected features.
- Video trimming, webcam picture-in-picture, cursor click-rings, or GPU/CPU hardware encoder rewrites.
- Merging `feat/phase3-screen-recording` into `main` or pushing commits to remote (`origin`).
- Rewriting the editor UI framework away from the existing window stack.

## Open Ambiguities

- None (all 4 tracks, local-commit-only Git scope, and full Task Contract + Blind Verifier rigor confirmed with owner on 2026-12-05).
