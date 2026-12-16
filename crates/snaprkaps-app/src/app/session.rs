//! The state of one capture, from the hotkey until the overlay closes.

use std::time::Instant;

use snaprkaps_capture::toplevel::VisibleWindow;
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
    /// Top left corner of a bar the user has moved during this capture.
    pub bar_at: Option<Point>,
    /// Where inside the bar it is held while being moved.
    pub bar_drag: Option<Point>,
    /// Hidden with the bar's hide key until the next capture.
    pub bar_hidden: bool,
    pub bar_animate: bool,
    /// When true, completing selection opens the screen recording bar instead of copying an image.
    pub record_mode: bool,
    /// When true, completing selection runs offline OCR and copies recognized text to clipboard.
    pub ocr_mode: bool,
    pub visible_windows: Vec<VisibleWindow>,
}

/// Hands unused pages back to Windows after a capture, so the idle footprint stays small.
pub(super) fn trim_memory() {
    use windows::Win32::System::Threading::{GetCurrentProcess, SetProcessWorkingSetSize};
    // SAFETY: (usize::MAX, usize::MAX) asks Windows to trim this process's working set.
    let _ = unsafe { SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX) };
}
