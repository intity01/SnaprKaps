//! Rebuilds paragraphs, columns and list items from OCR word boxes.
//!
//! The OCR engine reports lines of words with their boxes. This module cuts lines at wide gaps,
//! lets [`crate::ocr_columns`] split the page into blocks at column gutters, and hands each block
//! to [`crate::ocr_blocks`], which joins lines into paragraphs and list items. All distances are
//! measured in line heights so the result does not depend on the picture's scale.

use crate::ocr_blocks::layout_block;
use crate::ocr_columns::split_blocks;
use std::mem::take;

/// One recognised word and its box in image pixels (top-left origin).
#[derive(Clone, Debug, PartialEq)]
pub struct OcrWord {
    pub text: String,
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
}

impl OcrWord {
    fn right(&self) -> f32 {
        self.left + self.width
    }
}

/// A gap between two words, or a gutter between columns, wider than this many line heights
/// separates them. Word gaps are about 0.3 to 0.6 line heights, even in justified text.
pub(crate) const SPLIT_GAP: f32 = 1.2;
/// Two pieces are on the same row when their boxes overlap by this share of the smaller height.
const ROW_OVERLAP: f32 = 0.5;

/// A run of words read as one line: an OCR line, a piece of one, or a row of pieces.
#[derive(Clone, Debug)]
pub(crate) struct Line {
    pub(crate) words: Vec<OcrWord>,
    pub(crate) left: f32,
    pub(crate) top: f32,
    pub(crate) right: f32,
    pub(crate) bottom: f32,
    /// Made of pieces that were far apart on one row (a table row, a label and its value).
    pub(crate) split: bool,
}

impl Line {
    fn new(words: Vec<OcrWord>) -> Option<Self> {
        let first = words.first()?;
        let mut line = Self {
            left: first.left,
            top: first.top,
            right: first.right(),
            bottom: first.top + first.height,
            words: Vec::new(),
            split: false,
        };
        for w in &words {
            line.left = line.left.min(w.left);
            line.top = line.top.min(w.top);
            line.right = line.right.max(w.right());
            line.bottom = line.bottom.max(w.top + w.height);
        }
        line.words = words;
        Some(line)
    }

    pub(crate) fn height(&self) -> f32 {
        self.bottom - self.top
    }

    pub(crate) fn width(&self) -> f32 {
        self.right - self.left
    }

    /// Joins the pieces of one row, left to right, into one line.
    fn merge(mut parts: Vec<Line>) -> Option<Self> {
        parts.sort_by(|a, b| a.left.total_cmp(&b.left));
        let split = parts
            .windows(2)
            .any(|p| p[1].left - p[0].right > SPLIT_GAP * p[0].height().max(p[1].height()));
        let mut line = Self::new(parts.into_iter().flat_map(|p| p.words).collect())?;
        line.split = split;
        Some(line)
    }
}

/// The lower median (for two values, the smaller one), or 0 for no values.
pub(crate) fn lower_median(values: impl Iterator<Item = f32>) -> f32 {
    let mut v: Vec<f32> = values.collect();
    v.sort_by(f32::total_cmp);
    v.get(v.len().saturating_sub(1) / 2).copied().unwrap_or(0.0)
}

/// Turns OCR lines (each a list of words in the recogniser's order) into plain text: paragraphs
/// separated by a blank line, list items by a line break, columns left to right.
/// `spaceless` is true for languages written without spaces (see `is_spaceless_language`).
pub fn layout_ocr(lines: &[Vec<OcrWord>], spaceless: bool) -> String {
    let pieces = pieces(lines);
    let h = lower_median(pieces.iter().map(Line::height)).max(1.0);
    let mut blocks = Vec::new();
    split_blocks(pieces, h, &mut blocks);
    let mut out = String::new();
    for block in blocks {
        let rows: Vec<Line> = group_rows(block)
            .into_iter()
            .filter_map(Line::merge)
            .collect();
        let text = layout_block(&rows, spaceless);
        if text.is_empty() {
            continue;
        }
        if !out.is_empty() {
            out.push_str("\n\n");
        }
        out.push_str(&text);
    }
    out
}

/// Every OCR line without blank words, cut where two neighbouring words are far apart (an OCR
/// line that runs across a column gutter becomes two pieces).
fn pieces(lines: &[Vec<OcrWord>]) -> Vec<Line> {
    let mut out = Vec::new();
    for line in lines {
        let words: Vec<OcrWord> = line
            .iter()
            .filter(|w| !w.text.trim().is_empty())
            .filter(|w| {
                [w.left, w.top, w.width, w.height]
                    .iter()
                    .all(|v| v.is_finite())
            })
            .filter(|w| w.width >= 0.0 && w.height >= 0.0)
            .cloned()
            .collect();
        let Some(whole) = Line::new(words.clone()) else {
            continue;
        };
        let limit = SPLIT_GAP * whole.height();
        let mut current: Vec<OcrWord> = Vec::new();
        for w in words {
            if let Some(prev) = current.last() {
                let gap = (w.left - prev.right()).max(prev.left - w.right());
                if gap > limit {
                    out.extend(Line::new(take(&mut current)));
                }
            }
            current.push(w);
        }
        out.extend(Line::new(current));
    }
    out
}

/// Groups pieces into rows (top to bottom); each row is sorted left to right.
pub(crate) fn group_rows(mut pieces: Vec<Line>) -> Vec<Vec<Line>> {
    pieces.sort_by(|a, b| a.top.total_cmp(&b.top).then(a.left.total_cmp(&b.left)));
    let mut rows: Vec<(f32, f32, Vec<Line>)> = Vec::new();
    for p in pieces {
        if let Some((top, bottom, row)) = rows.last_mut() {
            let overlap = bottom.min(p.bottom) - top.max(p.top);
            if overlap >= ROW_OVERLAP * (*bottom - *top).min(p.height()) {
                *top = top.min(p.top);
                *bottom = bottom.max(p.bottom);
                row.push(p);
                continue;
            }
        }
        rows.push((p.top, p.bottom, vec![p]));
    }
    rows.into_iter()
        .map(|(_, _, mut row)| {
            row.sort_by(|a, b| a.left.total_cmp(&b.left));
            row
        })
        .collect()
}

#[cfg(test)]
#[path = "ocr_layout_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "ocr_layout_screen_tests.rs"]
mod screen_tests;

#[cfg(test)]
#[path = "ocr_layout_page_tests.rs"]
mod page_tests;
