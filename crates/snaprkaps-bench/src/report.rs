//! Statistics and the JSON report. Platform-free so it is unit tested.

use crate::extra::Extra;

pub fn median(values: &[f64]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    let mut v = values.to_vec();
    v.sort_by(f64::total_cmp);
    let n = v.len();
    Some(if n % 2 == 1 {
        v[n / 2]
    } else {
        (v[n / 2 - 1] + v[n / 2]) / 2.0
    })
}

pub fn max(values: &[f64]) -> Option<f64> {
    values.iter().copied().max_by(f64::total_cmp)
}

/// Reads one number field from a flat JSON line written by `SnaprKaps --trace`.
pub fn json_number(line: &str, key: &str) -> Option<f64> {
    let at = line.find(&format!("\"{key}\":"))? + key.len() + 3;
    let rest = &line[at..];
    let end = rest.find([',', '}']).unwrap_or(rest.len());
    rest[..end].trim().parse().ok()
}

/// Measurements of one tool (or of SnaprKaps with auto-save on).
#[derive(Debug, Default, Clone)]
pub struct Result {
    pub name: &'static str,
    pub runs: usize,
    pub failures: usize,
    /// Auto-save was on.
    pub autosave: bool,
    pub bar_in_first_frame: bool,
    /// Synthetic hotkey → overlay window visible (outside view, both tools).
    pub key_to_visible: Vec<f64>,
    /// Synthetic mouse release → clipboard changed (outside view, both tools).
    pub up_to_clipboard: Vec<f64>,
    /// SnaprKaps only: mouse release → toast window visible (outside view).
    pub up_to_toast: Vec<f64>,
    /// SnaprKaps only: its own trace.
    pub internal_overlay: Vec<f64>,
    pub internal_clipboard: Vec<f64>,
    pub internal_toast: Vec<f64>,
    pub max_frame: Vec<f64>,
    pub idle_mb: Option<f64>,
    /// Private commit while idle (informational; not trimmed like the working set).
    pub idle_private_mb: Option<f64>,
    pub refresh_ms: f64,
    /// With auto-save on: (captures copied, files found in the folder).
    pub files: Option<(usize, usize)>,
    pub editor: Option<Editor>,
    /// Set for the frame, app-button and settings runs, which have their own checks.
    pub extra: Option<Extra>,
}

/// Editor rounds: capture, click the toast, draw with the pen, close.
#[derive(Debug, Default, Clone)]
pub struct Editor {
    pub rounds: usize,
    pub failures: usize,
    /// SnaprKaps's trace: toast click → first frame shown, first window and the rest.
    pub cold: Vec<f64>,
    pub warm: Vec<f64>,
    /// Synthetic click → editor window visible (outside view).
    pub click_to_visible: Vec<f64>,
    /// Per pen stroke: slowest frame's work (without waiting in Present), longest wait in
    /// Present (the display's refresh), and longest gap between frames.
    pub pen_max_frame: Vec<f64>,
    pub pen_max_present: Vec<f64>,
    pub pen_max_gap: Vec<f64>,
    pub pen_frames: Vec<f64>,
    /// Longest time between two synthetic mouse moves the bench sent during a stroke.
    pub pen_input_max_gap: Vec<f64>,
    /// Working set after every editor window was closed.
    pub after_mb: Option<f64>,
    pub after_private_mb: Option<f64>,
}

pub fn num(v: Option<f64>) -> String {
    v.map_or("null".to_string(), |v| format!("{v:.3}"))
}

impl Editor {
    fn to_json(&self) -> String {
        let fields = [
            ("cold_first_frame_ms", max(&self.cold)),
            ("warm_first_frame_median_ms", median(&self.warm)),
            ("warm_first_frame_max_ms", max(&self.warm)),
            ("click_to_visible_median_ms", median(&self.click_to_visible)),
            ("pen_max_frame_ms", max(&self.pen_max_frame)),
            ("pen_max_present_ms", max(&self.pen_max_present)),
            ("pen_max_gap_ms", max(&self.pen_max_gap)),
            ("pen_frames_median", median(&self.pen_frames)),
            ("pen_input_max_gap_ms", max(&self.pen_input_max_gap)),
            ("after_close_working_set_mb", self.after_mb),
            ("after_close_private_mb", self.after_private_mb),
        ];
        let mut s = format!(
            "{{\"rounds\":{},\"failures\":{}",
            self.rounds, self.failures
        );
        for (k, v) in fields {
            s += &format!(",\"{k}\":{}", num(v));
        }
        // Every stroke's longest gap, in order: one late stroke and a late stroke in every
        // round need different fixes.
        let gaps: Vec<String> = self.pen_max_gap.iter().map(|g| num(Some(*g))).collect();
        s + &format!(",\"pen_gaps_ms\":[{}]}}", gaps.join(","))
    }
}

