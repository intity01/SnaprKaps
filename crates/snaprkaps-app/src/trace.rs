//! One JSON line of timings per capture (and per editor event), for snaprkaps-bench. Off unless
//! `--trace` is given.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;
use std::sync::Arc;

use snaprkaps_editor::Report;

#[derive(Clone, Copy, Debug, Default)]
pub struct Timings {
    /// WM_HOTKEY received → first overlay frame composited on screen.
    pub hotkey_to_overlay_ms: f64,
    /// Part of the above spent listing monitors and checking the GPU.
    pub prepare_ms: f64,
    /// First overlay frame → frozen capture drawn.
    pub overlay_to_frozen_ms: f64,
    /// Mouse released → clipboard closed with the image in it.
    pub up_to_clipboard_ms: f64,
    /// Mouse released → thumbnail toast shown (0 when nothing was copied).
    pub up_to_toast_ms: f64,
    /// Auto-save was on for this capture.
    pub autosave: bool,
    pub bar_in_first_frame: bool,
    /// Centre of the bar's first app button on screen; (0, 0) when there is none.
    pub app_x: i32,
    pub app_y: i32,
    /// App buttons on the bar of the first overlay frame.
    pub first_frame_apps: usize,
    /// First overlay frame to the app icons arriving; 0 when none had to be loaded.
    pub icons_ms: f64,
    pub frames: u32,
    pub max_frame_ms: f64,
    /// Frames drawn for mouse moves; average and worst move-to-Present time.
    pub input_frames: u32,
    pub input_lag_avg_ms: f64,
    pub input_lag_max_ms: f64,
    pub queued_avg: f64,
    pub queued_max: u32,
    pub width: i32,
    pub height: i32,
    pub copied: bool,
}

impl Timings {
    pub fn take_frames(&mut self, s: &snaprkaps_overlay::FrameStats) {
        self.frames = s.frames;
        self.max_frame_ms = s.max_frame_ms;
        self.input_frames = s.input_frames;
        self.input_lag_avg_ms = s.input_lag_sum_ms / f64::from(s.input_frames.max(1));
        self.input_lag_max_ms = s.input_lag_max_ms;
        self.queued_avg = s.queued_sum as f64 / f64::from(s.queued_samples.max(1));
        self.queued_max = s.queued_max;
    }

    pub fn to_json(self) -> String {
        format!(
            concat!(
                "{{\"hotkey_to_overlay_ms\":{:.3},\"prepare_ms\":{:.3},\"overlay_to_frozen_ms\":{:.3},",
                "\"up_to_clipboard_ms\":{:.3},\"up_to_toast_ms\":{:.3},\"autosave\":{},",
                "\"bar_in_first_frame\":{},\"frames\":{},\"max_frame_ms\":{:.3},",
                "\"input_frames\":{},\"input_lag_avg_ms\":{:.3},\"input_lag_max_ms\":{:.3},\"queued_avg\":{:.2},\"queued_max\":{},",
                "\"width\":{},\"height\":{},\"copied\":{},\"app_x\":{},\"app_y\":{},\"icons_ms\":{:.3},\"first_frame_apps\":{}}}"
            ),
            self.hotkey_to_overlay_ms,
            self.prepare_ms,
            self.overlay_to_frozen_ms,
            self.up_to_clipboard_ms,
            self.up_to_toast_ms,
            self.autosave,
            self.bar_in_first_frame,
            self.frames,
            self.max_frame_ms,
            self.input_frames,
            self.input_lag_avg_ms,
            self.input_lag_max_ms,
            self.queued_avg,
            self.queued_max,
            self.width,
            self.height,
            self.copied,
            self.app_x,
            self.app_y,
            self.icons_ms,
            self.first_frame_apps
        )
    }
}

#[derive(Clone)]
pub struct Trace(Option<PathBuf>);

impl Trace {
    pub fn new(path: Option<PathBuf>) -> Self {
        Self(path)
    }

    pub fn record(&self, t: &Timings) {
        self.line(&t.to_json());
    }

    /// Appends one line in a single write, so lines from the UI and editor threads never mix.
    fn line(&self, text: &str) {
        let Some(path) = &self.0 else { return };
        if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(path) {
            let _ = f.write_all(format!("{text}\n").as_bytes());
        }
    }

