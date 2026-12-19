//! Media Foundation H.264 / NV12 + AAC / PCM media type builders and COM guard.

use windows::Win32::Foundation::{RPC_E_CHANGED_MODE, S_FALSE, S_OK};
use windows::Win32::Media::MediaFoundation::{
    eAVEncH264VProfile_Main, IMFMediaType, MFAudioFormat_AAC, MFAudioFormat_PCM, MFCreateMediaType,
    MFMediaType_Audio, MFMediaType_Video, MFVideoFormat_H264, MFVideoFormat_NV12,
    MFVideoInterlace_Progressive, MF_MT_AAC_AUDIO_PROFILE_LEVEL_INDICATION, MF_MT_AAC_PAYLOAD_TYPE,
    MF_MT_AUDIO_AVG_BYTES_PER_SECOND, MF_MT_AUDIO_BITS_PER_SAMPLE, MF_MT_AUDIO_BLOCK_ALIGNMENT,
    MF_MT_AUDIO_NUM_CHANNELS, MF_MT_AUDIO_SAMPLES_PER_SECOND, MF_MT_AVG_BITRATE,
    MF_MT_DEFAULT_STRIDE, MF_MT_FRAME_RATE, MF_MT_FRAME_SIZE, MF_MT_INTERLACE_MODE,
    MF_MT_MAJOR_TYPE, MF_MT_MPEG2_PROFILE, MF_MT_PIXEL_ASPECT_RATIO, MF_MT_SUBTYPE,
};
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};

use crate::audio_mix::{TARGET_CHANNELS, TARGET_RATE};
use crate::model::h264_bitrate;

pub struct ComGuard(bool);

impl ComGuard {
    pub fn init() -> Result<Self, String> {
        // SAFETY: initializing COM MTA for this recording worker thread.
        let hr = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        if hr == S_OK || hr == S_FALSE {
            Ok(Self(true))
        } else if hr == RPC_E_CHANGED_MODE {
            Ok(Self(false))
        } else {
            Err(format!("CoInitializeEx failed: 0x{:08X}", hr.0))
        }
    }
}

impl Drop for ComGuard {
    fn drop(&mut self) {
        if self.0 {
            // SAFETY: balances CoInitializeEx on this same thread.
            unsafe { CoUninitialize() };
        }
    }
}

fn pack_u32_pair(hi: u32, lo: u32) -> u64 {
    (u64::from(hi) << 32) | u64::from(lo)
}

pub unsafe fn video_out_type(width: u32, height: u32, fps: u32) -> Result<IMFMediaType, String> {
    // SAFETY: configuring Media Foundation H.264 output media type.
    unsafe {
        let mt = MFCreateMediaType().map_err(|e| format!("MF out type: {e}"))?;
        mt.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)
            .map_err(|e| format!("MF major: {e}"))?;
        mt.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_H264)
            .map_err(|e| format!("MF subtype: {e}"))?;
        mt.SetUINT32(&MF_MT_AVG_BITRATE, h264_bitrate(width, height, fps))
            .map_err(|e| format!("MF bitrate: {e}"))?;
        mt.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)
            .map_err(|e| format!("MF interlace: {e}"))?;
        mt.SetUINT64(&MF_MT_FRAME_SIZE, pack_u32_pair(width, height))
            .map_err(|e| format!("MF size: {e}"))?;
        mt.SetUINT64(&MF_MT_FRAME_RATE, pack_u32_pair(fps, 1))
            .map_err(|e| format!("MF fps: {e}"))?;
        mt.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, pack_u32_pair(1, 1))
            .map_err(|e| format!("MF par: {e}"))?;
        let _ = mt.SetUINT32(&MF_MT_MPEG2_PROFILE, eAVEncH264VProfile_Main.0 as u32);
        Ok(mt)
    }
}

pub unsafe fn video_in_type(width: u32, height: u32, fps: u32) -> Result<IMFMediaType, String> {
    // SAFETY: configuring Media Foundation NV12 input media type.
    unsafe {
        let mt = MFCreateMediaType().map_err(|e| format!("MF in type: {e}"))?;
        mt.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)
            .map_err(|e| format!("MF in major: {e}"))?;
        mt.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_NV12)
            .map_err(|e| format!("MF in subtype: {e}"))?;
        mt.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)
            .map_err(|e| format!("MF in interlace: {e}"))?;
        mt.SetUINT64(&MF_MT_FRAME_SIZE, pack_u32_pair(width, height))
            .map_err(|e| format!("MF in size: {e}"))?;
        mt.SetUINT64(&MF_MT_FRAME_RATE, pack_u32_pair(fps, 1))
            .map_err(|e| format!("MF in fps: {e}"))?;
        mt.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, pack_u32_pair(1, 1))
            .map_err(|e| format!("MF in par: {e}"))?;
        let _ = mt.SetUINT32(&MF_MT_DEFAULT_STRIDE, width);
        Ok(mt)
    }
}

pub unsafe fn audio_out_type() -> Result<IMFMediaType, String> {
    // SAFETY: configuring Media Foundation AAC 48 kHz stereo 192 kbps output type.
    unsafe {
        let mt = MFCreateMediaType().map_err(|e| format!("MF aac type: {e}"))?;
        mt.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)
            .map_err(|e| format!("MF aac major: {e}"))?;
        mt.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_AAC)
            .map_err(|e| format!("MF aac subtype: {e}"))?;
        mt.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16)
            .map_err(|e| format!("MF aac bps: {e}"))?;
        mt.SetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND, TARGET_RATE)
            .map_err(|e| format!("MF aac rate: {e}"))?;
        mt.SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, TARGET_CHANNELS)
            .map_err(|e| format!("MF aac ch: {e}"))?;
        mt.SetUINT32(&MF_MT_AUDIO_AVG_BYTES_PER_SECOND, 24_000)
            .map_err(|e| format!("MF aac avg: {e}"))?;
        let _ = mt.SetUINT32(&MF_MT_AAC_PAYLOAD_TYPE, 0);
        let _ = mt.SetUINT32(&MF_MT_AAC_AUDIO_PROFILE_LEVEL_INDICATION, 0x29);
        Ok(mt)
    }
}

pub unsafe fn audio_in_type() -> Result<IMFMediaType, String> {
    // SAFETY: configuring Media Foundation 48 kHz stereo 16-bit PCM input type.
    unsafe {
        let mt = MFCreateMediaType().map_err(|e| format!("MF pcm type: {e}"))?;
        mt.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)
            .map_err(|e| format!("MF pcm major: {e}"))?;
        mt.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_PCM)
            .map_err(|e| format!("MF pcm subtype: {e}"))?;
        mt.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16)
            .map_err(|e| format!("MF pcm bps: {e}"))?;
        mt.SetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND, TARGET_RATE)
            .map_err(|e| format!("MF pcm rate: {e}"))?;
        mt.SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, TARGET_CHANNELS)
            .map_err(|e| format!("MF pcm ch: {e}"))?;
        mt.SetUINT32(&MF_MT_AUDIO_BLOCK_ALIGNMENT, TARGET_CHANNELS * 2)
            .map_err(|e| format!("MF pcm align: {e}"))?;
        mt.SetUINT32(
            &MF_MT_AUDIO_AVG_BYTES_PER_SECOND,
            TARGET_RATE * TARGET_CHANNELS * 2,
        )
        .map_err(|e| format!("MF pcm avg: {e}"))?;
        Ok(mt)
    }
}
