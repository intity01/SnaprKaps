//! SNAPR-003 R11: targets for captures with the frame on, the Mode Bar's app buttons and the
//! settings window. Platform-free so it is unit tested.

use crate::checks::{check, Check, MAX_IDLE_MB};
use crate::report::{max, median, num, Result};

pub const MAX_FRAMED_CLIPBOARD_MS: f64 = 60.0;
pub const MAX_APP_CLIPBOARD_MS: f64 = 150.0;
pub const MAX_SETTINGS_FIRST_FRAME_MS: f64 = 300.0;

/// What a run measured besides plain captures. Capture times are in `Result::up_to_clipboard`.
#[derive(Debug, Clone)]
pub enum Extra {
    /// A 1920×1080 capture with the frame on.
    Framed,
    /// A click on an app's button on the Mode Bar, while another window covers the app's.
    AppButton,
    /// The settings window opened from the tray menu.
    Settings(Settings),
}

#[derive(Debug, Default, Clone)]
pub struct Settings {
    /// snapr's trace: menu choice → first frame, first window and the rest.
    pub cold: Vec<f64>,
    pub warm: Vec<f64>,
    /// Working set after the last settings window closed.
    pub after_mb: Option<f64>,
}

impl Extra {
    pub fn checks(&self, r: &Result) -> Vec<Check> {
        let mut c = vec![check("failed runs", Some(r.failures as f64), 0.0)];
        match self {
            Extra::Framed => c.push(check(
                "release to clipboard with the frame on (outside), median ms",
                median(&r.up_to_clipboard),
                MAX_FRAMED_CLIPBOARD_MS,
            )),
            Extra::AppButton => c.push(check(
                "app button click to clipboard (outside), median ms",
                median(&r.up_to_clipboard),
                MAX_APP_CLIPBOARD_MS,
            )),
            Extra::Settings(s) => {
                c.push(check(
                    "settings first frame, first window, ms",
                    max(&s.cold),
                    MAX_SETTINGS_FIRST_FRAME_MS,
                ));
                c.push(check(
                    "settings first frame, later windows, median ms",
                    median(&s.warm),
                    MAX_SETTINGS_FIRST_FRAME_MS,
                ));
                c.push(check(
                    "working set after closing the settings window, MB",
                    s.after_mb,
                    MAX_IDLE_MB,
                ));
            }
        }
        c
    }

    /// Extra JSON members for the report, starting with a comma, or nothing.
    pub fn to_json(&self) -> String {
        let Extra::Settings(s) = self else {
            return String::new();
        };
        format!(
            ",\"settings\":{{\"cold_first_frame_ms\":{},\"warm_first_frame_median_ms\":{},\
\"warm_first_frame_max_ms\":{},\"after_close_working_set_mb\":{}}}",
            num(max(&s.cold)),
            num(median(&s.warm)),
            num(max(&s.warm)),
            num(s.after_mb)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(extra: Extra, ms: f64) -> Result {
        Result {
            name: "snapr-extra",
            up_to_clipboard: vec![ms],
            extra: Some(extra),
            ..Default::default()
        }
    }

    fn passes(r: &Result) -> bool {
        r.checks().iter().all(|c| c.pass)
    }

    #[test]
    fn framed_and_app_runs_check_only_their_own_limit() {
        assert!(passes(&run(Extra::Framed, 60.0)));
        assert!(!passes(&run(Extra::Framed, 60.1)));
        assert!(passes(&run(Extra::AppButton, 150.0)));
        assert!(!passes(&run(Extra::AppButton, 150.1)));
        let mut failed = run(Extra::Framed, 10.0);
        failed.failures = 1;
        assert!(!passes(&failed));
        failed.failures = 0;
        failed.up_to_clipboard.clear();
        assert!(!passes(&failed), "no samples must not pass");
    }

    #[test]
    fn settings_need_both_frames_and_the_memory() {
        let good = Settings {
            cold: vec![280.0],
            warm: vec![40.0, 60.0],
            after_mb: Some(9.0),
        };
        assert!(passes(&run(Extra::Settings(good.clone()), 0.0)));
        for bad in [
            Settings {
                cold: vec![301.0],
                ..good.clone()
            },
            Settings {
                warm: vec![],
                ..good.clone()
            },
            Settings {
                after_mb: Some(15.5),
                ..good.clone()
            },
        ] {
            assert!(!passes(&run(Extra::Settings(bad), 0.0)));
        }
        let json = run(Extra::Settings(good), 0.0).to_json(true);
        let parsed: serde_json::Value = serde_json::from_str(&json).expect("JSON");
        assert_eq!(parsed["settings"]["cold_first_frame_ms"], 280.0);
    }
}
