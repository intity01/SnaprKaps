//! The recording's output file: picks the output size, opens the MP4 or GIF encoder and writes
//! frames (shrunk to the output size) on the frame grid.

use std::path::Path;

use crate::frame_clock::slot_pts_100ns;
use crate::gif::GifEncoder;
use crate::gif_scale::AreaScaler;
use crate::model::{RecordConfig, RecordFormat};
use crate::mp4::Mp4Encoder;
use crate::mp4_hw::hardware_h264_available;
use crate::record_size::output_dims;

enum Encoder {
    Mp4(Mp4Encoder),
    Gif(Box<GifEncoder>),
}

pub(crate) struct Output {
    enc: Encoder,
    src: (u32, u32),
    size: (u32, u32),
    fps: u32,
    scaled: Vec<u8>,
    scaler: Option<AreaScaler>,
}

impl Output {
    /// Open the encoder for a `w`x`h` capture. Call with COM initialised.
    pub fn open(
        cfg: &RecordConfig,
        path: &Path,
        w: u32,
        h: u32,
        with_audio: bool,
    ) -> Result<Self, String> {
        let fps = cfg.fps.max(1);
        // Only Auto MP4 depends on the machine; skip the encoder query otherwise.
        let hw = cfg.format == RecordFormat::Mp4
            && cfg.size == crate::record_size::RecordSize::Auto
            && hardware_h264_available();
        let size = output_dims(w, h, cfg.size, cfg.format, hw);
        let (ow, oh) = size;
        let enc = match cfg.format {
            RecordFormat::Mp4 => Encoder::Mp4(Mp4Encoder::create_with_com(
                path, ow, oh, fps, with_audio, None,
            )?),
            RecordFormat::Gif => {
                Encoder::Gif(Box::new(GifEncoder::create_sized(path, ow, oh, fps)?))
            }
        };
        Ok(Self {
            enc,
            src: (w, h),
            size,
            fps,
            scaled: Vec::new(),
            // The GIF encoder shrinks frames itself.
            scaler: (cfg.format == RecordFormat::Mp4 && size != (w, h))
                .then(|| AreaScaler::new(w, h, size.0, size.1)),
        })
    }

    /// Write a full-size BGRA frame that starts showing at grid slot `slot`; `None` = the picture
    /// is still the one before.
    pub fn write_video(&mut self, bgra: Option<&[u8]>, slot: u64) -> Result<(), String> {
        let (w, h) = self.src;
        let Some(bgra) = bgra else {
            match &mut self.enc {
                Encoder::Mp4(m) => {
                    let at = slot_pts_100ns(slot, self.fps);
                    return m.write_same(at, slot_pts_100ns(1, self.fps));
                }
                Encoder::Gif(g) => g.hold(slot),
            }
            return Ok(());
        };
        match &mut self.enc {
            Encoder::Mp4(m) => {
                let frame = match &mut self.scaler {
                    None => bgra,
                    Some(s) => {
                        s.run(bgra, &mut self.scaled);
                        &self.scaled
                    }
                };
                let dur = slot_pts_100ns(1, self.fps);
                m.write_bgra(frame, slot_pts_100ns(slot, self.fps), dur)
            }
            // The GIF encoder shrinks to its own size.
            Encoder::Gif(g) => g.write_bgra_at(bgra, w, h, slot),
        }
    }

    /// The file takes captured pictures as they are, only in other colours (MP4, not shrunk).
    pub fn takes_nv12(&self) -> bool {
        matches!(self.enc, Encoder::Mp4(_)) && self.scaler.is_none()
    }

    /// Like [`Self::write_video`], with a picture that `make` fills in as NV12. `Ok(false)` = it
    /// could not, and nothing was written. Only when [`Self::takes_nv12`].
    pub fn write_nv12(
        &mut self,
        make: impl FnOnce(&mut Vec<u8>) -> bool,
        slot: u64,
    ) -> Result<bool, String> {
        let dur = slot_pts_100ns(1, self.fps);
        let at = slot_pts_100ns(slot, self.fps);
        match &mut self.enc {
            Encoder::Mp4(m) => {
                if !make(m.nv12_buf()) {
                    return Ok(false);
                }
                m.write_same(at, dur).map(|()| true)
            }
            Encoder::Gif(_) => Ok(false),
        }
    }

    pub fn mp4(&mut self) -> Option<&mut Mp4Encoder> {
        match &mut self.enc {
            Encoder::Mp4(m) => Some(m),
            Encoder::Gif(_) => None,
        }
    }

    /// Output size in pixels.
    pub fn size(&self) -> (u32, u32) {
        self.size
    }

    /// `Some(true)` for a hardware H.264 encoder, `Some(false)` for software, `None` for GIF.
    pub fn hardware_encoder(&self) -> Option<bool> {
        match &self.enc {
            Encoder::Mp4(m) => Some(m.uses_hardware()),
            Encoder::Gif(_) => None,
        }
    }

    /// Close the file; the last frame shows until grid slot `end_slot`.
    pub fn finish(self, end_slot: u64) -> Result<(), String> {
        match self.enc {
            Encoder::Mp4(m) => m.finish(),
            Encoder::Gif(g) => g.finish_at(end_slot),
        }
    }
}
