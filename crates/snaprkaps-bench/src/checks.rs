//! Pass/fail targets: SNAPR-001 R7 for capture, SNAPR-002 R10 for the toast, editor, pen
//! and auto-save, SNAPR-004 R10 and R13 for the pen's frame gap and the bench's own input.
//! Platform-free so it is unit tested.

use crate::report::{max, median, Result};

pub const MAX_OVERLAY_MS: f64 = 50.0;
pub const MAX_CLIPBOARD_MS: f64 = 30.0;
pub const MAX_TOAST_MS: f64 = 50.0;
pub const MAX_EDITOR_FIRST_FRAME_MS: f64 = 150.0;
pub const MAX_IDLE_MB: f64 = 15.0;
/// Private commit while idle after captures, before any editor opens (SNAPR-003 R11).
pub const MAX_IDLE_PRIVATE_MB: f64 = 135.0;
/// Longest gap between pen frames, in refresh intervals: no refresh skipped (SNAPR-004 R10).
pub const MAX_PEN_GAP_REFRESHES: f64 = 1.5;
/// Longest gap between the bench's own pen moves, in refresh intervals: input slower than
/// this could not show a gap under the limit above, so the run is rejected (SNAPR-004 R13).
pub const MAX_INPUT_GAP_REFRESHES: f64 = 0.5;

#[derive(Debug, PartialEq)]
pub struct Check {
    pub name: String,
    pub value: Option<f64>,
    pub limit: f64,
    pub pass: bool,
}

pub fn check(name: &str, value: Option<f64>, limit: f64) -> Check {
    Check {
        name: name.into(),
        pass: value.is_some_and(|v| v <= limit),
        value,
        limit,
    }
}

impl Result {
    /// The checks for this run. Only meaningful for SnaprKaps.
    pub fn checks(&self) -> Vec<Check> {
        if let Some(x) = &self.extra {
            return x.checks(self);
        }
        let mut c = vec![
            check("failed runs", Some(self.failures as f64), 0.0),
            check(
                "hotkey to overlay on screen, median ms",
                median(&self.internal_overlay),
                MAX_OVERLAY_MS,
            ),
            check(
                "hotkey to overlay visible (outside), median ms",
                median(&self.key_to_visible),
                MAX_OVERLAY_MS,
            ),
            check(
                "release to clipboard (outside), median ms",
                median(&self.up_to_clipboard),
                MAX_CLIPBOARD_MS,
            ),
            check(
                "release to toast visible (outside), median ms",
                median(&self.up_to_toast),
                MAX_TOAST_MS,
            ),
            check(
                "slowest frame while dragging, ms",
                max(&self.max_frame),
                self.refresh_ms,
            ),
        ];
        if let Some((copied, found)) = self.files {
            let missing = copied.abs_diff(found) as f64;
            c.push(check(
                "auto-save files missing or extra",
                Some(missing),
                0.0,
            ));
        } else {
            c.push(check("idle working set, MB", self.idle_mb, MAX_IDLE_MB));
            c.push(check(
                "idle private bytes, MB",
                self.idle_private_mb,
                MAX_IDLE_PRIVATE_MB,
            ));
        }
        if let Some(e) = &self.editor {
            c.push(check("failed editor rounds", Some(e.failures as f64), 0.0));
            c.push(check(
                "toast click to editor first frame, first window, ms",
                max(&e.cold),
                MAX_EDITOR_FIRST_FRAME_MS,
            ));
            c.push(check(
                "toast click to editor first frame, later windows, median ms",
                median(&e.warm),
                MAX_EDITOR_FIRST_FRAME_MS,
            ));
            c.push(check(
                "slowest editor frame work while drawing with the pen, ms",
                max(&e.pen_max_frame),
                self.refresh_ms,
            ));
            c.push(check(
                "bench's own pen input: longest gap between moves, ms",
                max(&e.pen_input_max_gap),
                self.refresh_ms * MAX_INPUT_GAP_REFRESHES,
            ));
            c.push(check(
                "longest gap between editor frames while drawing with the pen, ms",
                max(&e.pen_max_gap),
                self.refresh_ms * MAX_PEN_GAP_REFRESHES,
            ));
            c.push(check(
                "working set after closing every editor, MB",
                e.after_mb,
                MAX_IDLE_MB,
            ));
        }
        c
    }
}

#[cfg(test)]
mod tests {
    use crate::report::{Editor, Result};

    fn passing() -> Result {
        Result {
            name: "snaprkaps",
            refresh_ms: 6.9,
            idle_mb: Some(9.0),
            idle_private_mb: Some(120.0),
            internal_overlay: vec![20.0, 25.0],
            key_to_visible: vec![10.0],
            up_to_clipboard: vec![8.0],
            up_to_toast: vec![12.0],
            max_frame: vec![3.0, 5.0],
            ..Default::default()
        }
    }

    #[test]
    fn checks_fail_on_missing_data_or_slow_numbers() {
        let empty = Result {
            name: "snaprkaps",
            refresh_ms: 6.9,
            ..Default::default()
        };
        assert!(
            empty.checks().iter().any(|c| !c.pass),
            "no samples must not pass"
        );
        let mut r = passing();
        assert!(r.checks().iter().all(|c| c.pass), "{:?}", r.checks());
        r.up_to_clipboard = vec![31.0];
        assert!(!r.checks().iter().all(|c| c.pass));
        assert!(r.to_json(true).contains("\"pass\":false"));
        r.up_to_clipboard = vec![8.0];
        r.idle_private_mb = Some(135.1);
        assert!(!r.checks().iter().all(|c| c.pass));
    }

    #[test]
    fn autosave_counts_files_instead_of_memory() {
        let mut r = passing();
        r.idle_mb = None;
        r.idle_private_mb = None;
        r.files = Some((20, 20));
        assert!(r.checks().iter().all(|c| c.pass), "{:?}", r.checks());
        r.files = Some((20, 19));
        assert!(!r.checks().iter().all(|c| c.pass));
    }

    #[test]
    fn editor_checks_need_every_number() {
        let mut r = passing();
        r.editor = Some(Editor::default());
        assert!(r.checks().iter().any(|c| !c.pass));
        r.editor = Some(Editor {
            rounds: 3,
            cold: vec![90.0],
            warm: vec![30.0, 40.0],
            pen_max_frame: vec![2.0, 4.0],
            pen_max_gap: vec![7.5, 10.0],
            pen_input_max_gap: vec![1.2, 3.4],
            after_mb: Some(8.0),
            ..Default::default()
        });
        assert!(r.checks().iter().all(|c| c.pass), "{:?}", r.checks());
        // A skipped refresh (gap over 1.5 x 6.9 ms) fails.
        if let Some(e) = r.editor.as_mut() {
            e.pen_max_gap = vec![10.4];
        }
        assert!(!r.checks().iter().all(|c| c.pass));
        // Input slower than half a refresh rejects the run even when the frames look fine.
        if let Some(e) = r.editor.as_mut() {
            e.pen_max_gap = vec![7.0];
            e.pen_input_max_gap = vec![3.5];
        }
        assert!(!r.checks().iter().all(|c| c.pass));
        if let Some(e) = r.editor.as_mut() {
            e.cold = vec![151.0];
        }
        assert!(!r.checks().iter().all(|c| c.pass));
    }
}
