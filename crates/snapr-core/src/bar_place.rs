//! Square icon buttons in a row, centred at the top or bottom of the monitor.

use crate::apps_list::AppGroup;
use crate::bar::BarItem;
use crate::geometry::Rect;
use crate::monitor::Monitor;

const BUTTON: f32 = 32.0;
const PAD: f32 = 4.0;
const GAP: f32 = 2.0;
const SEPARATOR: f32 = 7.0;

pub(crate) fn total_width(
    m: &Monitor,
    base: &[BarItem],
    apps: &[BarItem],
    overflow: &[AppGroup],
    trailing: &[BarItem],
) -> i32 {
    let mut w = m.px(PAD) * 2;
    for (count, it) in base
        .iter()
        .chain(apps.iter())
        .chain(trailing.iter())
        .enumerate()
    {
        if count > 0 {
            w += m.px(GAP)
                + if it.separator_before {
                    m.px(SEPARATOR)
                } else {
                    0
                };
        }
        w += m.px(BUTTON);
    }
    if !overflow.is_empty() {
        w += m.px(GAP) + m.px(BUTTON);
    }
    w
}

pub(crate) fn place_bar(
    m: &Monitor,
    bottom: bool,
    items: &[BarItem],
) -> (Rect, Vec<(BarItem, Rect)>) {
    let pad = m.px(PAD);
    let gap = m.px(GAP);
    let sep_gap = m.px(SEPARATOR);
    let side = m.px(BUTTON);
    let bar_w = total_width(m, items, &[], &[], &[]);
    let bar_h = side + pad * 2;
    let left = (m.rect.left + (m.rect.width() - bar_w) / 2)
        .clamp(m.rect.left, (m.rect.right - bar_w).max(m.rect.left));
    let top = if bottom {
        m.rect.bottom - m.px(12.0) - bar_h
    } else {
        m.rect.top + m.px(12.0)
    };
    let bar_rect = Rect::from_size(left, top, bar_w, bar_h);

    let mut x = left + pad;
    let mut placed = Vec::with_capacity(items.len());
    for (i, it) in items.iter().cloned().enumerate() {
        if i > 0 {
            x += gap + if it.separator_before { sep_gap } else { 0 };
        }
        let r = Rect::from_size(x, top + pad, side, side);
        x += side;
        placed.push((it, r));
    }
    (bar_rect, placed)
}
