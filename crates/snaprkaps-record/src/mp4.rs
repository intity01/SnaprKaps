//! Streaming H.264 + optional AAC MP4 encoder using Windows Media Foundation `IMFSinkWriter`.

use std::path::Path;

use windows::Win32::Media::MediaFoundation::{
    IMFSinkWriter, MFCreateMemoryBuffer, MFCreateSample, MFShutdown, MFStartup, MFSTARTUP_NOSOCKET,
    MF_VERSION,
};

use crate::mp4_open::{open_file, Opened};
use crate::mp4_types::ComGuard;
use crate::nv12::bgra_to_nv12;

struct MfGuard;

impl MfGuard {
    fn startup() -> Result<Self, String> {
        // SAFETY: paired with MFShutdown on drop; NOSOCKET keeps us offline.
        unsafe { MFStartup(MF_VERSION, MFSTARTUP_NOSOCKET) }
            .map(|()| Self)
            .map_err(|e| format!("MFStartup failed: {e}"))
    }
}

impl Drop for MfGuard {
    fn drop(&mut self) {
        // SAFETY: balances MFStartup after IMFSinkWriter is already dropped.
        let _ = unsafe { MFShutdown() };
    }
}

pub struct Mp4Encoder {
    file: Opened,
    width: u32,
    height: u32,
    nv12_buf: Vec<u8>,
    sound_buf: Vec<u8>,
    // Drop order is declaration order: file -> _mf -> _com.
    _mf: MfGuard,
    _com: Option<ComGuard>,
}

impl Mp4Encoder {
    pub fn create(
        path: &Path,
        width: u32,
        height: u32,
        fps: u32,
        with_audio: bool,
    ) -> Result<Self, String> {
        let com = ComGuard::init()?;
        Self::create_with_com(path, width, height, fps, with_audio, Some(com))
    }

    pub(crate) fn create_with_com(
        path: &Path,
        width: u32,
        height: u32,
        fps: u32,
        with_audio: bool,
        com: Option<ComGuard>,
    ) -> Result<Self, String> {
        let mf = MfGuard::startup()?;
        Ok(Self {
            file: open_file(path, (width, height, fps), with_audio)?,
            width,
            height,
            nv12_buf: Vec::new(),
            sound_buf: Vec::new(),
            _mf: mf,
            _com: com,
        })
    }

    /// True when Windows picked a hardware (GPU) H.264 encoder for this file.
    pub fn uses_hardware(&self) -> bool {
        self.file.hardware
    }

    pub fn write_bgra(
        &mut self,
        bgra: &[u8],
        pts_100ns: i64,
        dur_100ns: i64,
    ) -> Result<(), String> {
        bgra_to_nv12(bgra, self.width, self.height, &mut self.nv12_buf);
        self.write_same(pts_100ns, dur_100ns)
    }

    /// The picture [`Self::write_same`] writes, to be filled by someone who already has NV12.
    pub(crate) fn nv12_buf(&mut self) -> &mut Vec<u8> {
        &mut self.nv12_buf
    }

    /// Writes the last picture once more, without converting it again.
    pub fn write_same(&mut self, pts_100ns: i64, dur_100ns: i64) -> Result<(), String> {
        let Opened {
            writer,
            video,
            limit,
            ..
        } = &mut self.file;
        if let Some(limit) = limit {
            limit.update(writer, *video);
        }
        write_bytes_sample(writer, *video, &self.nv12_buf, pts_100ns, dur_100ns)
    }

    pub fn write_pcm_i16(
        &mut self,
        samples: &[i16],
        pts_100ns: i64,
        dur_100ns: i64,
    ) -> Result<(), String> {
        let Some(stream) = self.file.audio else {
            return Ok(());
        };
        self.sound_buf.clear();
        self.sound_buf
            .extend(samples.iter().flat_map(|s| s.to_le_bytes()));
        write_bytes_sample(
            &self.file.writer,
            stream,
            &self.sound_buf,
            pts_100ns,
            dur_100ns,
        )
    }

