//! The bear, then the buttons in a row, centred at the top or bottom of the monitor or where the
//! user moved them.

use crate::apps_list::AppGroup;
use crate::bar::{BarAction, BarItem, BarStyle};
use crate::geometry::Rect;
use crate::glass::{BUTTON, CHOICE_W, GAP, GRIP_W, PAD, SEPARATOR};
use crate::monitor::Monitor;

/// Room kept between a moved bar and the edges of its screen.
const EDGE: f32 = 8.0;

/// One of the modes that share a track and touch each other.
pub(crate) fn is_choice(it: &BarItem) -> bool {
    matches!(it.action, BarAction::SetMode(_))
}

fn width(m: &Monitor, it: &BarItem) -> i32 {
    m.px(if is_choice(it) { CHOICE_W } else { BUTTON })
}

/// Space between `it` and what is left of it; `None` is the bear.
fn space(m: &Monitor, before: Option<&BarItem>, it: &BarItem) -> i32 {
    if is_choice(it) && before.is_some_and(is_choice) {
        return 0;
    }
    m.px(GAP)
        + if it.separator_before {
            m.px(SEPARATOR)
        } else {
            0
        }
}

pub(crate) fn total_width(
    m: &Monitor,
    base: &[BarItem],
    apps: &[BarItem],
    overflow: &[AppGroup],
    trailing: &[BarItem],
) -> i32 {
    let mut w = m.px(PAD) * 2 + m.px(GRIP_W);
    let mut before = None;
    for it in base.iter().chain(apps).chain(trailing) {
        w += space(m, before, it) + width(m, it);
        before = Some(it);
    }
    if !overflow.is_empty() {
        w += m.px(GAP) + m.px(BUTTON);
    }
    w
}

/// The bar, its grip, and the buttons with their boxes.
pub(crate) fn place_bar(
    m: &Monitor,
    style: &BarStyle,
    items: &[BarItem],
) -> (Rect, Rect, Vec<(BarItem, Rect)>) {
    let pad = m.px(PAD);
    let side = m.px(BUTTON);
    let bar_w = total_width(m, items, &[], &[], &[]);
    let bar_h = side + pad * 2;
    let s = m.rect;
    let edge = m.px(EDGE);
    let (left, top) = match style.at {
        Some(p) => (
            p.x.clamp(s.left + edge, (s.right - edge - bar_w).max(s.left + edge)),
            p.y.clamp(s.top + edge, (s.bottom - edge - bar_h).max(s.top + edge)),
        ),
        None => (
            (s.left + (s.width() - bar_w) / 2).clamp(s.left, (s.right - bar_w).max(s.left)),
            if style.bottom {
                s.bottom - m.px(12.0) - bar_h
            } else {
                s.top + m.px(12.0)
            },
        ),
    };
    let bar_rect = Rect::from_size(left, top, bar_w, bar_h);
    let grip = Rect::from_size(left + pad, top + pad, m.px(GRIP_W), side);

    let mut x = grip.right;
    let mut placed: Vec<(BarItem, Rect)> = Vec::with_capacity(items.len());
    for it in items {
        x += space(m, placed.last().map(|(b, _)| b), it);
        let w = width(m, it);
        placed.push((it.clone(), Rect::from_size(x, top + pad, w, side)));
        x += w;
    }
    (bar_rect, grip, placed)
}
