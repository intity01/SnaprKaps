# Learnings

One fact per file. Check that the claims still hold: `tc.py memory-check tasks/learnings`  <!-- memory-check: ignore -->

| date | learning | task | tags |
|---|---|---|---|
| 2026-11-23 | [egui-directx11 0.8 Texture::update_partial handles only ImageData::Font; a partial update of a co...](2026-11-23-egui-directx11-0-8-texture-update-partial-handle.md) | SNAPR-002 | egui, directx11, dependency |
| 2026-11-23 | [Windows sleep() rounds up to the timer resolution (~15.6 ms by default); synthetic input for fram...](2026-11-23-windows-sleep-rounds-up-to-the-timer-resolution.md) | SNAPR-002 | bench, windows, timing |
| 2026-11-23 | [Direct3D 11 destroys released textures and swap chains lazily; call ClearState and Flush on the i...](2026-11-23-direct3d-11-destroys-released-textures-and-swap.md) | SNAPR-002 | directx11, memory |
| 2026-11-23 | [Keep a frozen copy of the benchmark JSON that the docs cite; run-dod rewrites bench.json every ru...](2026-11-23-keep-a-frozen-copy-of-the-benchmark-json-that-th.md) | SNAPR-002 | docs, evidence |
| 2026-11-29 | [Do not run SendInput-based GUI benchmarks from a sandboxed shell: its desktop is not WinSta0\Defa...](2026-11-29-do-not-run-sendinput-based-gui-benchmarks-from-a.md) | SNAPR-004 | bench, windows, testing |
| 2026-11-29 | [A flip-model swap chain can stall Present during a real mouse drag when DWM switches planes; a bl...](2026-11-29-a-flip-model-swap-chain-can-stall-present-during.md) | SNAPR-004 | directx11, dwm, timing |
| 2026-11-29 | [Drop the app explicitly at the end of the message loop; relying on a thread-local destructor at p...](2026-11-29-drop-the-app-explicitly-at-the-end-of-the-messag.md) | SNAPR-004 | windows, shutdown |
| 2026-12-02 | [On a hybrid-GPU laptop, DXGI outputs cannot tell which adapter drives the screen (the discrete GP...](2026-12-02-on-a-hybrid-gpu-laptop-dxgi-outputs-cannot-tell.md) | SNAPR-011 | directx, gpu, windows |
| 2026-12-05 | [Use scoped MTA worker thread with RoInitialize for WinRT Windows.Media.Ocr calls from STA UI threads](2026-12-05-use-scoped-mta-worker-thread-with-roinitialize-f.md) | SNAPR-012 | winrt, ocr, threading |
| 2026-12-05 | [Put task logs and contract YAML in verification.packet_exclude when running tc.py check-packet ag...](2026-12-05-put-task-logs-and-contract-yaml-in-verification.md) | SNAPR-012 | task-contract, verification |
| 2026-12-14 | [A start-with-Windows check must compare where the Run value points with the running exe, not only...](2026-12-14-a-start-with-windows-check-must-compare-where-th.md) | SNAPR-014 | startup, registry, migration |
| 2026-12-15 | [A recorder's timing gauge must first check that the source changes fast enough (paint rate above ...](2026-12-15-a-recorder-s-timing-gauge-must-first-check-that.md) | SNAPR-015 | recording, measurement, gauges |
| 2026-12-15 | [Pause/resume in a shared audio-video clock needs a test that resumes and reaches the next slot; t...](2026-12-15-pause-resume-in-a-shared-audio-video-clock-needs.md) | SNAPR-015 | recording, clock, testing |
| 2026-12-15 | [A probe negative control is caught only when the expected reason is an exact element of reasons; ...](2026-12-15-a-probe-negative-control-is-caught-only-when-the.md) | SNAPR-016 | probe, negative-control |
| 2026-12-15 | [Diff file gates against git merge-base HEAD <base>, not the base tip, when other sessions commit ...](2026-12-15-diff-file-gates-against-git-merge-base-head-base.md) | SNAPR-016 | git, scope |
| 2026-12-15 | [Design interview round 1 must ask UI language, words vs icons on floating bars, and for a referen...](2026-12-15-design-interview-round-1-must-ask-ui-language-wo.md) | SNAPR-016 | design, interview |
| 2026-12-15 | [egui on an sRGB render target blends low-alpha white in linear light, so a 5-9% white plate is ne...](2026-12-15-egui-on-an-srgb-render-target-blends-low-alpha-w.md) | SNAPR-017 | egui, ui |
| 2026-12-15 | [Mica shows behind an HWND blt-model swap chain (DXGI_SWAP_EFFECT_DISCARD) after DwmEnableBlurBehi...](2026-12-15-mica-shows-behind-an-hwnd-blt-model-swap-chain-d.md) | SNAPR-017 | dwm, ui |
| 2026-12-15 | [Compare a built UI with its picked mock-up as two pictures side by side, not with the direction text](2026-12-15-compare-a-built-ui-with-its-picked-mock-up-as-tw.md) | SNAPR-017 | ui, design, review |
| 2026-12-16 | [egui Slider fixed_decimals rounds the stored value when the slider is merely drawn; use max_decim...](2026-12-16-egui-slider-fixed-decimals-rounds-the-stored-val.md) | SNAPR-018B | egui, ui, settings |
| 2026-12-17 | [Direct2D MIN blend with a transparent brush changes nothing; cut a hole with COPY blend](2026-12-17-direct2d-min-blend-with-a-transparent-brush-chan.md) | SNAPR-018A | direct2d, shadow |
| 2026-12-17 | [A Direct3D device of its own costs a window about 18 MB of private memory; share the app's](2026-12-17-a-direct3d-device-of-its-own-costs-a-window-abou.md) | SNAPR-018A | memory, direct3d |
| 2026-12-17 | [Only a screen capture with WDA_NONE shows window order and shadows of a layered live window; offl...](2026-12-17-only-a-screen-capture-with-wda-none-shows-window.md) | SNAPR-018A | testing, win32 |
| 2026-12-18 | [check_docs.py fails in a fresh git worktree: the benchmark evidence JSON it compares (tasks/SNAPR...](2026-12-18-check-docs-py-fails-in-a-fresh-git-worktree-the.md) | SNAPR-019 | worktree, dod, evidence |
| 2026-12-18 | [OCR layout rules tuned on prose break on screenshots of code, label lists, settings pages and cha...](2026-12-18-ocr-layout-rules-tuned-on-prose-break-on-screens.md) | SNAPR-019 | ocr, testing, heuristics |
