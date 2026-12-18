//! Finds text columns among OCR pieces and splits the page into blocks in reading order.

use crate::ocr_layout::{group_rows, lower_median, Line, SPLIT_GAP};

/// Each side of a column gutter needs lines at least this many line heights wide (median, about
/// 16 characters), so a table or a settings page of labels and values is not read as columns.
const MIN_COLUMN_WIDTH: f32 = 8.0;
/// Text columns run side by side: at least this many lines on the left share a row with a line
/// on the right. Chat bubbles on both sides take turns and never do.
const MIN_SIDE_BY_SIDE: usize = 2;

/// Splits pieces into blocks in reading order: at a gutter that runs through all of them, the
/// left side then the right; otherwise, where a gutter runs through some rows only (columns
/// under a full-width paragraph, say), the rows above the columns, the columns, and the rows
/// below, top to bottom.
pub(crate) fn split_blocks(pieces: Vec<Line>, h: f32, out: &mut Vec<Vec<Line>>) {
    if pieces.len() < 2 {
        if !pieces.is_empty() {
            out.push(pieces);
        }
        return;
    }
    if let Some(x) = vertical_cut(&pieces, h) {
        let (left, right): (Vec<Line>, Vec<Line>) = pieces.into_iter().partition(|p| p.right <= x);
        split_blocks(left, h, out);
        split_blocks(right, h, out);
        return;
    }
    let rows = group_rows(pieces);
    let parts = match row_gutter(&rows, h) {
        Some(gutter) => column_parts(rows, gutter),
        None => vec![rows],
    };
    if parts.len() > 1 {
        for part in parts {
            split_blocks(part.into_iter().flatten().collect(), h, out);
        }
    } else {
        out.push(parts.into_iter().flatten().flatten().collect());
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    /// Has a piece across the gutter (a full-width line).
    Cross,
    /// Has pieces on both sides of the gutter (a row of two columns).
    Split,
    /// Has pieces on one side only.
    Side,
}

/// Cuts rows into the parts above, inside and below each stretch of columns at `gutter`. A
/// stretch runs from its first to its last row with text on both sides, plus one-sided rows
/// next to it (a column's last lines) that are nearer to it than to the rows outside (the last
/// line of a paragraph above it).
fn column_parts(rows: Vec<Vec<Line>>, (a, b): (f32, f32)) -> Vec<Vec<Vec<Line>>> {
    let kinds: Vec<Kind> = rows
        .iter()
        .map(|row| {
            if row.iter().any(|p| p.left < b && p.right > a) {
                Kind::Cross
            } else if row.iter().any(|p| p.right <= a) && row.iter().any(|p| p.left >= b) {
                Kind::Split
            } else {
                Kind::Side
            }
        })
        .collect();
    let tops: Vec<f32> = rows
        .iter()
        .map(|row| row.iter().map(|p| p.top).fold(f32::INFINITY, f32::min))
        .collect();
    let n = rows.len();
    let mut cuts = vec![0, n];
    let mut i = 0;
    while i < n {
        let start = i;
        while i < n && kinds[i] != Kind::Cross {
            i += 1;
        }
        let split = |k: &usize| kinds[*k] == Kind::Split;
        let (Some(first), Some(last)) = ((start..i).find(split), (start..i).rev().find(split))
        else {
            i += 1;
            continue;
        };
        let mut lo = first;
        while lo > start && !(lo > 1 && tops[lo - 1] - tops[lo - 2] < tops[lo] - tops[lo - 1]) {
            lo -= 1;
        }
        let mut hi = last + 1;
        while hi < i && !(hi + 1 < n && tops[hi + 1] - tops[hi] < tops[hi] - tops[hi - 1]) {
            hi += 1;
        }
        cuts.extend([lo, hi]);
        i += 1;
    }
    cuts.sort_unstable();
    cuts.dedup();
    let mut parts = Vec::new();
    let mut rows = rows.into_iter();
    for w in cuts.windows(2) {
        parts.push(rows.by_ref().take(w[1] - w[0]).collect());
    }
    parts
}

/// The middle of the widest empty vertical band through all pieces that leaves text columns on
/// both sides, if any.
fn vertical_cut(pieces: &[Line], h: f32) -> Option<f32> {
    let mut spans: Vec<(f32, f32)> = pieces.iter().map(|p| (p.left, p.right)).collect();
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut best: Option<(f32, f32)> = None;
    let mut end = spans.first()?.1;
    for &(left, right) in &spans[1..] {
        let gap = left - end;
        if gap >= SPLIT_GAP * h && best.is_none_or(|(w, _)| gap > w) {
            let x = (left + end) / 2.0;
            if is_text_column(pieces, h, |p| p.right <= x)
                && is_text_column(pieces, h, |p| p.left >= x)
                && side_by_side(pieces, x) >= MIN_SIDE_BY_SIDE
            {
                best = Some((gap, x));
            }
        }
        end = end.max(right);
    }
    best.map(|(_, x)| x)
}

fn is_text_column(pieces: &[Line], h: f32, side: impl Fn(&Line) -> bool) -> bool {
    let widths: Vec<f32> = pieces.iter().filter(|p| side(p)).map(Line::width).collect();
    widths.len() >= 2 && lower_median(widths.into_iter()) >= MIN_COLUMN_WIDTH * h
}

/// How many pieces left of `x` share a row (overlap vertically) with a piece right of it.
fn side_by_side(pieces: &[Line], x: f32) -> usize {
    let (left, right): (Vec<&Line>, Vec<&Line>) = pieces.iter().partition(|p| p.right <= x);
    left.iter()
        .filter(|l| {
            right
                .iter()
                .any(|r| r.bottom.min(l.bottom) > r.top.max(l.top))
        })
        .count()
}

/// A gap that at least two rows share (as an x range), from the gaps between pieces of a row.
fn row_gutter(rows: &[Vec<Line>], h: f32) -> Option<(f32, f32)> {
    let gaps: Vec<(f32, f32)> = rows
        .iter()
        .flat_map(|row| row.windows(2).map(|p| (p[0].right, p[1].left)))
        .filter(|(a, b)| b - a >= SPLIT_GAP * h)
        .collect();
    let overlapping = |g: (f32, f32)| -> Vec<(f32, f32)> {
        gaps.iter()
            .copied()
            .filter(|o| o.0 < g.1 && o.1 > g.0)
            .collect()
    };
    let best = gaps.iter().copied().max_by_key(|g| overlapping(*g).len())?;
    let shared = overlapping(best);
    if shared.len() < 2 {
        return None;
    }
    let (a, b) = shared
        .iter()
        .fold(best, |(a, b), o| (a.max(o.0), b.min(o.1)));
    Some(if a < b { (a, b) } else { best })
}