impl Result {
    pub fn to_json(&self, with_checks: bool) -> String {
        let fields = [
            ("key_to_visible_median_ms", median(&self.key_to_visible)),
            ("up_to_clipboard_median_ms", median(&self.up_to_clipboard)),
            ("up_to_toast_median_ms", median(&self.up_to_toast)),
            ("internal_overlay_median_ms", median(&self.internal_overlay)),
            (
                "internal_clipboard_median_ms",
                median(&self.internal_clipboard),
            ),
            ("internal_toast_median_ms", median(&self.internal_toast)),
            ("max_frame_ms", max(&self.max_frame)),
            ("idle_working_set_mb", self.idle_mb),
            ("idle_private_mb", self.idle_private_mb),
            ("refresh_ms", Some(self.refresh_ms)),
        ];
        let mut s = format!(
            "{{\"name\":\"{}\",\"runs\":{},\"failures\":{},\"autosave\":{},\"bar_in_first_frame\":{}",
            self.name, self.runs, self.failures, self.autosave, self.bar_in_first_frame
        );
        for (k, v) in fields {
            s += &format!(",\"{k}\":{}", num(v));
        }
        if let Some((copied, found)) = self.files {
            s += &format!(",\"autosave_copied\":{copied},\"autosave_files\":{found}");
        }
        if let Some(e) = &self.editor {
            s += &format!(",\"editor\":{}", e.to_json());
        }
        if let Some(x) = &self.extra {
            s += &x.to_json();
        }
        if with_checks {
            let checks: Vec<String> = self
                .checks()
                .iter()
                .map(|c| {
                    format!(
                        "{{\"check\":\"{}\",\"value\":{},\"limit\":{:.3},\"pass\":{}}}",
                        c.name,
                        num(c.value),
                        c.limit,
                        c.pass
                    )
                })
                .collect();
            s += &format!(",\"checks\":[{}]", checks.join(","));
        }
        s + "}"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn median_and_max() {
        assert_eq!(median(&[]), None);
        assert_eq!(median(&[3.0, 1.0, 2.0]), Some(2.0));
        assert_eq!(median(&[4.0, 1.0, 3.0, 2.0]), Some(2.5));
        assert_eq!(max(&[1.0, 9.0, 3.0]), Some(9.0));
    }

    #[test]
    fn reads_the_same_numbers_a_json_parser_reads() {
        let line = "{\"hotkey_to_overlay_ms\":12.500,\"frames\":7,\"pen_max_gap_ms\":9.125,\"copied\":true}";
        let parsed: serde_json::Value = serde_json::from_str(line).expect("valid JSON");
        for key in ["hotkey_to_overlay_ms", "frames", "pen_max_gap_ms"] {
            assert_eq!(json_number(line, key), parsed[key].as_f64(), "{key}");
        }
    }

    #[test]
    fn reads_trace_fields() {
        let line = "{\"hotkey_to_overlay_ms\":12.500,\"frames\":7,\"copied\":true}";
        assert_eq!(json_number(line, "hotkey_to_overlay_ms"), Some(12.5));
        assert_eq!(json_number(line, "frames"), Some(7.0));
        assert_eq!(json_number(line, "missing"), None);
    }

    #[test]
    fn json_has_editor_and_files_only_when_measured() {
        let mut r = Result {
            name: "snaprkaps",
            ..Default::default()
        };
        let j = r.to_json(false);
        assert!(!j.contains("editor") && !j.contains("autosave_files"));
        assert!(j.contains("\"up_to_toast_median_ms\":null"));
        r.files = Some((3, 3));
        r.editor = Some(Editor {
            cold: vec![60.0],
            ..Default::default()
        });
        let j = r.to_json(false);
        let parsed: serde_json::Value = serde_json::from_str(&j).expect("the report is JSON");
        assert!(parsed.is_object());
        assert!(j.contains("\"autosave_files\":3"));
        assert!(j.contains("\"cold_first_frame_ms\":60.000"));
        assert!(j.starts_with('{') && j.ends_with('}'));
    }

    #[test]
    fn json_lists_every_stroke_gap() {
        let e = Editor {
            pen_max_gap: vec![7.5, 14.25],
            ..Default::default()
        };
        let parsed: serde_json::Value = serde_json::from_str(&e.to_json()).expect("JSON");
        let gaps: Vec<f64> = parsed["pen_gaps_ms"]
            .as_array()
            .expect("a list")
            .iter()
            .filter_map(|g| g.as_f64())
            .collect();
        assert_eq!(gaps, vec![7.5, 14.25]);
        let empty = Editor::default().to_json();
        assert!(empty.contains("\"pen_gaps_ms\":[]"));
    }
}
