//! Pure geometry, hit-testing, monitor inset clamping, and drag resizing for `RecFrameWin`.

use snaprkaps_core::Rect;

pub const PAD: i32 = 3;
pub const INTERACTIVE_PAD: i32 = 5;
pub const HIT_BAND: i32 = 8;
pub const MIN_SIDE: i32 = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DragHandle {
    Nw,
    N,
    Ne,
    E,
    Se,
    S,
    Sw,
    W,
    Move,
}

/// Computes the layered frame window bounds around `target`, clamped inside `monitor` so
/// fullscreen/monitor borders sit flush inside the screen instead of bleeding off-edge.
pub fn frame_outer_rect(target: Rect, monitor: Rect, interactive: bool) -> Rect {
    let pad = if interactive { INTERACTIVE_PAD } else { PAD };
    Rect::new(
        (target.left - pad).max(monitor.left),
        (target.top - pad).max(monitor.top),
        (target.right + pad).min(monitor.right),
        (target.bottom + pad).min(monitor.bottom),
    )
}

/// Classifies local frame coordinates `(x, y)` inside an outer window of size `(w, h)`.
pub fn hit_frame_handle(x: i32, y: i32, w: i32, h: i32) -> Option<DragHandle> {
    if x < 0 || y < 0 || x >= w || y >= h {
        return None;
    }
    let in_ring = x < HIT_BAND || x >= w - HIT_BAND || y < HIT_BAND || y >= h - HIT_BAND;
    if !in_ring {
        return None;
    }
    let c = 14.min(w / 3).min(h / 3);
    let left_c = x < c;
    let right_c = x >= w - c;
    let top_c = y < c;
    let bottom_c = y >= h - c;
    if top_c && left_c {
        return Some(DragHandle::Nw);
    }
    if top_c && right_c {
        return Some(DragHandle::Ne);
    }
    if bottom_c && left_c {
        return Some(DragHandle::Sw);
    }
    if bottom_c && right_c {
        return Some(DragHandle::Se);
    }

    let mx = w / 2;
    let my = h / 2;
    let mx_r = 14.min(w / 6);
    let my_r = 14.min(h / 6);
    if y < HIT_BAND && (x - mx).abs() <= mx_r {
        return Some(DragHandle::N);
    }
    if y >= h - HIT_BAND && (x - mx).abs() <= mx_r {
        return Some(DragHandle::S);
    }
    if x < HIT_BAND && (y - my).abs() <= my_r {
        return Some(DragHandle::W);
    }
    if x >= w - HIT_BAND && (y - my).abs() <= my_r {
        return Some(DragHandle::E);
    }
    Some(DragHandle::Move)
}

/// Applies pointer delta `(dx, dy)` to `start` clipped to `bounds`, keeping `>= MIN_SIDE` & even sizes.
pub fn apply_drag(start: Rect, handle: DragHandle, dx: i32, dy: i32, bounds: Rect) -> Rect {
    let min_side = MIN_SIDE.min(bounds.width()).min(bounds.height()).max(16) & !1;
    if handle == DragHandle::Move {
        let w = start.width();
        let h = start.height();
        let max_x = (bounds.right - w).max(bounds.left);
        let max_y = (bounds.bottom - h).max(bounds.top);
        let l = (start.left + dx).clamp(bounds.left, max_x);
        let t = (start.top + dy).clamp(bounds.top, max_y);
        return Rect::from_size(l, t, w, h);
    }

    let mut l = start.left;
    let mut t = start.top;
    let mut r = start.right;
    let mut b = start.bottom;

    let move_left = matches!(handle, DragHandle::Nw | DragHandle::W | DragHandle::Sw);
    let move_right = matches!(handle, DragHandle::Ne | DragHandle::E | DragHandle::Se);
    let move_top = matches!(handle, DragHandle::Nw | DragHandle::N | DragHandle::Ne);
    let move_bottom = matches!(handle, DragHandle::Sw | DragHandle::S | DragHandle::Se);

    if move_left {
        l = (start.left + dx).clamp(bounds.left, start.right - min_side);
    }
    if move_right {
        r = (start.right + dx).clamp(start.left + min_side, bounds.right);
    }
    if move_top {
        t = (start.top + dy).clamp(bounds.top, start.bottom - min_side);
    }
    if move_bottom {
        b = (start.bottom + dy).clamp(start.top + min_side, bounds.bottom);
    }

    let ew = ((r - l) & !1).max(min_side);
    let eh = ((b - t) & !1).max(min_side);
    if move_left && !move_right {
        l = r - ew;
    } else {
        r = l + ew;
    }
    if move_top && !move_bottom {
        t = b - eh;
    } else {
        b = t + eh;
    }
    Rect::new(l, t, r, b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outer_rect_insets_fullscreen_and_pads_inner_region() {
        let mon = Rect::new(0, 0, 1920, 1080);
        assert_eq!(frame_outer_rect(mon, mon, true), mon);
        assert_eq!(frame_outer_rect(mon, mon, false), mon);

        let inner = Rect::new(200, 150, 800, 550);
        assert_eq!(
            frame_outer_rect(inner, mon, false),
            Rect::new(197, 147, 803, 553)
        );
        assert_eq!(
            frame_outer_rect(inner, mon, true),
            Rect::new(195, 145, 805, 555)
        );
    }

    #[test]
    fn hit_test_covers_corners_midpoints_ring_and_interior() {
        let (w, h) = (300, 200);
        assert_eq!(hit_frame_handle(4, 4, w, h), Some(DragHandle::Nw));
        assert_eq!(hit_frame_handle(295, 4, w, h), Some(DragHandle::Ne));
        assert_eq!(hit_frame_handle(4, 195, w, h), Some(DragHandle::Sw));
        assert_eq!(hit_frame_handle(295, 195, w, h), Some(DragHandle::Se));
        assert_eq!(hit_frame_handle(150, 2, w, h), Some(DragHandle::N));
        assert_eq!(hit_frame_handle(150, 197, w, h), Some(DragHandle::S));
        assert_eq!(hit_frame_handle(2, 100, w, h), Some(DragHandle::W));
        assert_eq!(hit_frame_handle(297, 100, w, h), Some(DragHandle::E));
        assert_eq!(hit_frame_handle(50, 3, w, h), Some(DragHandle::Move));
        assert_eq!(hit_frame_handle(150, 100, w, h), None);
    }

    #[test]
    fn apply_drag_clamps_moves_and_keeps_even_resize_dimensions() {
        let bounds = Rect::new(0, 0, 1920, 1080);
        let start = Rect::new(100, 100, 500, 400);

        let moved = apply_drag(start, DragHandle::Move, -300, 900, bounds);
        assert_eq!(moved, Rect::new(0, 780, 400, 1080));

        let resized_nw = apply_drag(start, DragHandle::Nw, 999, 999, bounds);
        assert_eq!(resized_nw.right, 500);
        assert_eq!(resized_nw.bottom, 400);
        assert_eq!(resized_nw.width(), MIN_SIDE);
        assert_eq!(resized_nw.height(), MIN_SIDE);

        let resized_se = apply_drag(start, DragHandle::Se, 15, 23, bounds);
        assert_eq!(resized_se.left, 100);
        assert_eq!(resized_se.top, 100);
        assert_eq!(resized_se.width() % 2, 0);
        assert_eq!(resized_se.height() % 2, 0);
    }
}
