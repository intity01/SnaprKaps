//! Copying a region out of a 32-bit BGRA frame.

use crate::geometry::Rect;

/// A borrowed 32-bit BGRA image. `stride` is bytes per row and may exceed `width * 4`
/// (GPU textures pad their rows).
#[derive(Clone, Copy, Debug)]
pub struct BgraView<'a> {
    pub data: &'a [u8],
    pub width: u32,
    pub height: u32,
    pub stride: usize,
}

/// Row order of the destination.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowOrder {
    TopDown,
    /// Last row first, as a bottom-up Windows DIB expects.
    BottomUp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CropError {
    /// The region is empty or not fully inside the image.
    OutOfBounds,
    /// The destination is smaller than `width * height * 4` bytes.
    DestinationTooSmall,
    /// The source slice cannot hold `height` rows of `stride` bytes (last row unpadded).
    SourceTooSmall,
}

impl BgraView<'_> {
    /// Bytes the view needs: every row but the last padded to `stride`, the last one not.
    /// GPU mappings only guarantee this much.
    pub fn min_len(&self) -> usize {
        match self.height as usize {
            0 => 0,
            h => self.stride * (h - 1) + self.width as usize * 4,
        }
    }
}

/// Copies `region` of `src` into `dst` as tightly packed rows (`width * 4` bytes each) and
/// forces alpha to 255, so apps that honour DIB alpha never show a transparent screenshot.
pub fn crop_bgra(
    src: BgraView<'_>,
    region: Rect,
    order: RowOrder,
    dst: &mut [u8],
) -> Result<(), CropError> {
    let bounds = Rect::from_size(0, 0, src.width as i32, src.height as i32);
    if region.is_empty() || region.intersect(&bounds) != Some(region) {
        return Err(CropError::OutOfBounds);
    }
    if src.data.len() < src.min_len() {
        return Err(CropError::SourceTooSmall);
    }
    let row_bytes = region.width() as usize * 4;
    let rows = region.height() as usize;
    if dst.len() < row_bytes * rows {
        return Err(CropError::DestinationTooSmall);
    }
    let x0 = region.left as usize * 4;
    for (i, out) in dst.chunks_exact_mut(row_bytes).take(rows).enumerate() {
        let y = match order {
            RowOrder::TopDown => region.top as usize + i,
            RowOrder::BottomUp => region.bottom as usize - 1 - i,
        };
        let start = y * src.stride + x0;
        out.copy_from_slice(&src.data[start..start + row_bytes]);
        for px in out.chunks_exact_mut(4) {
            px[3] = 0xFF;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 7x5 image with padded rows, where every pixel encodes its own (x, y).
    fn sample() -> (Vec<u8>, BgraView<'static>) {
        let (w, h, stride) = (7u32, 5u32, 7 * 4 + 12);
        let mut data = vec![0xEEu8; stride * h as usize];
        for y in 0..h as usize {
            for x in 0..w as usize {
                let p = &mut data[y * stride + x * 4..][..4];
                p.copy_from_slice(&[x as u8, y as u8, 0x80, 0x00]);
            }
        }
        let leaked: &'static [u8] = Box::leak(data.clone().into_boxed_slice());
        (
            data,
            BgraView {
                data: leaked,
                width: w,
                height: h,
                stride,
            },
        )
    }

    #[test]
    fn crop_is_pixel_exact_top_down() {
        let (_, view) = sample();
        let region = Rect::new(2, 1, 5, 4);
        let mut out = vec![0u8; 3 * 3 * 4];
        crop_bgra(view, region, RowOrder::TopDown, &mut out).unwrap();
        for (i, px) in out.chunks_exact(4).enumerate() {
            let (x, y) = (2 + i % 3, 1 + i / 3);
            assert_eq!(px, [x as u8, y as u8, 0x80, 0xFF], "pixel {i}");
        }
    }

    #[test]
    fn last_row_needs_no_padding() {
        let (data, view) = sample();
        let trimmed = &data[..view.min_len()];
        assert_eq!(trimmed.len(), 40 * 4 + 28);
        let short = BgraView {
            data: trimmed,
            ..view
        };
        let mut out = vec![0u8; 7 * 5 * 4];
        assert!(crop_bgra(short, Rect::new(0, 0, 7, 5), RowOrder::TopDown, &mut out).is_ok());
        let too_short = BgraView {
            data: &trimmed[..trimmed.len() - 1],
            ..view
        };
        assert_eq!(
            crop_bgra(
                too_short,
                Rect::new(0, 0, 7, 5),
                RowOrder::TopDown,
                &mut out
            ),
            Err(CropError::SourceTooSmall)
        );
    }

    #[test]
    fn bottom_up_reverses_rows_only() {
        let (_, view) = sample();
        let region = Rect::new(0, 0, 7, 5);
        let mut top = vec![0u8; 7 * 5 * 4];
        let mut bottom = top.clone();
        crop_bgra(view, region, RowOrder::TopDown, &mut top).unwrap();
        crop_bgra(view, region, RowOrder::BottomUp, &mut bottom).unwrap();
        let flipped: Vec<u8> = top.chunks_exact(28).rev().flatten().copied().collect();
        assert_eq!(bottom, flipped);
    }

    #[test]
    fn rejects_bad_regions_and_buffers() {
        let (_, view) = sample();
        let mut out = vec![0u8; 1024];
        assert_eq!(
            crop_bgra(view, Rect::new(5, 0, 8, 1), RowOrder::TopDown, &mut out),
            Err(CropError::OutOfBounds)
        );
        assert_eq!(
            crop_bgra(view, Rect::new(1, 1, 1, 3), RowOrder::TopDown, &mut out),
            Err(CropError::OutOfBounds)
        );
        let mut tiny = vec![0u8; 4];
        assert_eq!(
            crop_bgra(view, Rect::new(0, 0, 2, 1), RowOrder::TopDown, &mut tiny),
            Err(CropError::DestinationTooSmall)
        );
    }
}