    /// Writes the editor's reports too, when tracing.
    pub fn editor_reporter(&self) -> Option<snaprkaps_editor::Reporter> {
        self.0.as_ref()?;
        let t = self.clone();
        Some(Arc::new(move |r| t.line(&report_json(r))))
    }
}

pub fn report_json(r: Report) -> String {
    match r {
        Report::FirstFrame { ms, cold } => {
            format!("{{\"editor_first_frame_ms\":{ms:.3},\"cold\":{cold}}}")
        }
        Report::SettingsFirstFrame { ms, cold } => {
            format!("{{\"settings_first_frame_ms\":{ms:.3},\"cold\":{cold}}}")
        }
        Report::Stroke {
            frames,
            max_frame_ms,
            max_present_ms,
            max_gap_ms,
        } => format!(
            concat!(
                "{{\"pen_frames\":{},\"pen_max_frame_ms\":{:.3},",
                "\"pen_max_present_ms\":{:.3},\"pen_max_gap_ms\":{:.3}}}"
            ),
            frames, max_frame_ms, max_present_ms, max_gap_ms
        ),
        Report::AllClosed => "{\"editors_closed\":true}".into(),
    }
}

/// A duration in milliseconds, as the trace records it.
pub fn ms(d: std::time::Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

#[cfg(test)]
mod tests {
    use super::{report_json, Report, Timings};

    /// Every trace line must be one valid JSON object (a format slip once wrote `{{`).
    fn parse(line: &str) -> serde_json::Map<String, serde_json::Value> {
        match serde_json::from_str(line) {
            Ok(serde_json::Value::Object(m)) => m,
            other => panic!("not a JSON object: {line} ({other:?})"),
        }
    }

    #[test]
    fn every_line_parses_as_json_with_the_values_written() {
        let t = Timings {
            up_to_clipboard_ms: 1.5,
            frames: 3,
            copied: true,
            ..Default::default()
        };
        let m = parse(&t.to_json());
        assert_eq!(m["up_to_clipboard_ms"], 1.5);
        assert_eq!(m["frames"], 3);
        assert_eq!(m["copied"], true);
        let reports = [
            Report::FirstFrame {
                ms: 51.25,
                cold: true,
            },
            Report::SettingsFirstFrame {
                ms: 35.0,
                cold: false,
            },
            Report::Stroke {
                frames: 40,
                max_frame_ms: 3.5,
                max_present_ms: 7.0,
                max_gap_ms: 9.0,
            },
            Report::AllClosed,
        ];
        for r in reports {
            let m = parse(&report_json(r));
            assert!(!m.is_empty());
        }
        let m = parse(&report_json(reports[2]));
        assert_eq!(m["pen_max_gap_ms"], 9.0);
        assert_eq!(m["pen_frames"], 40);
        let sf = parse(&report_json(reports[1]));
        assert_eq!(sf["settings_first_frame_ms"], 35.0);
    }

    #[test]
    fn json_line_has_every_field() {
        let t = Timings {
            up_to_clipboard_ms: 1.5,
            frames: 3,
            copied: true,
            ..Default::default()
        };
        let j = t.to_json();
        assert!(j.starts_with('{') && j.ends_with('}'));
        assert!(j.contains("\"up_to_clipboard_ms\":1.500"));
        assert!(j.contains("\"frames\":3") && j.contains("\"copied\":true"));
        assert!(j.contains("\"bar_in_first_frame\":false"));
        assert!(j.contains("\"up_to_toast_ms\":0.000") && j.contains("\"autosave\":false"));
    }

    #[test]
    fn editor_reports_are_flat_json() {
        let cold = report_json(Report::FirstFrame {
            ms: 51.25,
            cold: true,
        });
        assert_eq!(cold, "{\"editor_first_frame_ms\":51.250,\"cold\":true}");
        let s = report_json(Report::Stroke {
            frames: 40,
            max_frame_ms: 3.5,
            max_present_ms: 7.0,
            max_gap_ms: 9.0,
        });
        assert_eq!(
            s,
            "{\"pen_frames\":40,\"pen_max_frame_ms\":3.500,\"pen_max_present_ms\":7.000,\"pen_max_gap_ms\":9.000}"
        );
        assert_eq!(report_json(Report::AllClosed), "{\"editors_closed\":true}");
    }
}
