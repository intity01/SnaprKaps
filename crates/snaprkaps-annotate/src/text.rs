//! Text layout and rasterising with OpenType shaping (`rustybuzz`) and a font fallback
//! chain (for example Segoe UI, then Leelawadee UI for Thai).

#[path = "thai_shape.rs"]
mod thai_shape;

use ab_glyph::{Font, FontVec, GlyphId, PxScale, ScaleFont};

use self::thai_shape::FontEntry;
use crate::shape::Pt;

/// Fonts tried in order for every character.
pub struct Fonts {
    chain: Vec<FontEntry>,
}

/// Windows fonts tried by [`Fonts::system`], in order.
pub const SYSTEM_FONTS: &[&str] = &[
    "C:\\Windows\\Fonts\\segoeui.ttf",
    "C:\\Windows\\Fonts\\LeelawUI.ttf",
    "C:\\Windows\\Fonts\\seguiemj.ttf",
];

/// `ab_glyph` measures a font by its line height, but `size` is its em square, as in the text
/// box and in the spacing between the letters.
fn scale(font: &FontVec, size: f32) -> PxScale {
    let em = font.units_per_em().unwrap_or(font.height_unscaled());
    PxScale::from(size * font.height_unscaled() / em)
}

impl Fonts {
    /// Parses each font; unreadable ones are skipped. `None` when none parse.
    pub fn from_bytes(fonts: Vec<Vec<u8>>) -> Option<Self> {
        let chain: Vec<FontEntry> = fonts
            .into_iter()
            .filter_map(|bytes| {
                let font = FontVec::try_from_vec(bytes.clone()).ok()?;
                rustybuzz::Face::from_slice(&bytes, 0)?;
                Some(FontEntry { font, bytes })
            })
            .collect();
        (!chain.is_empty()).then_some(Self { chain })
    }

    /// Loads [`SYSTEM_FONTS`] from disk.
    pub fn system() -> Option<Self> {
        Self::from_bytes(
            SYSTEM_FONTS
                .iter()
                .filter_map(|p| std::fs::read(p).ok())
                .collect(),
        )
    }

    /// Distance from one line's top to the next, in pixels.
    pub fn line_height(&self, size: f32) -> f32 {
        let Some(first) = self.chain.first() else {
            return 0.0;
        };
        let f = first.font.as_scaled(scale(&first.font, size));
        f.ascent() - f.descent() + f.line_gap()
    }

    /// Width and height of `text` (lines split on `\n`) at `size` pixels.
    pub fn measure(&self, text: &str, size: f32) -> (f32, f32) {
        let mut width: f32 = 0.0;
        let mut lines = 0;
        for line in text.split('\n') {
            lines += 1;
            let w: f32 = thai_shape::shape_line(&self.chain, line, size)
                .into_iter()
                .map(|(_, g)| g.x_advance)
                .sum();
            width = width.max(w);
        }
        (width, lines as f32 * self.line_height(size))
    }

