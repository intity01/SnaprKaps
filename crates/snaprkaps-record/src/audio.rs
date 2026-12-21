//! WASAPI shared-mode desktop loopback & microphone capture synced to the recording clock.

use std::collections::VecDeque;

use windows::core::HSTRING;
use windows::Win32::Media::Audio::{
    eCapture, eConsole, eRender, IAudioCaptureClient, IAudioClient, IMMDevice, IMMDeviceEnumerator,
    MMDeviceEnumerator, AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_SHAREMODE_SHARED,
    AUDCLNT_STREAMFLAGS_LOOPBACK, WAVEFORMATEX, WAVEFORMATEXTENSIBLE, WAVE_FORMAT_PCM,
};
use windows::Win32::Media::MediaFoundation::MFAudioFormat_Float;
use windows::Win32::System::Com::{CoCreateInstance, CoTaskMemFree, CLSCTX_ALL};

use crate::audio_mix::{
    decode_to_stereo_f32, mic_rms_milli, mix_chunk_samples, resample_stereo, SampleFmt,
    CHUNK_FRAMES, MAX_RING_SAMPLES, TARGET_RATE,
};
use crate::model::{AudioConfig, AudioDeviceSelection, LostSound};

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
    fn open(loopback: bool, device_id: Option<&str>) -> Result<Self, String> {
        let (flow, flags) = if loopback {
            (eRender, AUDCLNT_STREAMFLAGS_LOOPBACK)
        } else {
            (eCapture, 0)
        };
        // SAFETY: creating WASAPI device enumerator, opening chosen or default endpoint.
        unsafe {
            let enumerator: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
                    .map_err(|e| format!("MMDeviceEnumerator: {e}"))?;
            if let Some(dev) =
                device_id.and_then(|id| enumerator.GetDevice(&HSTRING::from(id)).ok())
            {
                if let Ok(stream) = Self::open_device(&dev, flags) {
                    return Ok(stream);
                }
            }
            let device = enumerator
                .GetDefaultAudioEndpoint(flow, eConsole)
                .map_err(|e| format!("GetDefaultAudioEndpoint: {e}"))?;
            Self::open_device(&device, flags)
        }
    }

    unsafe fn open_device(device: &IMMDevice, flags: u32) -> Result<Self, String> {
        // SAFETY: caller provides a valid COM apartment and live `IMMDevice`.
        unsafe {
            let client: IAudioClient = device
                .Activate(CLSCTX_ALL, None)
                .map_err(|e| format!("Activate: {e}"))?;
            let raw_fmt = client
                .GetMixFormat()
                .map_err(|e| format!("GetMixFormat: {e}"))?;
            let _fmt_guard = MixFmtGuard(raw_fmt);
            let wf = std::ptr::read_unaligned(raw_fmt);
            let sample_rate = wf.nSamplesPerSec.max(1);
            let channels = usize::from(wf.nChannels.max(1));
            let fmt = detect_sample_fmt(raw_fmt, &wf)
                .ok_or_else(|| "Unsupported WASAPI format".to_string())?;
            client
                .Initialize(AUDCLNT_SHAREMODE_SHARED, flags, 2_000_000, 0, raw_fmt, None)
                .map_err(|e| format!("Initialize: {e}"))?;
            let capture: IAudioCaptureClient = client
                .GetService()
                .map_err(|e| format!("GetService: {e}"))?;
            client.Start().map_err(|e| format!("Start: {e}"))?;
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
        let block = self.channels
            * if matches!(self.fmt, SampleFmt::F32) {
                4
            } else {
                2
            };
        // SAFETY: draining queued WASAPI capture packets cleanly on this thread.
        unsafe {
            while self.capture.GetNextPacketSize().unwrap_or(0) > 0 {
                let (mut ptr, mut frames, mut flags) = (std::ptr::null_mut(), 0u32, 0u32);
                if self
                    .capture
                    .GetBuffer(&mut ptr, &mut frames, &mut flags, None, None)
                    .is_err()
                {
                    break;
                }
                if frames > 0 {
                    if (flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32) != 0 || ptr.is_null() {
                        let n = ((frames as u64 * u64::from(TARGET_RATE))
                            / u64::from(self.sample_rate))
                        .max(1) as usize
                            * 2;
                        ring.extend(std::iter::repeat_n(0.0f32, n));
                    } else {
                        let bytes = std::slice::from_raw_parts(ptr, frames as usize * block);
                        let stereo = decode_to_stereo_f32(bytes, self.fmt, self.channels);
                        ring.extend(resample_stereo(&stereo, self.sample_rate, TARGET_RATE));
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
    sys: Slot,
    mic: Slot,
    emitted_frames: u64,
    scratch_sys: Vec<f32>,
    scratch_mic: Vec<f32>,
}

type Slot = Option<(WasapiStream, VecDeque<f32>)>;

impl AudioMixer {
    /// The sources that open, and those that do not.
    pub fn open(
        cfg: AudioConfig,
        devs: &AudioDeviceSelection,
    ) -> (Option<Self>, Option<LostSound>) {
        Self::open_with(cfg, devs, WasapiStream::open)
    }

    /// `open` opens one source: the sound of the PC (`true`) or the microphone.
    fn open_with(
        cfg: AudioConfig,
        devs: &AudioDeviceSelection,
        open: impl Fn(bool, Option<&str>) -> Result<WasapiStream, String>,
    ) -> (Option<Self>, Option<LostSound>) {
        let mut why = String::new();
        // `true` = asked for, but not there.
        let mut slot = |wanted: bool, loopback: bool, id: &Option<String>| -> (Slot, bool) {
            match wanted.then(|| open(loopback, id.as_deref())) {
                None => (None, false),
                Some(Ok(stream)) => (Some((stream, VecDeque::new())), false),
                Some(Err(e)) => {
                    why = e;
                    (None, true)
                }
            }
        };
        let (sys, no_sys) = slot(cfg.system, true, &devs.system_id);
        let (mic, no_mic) = slot(cfg.mic, false, &devs.mic_id);
        let sources = AudioConfig {
            system: no_sys,
            mic: no_mic,
        };
        let lost = sources.any().then_some(LostSound { sources, why });
        let mixer = (sys.is_some() || mic.is_some()).then(|| Self {
            sys,
            mic,
            emitted_frames: 0,
            scratch_sys: Vec::new(),
            scratch_mic: Vec::new(),
        });
        (mixer, lost)
    }

    pub fn discard(&mut self) {
        for slot in [&mut self.sys, &mut self.mic].into_iter().flatten() {
            slot.0.drain(&mut slot.1);
            slot.1.clear();
        }
    }

    /// Mixed chunks ready to encode, then the peak mic and desktop levels (`0..=1000`).
    pub fn drain_chunks(&mut self, active_ns: u128, mic_muted: bool) -> (Vec<PcmChunk>, u16, u16) {
        for slot in [&mut self.sys, &mut self.mic].into_iter().flatten() {
            slot.0.drain(&mut slot.1);
        }
        let target_frames = ((active_ns * u128::from(TARGET_RATE)) / 1_000_000_000) as u64;
        let samples_per_chunk = CHUNK_FRAMES * 2;
        let mut out = Vec::new();
        let (mut peak_mic, mut peak_sys) = (0u16, 0u16);
        let dur_100ns = (CHUNK_FRAMES as i64 * 10_000_000) / i64::from(TARGET_RATE);

        while self.emitted_frames + CHUNK_FRAMES as u64 <= target_frames {
            pop_padded(&mut self.sys, samples_per_chunk, &mut self.scratch_sys);
            pop_padded(&mut self.mic, samples_per_chunk, &mut self.scratch_mic);
            let mut pcm = Vec::new();
            let lvl = mix_chunk_samples(
                &self.scratch_sys,
                &mut self.scratch_mic,
                mic_muted,
                &mut pcm,
            );
            peak_mic = peak_mic.max(lvl);
            peak_sys = peak_sys.max(mic_rms_milli(&self.scratch_sys));
            let pts_100ns = (self.emitted_frames as i64 * 10_000_000) / i64::from(TARGET_RATE);
            out.push((pcm, pts_100ns, dur_100ns));
            self.emitted_frames += CHUNK_FRAMES as u64;
        }
        (out, peak_mic, peak_sys)
    }
}

/// One encoded-ready PCM chunk: interleaved stereo samples, pts and duration (100 ns units).
pub type PcmChunk = (Vec<i16>, i64, i64);

fn pop_padded(slot: &mut Slot, count: usize, dst: &mut Vec<f32>) {
    dst.clear();
    let Some((_, q)) = slot else { return };
    let take = q.len().min(count);
    dst.extend(q.drain(..take));
    if take < count {
        dst.resize(count, 0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sound_that_was_not_asked_for_is_not_lost() {
        let (mixer, lost) =
            AudioMixer::open(AudioConfig::default(), &AudioDeviceSelection::default());
        assert!(mixer.is_none() && lost.is_none());
    }

    #[test]
    fn sound_that_does_not_open_is_told() {
        let both = AudioConfig {
            system: true,
            mic: true,
        };
        let devs = AudioDeviceSelection::default();
        let (mixer, lost) = AudioMixer::open_with(both, &devs, |_, _| Err("no device".into()));
        assert!(mixer.is_none());
        let lost = lost.expect("both are missing");
        assert_eq!(lost.sources, both);
        assert_eq!(lost.why, "no device");
    }
}
