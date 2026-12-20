//! Opens the MP4 file's sink writer: which encoder it uses, and how that one spends its bits.

use std::path::Path;

use windows::Win32::Media::MediaFoundation::{
    eAVEncCommonRateControlMode_Quality, CODECAPI_AVEncCommonQuality,
    CODECAPI_AVEncCommonRateControlMode, CODECAPI_AVEncMPVGOPSize, IMFAttributes, IMFByteStream,
    IMFDXGIDeviceManager, IMFSinkWriter, MFCreateAttributes, MFCreateSinkWriterFromURL,
    MFTranscodeContainerType_MPEG4, MF_LOW_LATENCY, MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS,
    MF_SINK_WRITER_D3D_MANAGER, MF_TRANSCODE_CONTAINERTYPE,
};
use windows_core::{HSTRING, PCWSTR};

use crate::model::h264_bitrate;
use crate::mp4_d3d::device_manager;
use crate::mp4_hw::writer_uses_hardware;
use crate::mp4_rate::{RateLimit, QUALITY};
use crate::mp4_types::{audio_in_type, audio_out_type, video_in_type, video_out_type};

/// Seconds between whole pictures. One a second was most of the file of a still screen.
const KEY_SECS: u32 = 2;

/// How the encoder spends its bits.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Bits {
    /// As many as the picture needs: a still screen takes almost none.
    Quality,
    /// Around a fixed rate. The software encoder makes far larger files with `Quality`.
    Rate,
}

/// A file ready to write.
pub(crate) struct Opened {
    pub writer: IMFSinkWriter,
    pub video: u32,
    pub audio: Option<u32>,
    /// A graphics card does the work.
    pub hardware: bool,
    /// Present when the bits follow the picture.
    pub limit: Option<RateLimit>,
}

/// Opens `path` for `(width, height, fps)` pictures. Call with Media Foundation started.
pub(crate) fn open_file(
    path: &Path,
    video: (u32, u32, u32),
    with_audio: bool,
) -> Result<Opened, String> {
    let (width, height, fps) = video;
    let open = |hw, gpu: Option<IMFDXGIDeviceManager>, bits| {
        let (writer, video, audio) = open_writer(path, video, with_audio, hw, gpu.as_ref(), bits)?;
        let hardware = writer_uses_hardware(&writer, video);
        let limit = (bits == Bits::Quality)
            .then(|| RateLimit::new(&writer, video, h264_bitrate(width, height, fps)))
            .flatten();
        Ok::<_, String>(Opened {
            writer,
            video,
            audio,
            hardware,
            limit,
        })
    };
    let fits = |o: &Opened| o.hardware && o.limit.is_some();
    // With our own graphics device first (opens fast), else the one Windows finds by itself.
    let own = || device_manager().and_then(|m| open(true, Some(m), Bits::Quality).ok());
    let by_windows = || open(true, None, Bits::Quality).ok();
    if let Some(o) = own().filter(fits).or_else(|| by_windows().filter(fits)) {
        return Ok(o);
    }
    let own = || device_manager().and_then(|m| open(true, Some(m), Bits::Rate).ok());
    match own().filter(|o| o.hardware) {
        Some(o) => Ok(o),
        None => open(true, None, Bits::Rate).or_else(|_| open(false, None, Bits::Rate)),
    }
}

/// Encoder settings for [`Bits::Quality`].
fn steady_quality(fps: u32) -> Result<IMFAttributes, String> {
    let mut made: Option<IMFAttributes> = None;
    // SAFETY: fills a local attribute store.
    unsafe {
        MFCreateAttributes(&mut made, 3).map_err(|e| format!("MF encoder setup: {e}"))?;
        let set = made.ok_or_else(|| "MF encoder setup returned null".to_string())?;
        let quality = eAVEncCommonRateControlMode_Quality.0 as u32;
        for (key, value) in [
            (CODECAPI_AVEncCommonRateControlMode, quality),
            (CODECAPI_AVEncCommonQuality, QUALITY),
            (CODECAPI_AVEncMPVGOPSize, fps * KEY_SECS),
        ] {
            set.SetUINT32(&key, value)
                .map_err(|e| format!("MF encoder setup: {e}"))?;
        }
        Ok(set)
    }
}

fn open_writer(
    path: &Path,
    (width, height, fps): (u32, u32, u32),
    with_audio: bool,
    hw: bool,
    gpu: Option<&IMFDXGIDeviceManager>,
    bits: Bits,
) -> Result<(IMFSinkWriter, u32, Option<u32>), String> {
    let url = HSTRING::from(path.as_os_str());
    let mut attrs: Option<IMFAttributes> = None;
    // SAFETY: MF calls on live local COM/MF session.
    unsafe {
        MFCreateAttributes(&mut attrs, 4).map_err(|e| format!("MFCreateAttributes: {e}"))?;
        let attrs = attrs.ok_or_else(|| "MFCreateAttributes returned null".to_string())?;
        attrs
            .SetGUID(&MF_TRANSCODE_CONTAINERTYPE, &MFTranscodeContainerType_MPEG4)
            .map_err(|e| format!("MF container: {e}"))?;
        attrs
            .SetUINT32(&MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, u32::from(hw))
            .map_err(|e| format!("MF hw attr: {e}"))?;
        attrs
            .SetUINT32(&MF_LOW_LATENCY, 1)
            .map_err(|e| format!("MF latency attr: {e}"))?;
        if let Some(gpu) = gpu {
            attrs
                .SetUnknown(&MF_SINK_WRITER_D3D_MANAGER, gpu)
                .map_err(|e| format!("MF device attr: {e}"))?;
        }

        let writer =
            MFCreateSinkWriterFromURL(PCWSTR(url.as_ptr()), None::<&IMFByteStream>, &attrs)
                .map_err(|e| format!("MFCreateSinkWriterFromURL: {e}"))?;

        let out_v = video_out_type(width, height, fps)?;
        let video_stream = writer
            .AddStream(&out_v)
            .map_err(|e| format!("MF AddStream video: {e}"))?;
        let in_v = video_in_type(width, height, fps)?;
        let setup = match bits {
            Bits::Quality => Some(steady_quality(fps)?),
            Bits::Rate => None,
        };
        writer
            .SetInputMediaType(video_stream, &in_v, setup.as_ref())
            .map_err(|e| format!("MF SetInputMediaType video: {e}"))?;

        let audio_stream = if with_audio {
            let out_a = audio_out_type()?;
            let s = writer
                .AddStream(&out_a)
                .map_err(|e| format!("MF AddStream audio: {e}"))?;
            let in_a = audio_in_type()?;
            writer
                .SetInputMediaType(s, &in_a, None::<&IMFAttributes>)
                .map_err(|e| format!("MF SetInputMediaType audio: {e}"))?;
            Some(s)
        } else {
            None
        };

        writer
            .BeginWriting()
            .map_err(|e| format!("MF BeginWriting: {e}"))?;
        Ok((writer, video_stream, audio_stream))
    }
}
