//! The state of one capture, from the hotkey until the overlay closes.

use std::time::Instant;

use snaprkaps_capture::{Canvas, CaptureJob};
use snaprkaps_core::apps_list::AppGroup;
use snaprkaps_core::bar::{BarLayout, PopupKind};
use snaprkaps_core::{Desktop, Monitor, Point, Rect, Selection};

use crate::trace::Timings;

pub(crate) struct Session {
    pub selection: Selection,
    pub desktop: Desktop,
    pub job: Option<CaptureJob>,
    pub canvas: Option<Canvas>,
    pub t_overlay: Instant,
    pub timings: Timings,
    pub bar_monitor: Monitor,
    pub groups: Vec<AppGroup>,
    pub bar_layout: BarLayout,
    pub bar_hover: Option<Point>,
    pub bar_popup: Option<(PopupKind, Rect)>,
    pub bar_click: bool,
    /// Hidden with the bar's hide key until the next capture.
    pub bar_hidden: bool,
    pub bar_animate: bool,
}
