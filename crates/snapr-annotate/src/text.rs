//! Text layout and rasterising with a font fallback chain (for example Segoe UI, then
//! Leelawadee UI for Thai).
//!
//! There is no shaping: each character is one glyph from the first font that has it. Thai
//! marks are zero-advance glyphs in Leelawadee UI, so they stack on their base letter; exact
//! mark positioning would need a shaper (recorded in the decision log).

use ab_glyph::{Font, FontVec, PxScale, ScaleFont};

use crate::shape::Pt;

/// Fonts tried in order for every character.
pub struct Fonts {
    chain: Vec<FontVec>,
}

/// Windows fonts tried by [`Fonts::system`], in order.
pub const SYSTEM_FONTS: &[&str] = &[
    "C:\\Windows\\Fonts\\segoeui.ttf",
    "C:\\Windows\\Fonts\\LeelawUI.ttf",
    "C:\\Windows\\Fonts\\seguiemj.ttf",
];

impl Fonts {
    /// Parses each font; unreadable ones are skipped. `None` when none parse.
    pub fn from_bytes(fonts: Vec<Vec<u8>>) -> Option<Self> {
        let chain: Vec<FontVec> = fonts
            .into_iter()
            .filter_map(|b| FontVec::try_from_vec(b).ok())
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

    fn font_for(&self, c: char) -> &FontVec {
        self.chain
            .iter()
            .find(|f| f.glyph_id(c).0 != 0)
            .unwrap_or(&self.chain[0])
    }

    /// Distance from one line's top to the next, in pixels.
    pub fn line_height(&self, size: f32) -> f32 {
        let f = self.chain[0].as_scaled(PxScale::from(size));
        f.ascent() - f.descent() + f.line_gap()
    }

    /// Width and height of `text` (lines split on `\n`) at `size` pixels.
    pub fn measure(&self, text: &str, size: f32) -> (f32, f32) {
        let mut width: f32 = 0.0;
        let mut lines = 0;
        for line in text.split('\n') {
            lines += 1;
            let w: f32 = line
                .chars()
                .map(|c| {
                    let f = self.font_for(c).as_scaled(PxScale::from(size));
                    f.h_advance(f.glyph_id(c))
                })
                .sum();
            width = width.max(w);
        }
        (width, lines as f32 * self.line_height(size))
    }

    /// Calls `plot(x, y, coverage)` for every covered pixel of `text` whose first line's
    /// top-left corner is at `at`. Coverage is 0..=1.
    pub fn rasterize(&self, text: &str, at: Pt, size: f32, mut plot: impl FnMut(i32, i32, f32)) {
        let scale = PxScale::from(size);
        let ascent = self.chain[0].as_scaled(scale).ascent();
        let line_h = self.line_height(size);
        for (row, line) in text.split('\n').enumerate() {
            let mut x = at.x;
            let baseline = at.y + ascent + row as f32 * line_h;
            for c in line.chars() {
                let font = self.font_for(c);
                let f = font.as_scaled(scale);
                let id = f.glyph_id(c);
                let glyph = id.with_scale_and_position(scale, ab_glyph::point(x, baseline));
                x += f.h_advance(id);
                if let Some(og) = font.outline_glyph(glyph) {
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

    #[test]
    fn no_fonts_means_none() {
        assert!(Fonts::from_bytes(vec![]).is_none());
        assert!(Fonts::from_bytes(vec![b"not a font".to_vec()]).is_none());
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
}
