//! Statistics, targets and the JSON report. Platform-free so it is unit tested.

/// Targets from task SNAPR-001 (R7).
pub const MAX_OVERLAY_MS: f64 = 50.0;
pub const MAX_CLIPBOARD_MS: f64 = 30.0;
pub const MAX_IDLE_MB: f64 = 15.0;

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

/// Reads one number field from a flat JSON line written by `snapr --trace`.
pub fn json_number(line: &str, key: &str) -> Option<f64> {
    let at = line.find(&format!("\"{key}\":"))? + key.len() + 3;
    let rest = &line[at..];
    let end = rest.find([',', '}']).unwrap_or(rest.len());
    rest[..end].trim().parse().ok()
}

/// Measurements of one tool.
#[derive(Debug, Default, Clone)]
pub struct Result {
    pub name: &'static str,
    pub runs: usize,
    pub failures: usize,
    /// Synthetic hotkey → overlay window visible (outside view, both tools).
    pub key_to_visible: Vec<f64>,
    /// Synthetic mouse release → clipboard changed (outside view, both tools).
    pub up_to_clipboard: Vec<f64>,
    /// snapr only: its own trace.
    pub internal_overlay: Vec<f64>,
    pub internal_clipboard: Vec<f64>,
    pub max_frame: Vec<f64>,
    pub idle_mb: Option<f64>,
    /// Private commit while idle (informational; not trimmed like the working set).
    pub idle_private_mb: Option<f64>,
    pub refresh_ms: f64,
}

#[derive(Debug, PartialEq)]
pub struct Check {
    pub name: String,
    pub value: Option<f64>,
    pub limit: f64,
    pub pass: bool,
}

fn check(name: &str, value: Option<f64>, limit: f64) -> Check {
    Check {
        name: name.into(),
        pass: value.is_some_and(|v| v <= limit),
        value,
        limit,
    }
}

impl Result {
    /// The R7 checks. Only meaningful for snapr.
    pub fn checks(&self) -> Vec<Check> {
        vec![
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
                "slowest frame while dragging, ms",
                max(&self.max_frame),
                self.refresh_ms,
            ),
            check("idle working set, MB", self.idle_mb, MAX_IDLE_MB),
        ]
    }

    pub fn to_json(&self, with_checks: bool) -> String {
        let f = |v: Option<f64>| v.map_or("null".to_string(), |v| format!("{v:.3}"));
        let mut s = format!(
            concat!(
                "{{\"name\":\"{}\",\"runs\":{},\"failures\":{},",
                "\"key_to_visible_median_ms\":{},\"up_to_clipboard_median_ms\":{},",
                "\"internal_overlay_median_ms\":{},\"internal_clipboard_median_ms\":{},",
                "\"max_frame_ms\":{},\"idle_working_set_mb\":{},\"idle_private_mb\":{},\"refresh_ms\":{:.3}"
            ),
            self.name,
            self.runs,
            self.failures,
            f(median(&self.key_to_visible)),
            f(median(&self.up_to_clipboard)),
            f(median(&self.internal_overlay)),
            f(median(&self.internal_clipboard)),
            f(max(&self.max_frame)),
            f(self.idle_mb),
            f(self.idle_private_mb),
            self.refresh_ms
        );
        if with_checks {
            let checks: Vec<String> = self
                .checks()
                .iter()
                .map(|c| {
                    format!(
                        "{{\"check\":\"{}\",\"value\":{},\"limit\":{:.3},\"pass\":{}}}",
                        c.name,
                        f(c.value),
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
    fn reads_trace_fields() {
        let line = "{\"hotkey_to_overlay_ms\":12.500,\"frames\":7,\"copied\":true}";
        assert_eq!(json_number(line, "hotkey_to_overlay_ms"), Some(12.5));
        assert_eq!(json_number(line, "frames"), Some(7.0));
        assert_eq!(json_number(line, "missing"), None);
    }

    #[test]
    fn checks_fail_on_missing_data_or_slow_numbers() {
        let mut r = Result {
            name: "snapr",
            refresh_ms: 6.9,
            idle_mb: Some(9.0),
            ..Default::default()
        };
        assert!(
            r.checks().iter().any(|c| !c.pass),
            "no samples must not pass"
        );
        r.internal_overlay = vec![20.0, 25.0];
        r.key_to_visible = vec![10.0];
        r.up_to_clipboard = vec![8.0];
        r.max_frame = vec![3.0, 5.0];
        assert!(r.checks().iter().all(|c| c.pass), "{:?}", r.checks());
        r.up_to_clipboard = vec![31.0];
        assert!(!r.checks().iter().all(|c| c.pass));
        assert!(r.to_json(true).contains("\"pass\":false"));
    }
}
