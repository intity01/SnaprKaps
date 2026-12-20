//! Pure safe streaming GIF89a encoder with delta frames and automatic wide-screen scaling.

use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

use crate::gif_lzw::Lzw;
use crate::gif_quant::{compute_patch, GifPatch, QuantScratch};
use crate::gif_scale::{gif_delay_cs, AreaScaler};

const MAX_GIF_WIDTH: u32 = 1280;
/// The longest delay one GIF frame can hold: 655.35 s.
const MAX_DELAY_CS: u64 = u16::MAX as u64;

pub struct GifEncoder {
    out: BufWriter<File>,
    out_w: u32,
    out_h: u32,
    fps: u32,
    prev: Option<Vec<u8>>,
    scaled_buf: Vec<u8>,
    scaler: Option<AreaScaler>,
    quant: QuantScratch,
    lzw: Lzw,
    pending_patch: Option<GifPatch>,
    /// Grid slot where the pending frame starts showing.
    pending_start: u64,
    next_slot: u64,
}

impl GifEncoder {
    pub fn create(path: &Path, src_w: u32, src_h: u32, fps: u32) -> Result<Self, String> {
        let (out_w, out_h) = scaled_gif_dims(src_w, src_h);
        Self::create_sized(path, out_w, out_h, fps)
    }

    /// A GIF of exactly `out_w`x`out_h`; frames of another size are shrunk to it.
    pub fn create_sized(path: &Path, out_w: u32, out_h: u32, fps: u32) -> Result<Self, String> {
        let file = File::create(path).map_err(|e| format!("create gif: {e}"))?;
        let mut out = BufWriter::new(file);
        write_header(&mut out, out_w as u16, out_h as u16)
            .map_err(|e| format!("gif header: {e}"))?;
        Ok(Self {
            out,
            out_w,
            out_h,
            fps: fps.max(1),
            prev: None,
            scaled_buf: Vec::new(),
            scaler: None,
            quant: QuantScratch::default(),
            lzw: Lzw::default(),
            pending_patch: None,
            pending_start: 0,
            next_slot: 0,
        })
    }

    /// Add the next frame of an evenly spaced sequence.
    pub fn write_bgra(&mut self, bgra: &[u8], src_w: u32, src_h: u32) -> Result<(), String> {
        self.write_bgra_at(bgra, src_w, src_h, self.next_slot)
    }

    /// Add a frame that starts showing at grid slot `slot` (slots are `1/fps` s apart; skipped
    /// slots make the previous frame stay longer, so the GIF keeps real speed).
    pub fn write_bgra_at(
        &mut self,
        bgra: &[u8],
        src_w: u32,
        src_h: u32,
        slot: u64,
    ) -> Result<(), String> {
        let slot = slot.max(self.next_slot);
        let curr: &[u8] = if (src_w, src_h) == (self.out_w, self.out_h) {
            bgra
        } else {
            let (ow, oh) = (self.out_w, self.out_h);
            let scaler = match &mut self.scaler {
                Some(s) if s.fits(src_w, src_h, ow, oh) => s,
                empty => empty.insert(AreaScaler::new(src_w, src_h, ow, oh)),
            };
            scaler.run(bgra, &mut self.scaled_buf);
            &self.scaled_buf
        };

        if let Some(patch) = compute_patch(
            self.prev.as_deref(),
            curr,
            self.out_w,
            self.out_h,
            &mut self.quant,
        ) {
            flush(
                &mut self.out,
                &mut self.lzw,
                &mut self.pending_patch,
                self.pending_start,
                slot,
                self.fps,
            )?;
            let len = curr.len();
            let prev = self.prev.get_or_insert_with(|| Vec::with_capacity(len));
            prev.resize(len, 0);
            prev.copy_from_slice(curr);
            self.pending_patch = Some(patch);
            self.pending_start = slot;
        }
        self.next_slot = slot + 1;
        Ok(())
    }

    /// The picture on screen stays through grid slot `slot`.
    pub fn hold(&mut self, slot: u64) {
        self.next_slot = self.next_slot.max(slot + 1);
    }

    pub fn finish(self) -> Result<(), String> {
        let end = self.next_slot;
        self.finish_at(end)
    }

    /// Close the file; the last frame shows until grid slot `end_slot`.
    pub fn finish_at(mut self, end_slot: u64) -> Result<(), String> {
        let end = end_slot.max(self.next_slot);
        flush(
            &mut self.out,
            &mut self.lzw,
            &mut self.pending_patch,
            self.pending_start,
            end,
            self.fps,
        )?;
        self.out
            .write_all(&[0x3B])
            .map_err(|e| format!("gif trailer: {e}"))?;
        self.out.flush().map_err(|e| format!("gif flush: {e}"))
    }
}

/// Write the pending frame, shown from slot `start` until slot `end`. A still picture keeps its
/// real time: past the longest delay one frame can hold, empty frames carry the rest.
fn flush(
    out: &mut BufWriter<File>,
    lzw: &mut Lzw,
    pending: &mut Option<GifPatch>,
    start: u64,
    end: u64,
    fps: u32,
) -> Result<(), String> {
    let Some(patch) = pending.take() else {
        return Ok(());
    };
    let mut left = gif_delay_cs(start, end, fps).max(2);
    let mut frame = patch;
    loop {
        // Never leave a rest under 2 cs: players slow such frames down.
        let now = if left > MAX_DELAY_CS {
            MAX_DELAY_CS - 2
        } else {
            left
        };
        write_frame(out, lzw, &frame, now as u16).map_err(|e| format!("write gif frame: {e}"))?;
        left -= now;
        if left == 0 {
            return Ok(());
        }
        frame = GifPatch::unchanged();
    }
}