    pub fn finish(self) -> Result<(), String> {
        // SAFETY: finalizes container atoms (ftyp/moov) before writer drops.
        unsafe { self.file.writer.Finalize() }.map_err(|e| format!("MF Finalize: {e}"))
    }
}

fn write_bytes_sample(
    writer: &IMFSinkWriter,
    stream: u32,
    data: &[u8],
    pts_100ns: i64,
    dur_100ns: i64,
) -> Result<(), String> {
    let len = data.len() as u32;
    // SAFETY: creating MF sample/buffer of exact payload size and submitting to IMFSinkWriter.
    unsafe {
        let buffer = MFCreateMemoryBuffer(len).map_err(|e| format!("MF buffer: {e}"))?;
        let mut ptr = std::ptr::null_mut();
        buffer
            .Lock(&mut ptr, None, None)
            .map_err(|e| format!("MF buffer lock: {e}"))?;
        std::ptr::copy_nonoverlapping(data.as_ptr(), ptr, len as usize);
        buffer
            .Unlock()
            .map_err(|e| format!("MF buffer unlock: {e}"))?;
        buffer
            .SetCurrentLength(len)
            .map_err(|e| format!("MF buffer len: {e}"))?;

        let sample = MFCreateSample().map_err(|e| format!("MF sample: {e}"))?;
        sample
            .AddBuffer(&buffer)
            .map_err(|e| format!("MF add buffer: {e}"))?;
        sample
            .SetSampleTime(pts_100ns)
            .map_err(|e| format!("MF sample time: {e}"))?;
        sample
            .SetSampleDuration(dur_100ns)
            .map_err(|e| format!("MF sample dur: {e}"))?;
        writer
            .WriteSample(stream, &sample)
            .map_err(|e| format!("MF WriteSample: {e}"))
    }
}

#[cfg(test)]
mod tests {
    use super::Mp4Encoder;

    #[test]
    fn encodes_synthetic_frames_into_valid_mp4() {
        let dir = std::env::temp_dir().join(format!("snaprkaps-mp4-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("clip.mp4");
        let (w, h, fps) = (160u32, 120u32, 30u32);
        let dur = 10_000_000i64 / i64::from(fps);
        let mut enc = Mp4Encoder::create(&path, w, h, fps, false).expect("create Mp4Encoder");
        let bgra = vec![128u8; (w * h * 4) as usize];
        for i in 0..8i64 {
            enc.write_bgra(&bgra, i * dur, dur).expect("write frame");
        }
        enc.finish().expect("finalize mp4");
        let bytes = std::fs::read(&path).expect("read output mp4");
        assert!(bytes.len() > 512);
        assert_eq!(&bytes[4..8], b"ftyp");
        assert!(bytes.windows(4).any(|w| w == b"moov"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn encodes_video_and_aac_audio_into_valid_mp4() {
        let dir = std::env::temp_dir().join(format!("snaprkaps-mp4a-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("av.mp4");
        let (w, h, fps) = (160u32, 120u32, 30u32);
        let v_dur = 10_000_000i64 / i64::from(fps);
        let a_dur = (1024i64 * 10_000_000) / 48_000;
        let mut enc = Mp4Encoder::create(&path, w, h, fps, true).expect("create AV Mp4Encoder");
        let bgra = vec![96u8; (w * h * 4) as usize];
        let pcm = vec![1200i16; 1024 * 2];
        for i in 0..10i64 {
            enc.write_bgra(&bgra, i * v_dur, v_dur)
                .expect("write video");
        }
        for j in 0..15i64 {
            enc.write_pcm_i16(&pcm, j * a_dur, a_dur)
                .expect("write audio");
        }
        enc.finish().expect("finalize av mp4");
        let bytes = std::fs::read(&path).expect("read av mp4");
        assert!(
            bytes.windows(4).any(|w| w == b"avc1"),
            "missing H.264 avc1 box"
        );
        assert!(
            bytes.windows(4).any(|w| w == b"mp4a"),
            "missing AAC mp4a box"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
