//! Pure safe audio format conversion, linear resampling, and stereo mixing (`48 kHz`).

pub const TARGET_RATE: u32 = 48_000;
pub const TARGET_CHANNELS: u32 = 2;
pub const CHUNK_FRAMES: usize = 1024;
pub const MAX_RING_SAMPLES: usize = (TARGET_RATE as usize) * (TARGET_CHANNELS as usize) / 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SampleFmt {
    F32,
    I16,
}

/// Decodes interleaved `bytes` (`F32` or `I16`, >= 1 channel) into stereo `f32` pairs `[L, R, ...]`.
pub fn decode_to_stereo_f32(bytes: &[u8], fmt: SampleFmt, channels: usize) -> Vec<f32> {
    if channels == 0 {
        return Vec::new();
    }
    let bps = match fmt {
        SampleFmt::F32 => 4,
        SampleFmt::I16 => 2,
    };
    let frame_bytes = channels * bps;
    let frames = bytes.len() / frame_bytes;
    let mut out = Vec::with_capacity(frames * 2);

    for f in 0..frames {
        let base = f * frame_bytes;
        let read = |ch: usize| -> f32 {
            let off = base + ch * bps;
            match fmt {
                SampleFmt::F32 => {
                    f32::from_le_bytes([bytes[off], bytes[off + 1], bytes[off + 2], bytes[off + 3]])
                }
                SampleFmt::I16 => {
                    f32::from(i16::from_le_bytes([bytes[off], bytes[off + 1]])) / 32768.0
                }
            }
        };
        let l = read(0);
        let r = if channels > 1 { read(1) } else { l };
        out.push(l);
        out.push(r);
    }
    out
}

/// Linearly resamples interleaved stereo `src` from `src_rate` to `dst_rate`.
pub fn resample_stereo(src: &[f32], src_rate: u32, dst_rate: u32) -> Vec<f32> {
    let frames = src.len() / 2;
    if frames == 0 || src_rate == 0 || dst_rate == 0 {
        return Vec::new();
    }
    if src_rate == dst_rate {
        return src.to_vec();
    }
    let out_frames = ((frames as u64 * u64::from(dst_rate)) / u64::from(src_rate)).max(1) as usize;
    let step = f64::from(src_rate) / f64::from(dst_rate);
    let max_idx = frames - 1;
    let mut out = Vec::with_capacity(out_frames * 2);

    for i in 0..out_frames {
        let pos = i as f64 * step;
        let idx = (pos as usize).min(max_idx);
        let next = (idx + 1).min(max_idx);
        let t = (pos - idx as f64) as f32;
        let l = src[idx * 2] + (src[next * 2] - src[idx * 2]) * t;
        let r = src[idx * 2 + 1] + (src[next * 2 + 1] - src[idx * 2 + 1]) * t;
        out.push(l);
        out.push(r);
    }
    out
}

/// Mixes `sys` and `mic` stereo `f32` slices into clamped signed 16-bit PCM.
pub fn mix_to_i16(sys: &[f32], mic: &[f32], out: &mut Vec<i16>) {
    let len = sys.len().max(mic.len());
    out.clear();
    out.reserve(len);
    for i in 0..len {
        let s = sys.get(i).copied().unwrap_or(0.0);
        let m = mic.get(i).copied().unwrap_or(0.0);
        let v = (s + m).clamp(-1.0, 1.0);
        out.push((v * 32767.0).round() as i16);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_mono_i16_to_stereo_f32() {
        let pcm: Vec<u8> = [16384i16, -16384i16]
            .into_iter()
            .flat_map(|s| s.to_le_bytes())
            .collect();
        let stereo = decode_to_stereo_f32(&pcm, SampleFmt::I16, 1);
        assert_eq!(stereo.len(), 4);
        assert!((stereo[0] - 0.5).abs() < 1e-3);
        assert_eq!(stereo[0], stereo[1]);
        assert!((stereo[2] + 0.5).abs() < 1e-3);
    }

    #[test]
    fn resamples_44100_to_48000_length() {
        let src = vec![0.25f32; 441 * 2];
        let dst = resample_stereo(&src, 44_100, 48_000);
        assert_eq!(dst.len(), 480 * 2);
        assert!(dst.iter().all(|&x| (x - 0.25).abs() < 1e-5));
    }

    #[test]
    fn mixes_and_clamps_without_overflow() {
        let sys = [0.8f32, -0.7];
        let mic = [0.7f32, -0.8];
        let mut out = Vec::new();
        mix_to_i16(&sys, &mic, &mut out);
        assert_eq!(out, vec![32767, -32767]);
    }
}
