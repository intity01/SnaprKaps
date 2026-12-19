//! Colours of the frame around the recorded area, taken from the shared A2 tokens
//! (`snaprkaps_core::a2`) and turned into GDI `COLORREF` values (0x00BB_GGRR) here only.

use snaprkaps_core::a2::{self, Rgb};

/// A2 RGB to a GDI `COLORREF` value (0x00BB_GGRR).
pub(super) const fn bgr([r, g, b]: Rgb) -> u32 {
    ((b as u32) << 16) | ((g as u32) << 8) | r as u32
}

/// Region frame: setup (yellow), recording (coral), paused (orange).
pub(super) const FRAME_SETUP: u32 = bgr(a2::ACCENT);
pub(super) const FRAME_RECORDING: u32 = bgr(a2::ERROR);
pub(super) const FRAME_PAUSED: u32 = bgr(a2::WARN);
/// Interactive (setup) border stroke.
pub(super) const FRAME_BORDER: u32 = bgr(a2::TEXT);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bgr_swaps_red_and_blue() {
        assert_eq!(bgr([0x12, 0x34, 0x56]), 0x0056_3412);
        assert_eq!(bgr(a2::ACCENT), 0x003C_C9FF);
        assert_eq!(bgr(a2::ERROR), 0x0066_7AFF);
        assert_eq!(bgr(a2::TEXT), 0x00DC_E3E6);
    }
}
