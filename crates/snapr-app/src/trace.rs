//! One JSON line of timings per capture, for snapr-bench. Off unless `--trace` is given.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;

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
    pub frames: u32,
    pub max_frame_ms: f64,
    pub width: i32,
    pub height: i32,
    pub copied: bool,
}

impl Timings {
    pub fn to_json(self) -> String {
        format!(
            concat!(
                "{{\"hotkey_to_overlay_ms\":{:.3},\"prepare_ms\":{:.3},\"overlay_to_frozen_ms\":{:.3},",
                "\"up_to_clipboard_ms\":{:.3},\"frames\":{},\"max_frame_ms\":{:.3},",
                "\"width\":{},\"height\":{},\"copied\":{}}}"
            ),
            self.hotkey_to_overlay_ms,
            self.prepare_ms,
            self.overlay_to_frozen_ms,
            self.up_to_clipboard_ms,
            self.frames,
            self.max_frame_ms,
            self.width,
            self.height,
            self.copied
        )
    }
}

pub struct Trace(Option<PathBuf>);

impl Trace {
    pub fn new(path: Option<PathBuf>) -> Self {
        Self(path)
    }

    pub fn record(&self, t: &Timings) {
        let Some(path) = &self.0 else { return };
        if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(path) {
            let _ = writeln!(f, "{}", t.to_json());
        }
    }
}

/// A duration in milliseconds, as the trace records it.
pub fn ms(d: std::time::Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

#[cfg(test)]
mod tests {
    use super::Timings;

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
    }
}