    /// Calls `plot(x, y, coverage)` for every covered pixel of `text` whose first line's
    /// top-left corner is at `at`. Coverage is 0..=1.
    pub fn rasterize(&self, text: &str, at: Pt, size: f32, mut plot: impl FnMut(i32, i32, f32)) {
        let Some(first) = self.chain.first() else {
            return;
        };
        let ascent = first.font.as_scaled(scale(&first.font, size)).ascent();
        let line_h = self.line_height(size);
        for (row, line) in text.split('\n').enumerate() {
            let mut x = at.x;
            let baseline = at.y + ascent + row as f32 * line_h;
            for (font_idx, g) in thai_shape::shape_line(&self.chain, line, size) {
                let Some(entry) = self.chain.get(font_idx) else {
                    continue;
                };
                // OpenType GPOS positive y_offset moves up, opposite to Y-down screen coords.
                let glyph = GlyphId(g.glyph_id).with_scale_and_position(
                    scale(&entry.font, size),
                    ab_glyph::point(x + g.x_offset, baseline - g.y_offset),
                );
                x += g.x_advance;
                if let Some(og) = entry.font.outline_glyph(glyph) {
                    let b = og.px_bounds();
                    og.draw(|gx, gy, cov| {
                        plot(b.min.x as i32 + gx as i32, b.min.y as i32 + gy as i32, cov)
                    });
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn min_rasterized_y(fonts: &Fonts, text: &str, at: Pt, size: f32) -> Option<i32> {
        let mut min_y: Option<i32> = None;
        fonts.rasterize(text, at, size, |_, y, cov| {
            if cov > 0.25 {
                min_y = Some(min_y.map_or(y, |m| m.min(y)));
            }
        });
        min_y
    }

    #[test]
    fn no_fonts_means_none() {
        assert!(Fonts::from_bytes(vec![]).is_none());
        assert!(Fonts::from_bytes(vec![b"not a font".to_vec()]).is_none());
    }

    #[test]
    fn letters_fill_the_width_they_are_spaced_for() {
        let Some(fonts) = Fonts::system() else { return };
        let (mut left, mut right) = (i32::MAX, i32::MIN);
        fonts.rasterize("M", Pt::new(0.0, 0.0), 100.0, |x, _, _| {
            left = left.min(x);
            right = right.max(x);
        });
        let (advance, _) = fonts.measure("M", 100.0);
        let gaps = advance - (right - left) as f32;
        assert!(gaps < 25.0, "{gaps} px of space beside an M of {advance}");
    }

    #[test]
    fn system_fonts_draw_latin_and_thai_inside_the_measured_box() {
        // CI runs on Windows, where these fonts exist; skip quietly elsewhere.
        let Some(fonts) = Fonts::system() else { return };
        for text in ["Hello", "สวัสดี", "two\nlines"] {
            let (w, h) = fonts.measure(text, 24.0);
            assert!(w > 10.0 && h >= fonts.line_height(24.0), "{text}: {w}x{h}");
            let mut covered = 0;
            let at = Pt::new(5.0, 5.0);
            fonts.rasterize(text, at, 24.0, |x, y, cov| {
                if cov > 0.5 {
                    covered += 1;
                    assert!(x >= 3 && (x as f32) <= at.x + w + 3.0, "{text}: x={x}");
                    assert!(y >= 0 && (y as f32) <= at.y + h + 3.0, "{text}: y={y}");
                }
            });
            assert!(covered > 20, "{text}: only {covered} pixels drawn");
        }
    }

    #[test]
    fn thai_stacked_tone_mark_shifts_above_upper_vowel() {
        let Some(fonts) = Fonts::system() else { return };
        let at = Pt::new(10.0, 20.0);
        let y_without_vowel =
            min_rasterized_y(&fonts, "ป่", at, 32.0).expect("ป่ should rasterize covered pixels");
        let y_with_upper_vowel =
            min_rasterized_y(&fonts, "ปี่", at, 32.0).expect("ปี่ should rasterize covered pixels");
        assert!(
            y_with_upper_vowel < y_without_vowel,
            "expected tone mark in ปี่ (min_y={y_with_upper_vowel}) to sit higher than in ป่ (min_y={y_without_vowel})"
        );
    }

    #[test]
    fn complex_thai_phrases_cover_pixels_within_measured_bounds() {
        let Some(fonts) = Fonts::system() else { return };
        for text in ["ผู้ใหญ่", "น้ำ", "ญี่ปุ่น", "สวัสดีครับ"]
        {
            let (w, h) = fonts.measure(text, 24.0);
            assert!(w > 10.0 && h >= fonts.line_height(24.0), "{text}: {w}x{h}");
            let mut covered = 0;
            let at = Pt::new(10.0, 10.0);
            fonts.rasterize(text, at, 24.0, |x, y, cov| {
                if cov > 0.5 {
                    covered += 1;
                    assert!(
                        (x as f32) >= at.x - 3.0 && (x as f32) <= at.x + w + 3.0,
                        "{text}: x={x} outside [{}, {}]",
                        at.x - 3.0,
                        at.x + w + 3.0
                    );
                    assert!(
                        (y as f32) >= at.y - 4.0 && (y as f32) <= at.y + h + 4.0,
                        "{text}: y={y} outside [{}, {}]",
                        at.y - 4.0,
                        at.y + h + 4.0
                    );
                }
            });
            assert!(covered > 20, "{text}: only {covered} pixels drawn");
        }
    }

    #[test]
    fn combining_marks_stay_attached_to_preceding_base_font_in_run_segmentation() {
        let Some(fonts) = Fonts::system() else { return };
        let runs = thai_shape::segment_runs(&fonts.chain, "ปี่ e\u{0301} น้ำ");
        assert!(
            runs.len() >= 3,
            "expected Thai and Latin runs to split cleanly: {:?}",
            runs.iter().map(|(i, s)| (*i, *s)).collect::<Vec<_>>()
        );
        assert_eq!(runs[0].1, "ปี่");
        assert_eq!(runs.last().map(|r| r.1), Some("น้ำ"));
    }
}
