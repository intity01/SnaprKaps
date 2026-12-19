//! OpenType run segmentation and shaping via `rustybuzz`.

use ab_glyph::{Font, FontVec};

/// A loaded font face paired with its raw bytes for `rustybuzz` shaping.
pub(crate) struct FontEntry {
    pub(crate) font: FontVec,
    pub(crate) bytes: Vec<u8>,
}

/// A single shaped glyph in pixel units.
pub(crate) struct ShapedGlyph {
    pub(crate) glyph_id: u16,
    pub(crate) x_advance: f32,
    pub(crate) x_offset: f32,
    pub(crate) y_offset: f32,
}

/// Returns `true` for Unicode combining marks that should stay attached to their
/// preceding base character's font when supported (Thai marks and general diacritics).
pub(crate) fn is_combining_mark(c: char) -> bool {
    matches!(
        c as u32,
        0x0300..=0x036F
            | 0x0E31
            | 0x0E34..=0x0E3A
            | 0x0E47..=0x0E4E
            | 0x1AB0..=0x1AFF
            | 0x1DC0..=0x1DFF
            | 0x20D0..=0x20FF
            | 0xFE00..=0xFE0F
            | 0xFE20..=0xFE2F
    )
}

fn font_index_for(chain: &[FontEntry], c: char) -> usize {
    chain
        .iter()
        .position(|e| e.font.glyph_id(c).0 != 0)
        .unwrap_or(0)
}

/// Groups `line` into contiguous `(font_index, text_slice)` runs.
///
/// Combining marks stay on the preceding base character's font whenever that font
/// defines a glyph for them, keeping Thai vowel/tone clusters in one shaping run.
pub(crate) fn segment_runs<'a>(chain: &[FontEntry], line: &'a str) -> Vec<(usize, &'a str)> {
    let mut runs = Vec::new();
    let mut run_start = 0usize;
    let mut current_font: Option<usize> = None;

    for (idx, c) in line.char_indices() {
        let font_idx = if is_combining_mark(c) {
            match current_font {
                Some(prev) if chain.get(prev).is_some_and(|e| e.font.glyph_id(c).0 != 0) => prev,
                _ => font_index_for(chain, c),
            }
        } else {
            font_index_for(chain, c)
        };

        match current_font {
            None => {
                current_font = Some(font_idx);
                run_start = idx;
            }
            Some(prev) if prev != font_idx => {
                runs.push((prev, &line[run_start..idx]));
                current_font = Some(font_idx);
                run_start = idx;
            }
            Some(_) => {}
        }
    }

    if let Some(prev) = current_font {
        runs.push((prev, &line[run_start..]));
    }
    runs
}

/// Shapes a single font run into `(font_index, ShapedGlyph)` entries in pixels.
fn shape_run(
    font_idx: usize,
    entry: &FontEntry,
    text: &str,
    size: f32,
    out: &mut Vec<(usize, ShapedGlyph)>,
) {
    let Some(face) = rustybuzz::Face::from_slice(&entry.bytes, 0) else {
        return;
    };
    let units_per_em = face.units_per_em();
    if units_per_em <= 0 {
        return;
    }
    let unit_scale = size / units_per_em as f32;

    let mut buffer = rustybuzz::UnicodeBuffer::new();
    buffer.push_str(text);
    let glyphs = rustybuzz::shape(&face, &[], buffer);

    for (info, pos) in glyphs
        .glyph_infos()
        .iter()
        .zip(glyphs.glyph_positions().iter())
    {
        let Ok(glyph_id) = u16::try_from(info.glyph_id) else {
            continue;
        };
        out.push((
            font_idx,
            ShapedGlyph {
                glyph_id,
                x_advance: pos.x_advance as f32 * unit_scale,
                x_offset: pos.x_offset as f32 * unit_scale,
                y_offset: pos.y_offset as f32 * unit_scale,
            },
        ));
    }
}

/// Segments `line` by fallback font and shapes every run with `rustybuzz`.
pub(crate) fn shape_line(chain: &[FontEntry], line: &str, size: f32) -> Vec<(usize, ShapedGlyph)> {
    if size <= 0.0 || !size.is_finite() || line.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    for (font_idx, slice) in segment_runs(chain, line) {
        if let Some(entry) = chain.get(font_idx) {
            shape_run(font_idx, entry, slice, size, &mut out);
        }
    }
    out
}
