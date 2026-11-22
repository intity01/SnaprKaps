//! The drag-to-select state machine, free of any window or input API.

use crate::geometry::{Point, Rect};
use crate::monitor::Desktop;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectionEvent {
    /// Left button pressed at a point (physical pixels, virtual-desktop coordinates).
    Down(Point),
    Move(Point),
    /// Left button released.
    Up(Point),
    /// Esc, right click, or the overlay losing focus.
    Cancel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectionOutcome {
    /// Still selecting.
    Pending,
    /// The user picked this region. It is never empty and always on screen.
    Region(Rect),
    /// The user gave up. The clipboard must not be touched.
    Cancelled,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    Idle,
    Pressed {
        anchor: Point,
        current: Point,
        dragged: bool,
    },
    Finished,
}

/// One selection session, from overlay shown to region picked or cancelled.
#[derive(Clone, Debug)]
pub struct Selection {
    desktop: Desktop,
    drag_threshold: i32,
    state: State,
}

impl Selection {
    /// `drag_threshold` is how far (physical pixels) the pointer must move before a press
    /// counts as a drag. A press released before that selects the whole monitor under it.
    pub fn new(desktop: Desktop, drag_threshold: i32) -> Self {
        Self {
            desktop,
            drag_threshold: drag_threshold.max(1),
            state: State::Idle,
        }
    }

    pub fn desktop(&self) -> &Desktop {
        &self.desktop
    }

    /// The rectangle to draw right now, if a drag is in progress.
    pub fn current_rect(&self) -> Option<Rect> {
        match self.state {
            State::Pressed {
                anchor,
                current,
                dragged: true,
            } => Some(self.clip(anchor, current)),
            _ => None,
        }
    }

    pub fn handle(&mut self, event: SelectionEvent) -> SelectionOutcome {
        if self.state == State::Finished {
            return SelectionOutcome::Pending;
        }
        match (self.state, event) {
            (_, SelectionEvent::Cancel) => self.finish(SelectionOutcome::Cancelled),
            (State::Idle, SelectionEvent::Down(p)) => {
                let p = self.on_screen(p);
                self.state = State::Pressed {
                    anchor: p,
                    current: p,
                    dragged: false,
                };
                SelectionOutcome::Pending
            }
            (
                State::Pressed {
                    anchor, dragged, ..
                },
                SelectionEvent::Move(p),
            ) => {
                let p = self.on_screen(p);
                let dragged = dragged || self.far_enough(anchor, p);
                self.state = State::Pressed {
                    anchor,
                    current: p,
                    dragged,
                };
                SelectionOutcome::Pending
            }
            (
                State::Pressed {
                    anchor, dragged, ..
                },
                SelectionEvent::Up(p),
            ) => {
                let p = self.on_screen(p);
                let region = if dragged || self.far_enough(anchor, p) {
                    self.clip(anchor, p)
                } else {
                    match self.desktop.nearest_monitor(anchor) {
                        Some(m) => m.rect,
                        None => return self.finish(SelectionOutcome::Cancelled),
                    }
                };
                self.finish(SelectionOutcome::Region(region))
            }
            _ => SelectionOutcome::Pending,
        }
    }

    fn finish(&mut self, outcome: SelectionOutcome) -> SelectionOutcome {
        self.state = State::Finished;
        outcome
    }

    fn far_enough(&self, a: Point, b: Point) -> bool {
        (a.x - b.x).abs() >= self.drag_threshold || (a.y - b.y).abs() >= self.drag_threshold
    }

    fn on_screen(&self, p: Point) -> Point {
        self.desktop.bounds().clamp(p)
    }

    fn clip(&self, a: Point, b: Point) -> Rect {
        let r = Rect::from_corners(a, b);
        r.intersect(&self.desktop.bounds()).unwrap_or(r)
    }
}

#[cfg(test)]
mod tests {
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
}
