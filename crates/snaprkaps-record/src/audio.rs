//! WASAPI shared-mode desktop loopback & microphone capture synced to the recording clock.

use std::collections::VecDeque;

use windows::Win32::Media::Audio::{
    eCapture, eConsole, eRender, IAudioCaptureClient, IAudioClient, IMMDeviceEnumerator,
    MMDeviceEnumerator, AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_SHAREMODE_SHARED,
    AUDCLNT_STREAMFLAGS_LOOPBACK, WAVEFORMATEX, WAVEFORMATEXTENSIBLE, WAVE_FORMAT_PCM,
};
use windows::Win32::Media::MediaFoundation::MFAudioFormat_Float;
use windows::Win32::System::Com::{CoCreateInstance, CoTaskMemFree, CLSCTX_ALL};

use crate::audio_mix::{
    decode_to_stereo_f32, mix_to_i16, resample_stereo, SampleFmt, CHUNK_FRAMES, MAX_RING_SAMPLES,
    TARGET_RATE,
};
use crate::model::AudioConfig;

const WAVE_FORMAT_IEEE_FLOAT_TAG: u16 = 3;
const WAVE_FORMAT_EXTENSIBLE_TAG: u16 = 0xFFFE;

struct MixFmtGuard(*mut WAVEFORMATEX);

impl Drop for MixFmtGuard {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: pointer allocated by `IAudioClient::GetMixFormat` via COM task allocator.
            unsafe { CoTaskMemFree(Some(self.0.cast())) };
        }
    }
}

struct WasapiStream {
    client: IAudioClient,
    capture: IAudioCaptureClient,
    sample_rate: u32,
    channels: usize,
    fmt: SampleFmt,
}

impl WasapiStream {
    fn open(loopback: bool) -> Result<Self, String> {
        let (flow, flags) = if loopback {
            (eRender, AUDCLNT_STREAMFLAGS_LOOPBACK)
        } else {
            (eCapture, 0)
        };
        // SAFETY: creating WASAPI device enumerator, opening default endpoint in shared mode.
        unsafe {
            let enumerator: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
                    .map_err(|e| format!("MMDeviceEnumerator: {e}"))?;
            let device = enumerator
                .GetDefaultAudioEndpoint(flow, eConsole)
                .map_err(|e| format!("GetDefaultAudioEndpoint: {e}"))?;
            let client: IAudioClient = device
                .Activate(CLSCTX_ALL, None)
                .map_err(|e| format!("Activate IAudioClient: {e}"))?;
            let raw_fmt = client
                .GetMixFormat()
                .map_err(|e| format!("GetMixFormat: {e}"))?;
            let _fmt_guard = MixFmtGuard(raw_fmt);
            let wf = std::ptr::read_unaligned(raw_fmt);
            let sample_rate = wf.nSamplesPerSec.max(1);
            let channels = usize::from(wf.nChannels.max(1));
            let fmt = detect_sample_fmt(raw_fmt, &wf)
                .ok_or_else(|| "Unsupported WASAPI mix format".to_string())?;

            client
                .Initialize(AUDCLNT_SHAREMODE_SHARED, flags, 2_000_000, 0, raw_fmt, None)
                .map_err(|e| format!("IAudioClient::Initialize: {e}"))?;
            let capture: IAudioCaptureClient = client
                .GetService()
                .map_err(|e| format!("GetService IAudioCaptureClient: {e}"))?;
            client
                .Start()
                .map_err(|e| format!("IAudioClient::Start: {e}"))?;
            Ok(Self {
                client,
                capture,
                sample_rate,
                channels,
                fmt,
            })
        }
    }

    fn drain(&self, ring: &mut VecDeque<f32>) {
        let block_align = self.channels
            * match self.fmt {
                SampleFmt::F32 => 4,
                SampleFmt::I16 => 2,
            };
        // SAFETY: draining queued WASAPI capture packets cleanly on this thread.
        unsafe {
            while let Ok(pkt) = self.capture.GetNextPacketSize() {
                if pkt == 0 {
                    break;
                }
                let mut ptr = std::ptr::null_mut();
                let mut frames = 0u32;
                let mut flags = 0u32;
                if self
                    .capture
                    .GetBuffer(&mut ptr, &mut frames, &mut flags, None, None)
                    .is_err()
                {
                    break;
                }
                if frames > 0 {
                    if (flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32) != 0 || ptr.is_null() {
                        let silence = ((frames as u64 * u64::from(TARGET_RATE))
                            / u64::from(self.sample_rate))
                        .max(1) as usize
                            * 2;
                        ring.extend(std::iter::repeat_n(0.0f32, silence));
                    } else {
                        let bytes = std::slice::from_raw_parts(ptr, frames as usize * block_align);
                        let stereo = decode_to_stereo_f32(bytes, self.fmt, self.channels);
                        let resampled = resample_stereo(&stereo, self.sample_rate, TARGET_RATE);
                        ring.extend(resampled);
                    }
                }
                let _ = self.capture.ReleaseBuffer(frames);
                while ring.len() > MAX_RING_SAMPLES {
                    ring.pop_front();
                }
            }
        }
    }
}

