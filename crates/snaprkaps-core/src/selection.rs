//! The drag-to-select state machine, free of any window or input API.
//!
//! A press released without dragging picks the window under the pointer (from the list the
//! caller gives, topmost first), or the whole monitor when no window is there.

use crate::cut::{Cut, Ratio};
use crate::geometry::{Point, Rect};
use crate::monitor::Desktop;

#[path = "selection_shape.rs"]
mod shape;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CaptureMode {
    #[default]
    Region,
    Window,
    Fullscreen,
}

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
pub enum PickKind {
    Dragged,
    Window(usize),
    Monitor,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    /// Not pressed; `hover` is the last pointer position seen, if any.
    Idle {
        hover: Option<Point>,
    },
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
    mode: CaptureMode,
    /// Visible top-level windows, topmost first, in physical pixels.
    windows: Vec<Rect>,
    state: State,
    last_pick: Option<PickKind>,
    cut: Cut,
    ratio: Ratio,
    /// Shift is down: the drag is held square.
    square: bool,
}

impl Selection {
    /// `drag_threshold` is how far (physical pixels) the pointer must move before a press
    /// counts as a drag. A press released before that selects the whole monitor under it.
    pub fn new(desktop: Desktop, drag_threshold: i32) -> Self {
        Self {
            desktop,
            drag_threshold: drag_threshold.max(1),
            mode: CaptureMode::Region,
            windows: Vec::new(),
            state: State::Idle { hover: None },
            last_pick: None,
            cut: Cut::Rect,
            ratio: Ratio::Free,
            square: false,
        }
    }

    pub fn last_pick(&self) -> Option<PickKind> {
        self.last_pick
    }

    pub fn mode(&self) -> CaptureMode {
        self.mode
    }

    pub fn set_mode(&mut self, mode: CaptureMode) {
        if mode != CaptureMode::Region {
            // Shape and ratio are for dragged regions only.
            (self.cut, self.ratio) = (Cut::Rect, Ratio::Free);
        }
        self.mode = mode;
        if let State::Pressed {
            anchor,
            dragged: false,
            ..
        } = self.state
        {
            self.state = State::Idle {
                hover: Some(anchor),
            };
        }
    }

    pub fn is_dragging(&self) -> bool {
        matches!(self.state, State::Pressed { dragged: true, .. })
    }

    pub fn desktop(&self) -> &Desktop {
        &self.desktop
    }

    /// Sets the windows a click can pick: visible top-level windows, topmost first.
    pub fn set_windows(&mut self, windows: Vec<Rect>) {
        self.windows = windows;
    }

    /// What a click at `p` would capture: the topmost window there (clipped to the desktop),
    /// else the monitor under `p`.
    fn target_with_kind(&self, p: Point) -> Option<(Rect, PickKind)> {
        if self.mode == CaptureMode::Fullscreen {
            return self
                .desktop
                .nearest_monitor(p)
                .map(|m| (m.rect, PickKind::Monitor));
        }
        let bounds = self.desktop.bounds();
        self.windows
            .iter()
            .enumerate()
            .find(|(_, w)| w.contains(p))
            .and_then(|(idx, w)| w.intersect(&bounds).map(|r| (r, PickKind::Window(idx))))
            .or_else(|| {
                self.desktop
                    .nearest_monitor(p)
                    .map(|m| (m.rect, PickKind::Monitor))
            })
    }

    /// The rectangle to highlight now: the drag in progress, or else what a click would pick.
    pub fn highlight(&self) -> Option<Rect> {
        self.highlight_with_kind().map(|(r, _)| r)
    }

    /// Like [`Selection::highlight`], plus whether the highlight is a drag, window, or monitor.
    pub fn highlight_with_kind(&self) -> Option<(Rect, PickKind)> {
        match self.state {
            State::Idle { hover: Some(p) } => self.target_with_kind(p),
            State::Pressed {
                anchor,
                dragged: false,
                ..
            } => self.target_with_kind(anchor),
            _ => self.current_rect().map(|r| (r, PickKind::Dragged)),
        }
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
            (State::Idle { .. }, SelectionEvent::Move(p)) => {
                self.state = State::Idle {
                    hover: Some(self.on_screen(p)),
                };
                SelectionOutcome::Pending
            }
            (State::Idle { .. }, SelectionEvent::Down(p)) => {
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
                let dragged =
                    self.mode == CaptureMode::Region && (dragged || self.far_enough(anchor, p));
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
                let (region, kind) = if self.mode == CaptureMode::Region
                    && (dragged || self.far_enough(anchor, p))
                {
                    (self.clip(anchor, p), PickKind::Dragged)
                } else {
                    let pick = if self.mode == CaptureMode::Region {
                        anchor
                    } else {
                        p
                    };
                    match self.target_with_kind(pick) {
                        Some(pair) => pair,
                        None => return self.finish(SelectionOutcome::Cancelled),
                    }
                };
                self.last_pick = Some(kind);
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
}

#[cfg(test)]
#[path = "selection_tests.rs"]
mod tests;
