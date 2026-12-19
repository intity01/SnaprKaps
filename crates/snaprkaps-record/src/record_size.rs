//! Output size choice for recordings: Auto (picked for the machine), 1080p, 720p or the
//! original size. Pure, so the rules are unit-tested.

use crate::model::RecordFormat;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RecordSize {
    /// MP4: up to 1080p when the PC has a hardware H.264 encoder, else up to 720p.
    /// GIF: up to 720p (bigger GIFs get slow and heavy).
    #[default]
    Auto,
    P1080,
    P720,
    Original,
}

impl RecordSize {
    pub const ALL: [Self; 4] = [Self::Auto, Self::P1080, Self::P720, Self::Original];

    /// The next choice, for the bar's size button (wraps around).
    pub fn next(self) -> Self {
        match self {
            Self::Auto => Self::P1080,
            Self::P1080 => Self::P720,
            Self::P720 => Self::Original,
            Self::Original => Self::Auto,
        }
    }

    /// Short button label.
    pub fn label(self, thai: bool) -> &'static str {
        match (self, thai) {
            (Self::Auto, true) => "อัตโนมัติ",
            (Self::Auto, false) => "Auto",
            (Self::P1080, _) => "1080p",
            (Self::P720, _) => "720p",
            (Self::Original, true) => "ขนาดจริง",
            (Self::Original, false) => "Full",
        }
    }

    /// Key used in the remembered-picks file.
    pub fn key(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::P1080 => "1080p",
            Self::P720 => "720p",
            Self::Original => "original",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.key() == key)
    }

    /// Largest long and short edge allowed, or `None` for no limit.
    fn limit(self, format: RecordFormat, hardware_h264: bool) -> Option<(u32, u32)> {
        match (self, format) {
            (Self::Original, _) => None,
            (Self::P1080, _) => Some((1920, 1080)),
            (Self::P720, _) => Some((1280, 720)),
            (Self::Auto, RecordFormat::Mp4) if hardware_h264 => Some((1920, 1080)),
            (Self::Auto, _) => Some((1280, 720)),
        }
    }
}

/// Output size for a `w`x`h` capture: shrunk to fit the choice's limit (never enlarged), aspect
/// kept, both sides even (H.264 needs even sizes) and at least 2.
pub fn output_dims(
    w: u32,
    h: u32,
    size: RecordSize,
    format: RecordFormat,
    hardware_h264: bool,
) -> (u32, u32) {
    let even = |v: u64| ((v as u32) & !1).max(2);
    let (w64, h64) = (u64::from(w.max(1)), u64::from(h.max(1)));
    let Some((long_max, short_max)) = size.limit(format, hardware_h264) else {
        return (even(w64), even(h64));
    };
    let (long, short) = (w64.max(h64), w64.min(h64));
    // Scale = min(1, long_max / long, short_max / short), kept as a fraction num / den.
    let (mut num, mut den) = (1u64, 1u64);
    if long * u64::from(short_max) > short * u64::from(long_max) {
        if long > u64::from(long_max) {
            (num, den) = (u64::from(long_max), long);
        }
    } else if short > u64::from(short_max) {
        (num, den) = (u64::from(short_max), short);
    }
    (even(w64 * num / den), even(h64 * num / den))
}

#[cfg(test)]
mod tests {
    use super::*;
    use RecordFormat::{Gif, Mp4};

    #[test]
    fn record_size_auto_follows_the_machine() {
        assert_eq!(
            output_dims(1920, 1080, RecordSize::Auto, Mp4, true),
            (1920, 1080)
        );
        assert_eq!(
            output_dims(1920, 1080, RecordSize::Auto, Mp4, false),
            (1280, 720)
        );
        assert_eq!(
            output_dims(3840, 2160, RecordSize::Auto, Mp4, true),
            (1920, 1080)
        );
        // GIF stays at most 720p even with a hardware encoder.
        assert_eq!(
            output_dims(1920, 1080, RecordSize::Auto, Gif, true),
            (1280, 720)
        );
    }

    #[test]
    fn record_size_never_enlarges_and_keeps_aspect_even() {
        assert_eq!(
            output_dims(800, 451, RecordSize::P1080, Mp4, true),
            (800, 450)
        );
        assert_eq!(
            output_dims(2560, 1440, RecordSize::P720, Mp4, true),
            (1280, 720)
        );
        // Ultra-wide: the long edge limits.
        assert_eq!(
            output_dims(3440, 1440, RecordSize::P1080, Mp4, true),
            (1920, 802)
        );
        // Portrait window: the same limits on long and short edge.
        assert_eq!(
            output_dims(1080, 1920, RecordSize::P720, Gif, false),
            (720, 1280)
        );
        assert_eq!(
            output_dims(3841, 2161, RecordSize::Original, Mp4, true),
            (3840, 2160)
        );
        assert_eq!(output_dims(1, 1, RecordSize::Original, Mp4, true), (2, 2));
    }

    #[test]
    fn record_size_cycles_and_round_trips_its_key() {
        let mut s = RecordSize::Auto;
        for _ in 0..4 {
            assert_eq!(RecordSize::from_key(s.key()), Some(s));
            s = s.next();
        }
        assert_eq!(s, RecordSize::Auto);
        assert_eq!(RecordSize::from_key("8k"), None);
    }
}