impl Drop for WasapiStream {
    fn drop(&mut self) {
        // SAFETY: stops live WASAPI client cleanly before releasing COM pointer.
        let _ = unsafe { self.client.Stop() };
    }
}

unsafe fn detect_sample_fmt(raw_fmt: *const WAVEFORMATEX, wf: &WAVEFORMATEX) -> Option<SampleFmt> {
    if wf.wFormatTag == WAVE_FORMAT_IEEE_FLOAT_TAG && wf.wBitsPerSample == 32 {
        return Some(SampleFmt::F32);
    }
    if wf.wFormatTag as u32 == WAVE_FORMAT_PCM && wf.wBitsPerSample == 16 {
        return Some(SampleFmt::I16);
    }
    if wf.wFormatTag == WAVE_FORMAT_EXTENSIBLE_TAG && wf.cbSize >= 22 {
        // SAFETY: cbSize >= 22 guarantees a full WAVEFORMATEXTENSIBLE struct.
        let sub =
            unsafe { std::ptr::read_unaligned(raw_fmt.cast::<WAVEFORMATEXTENSIBLE>()).SubFormat };
        if sub == MFAudioFormat_Float && wf.wBitsPerSample == 32 {
            return Some(SampleFmt::F32);
        }
        if wf.wBitsPerSample == 16 {
            return Some(SampleFmt::I16);
        }
    }
    None
}

pub struct AudioMixer {
    sys: Option<(WasapiStream, VecDeque<f32>)>,
    mic: Option<(WasapiStream, VecDeque<f32>)>,
    emitted_frames: u64,
    scratch_sys: Vec<f32>,
    scratch_mic: Vec<f32>,
}

impl AudioMixer {
    pub fn open(cfg: AudioConfig) -> Option<Self> {
        let sys = cfg
            .system
            .then(|| WasapiStream::open(true).ok())
            .flatten()
            .map(|s| (s, VecDeque::new()));
        let mic = cfg
            .mic
            .then(|| WasapiStream::open(false).ok())
            .flatten()
            .map(|s| (s, VecDeque::new()));
        if sys.is_none() && mic.is_none() {
            return None;
        }
        Some(Self {
            sys,
            mic,
            emitted_frames: 0,
            scratch_sys: Vec::new(),
            scratch_mic: Vec::new(),
        })
    }

    pub fn discard(&mut self) {
        if let Some((s, q)) = &mut self.sys {
            s.drain(q);
            q.clear();
        }
        if let Some((s, q)) = &mut self.mic {
            s.drain(q);
            q.clear();
        }
    }

    pub fn drain_chunks(&mut self, active_ns: u128) -> Vec<(Vec<i16>, i64, i64)> {
        if let Some((s, q)) = &mut self.sys {
            s.drain(q);
        }
        if let Some((s, q)) = &mut self.mic {
            s.drain(q);
        }
        let target_frames = ((active_ns * u128::from(TARGET_RATE)) / 1_000_000_000) as u64;
        let samples_per_chunk = CHUNK_FRAMES * 2;
        let mut out = Vec::new();
        let dur_100ns = (CHUNK_FRAMES as i64 * 10_000_000) / i64::from(TARGET_RATE);

        while self.emitted_frames + CHUNK_FRAMES as u64 <= target_frames {
            pop_padded(
                self.sys.as_mut().map(|(_, q)| q),
                samples_per_chunk,
                &mut self.scratch_sys,
            );
            pop_padded(
                self.mic.as_mut().map(|(_, q)| q),
                samples_per_chunk,
                &mut self.scratch_mic,
            );
            let mut pcm = Vec::new();
            mix_to_i16(&self.scratch_sys, &self.scratch_mic, &mut pcm);
            let pts_100ns = (self.emitted_frames as i64 * 10_000_000) / i64::from(TARGET_RATE);
            out.push((pcm, pts_100ns, dur_100ns));
            self.emitted_frames += CHUNK_FRAMES as u64;
        }
        out
    }
}

fn pop_padded(ring: Option<&mut VecDeque<f32>>, count: usize, dst: &mut Vec<f32>) {
    dst.clear();
    let Some(q) = ring else { return };
    let take = q.len().min(count);
    dst.extend(q.drain(..take));
    if take < count {
        dst.resize(count, 0.0);
    }
}
