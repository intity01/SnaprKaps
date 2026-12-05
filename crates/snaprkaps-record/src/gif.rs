//! Pure safe streaming GIF89a encoder with delta frames and automatic wide-screen scaling.

use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

use crate::gif_lzw::encode_image_data;
use crate::gif_quant::{compute_patch, GifPatch, TRANSPARENT_INDEX};

const MAX_GIF_WIDTH: u32 = 1280;

pub struct GifEncoder {
    out: BufWriter<File>,
    out_w: u32,
    out_h: u32,
    fps: u32,
    prev: Option<Vec<u8>>,
    scaled_buf: Vec<u8>,
    pending_patch: Option<GifPatch>,
    pending_cs: u16,
}

impl GifEncoder {
    pub fn create(path: &Path, src_w: u32, src_h: u32, fps: u32) -> Result<Self, String> {
        let (out_w, out_h) = scaled_gif_dims(src_w, src_h);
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
            pending_patch: None,
            pending_cs: 0,
        })
    }

    pub fn write_bgra(&mut self, bgra: &[u8], src_w: u32, src_h: u32) -> Result<(), String> {
        let frame_cs = (100 / self.fps).max(2) as u16;
        let curr: &[u8] = if (src_w, src_h) == (self.out_w, self.out_h) {
            bgra
        } else {
            downsample_bgra(
                bgra,
                src_w,
                src_h,
                self.out_w,
                self.out_h,
                &mut self.scaled_buf,
            );
            &self.scaled_buf
        };

        if let Some(patch) = compute_patch(self.prev.as_deref(), curr, self.out_w, self.out_h) {
            flush_pending_raw(&mut self.out, &mut self.pending_patch, &mut self.pending_cs)?;
            let len = curr.len();
            let prev = self.prev.get_or_insert_with(|| Vec::with_capacity(len));
            prev.resize(len, 0);
            prev.copy_from_slice(curr);
            self.pending_patch = Some(patch);
            self.pending_cs = frame_cs;
        } else {
            self.pending_cs = self.pending_cs.saturating_add(frame_cs);
            if self.pending_cs >= 500 {
                flush_pending_raw(&mut self.out, &mut self.pending_patch, &mut self.pending_cs)?;
            }
        }
        Ok(())
    }

    pub fn finish(mut self) -> Result<(), String> {
        flush_pending_raw(&mut self.out, &mut self.pending_patch, &mut self.pending_cs)?;
        self.out
            .write_all(&[0x3B])
            .map_err(|e| format!("gif trailer: {e}"))?;
        self.out.flush().map_err(|e| format!("gif flush: {e}"))
    }
}

fn flush_pending_raw(
    out: &mut BufWriter<File>,
    pending_patch: &mut Option<GifPatch>,
    pending_cs: &mut u16,
) -> Result<(), String> {
    let Some(patch) = pending_patch.take() else {
        return Ok(());
    };
    let delay_cs = (*pending_cs).max(2);
    *pending_cs = 0;
    write_frame(out, &patch, delay_cs).map_err(|e| format!("write gif frame: {e}"))
}

pub fn scaled_gif_dims(w: u32, h: u32) -> (u32, u32) {
    if w <= MAX_GIF_WIDTH {
        return (w.max(2), h.max(2));
    }
    let nw = MAX_GIF_WIDTH & !1;
    let nh = (((u64::from(h) * u64::from(nw)) / u64::from(w.max(1))) as u32 & !1).max(2);
    (nw, nh)
}

fn downsample_bgra(src: &[u8], sw: u32, sh: u32, dw: u32, dh: u32, dst: &mut Vec<u8>) {
    dst.resize(dw as usize * dh as usize * 4, 0);
    let sw_stride = sw as usize * 4;
    let dw_stride = dw as usize * 4;
    for y in 0..dh {
        let sy = (y as u64 * sh as u64 / dh as u64) as usize;
        let srow = &src[sy * sw_stride..(sy + 1) * sw_stride];
        let drow = &mut dst[y as usize * dw_stride..(y as usize + 1) * dw_stride];
        for x in 0..dw {
            let sx = (x as u64 * sw as u64 / dw as u64) as usize * 4;
            let dx = x as usize * 4;
            drow[dx..dx + 4].copy_from_slice(&srow[sx..sx + 4]);
        }
    }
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

fn write_frame(out: &mut impl Write, p: &GifPatch, delay_cs: u16) -> std::io::Result<()> {
    // Graphic Control Extension: disposal = 1 (leave in place), transparent index = 255.
    out.write_all(&[0x21, 0xF9, 0x04, 0x05])?;
    out.write_all(&delay_cs.to_le_bytes())?;
    out.write_all(&[TRANSPARENT_INDEX, 0x00])?;

    // Image Descriptor with 256-entry Local Color Table (0x87 = LCT present, 2^(7+1)=256).
    out.write_all(&[0x2C])?;
    out.write_all(&p.x.to_le_bytes())?;
    out.write_all(&p.y.to_le_bytes())?;
    out.write_all(&p.w.to_le_bytes())?;
    out.write_all(&p.h.to_le_bytes())?;
    out.write_all(&[0x87])?;

    for rgb in &p.palette {
        out.write_all(rgb)?;
    }
    encode_image_data(out, &p.indices)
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
}
