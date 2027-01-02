//! Tests for the selection state machine.

use super::*;
use crate::monitor::Monitor;

fn desktop() -> Desktop {
    Desktop::new(vec![
        Monitor {
            rect: Rect::from_size(0, 0, 1920, 1080),
            dpi: 96,
            primary: true,
        },
        Monitor {
            rect: Rect::from_size(1920, 0, 3840, 2160),
            dpi: 144,
            primary: false,
        },
    ])
}

fn run(events: &[SelectionEvent]) -> SelectionOutcome {
    let mut s = Selection::new(desktop(), 4);
    events.iter().map(|e| s.handle(*e)).last().unwrap()
}

use SelectionEvent::*;

#[test]
fn drag_across_monitors_selects_region() {
    let out = run(&[
        Down(Point::new(1800, 10)),
        Move(Point::new(2000, 50)),
        Up(Point::new(2100, 99)),
    ]);
    assert_eq!(
        out,
        SelectionOutcome::Region(Rect::new(1800, 10, 2101, 100))
    );
}

#[test]
fn click_without_drag_selects_monitor_under_pointer() {
    let out = run(&[
        Down(Point::new(3000, 900)),
        Move(Point::new(3001, 901)),
        Up(Point::new(3002, 900)),
    ]);
    assert_eq!(
        out,
        SelectionOutcome::Region(Rect::from_size(1920, 0, 3840, 2160))
    );
}

#[test]
fn cancel_at_any_time_gives_cancelled_and_then_nothing() {
    let mut s = Selection::new(desktop(), 4);
    s.handle(Down(Point::new(5, 5)));
    s.handle(Move(Point::new(500, 500)));
    assert_eq!(s.handle(Cancel), SelectionOutcome::Cancelled);
    assert_eq!(
        s.handle(Up(Point::new(600, 600))),
        SelectionOutcome::Pending
    );
}

#[test]
fn drag_past_the_screen_edge_is_clipped() {
    let out = run(&[
        Down(Point::new(100, 100)),
        Move(Point::new(-500, -500)),
        Up(Point::new(-500, -500)),
    ]);
    assert_eq!(out, SelectionOutcome::Region(Rect::new(0, 0, 101, 101)));
}

#[test]
fn current_rect_only_after_threshold() {
    let mut s = Selection::new(desktop(), 4);
    s.handle(Down(Point::new(10, 10)));
    s.handle(Move(Point::new(12, 12)));
    assert_eq!(s.current_rect(), None);
    s.handle(Move(Point::new(30, 12)));
    assert_eq!(s.current_rect(), Some(Rect::new(10, 10, 31, 13)));
}

#[test]
fn move_without_press_does_nothing() {
    assert_eq!(
        run(&[Move(Point::new(1, 1)), Up(Point::new(5, 5))]),
        SelectionOutcome::Pending
    );
}

fn with_windows() -> Selection {
    let mut s = Selection::new(desktop(), 4);
    s.set_windows(vec![
        Rect::new(100, 100, 400, 300),   // topmost
        Rect::new(50, 50, 900, 700),     // behind it
        Rect::new(1800, -20, 2500, 500), // spans both monitors, above the top edge
    ]);
    s
}

#[test]
fn click_picks_the_topmost_window_under_the_pointer() {
    let mut s = with_windows();
    s.handle(Down(Point::new(200, 200)));
    assert_eq!(
        s.handle(Up(Point::new(201, 200))),
        SelectionOutcome::Region(Rect::new(100, 100, 400, 300))
    );
    let mut s = with_windows();
    s.handle(Down(Point::new(800, 600)));
    assert_eq!(
        s.handle(Up(Point::new(800, 600))),
        SelectionOutcome::Region(Rect::new(50, 50, 900, 700))
    );
}

#[test]
fn picked_window_is_clipped_to_the_desktop() {
    let mut s = with_windows();
    s.handle(Down(Point::new(2000, 10)));
    assert_eq!(
        s.handle(Up(Point::new(2000, 10))),
        SelectionOutcome::Region(Rect::new(1800, 0, 2500, 500))
    );
}

#[test]
fn click_with_no_window_picks_the_monitor() {
    let mut s = with_windows();
    s.handle(Down(Point::new(3000, 1500)));
    assert_eq!(
        s.handle(Up(Point::new(3000, 1500))),
        SelectionOutcome::Region(Rect::from_size(1920, 0, 3840, 2160))
    );
}

#[test]
fn hover_highlights_the_target_and_a_drag_replaces_it() {
    let mut s = with_windows();
    assert_eq!(s.highlight(), None);
    s.handle(Move(Point::new(150, 150)));
    assert_eq!(s.highlight(), Some(Rect::new(100, 100, 400, 300)));
    s.handle(Down(Point::new(150, 150)));
    assert_eq!(s.highlight(), Some(Rect::new(100, 100, 400, 300)));
    s.handle(Move(Point::new(600, 500)));
    assert_eq!(s.highlight(), Some(Rect::new(150, 150, 601, 501)));
    assert!(s.is_dragging());
}

