# Screen recording to MP4 (and GIF later)

Collected 2026-11-24 from Microsoft Learn, crate metadata (`cargo info`, run 2026-11-24), crate
source in the local cargo registry, and read-only queries on the owner's machine (Windows 11 IoT
Enterprise LTSC 24H2, build 26100.9550). No spike was run (owner's choice: read-only queries
only), so every speed, CPU and file-size number for screen content is **not measured**.
Anything not checked is marked **not verified**.

## Owner answers (2026-11-24)

| Question | Answer |
| --- | --- |
| Format | **MP4 first, GIF later** |
| Longest recording | **Short, up to 30 s** |
| Audio | **None in the first round** |
| Where the file goes | **Auto-save folder**, **copy the file to the clipboard**, **ask where to save every time** |
| fps | **30, with 60 as a setting** |
| Area | **Full screen only** |
| What may run during research | Read-only queries only |

## What already exists

- snapr already captures monitors with Windows.Graphics.Capture (WGC) into one D3D11 device
  (`crates/snapr-capture`). The device is created on the **default adapter**, falling back to WARP
  ([gpu.rs:27](../../crates/snapr-capture/src/gpu.rs#L27)).
- The SNAPR-003 spike measured WGC on single windows: creating a capture item took 50–90 ms and
  the first frame came 72–122 ms after that; `SetIsBorderRequired(false)` succeeded but the
  missing border was not checked by eye ([SNAPR-003.spike-wgc.md](../../tasks/SNAPR-003.spike-wgc.md)).
  Monitor capture start-up time for recording is **not measured**.

## Measured on the owner's machine

GPUs (`Win32_VideoController`): **NVIDIA GeForce RTX 2050** (driver 32.0.16.2114) and
**AMD Radeon Graphics** (driver 32.0.32029.2010). Which one drives the screen is **not verified**.

Video encoder MFTs registered under `MFT_CATEGORY_VIDEO_ENCODER` (registry, read-only).
`MFTFlags=4` is `MFT_ENUM_FLAG_HARDWARE`
([_MFT_ENUM_FLAG](https://learn.microsoft.com/en-us/windows/win32/api/mfapi/ne-mfapi-_mft_enum_flag)):

| Encoder | MFTFlags | Kind |
| --- | --- | --- |
| NVIDIA H.264 Encoder MFT | 4 | hardware |
| NVIDIA HEVC Encoder MFT | 4 | hardware |
| AMDh264Encoder | 4 | hardware |
| AMDh265Encoder | 4 | hardware |
| AMDav1Encoder | 4 | hardware |
| H264 Encoder MFT | (none) | Microsoft software encoder |
| WMVideo8/9, H263, MPEG-2 | - | not useful here |

There is **no Microsoft software HEVC encoder** registered; HEVC exists here only as hardware.

WGC session properties present on this build (`ApiInformation.IsPropertyPresent`, all `True`):
`IsCursorCaptureEnabled`, `IsBorderRequired`, `DirtyRegionMode`, `MinUpdateInterval`,
`IncludeSecondaryWindows`.

## Frames: Windows.Graphics.Capture

- **Cursor.** `IsCursorCaptureEnabled` (added in Windows 10 2004) draws the cursor into the frame,
  so no cursor code is needed.
  ([GraphicsCaptureSession](https://learn.microsoft.com/en-us/uwp/api/windows.graphics.capture.graphicscapturesession?view=winrt-26100))
  Click highlights or key overlays would be our own drawing: not researched, see questions.
- **fps cap.** `MinUpdateInterval` exists (windows 0.62.2: `IGraphicsCaptureSession5`) and is
  present here, but Microsoft's page has no description of what it does
  ([MinUpdateInterval](https://learn.microsoft.com/en-us/uwp/api/windows.graphics.capture.graphicscapturesession.minupdateinterval?view=winrt-26100)).
  That setting it to 33.3 ms gives at most 30 frames a second is **not verified**; the fallback
  is to drop frames by timestamp ourselves.
- **Static screen.** Whether WGC sends frames when nothing changes is **not verified**. The
  encoder must cope either way: use each frame's `SystemRelativeTime` as its timestamp (as
  Microsoft's sample does, below) rather than assuming a fixed rate.
- **Memory.** One 1920×1080 BGRA frame is 8,294,400 bytes; 30 s at 30 fps is 900 frames =
  7.46 GB (14.9 GB at 60 fps). Frames cannot be kept until the end: they must be encoded as they
  arrive and only the encoded stream kept.

## Encoding paths

| Path | How | Hardware encoder | GPU frames in | Control | Rust | Verdict |
| --- | --- | --- | --- | --- | --- | --- |
| **A. WinRT `MediaTranscoder` + `MediaStreamSource`** | Microsoft's documented WGC → MP4 sample: BGRA8 input, `MediaStreamSample.CreateFromDirect3D11Surface(frame.Surface, frame.SystemRelativeTime)`, H.264 in MPEG4 set by a `MediaEncodingProfile` ([Screen capture to video](https://learn.microsoft.com/en-us/windows/uwp/audio-video-camera/screen-capture-video)) | `HardwareAccelerationEnabled` property; its default is not stated ([docs](https://learn.microsoft.com/en-us/uwp/api/windows.media.transcoding.mediatranscoder.hardwareaccelerationenabled?view=winrt-26100)) | yes (D3D11 surface) | bitrate, size, fps in the profile; rate-control mode **not verified** | `Media_Core`, `Media_Transcoding`, `Media_MediaProperties` in windows 0.62.2 | Simplest; pull model (`SampleRequested` asks for frames) |
| **B. Media Foundation Sink Writer** | `MFCreateSinkWriterFromURL` picks the MP4 sink from the `.mp4` extension; app pushes samples with timestamps ([Using the Sink Writer](https://learn.microsoft.com/en-us/windows/win32/medfound/using-the-sink-writer)) | off by default; set `MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS` ([docs](https://learn.microsoft.com/en-us/windows/win32/medfound/mf-readwrite-enable-hardware-transforms)) | yes: `MF_SINK_WRITER_D3D_MANAGER` takes an `IMFDXGIDeviceManager` ([docs](https://learn.microsoft.com/en-us/windows/win32/medfound/mf-sink-writer-d3d-manager)) | full `ICodecAPI` (rate control, quality, GOP, B-frames, low latency) | `Win32_Media_MediaFoundation` in windows 0.62.2 | **Recommended**: push model fits WGC's `FrameArrived`; most control |
| C. Encoder MFT directly + own MP4 muxer | `IMFTransform` by hand | hardware MFTs "must use the new asynchronous processing model" ([Hardware MFTs](https://learn.microsoft.com/en-us/windows/win32/medfound/hardware-mfts)) | yes | everything | same feature + a muxer | Most code; no gain we need |

Notes on path B:

- The sink writer "does not support video resizing, frame-rate conversion, or audio resampling,
  unless these functions are provided by the encoder"
  ([Using the Sink Writer](https://learn.microsoft.com/en-us/windows/win32/medfound/using-the-sink-writer)).
  It "can perform some format conversions on uncompressed audio and video streams"
  ([MF_READWRITE_DISABLE_CONVERTERS](https://learn.microsoft.com/en-us/windows/win32/medfound/mf-readwrite-disable-converters));
  whether that covers BGRA → NV12 on the GPU is **not verified**.
- The `MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS` page lists `MFCreateSinkWriterFromMediaSink`,
  not `...FromURL`; that the URL variant honours it is **not verified**.
- **Two GPUs.** WGC frames live on snapr's D3D device (default adapter). An encoder on the other
  GPU would need a cross-adapter copy. `MFTEnum2` with `MFT_ENUM_ADAPTER_LUID` lists the MFTs for
  one adapter ([docs](https://learn.microsoft.com/en-us/windows/win32/medfound/mft-enum-adapter-luid)).
  Which MFT the sink writer picks on this machine is **not verified**.

## Codec and colour

- **H.264 (recommended).** Hardware encoders from both GPUs, plus Microsoft's software encoder as
  a fallback. "If a certified hardware encoder is present, it will generally be used instead of
  the inbox system encoder." The software encoder accepts only I420, IYUV, **NV12**, YUY2 and
  YV12 input (no BGRA), supports Baseline, Main and High profiles, and defaults to no B-frames and
  low-latency slice encoding.
  ([H.264 Video Encoder](https://learn.microsoft.com/en-us/windows/win32/medfound/h-264-video-encoder))
- **BGRA → NV12** therefore has to happen somewhere. The Video Processor MFT does colour-space
  conversion and resizing with "GPU-accelerated video processing, using Microsoft Direct3D 11";
  4:2:0 formats round odd rectangles to even sizes (its example rounds `{1, 0, 319, 240}` to
  `{2, 0, 320, 240}`), so frame sizes should be even.
  ([Video Processor MFT](https://learn.microsoft.com/en-us/windows/win32/medfound/video-processor-mft))
- **HEVC.** Hardware only on this machine (table above), and Microsoft documents a single
  profile for its own HEVC encoder (`Main_420_8`).
  ([H.265 / HEVC Video Encoder](https://learn.microsoft.com/en-us/windows/win32/medfound/h-265---hevc-video-encoder))
  Whether other people's PCs and chat apps play HEVC MP4 without an extra codec is **not verified**;
  for short clips that get shared, H.264 is the safer default.
- **AV1.** An AMD AV1 MFT is registered; playback support elsewhere is **not verified**. Not now.

## Rate control and file size

The encoder's modes: CBR, peak-constrained VBR, **quality-based VBR** (`AVEncCommonQuality`
1–100, default 70; or `AVEncVideoEncodeQP`, default 24) and unconstrained VBR (the default,
target from `MF_MT_AVG_BITRATE`). "In CBR and unconstrained VBR modes, the average bit rate
determines the final size of the file."
([H.264 Video Encoder](https://learn.microsoft.com/en-us/windows/win32/medfound/h-264-video-encoder))

So with a fixed average bit rate, size is arithmetic (bit rate × seconds ÷ 8):

| Average bit rate | 30 s clip | 1 minute |
| --- | --- | --- |
| 4 Mbit/s | 15 MB | 30 MB |
| 8 Mbit/s | 30 MB | 60 MB |
| 12 Mbit/s | 45 MB | 90 MB |

With quality-based VBR the encoder holds a quality level instead, so size follows how much the
screen changes; how small that is for typical screen work is **not measured**. Which modes NVIDIA's and AMD's MFTs
support beyond the certification list is **not verified**.

## Audio (not in the first round)

For later: WASAPI loopback captures "the system mix that is being played by the audio engine"
from a render endpoint
([Loopback Recording](https://learn.microsoft.com/en-us/windows/win32/coreaudio/loopback-recording));
the microphone is an ordinary WASAPI capture stream. `Win32_Media_Audio` exists in windows
0.62.2. The AAC encoder, A/V sync and mixing were **not researched**.

## Where the file goes

- **Auto-save:** same folder and naming as captures (`snapr_YYYY-MM-DD_HH-MM-SS.mp4`).
- **Clipboard:** `CF_HDROP` carries "the locations of a group of existing files" as a `DROPFILES`
  structure ([Shell Clipboard Formats](https://learn.microsoft.com/en-us/windows/win32/shell/clipboard)),
  so the MP4 must be on disk first: copying works after auto-save or after Save As, not before.
  Which apps accept a pasted file (Discord, LINE, Explorer) is **not verified**.
- **Ask every time** and **auto-save** were both chosen: see question 1.

## GIF (later)

GIF is 256 colours per frame, so each frame needs a palette (quantisation), then LZW.

| Option | Licence (`cargo info`) | C code | Notes | Verdict |
| --- | --- | --- | --- | --- |
| `gif` 0.14.2 | MIT OR Apache-2.0 | no | image-rs; default feature `color_quant`; frame delay "in units of 10 ms"; frames have `left`/`top`/`width`/`height` (sub-rectangles) and `Repeat::Infinite` (crate source `src/common.rs`, `src/encoder.rs`) | **Use** (writer) |
| ↳ `weezl` 0.2.1 (LZW, used by `gif`) | MIT OR Apache-2.0 | no | rust-version 1.88 | fine |
| `color_quant` 2.0.0 (NeuQuant) | **MIT** | no | used by `Frame::from_rgba_speed`: `speed` 1–30, "10 is a good compromise", panics outside 1–30; palette per frame | Simplest |
| `quantette` 0.6.0 | MIT OR Apache-2.0 | no | Wu ("fast but still quite good") and k-means ("high quality"), Oklab, optional threads (README); deps `bitvec`, `libm`, `ordered-float` are **MIT**, `wide` Zlib OR Apache-2.0 OR MIT, `palette` MIT OR Apache-2.0; rust-version 1.90 | **Recommended** quantiser |
| `exoquant` 0.2.0 | MIT | no | not looked at further | - |
| `imagequant` 4.4.1 | **GPL-3.0-or-later** | no | high quality | **Refused** (licence) |
| `gifski` 1.34.0 | **AGPL-3.0-or-later** | no | built on imagequant | **Refused** (licence) |
| WIC GIF encoder (`CLSID_WICGifEncoder`) | part of Windows | none of ours | "does not support any basic WIC options and does not provide custom encoder options"; delay via `/grctlext/Delay`, loop via `/appext` metadata ([GIF Format Overview](https://learn.microsoft.com/en-us/windows/win32/wic/gif-format-overview), [metadata queries](https://learn.microsoft.com/en-us/windows/win32/wic/-wic-native-image-format-metadata-queries)) | Possible; palette quality and speed **not verified** |

Notes:

- **Timing.** With 10 ms units, 30 fps (33.3 ms) cannot be exact; 25 fps (40 ms) or 50 fps
  (20 ms) can.
- **Source of GIF frames.** Since MP4 comes first, a GIF can be made from the finished MP4:
  `MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS` also applies to the source reader (same page as
  above), and the Video Processor MFT can scale down. That keeps one recording path.
- **Size.** Only an upper bound is known: at 1920×1080 one index byte per pixel is 2,073,600
  bytes per frame, so 30 s at 25 fps is 1.56 GB *before* LZW and before sending only the changed
  rectangle per frame (960×540 is a quarter of that). Real sizes and encode speed are
  **not measured**.
- **Licences, for context.** The current lock file already contains MIT-only crates
  (`redox_syscall`, `simd-adler32`, `strict-num`, `winnow`, `zmij`), Apache-2.0-only
  (`ab_glyph`, `owned_ttf_parser`), BSD-3-Clause (`tiny-skia`) and Zlib (`zlib-rs`)
  (`cargo metadata --locked --offline`). The refused case in SNAPR-004 was the extra IJG term.
  See question 4 for MIT-only GIF crates.
- **rust-version.** The workspace says 1.85, but `image` 0.25.10 (already used) needs 1.88 and
  `quantette` needs 1.90 (`cargo info`). The toolchain here is 1.100.

## Recommendation

1. **MP4 with the Media Foundation Sink Writer (path B), H.264, hardware encoder enabled,** fed
   from WGC monitor capture on snapr's existing D3D device, with frame timestamps from
   `SystemRelativeTime`, cursor on, 30 fps by default and 60 as a setting. Write straight to the
   output file; keep nothing raw in memory.
2. Convert BGRA → NV12 on the GPU (Video Processor MFT or the sink writer's own converter,
   whichever the spike shows stays on the GPU).
3. Quality-based VBR rather than a fixed bit rate, so quiet screens should cost few bytes
   (to be measured); pick the quality level from measurements.
4. **GIF later:** `gif` + `quantette` (Wu), made from the finished MP4, 25 fps, sub-rectangle
   frames. `imagequant` and `gifski` are out on licence.
5. **Before a task contract:** a small spike (needs your yes, and only while SNAPR-004 is not
   benchmarking) to answer what this note could not: which GPU and MFT get picked, whether BGRA
   goes in without a CPU copy, CPU % and dropped frames at 30 and 60 fps, what
   `MinUpdateInterval` does, and real MB per 30 s for typical screen work.

## Questions for the owner (ถามเจ้าของงาน)

1. เลือกทั้ง "บันทึกใน auto-save" และ "ถามที่บันทึกทุกครั้ง": ต้องการให้ทำทั้งสองอย่างทุกครั้ง (มีสองไฟล์)
   หรือเป็นตัวเลือกใน settings (ค่าเริ่มต้นแบบไหน)
2. เคอร์เซอร์: แสดงเคอร์เซอร์อย่างเดียว (WGC ทำให้) / เพิ่มวงตอนคลิก / เพิ่มปุ่มที่กด / ไม่แสดง
3. เริ่มและหยุดอัดอย่างไร: hotkey แยก (เช่น Ctrl+Alt+R; Win+Shift+R ใช้ไม่ได้) / ปุ่ม Record บนแถบของ SNAPR-003 / ทั้งสอง
   และพอครบ 30 วิให้หยุดเองไหม
4. crate ที่เป็น MIT อย่างเดียว (เช่น `color_quant`, และ `bitvec`/`libm`/`ordered-float` ที่ `quantette` ใช้) รับได้ไหม
   (ใน Cargo.lock ตอนนี้มี crate MIT อย่างเดียวอยู่แล้วหลายตัว)
5. ยอมให้ทำ spike เล็ก (โฟลเดอร์ใหม่ เช่น `spikes/recording/`) ตอนที่ SNAPR-004 ไม่ได้วัด benchmark ไหม
   ภาพทดสอบ: ภาพสังเคราะห์อย่างเดียว (ไม่จับจอคุณ) หรือจับจอจริง 10 วิแล้วลบไฟล์ทันที
6. จอสองการ์ดจอ (NVIDIA + AMD): ถ้า encoder ของการ์ดที่ต่อจออยู่ใช้ได้ ใช้ตัวนั้นเลย (ไม่ต้องคัดลอกข้าม GPU) โอเคไหม
