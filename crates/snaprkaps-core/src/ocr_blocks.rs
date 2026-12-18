//! Joins the lines of one column into paragraphs and list items.
//!
//! Lines arrive top to bottom. A line joins the paragraph or list item above it unless one of
//! these says it starts something new: a list marker, a larger vertical gap, a clearly bigger or
//! smaller text size, an indent change, or a line above that ends well short of the column's
//! right edge followed by a new start. Distances are in line heights (`h`).

use crate::ocr_layout::{lower_median, Line};
use crate::ocr_text::{char_units, ends_sentence, is_list_marker, push_joined, starts_new};

/// A line further below the one above than the usual line pitch plus this many line heights
/// starts a new paragraph.
const GAP_EXTRA: f32 = 0.5;
/// The usual line pitch is taken as at most this many line heights, so a block whose lines are
/// all far apart (one-line paragraphs) still breaks between them.
const MAX_NORMAL_PITCH: f32 = 1.7;
/// A left edge that moves by more than this many line heights is an indent change.
const INDENT: f32 = 0.8;
/// Text whose characters are this many times wider and whose box is `SIZE_HEIGHT` times taller
/// than the line next to it is a different size (a heading).
const SIZE_WIDTH: f32 = 1.3;
const SIZE_HEIGHT: f32 = 1.2;
/// Fewer narrow characters than this give no trustworthy size estimate.
const SIZE_MIN_UNITS: f32 = 4.0;
/// A line that stops more than this share of the column width (and 2 line heights) before the
/// right edge is short.
const SHORT_LINE: f32 = 0.35;
/// A wrapped list item line stays within this many line heights of the item's text.
const ITEM_ALIGN: f32 = 0.8;
/// A column narrower than this many line heights (about 16 characters) holds labels, not prose.
const MIN_PROSE_WIDTH: f32 = 8.0;

struct Unit {
    item: bool,
    text: String,
    /// Separated from the unit above by one line break instead of a blank line.
    soft: bool,
    lines: usize,
    marker_left: f32,
    text_left: f32,
    cont_left: Option<f32>,
}

impl Unit {
    fn start(line: &Line, item: bool, text: String) -> Self {
        let text_left = line.words.get(1).map_or(line.right, |w| w.left);
        Self {
            item,
            text,
            soft: false,
            lines: 1,
            marker_left: line.left,
            text_left,
            cont_left: None,
        }
    }

    /// Whether `line`'s left edge fits a continuation of this unit, whose last line is `prev`.
    fn fits(&self, prev: &Line, line: &Line, h: f32) -> bool {
        if self.item {
            return match self.cont_left {
                None => {
                    line.left >= self.marker_left - 0.5 * h
                        && line.left <= self.text_left + ITEM_ALIGN * h
                }
                Some(c) => (line.left - c).abs() <= ITEM_ALIGN * h,
            };
        }
        let d = line.left - prev.left;
        // Centred lines move both edges by the same amount in opposite directions.
        let centre = (line.left + line.right - prev.left - prev.right) / 2.0;
        if centre.abs() <= 0.5 * h && centre.abs() <= 0.25 * d.abs() {
            return true;
        }
        // An indented first line followed by lines back at the margin is one paragraph.
        d <= INDENT * h && (d >= -INDENT * h || self.lines == 1)
    }
}

/// The text of one line, its words joined by the script's rule.
pub(crate) fn line_text(line: &Line, spaceless: bool) -> String {
    let mut s = String::new();
    for w in &line.words {
        push_joined(&mut s, &w.text, spaceless, false);
    }
    s
}

/// Width of one narrow character in pixels, if the line has enough characters to tell.
fn char_size(line: &Line) -> Option<f32> {
    let (mut units, mut width) = (0.0, 0.0);
    for w in &line.words {
        units += w.text.chars().map(char_units).sum::<f32>();
        width += w.width;
    }
    (units >= SIZE_MIN_UNITS).then(|| width / units)
}

fn size_changes(a: &Line, b: &Line) -> bool {
    let ratio = |x: f32, y: f32| x.max(y) / x.min(y).max(f32::EPSILON);
    match (char_size(a), char_size(b)) {
        (Some(x), Some(y)) => {
            ratio(x, y) >= SIZE_WIDTH && ratio(a.height(), b.height()) >= SIZE_HEIGHT
        }
        _ => false,
    }
}

/// Lays out one column: paragraphs separated by a blank line, list items by a line break.
pub(crate) fn layout_block(lines: &[Line], spaceless: bool) -> String {
    let Some(first) = lines.first() else {
        return String::new();
    };
    let h = lower_median(lines.iter().map(Line::height)).max(1.0);
    let col_right = lines.iter().map(|l| l.right).fold(f32::MIN, f32::max);
    let col_left = lines.iter().map(|l| l.left).fold(f32::MAX, f32::min);
    let col_width = (col_right - col_left).max(h);
    let mut pitches: Vec<f32> = lines.windows(2).map(|p| p[1].top - p[0].top).collect();
    pitches.sort_by(f32::total_cmp);
    let usual = pitches.get(pitches.len().saturating_sub(1) / 4).copied();
    let normal = usual.unwrap_or(h).min(MAX_NORMAL_PITCH * h);

    let starts_item = |l: &Line| l.words.first().is_some_and(|w| is_list_marker(&w.text));
    let full = |l: &Line| {
        let room = col_right - l.right;
        room <= SHORT_LINE * col_width || room <= 2.0 * h
    };
    // Prose: a wide column where most lines that another line could join run to the right edge.
    // Code, forms, poems and label lists fail this and keep one line per line.
    let joinable: Vec<&Line> = lines
        .windows(2)
        .filter(|p| !starts_item(&p[1]))
        .map(|p| &p[0])
        .collect();
    let full_count = joinable.iter().filter(|l| full(l)).count();
    let prose = col_width >= MIN_PROSE_WIDTH * h && full_count * 2 >= joinable.len();

    let mut units = vec![Unit::start(
        first,
        starts_item(first),
        line_text(first, spaceless),
    )];
    for pair in lines.windows(2) {
        let (prev, line) = (&pair[0], &pair[1]);
        let text = line_text(line, spaceless);
        let item = starts_item(line);
        let gap = line.top - prev.top > normal + GAP_EXTRA * h;
        let size = size_changes(prev, line);
        let new_start =
            !full(prev) && (ends_sentence(&line_text(prev, spaceless)) || starts_new(&text));
        // A row made of pieces far apart (a table row, a label and its value) stays a line.
        let table_row = prev.split || line.split;
        let Some(unit) = units.last_mut() else {
            continue;
        };
        let joins =
            prose && !item && !gap && !size && !new_start && !table_row && unit.fits(prev, line, h);
        if joins {
            push_joined(&mut unit.text, &text, spaceless, true);
            unit.lines += 1;
            if unit.item && unit.cont_left.is_none() {
                unit.cont_left = Some(line.left);
            }
        } else {
            let soft = (item && unit.item) || ((!prose || table_row) && !gap && !size);
            let mut next = Unit::start(line, item, text);
            next.soft = soft;
            units.push(next);
        }
    }

    let mut out = String::new();
    for (i, u) in units.iter().enumerate() {
        if i > 0 {
            out.push_str(if u.soft { "\n" } else { "\n\n" });
        }
        out.push_str(&u.text);
    }
    out
}