#[test]
fn window_mode_disables_drag_and_fullscreen_mode_ignores_windows() {
    let mut s = with_windows();
    s.set_mode(CaptureMode::Window);
    s.handle(Down(Point::new(150, 150)));
    s.handle(Move(Point::new(600, 500)));
    assert!(!s.is_dragging());
    assert_eq!(s.current_rect(), None);
    assert_eq!(
        s.handle(Up(Point::new(160, 160))),
        SelectionOutcome::Region(Rect::new(100, 100, 400, 300))
    );

    let mut s2 = with_windows();
    s2.set_mode(CaptureMode::Fullscreen);
    s2.handle(Down(Point::new(200, 200)));
    assert_eq!(
        s2.handle(Up(Point::new(600, 500))),
        SelectionOutcome::Region(Rect::from_size(0, 0, 1920, 1080))
    );
    assert_eq!(s2.last_pick(), Some(PickKind::Monitor));
}

#[test]
fn last_pick_distinguishes_drag_window_and_monitor() {
    let mut drag = with_windows();
    drag.handle(Down(Point::new(150, 150)));
    drag.handle(Move(Point::new(300, 300)));
    assert!(matches!(
        drag.handle(Up(Point::new(300, 300))),
        SelectionOutcome::Region(_)
    ));
    assert_eq!(drag.last_pick(), Some(PickKind::Dragged));

    let mut win_click = with_windows();
    win_click.handle(Down(Point::new(200, 200)));
    assert!(matches!(
        win_click.handle(Up(Point::new(200, 200))),
        SelectionOutcome::Region(_)
    ));
    assert_eq!(win_click.last_pick(), Some(PickKind::Window(0)));

    let mut second_win = with_windows();
    second_win.set_mode(CaptureMode::Window);
    second_win.handle(Down(Point::new(800, 600)));
    assert!(matches!(
        second_win.handle(Up(Point::new(800, 600))),
        SelectionOutcome::Region(_)
    ));
    assert_eq!(second_win.last_pick(), Some(PickKind::Window(1)));

    let mut empty = with_windows();
    empty.handle(Down(Point::new(3000, 1500)));
    assert!(matches!(
        empty.handle(Up(Point::new(3000, 1500))),
        SelectionOutcome::Region(_)
    ));
    assert_eq!(empty.last_pick(), Some(PickKind::Monitor));
}

fn dragged(from: (i32, i32), to: (i32, i32), set: impl Fn(&mut Selection)) -> (Rect, Selection) {
    let mut s = Selection::new(desktop(), 4);
    set(&mut s);
    s.handle(Down(Point::new(from.0, from.1)));
    s.handle(Move(Point::new(to.0, to.1)));
    let seen = s.current_rect().expect("dragging");
    let out = s.handle(Up(Point::new(to.0, to.1)));
    assert_eq!(
        out,
        SelectionOutcome::Region(seen),
        "drawn and captured alike"
    );
    (seen, s)
}

#[test]
fn a_held_ratio_grows_from_the_first_corner_in_every_direction() {
    let square = |s: &mut Selection| s.set_ratio(Ratio::Square);
    let (r, _) = dragged((100, 100), (299, 149), square);
    assert_eq!(r, Rect::from_size(100, 100, 200, 200));
    let (r, _) = dragged((500, 500), (301, 451), square);
    assert_eq!(r, Rect::from_size(301, 301, 200, 200));
    let (r, _) = dragged((100, 100), (1699, 200), |s| s.set_ratio(Ratio::Wide));
    assert_eq!(r, Rect::from_size(100, 100, 1600, 900));
    let (r, _) = dragged((100, 100), (299, 149), |s| s.hold_square(true));
    assert_eq!((r.width(), r.height()), (200, 200), "Shift alone");
}

#[test]
fn a_held_ratio_stays_on_screen() {
    for to in [(5759, 2159), (0, 0), (5759, 0), (0, 2159)] {
        for ratio in [Ratio::Square, Ratio::Wide] {
            let (r, s) = dragged((900, 700), to, |s| s.set_ratio(ratio));
            assert_eq!(r.intersect(&s.desktop().bounds()), Some(r), "{to:?}");
            let got = r.width() as f32 / r.height() as f32;
            assert!((got - ratio.value().unwrap()).abs() < 0.01, "{to:?} {got}");
        }
    }
}

#[test]
fn a_circle_is_square_until_another_ratio_makes_it_an_ellipse() {
    let (r, mut s) = dragged((100, 100), (299, 149), |s| s.set_cut(Cut::Circle));
    assert_eq!((r.width(), r.height()), (200, 200));
    assert_eq!((s.picked_cut(), s.ratio()), (Cut::Circle, Ratio::Square));
    s.set_ratio(Ratio::Wide);
    assert_eq!((s.cut(), s.ratio()), (Cut::Ellipse, Ratio::Wide));
}

#[test]
fn only_a_dragged_region_is_cut() {
    let mut s = Selection::new(desktop(), 4);
    s.set_cut(Cut::Ellipse);
    s.handle(Down(Point::new(10, 10)));
    s.handle(Up(Point::new(10, 10)));
    assert_eq!(s.picked_cut(), Cut::Rect);
}

#[test]
fn leaving_region_mode_drops_shape_and_ratio() {
    let mut s = Selection::new(desktop(), 4);
    s.set_cut(Cut::Ellipse);
    s.set_ratio(Ratio::Wide);
    s.set_mode(CaptureMode::Window);
    assert_eq!((s.cut(), s.ratio()), (Cut::Rect, Ratio::Free));
}
