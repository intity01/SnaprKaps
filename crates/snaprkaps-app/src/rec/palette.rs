//! Recording-bar, frame and countdown colours, all taken from the shared A2 tokens
//! (`snaprkaps_core::a2`) and turned into GDI `COLORREF` values (0x00BB_GGRR) here only.

use snaprkaps_core::a2::{self, Rgb};

/// A2 RGB to a GDI `COLORREF` value (0x00BB_GGRR).
pub(super) const fn bgr([r, g, b]: Rgb) -> u32 {
    ((b as u32) << 16) | ((g as u32) << 8) | r as u32
}

/// `a` moved `pct` percent toward `b`, per channel, rounded.
const fn mix(a: Rgb, b: Rgb, pct: u32) -> Rgb {
    const fn ch(x: u8, y: u8, pct: u32) -> u8 {
        ((x as u32 * (100 - pct) + y as u32 * pct + 50) / 100) as u8
    }
    [
        ch(a[0], b[0], pct),
        ch(a[1], b[1], pct),
        ch(a[2], b[2], pct),
    ]
}

pub(super) const BG_SURFACE: u32 = bgr(a2::GROUND);
pub(super) const BG_TRACK: u32 = bgr(a2::RAISED);
pub(super) const BG_SEGMENT: u32 = bgr(a2::CONTROL);
pub(super) const BG_HOVER: u32 = bgr(a2::ACTIVE);
pub(super) const LINE_SUBTLE: u32 = bgr(a2::LINE);
pub(super) const GRIP_DOT: u32 = bgr(a2::CONTROL_LINE);
pub(super) const ACCENT_YELLOW: u32 = bgr(a2::ACCENT);
pub(super) const ACCENT_HOVER: u32 = bgr(a2::ACCENT_HOVER);
/// Stop button, live dot and armed trash: A2 error coral.
pub(super) const STOP_FILL: u32 = bgr(a2::ERROR);
pub(super) const STOP_HOVER: u32 = bgr(mix(a2::ERROR, a2::TEXT, 20));
/// Glyphs on a coral fill: dark, for contrast.
pub(super) const TEXT_ON_STOP: u32 = bgr(a2::ON_ACCENT);
pub(super) const TEXT_PRIMARY: u32 = bgr(a2::TEXT);
pub(super) const TEXT_SECONDARY: u32 = bgr(a2::TEXT_2);
pub(super) const TEXT_MUTED: u32 = bgr(a2::MUTED);
pub(super) const TEXT_DISABLED: u32 = bgr(mix(a2::MUTED, a2::GROUND, 50));
pub(super) const WARN_CORAL: u32 = bgr(a2::ERROR);
pub(super) const TEXT_ON_ACCENT: u32 = bgr(a2::ON_ACCENT);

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

    #[test]
    fn mix_ends_and_midpoint() {
        assert_eq!(mix(a2::ERROR, a2::TEXT, 0), a2::ERROR);
        assert_eq!(mix(a2::ERROR, a2::TEXT, 100), a2::TEXT);
        assert_eq!(mix([0, 0, 0], [255, 100, 1], 50), [128, 50, 1]);
    }
}