pub fn scaled_gif_dims(w: u32, h: u32) -> (u32, u32) {
    if w <= MAX_GIF_WIDTH {
        return (w.max(2), h.max(2));
    }
    let nw = MAX_GIF_WIDTH & !1;
    let nh = (((u64::from(h) * u64::from(nw)) / u64::from(w.max(1))) as u32 & !1).max(2);
    (nw, nh)
}

fn write_header(out: &mut impl Write, w: u16, h: u16) -> std::io::Result<()> {
    out.write_all(b"GIF89a")?;
    out.write_all(&w.to_le_bytes())?;
    out.write_all(&h.to_le_bytes())?;
    // Global palette absent (flag 0x70 = 8-bit color resolution, no GCT), bg=0, aspect=0.
    out.write_all(&[0x70, 0x00, 0x00])?;
    // NETSCAPE2.0 infinite loop Application Extension.
    out.write_all(&[
        0x21, 0xFF, 0x0B, b'N', b'E', b'T', b'S', b'C', b'A', b'P', b'E', b'2', b'.', b'0', 0x03,
        0x01, 0x00, 0x00, 0x00,
    ])
}

fn write_frame(
    out: &mut impl Write,
    lzw: &mut Lzw,
    p: &GifPatch,
    delay_cs: u16,
) -> std::io::Result<()> {
    // Room for the colours and the see-through one, in a table of 2, 4, 8 ... 256.
    let see_through = p.palette.len();
    let bits = (see_through.max(1).ilog2() + 1) as u8;

    // Graphic Control Extension: disposal = 1 (leave in place), has a see-through index.
    out.write_all(&[0x21, 0xF9, 0x04, 0x05])?;
    out.write_all(&delay_cs.to_le_bytes())?;
    out.write_all(&[see_through as u8, 0x00])?;

    // Image Descriptor with a local colour table of 2^bits entries.
    out.write_all(&[0x2C])?;
    for v in [p.x, p.y, p.w, p.h] {
        out.write_all(&v.to_le_bytes())?;
    }
    out.write_all(&[0x80 | (bits - 1)])?;
    out.write_all(p.palette.as_flattened())?;
    for _ in see_through..1 << bits {
        out.write_all(&[0; 3])?;
    }
    lzw.write(out, &p.indices, bits.max(2))
}

#[cfg(test)]
mod tests {
    use super::GifEncoder;

    #[test]
    fn streams_valid_animated_gif89a() {
        let dir = std::env::temp_dir().join(format!("snaprkaps-gif-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("anim.gif");
        let (w, h) = (96u32, 64u32);
        let mut enc = GifEncoder::create(&path, w, h, 15).expect("create GifEncoder");
        let mut frame = vec![0u8; (w * h * 4) as usize];
        for i in 0..5u32 {
            if i != 2 {
                for y in 0..h {
                    for x in 0..w {
                        let idx = ((y * w + x) * 4) as usize;
                        frame[idx] = ((x + i * 24) & 0xFF) as u8;
                        frame[idx + 1] = ((y * 3) & 0xFF) as u8;
                        frame[idx + 2] = 0xCC;
                        frame[idx + 3] = 255;
                    }
                }
            }
            enc.write_bgra(&frame, w, h).expect("write gif frame");
        }
        enc.finish().expect("finish gif");
        let bytes = std::fs::read(&path).expect("read gif");
        assert!(bytes.starts_with(b"GIF89a"));
        assert!(bytes.windows(11).any(|s| s == b"NETSCAPE2.0"));
        assert_eq!(bytes.last().copied(), Some(0x3B));
        assert!(bytes.len() > 200);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Delays (cs) in a GIF of one picture, still for `still` slots, then one changed picture.
    fn delays_after_still(name: &str, still: u64, fps: u32) -> Vec<u64> {
        let file = format!("snaprkaps-still-{name}-{}.gif", std::process::id());
        let path = std::env::temp_dir().join(file);
        let mut enc = GifEncoder::create(&path, 8, 8, fps).expect("create");
        let mut frame = vec![255u8; 8 * 8 * 4];
        enc.write_bgra_at(&frame, 8, 8, 0).expect("first");
        // While nothing moves the recorder says so; a picture may also come again unchanged.
        for slot in (1..still).step_by(7) {
            enc.hold(slot);
            enc.write_bgra_at(&frame, 8, 8, slot + 1).expect("still");
        }
        frame[..4].copy_from_slice(&[0, 0, 0, 255]);
        enc.write_bgra_at(&frame, 8, 8, still).expect("changed");
        enc.finish_at(still + u64::from(fps)).expect("finish");
        let bytes = std::fs::read(&path).expect("read");
        let _ = std::fs::remove_file(&path);
        let control = |w: &&[u8]| w[..4] == [0x21, 0xF9, 0x04, 0x05];
        let delay = |w: &[u8]| u64::from(u16::from_le_bytes([w[4], w[5]]));
        bytes.windows(6).filter(control).map(delay).collect()
    }

    #[test]
    fn gif_still_picture_keeps_its_real_time() {
        assert_eq!(delays_after_still("8s", 8 * 15, 15), [800, 100]);
    }

    #[test]
    fn gif_still_picture_past_the_longest_delay_is_carried_on() {
        let delays = delays_after_still("11min", 660 * 15, 15);
        assert_eq!(delays.iter().sum::<u64>(), 66_000 + 100);
        assert_eq!(delays.len(), 3);
    }
}
