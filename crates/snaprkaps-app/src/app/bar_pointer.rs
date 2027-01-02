//! The mouse on the capture bar: clicks, the lists, and moving the bar by its bear.

use snaprkaps_core::bar::{self, BarLayout, PopupKind};
use snaprkaps_core::{Point, SelectionEvent, SelectionOutcome};

use super::bar_flow::{exec_action, rebuild_and_draw, redraw_active};
use super::bar_view::on_bar;
use super::shape_flow::shift_down;
use super::App;

/// Where inside the bar the bear was taken, or `None` when `p` is not on the bear.
pub fn grab(layout: &BarLayout, p: Point) -> Option<Point> {
    let bar = layout.bar_rect.top_left();
    layout
        .grip_rect
        .contains(p)
        .then(|| Point::new(p.x - bar.x, p.y - bar.y))
}

/// The bar's new corner when it was taken at `held` and the pointer is at `p`.
pub fn moved(held: Point, p: Point) -> Point {
    Point::new(p.x - held.x, p.y - held.y)
}

pub(super) fn handle_selection(app: &mut App, sel_ev: SelectionEvent) {
    let (mut act, mut finish_with) = (None, None);
    let (mut need_rebuild, mut need_redraw) = (false, false);

    if let Some(s) = app.session.as_mut() {
        s.selection.hold_square(shift_down());
        match sel_ev {
            SelectionEvent::Down(p) if on_bar(s, p) => {
                s.bar_click = true;
                s.bar_drag = grab(&s.bar_layout, p);
                need_redraw = true;
            }
            SelectionEvent::Down(_) if s.bar_popup.take().is_some() => {
                s.bar_click = true;
                need_rebuild = true;
            }
            SelectionEvent::Up(_) if s.bar_drag.take().is_some() => {
                s.bar_click = false;
                need_redraw = true;
            }
            SelectionEvent::Up(p) if s.bar_click => {
                s.bar_click = false;
                act = bar::hit_test(&s.bar_layout, p);
                if act.is_none() && s.bar_popup.take().is_some() {
                    need_rebuild = true;
                }
            }
            SelectionEvent::Move(p) if s.bar_drag.is_some() => {
                s.bar_hover = Some(p);
                s.bar_popup = None;
                s.bar_at = s.bar_drag.map(|from| moved(from, p));
                need_rebuild = true;
            }
            SelectionEvent::Move(p) => {
                s.bar_hover = Some(p);
                if !s.bar_click {
                    let _ = s.selection.handle(SelectionEvent::Move(p));
                }
                app.overlay
                    .set_over_bar(!s.selection.is_dragging() && on_bar(s, p));
                need_redraw = true;
            }
            other => match s.selection.handle(other) {
                SelectionOutcome::Pending => need_redraw = true,
                SelectionOutcome::Region(r) => finish_with = Some(Some(r)),
                SelectionOutcome::Cancelled => finish_with = Some(None),
            },
        }
    }

    if let Some(region) = finish_with {
        app.finish(region);
    } else if let Some(a) = act {
        exec_action(app, a);
    } else if need_rebuild {
        rebuild_and_draw(app);
    } else if need_redraw {
        redraw_active(app);
    }
}

pub(super) fn handle_right_click(app: &mut App, p: Point) {
    let mut toggle = None;
    let mut had_popup = false;
    if let Some(s) = app.session.as_mut() {
        let hit = bar::hit_item(&s.bar_layout, p).filter(|_| !s.bar_hidden);
        if let Some((item, rect)) = hit {
            if let Some(exe) = &item.exe_name {
                if item.window_count > 1 {
                    toggle = Some((
                        PopupKind::AppWindows {
                            exe_name: exe.clone(),
                        },
                        rect,
                    ));
                }
            }
        }
        if toggle.is_some() {
            s.bar_popup = if s.bar_popup == toggle { None } else { toggle };
            rebuild_and_draw(app);
            return;
        }
        had_popup = s.bar_popup.take().is_some();
    }
    if had_popup {
        rebuild_and_draw(app);
    } else {
        app.finish(None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use snaprkaps_core::Rect;

    #[test]
    fn capture_bar_items_the_bear_moves_the_bar_and_nothing_else_does() {
        let layout = BarLayout {
            bar_rect: Rect::from_size(100, 10, 600, 56),
            grip_rect: Rect::from_size(108, 18, 38, 40),
            ..Default::default()
        };
        let held = grab(&layout, Point::new(120, 30)).expect("on the bear");
        assert_eq!(moved(held, Point::new(120, 30)), Point::new(100, 10));
        assert_eq!(moved(held, Point::new(320, 230)), Point::new(300, 210));
        assert!(grab(&layout, Point::new(160, 30)).is_none());
    }
}
