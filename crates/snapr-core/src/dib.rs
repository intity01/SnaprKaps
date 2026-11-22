//! Encoding a region as a `CF_DIBV5` clipboard blob: a `BITMAPV5HEADER` followed by
//! bottom-up 32-bit BGRA rows.
//!
//! Built by hand (little-endian bytes) so it is testable without Windows headers.

use crate::geometry::Rect;
use crate::image::{crop_bgra, BgraView, CropError, RowOrder};

/// `sizeof(BITMAPV5HEADER)`.
pub const HEADER_LEN: usize = 124;
const BI_BITFIELDS: u32 = 3;
const LCS_SRGB: u32 = 0x7352_4742; // 'sRGB'
const LCS_GM_IMAGES: u32 = 4;

/// Total bytes of a DIBV5 blob for a `width` x `height` image.
pub fn dibv5_len(width: u32, height: u32) -> usize {
    HEADER_LEN + width as usize * height as usize * 4
}

/// The `BITMAPV5HEADER` for a bottom-up 32-bit sRGB image with alpha.
pub fn dibv5_header(width: u32, height: u32) -> [u8; HEADER_LEN] {
    let mut h = [0u8; HEADER_LEN];
    let mut at = 0;
    let mut put = |bytes: &[u8]| {
        h[at..at + bytes.len()].copy_from_slice(bytes);
        at += bytes.len();
    };
    put(&(HEADER_LEN as u32).to_le_bytes()); // bV5Size
    put(&(width as i32).to_le_bytes()); // bV5Width
    put(&(height as i32).to_le_bytes()); // bV5Height (> 0: bottom-up)
    put(&1u16.to_le_bytes()); // bV5Planes
    put(&32u16.to_le_bytes()); // bV5BitCount
    put(&BI_BITFIELDS.to_le_bytes()); // bV5Compression
    put(&(width * height * 4).to_le_bytes()); // bV5SizeImage
    put(&2835i32.to_le_bytes()); // bV5XPelsPerMeter (72 dpi)
    put(&2835i32.to_le_bytes()); // bV5YPelsPerMeter
    put(&0u32.to_le_bytes()); // bV5ClrUsed
    put(&0u32.to_le_bytes()); // bV5ClrImportant
    put(&0x00FF_0000u32.to_le_bytes()); // bV5RedMask
    put(&0x0000_FF00u32.to_le_bytes()); // bV5GreenMask
    put(&0x0000_00FFu32.to_le_bytes()); // bV5BlueMask
    put(&0xFF00_0000u32.to_le_bytes()); // bV5AlphaMask
    put(&LCS_SRGB.to_le_bytes()); // bV5CSType
    put(&[0u8; 36]); // bV5Endpoints
    put(&[0u8; 12]); // bV5GammaRed/Green/Blue
    put(&LCS_GM_IMAGES.to_le_bytes()); // bV5Intent
    put(&[0u8; 12]); // bV5ProfileData, bV5ProfileSize, bV5Reserved
    debug_assert_eq!(at, HEADER_LEN);
    h
}

/// Writes the DIBV5 blob for `region` of `src` straight into `dst` (for example the locked
/// memory of a clipboard `HGLOBAL`), so the pixels are copied exactly once.
pub fn write_dibv5(src: BgraView<'_>, region: Rect, dst: &mut [u8]) -> Result<usize, CropError> {
    let (w, h) = (region.width() as u32, region.height() as u32);
    let len = dibv5_len(w, h);
    if dst.len() < len {
        return Err(CropError::DestinationTooSmall);
    }
    let (head, pixels) = dst.split_at_mut(HEADER_LEN);
    crop_bgra(src, region, RowOrder::BottomUp, pixels)?;
    head.copy_from_slice(&dibv5_header(w, h));
    Ok(len)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn u32_at(b: &[u8], at: usize) -> u32 {
        u32::from_le_bytes(b[at..at + 4].try_into().unwrap())
    }

    #[test]
    fn header_fields_match_bitmapv5header_layout() {
        let h = dibv5_header(300, 200);
        assert_eq!(u32_at(&h, 0), 124);
        assert_eq!(u32_at(&h, 4), 300);
        assert_eq!(u32_at(&h, 8), 200);
        assert_eq!(u16::from_le_bytes([h[14], h[15]]), 32);
        assert_eq!(u32_at(&h, 16), BI_BITFIELDS);
        assert_eq!(u32_at(&h, 20), 300 * 200 * 4);
        assert_eq!(u32_at(&h, 40), 0x00FF_0000, "red mask at offset 40");
        assert_eq!(u32_at(&h, 52), 0xFF00_0000, "alpha mask at offset 52");
        assert_eq!(u32_at(&h, 56), LCS_SRGB);
        assert_eq!(u32_at(&h, 108), LCS_GM_IMAGES, "intent at offset 108");
    }

    #[test]
    fn blob_is_header_then_bottom_up_pixels() {
        let data: Vec<u8> = (0..4 * 2 * 4).map(|i| i as u8).collect(); // 4x2 image
        let view = BgraView {
            data: &data,
            width: 4,
            height: 2,
            stride: 16,
        };
        let mut blob = vec![0u8; dibv5_len(2, 2)];
        let n = write_dibv5(view, Rect::new(1, 0, 3, 2), &mut blob).unwrap();
        assert_eq!(n, 124 + 16);
        // First stored row is the bottom row (y = 1), pixels x = 1..3, alpha forced to 255.
        assert_eq!(&blob[124..132], &[20, 21, 22, 255, 24, 25, 26, 255]);
        assert_eq!(&blob[132..140], &[4, 5, 6, 255, 8, 9, 10, 255]);
    }
}
