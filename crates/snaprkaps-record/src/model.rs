//! Pure recording metadata, format defaults, dimension rounding, and output naming.

use std::path::{Path, PathBuf};

use snaprkaps_annotate::Image;

pub use crate::record_size::RecordSize;
use snaprkaps_core::Rect;
use windows::Win32::Foundation::SYSTEMTIME;
use windows::Win32::System::SystemInformation::GetLocalTime;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RecordFormat {
    #[default]
    Mp4,
    Gif,
}

impl RecordFormat {
    pub const fn ext(self) -> &'static str {
        match self {
            Self::Mp4 => "mp4",
            Self::Gif => "gif",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Mp4 => "MP4",
            Self::Gif => "GIF",
        }
    }

    pub const fn fps_options(self) -> [u32; 2] {
        match self {
            Self::Mp4 => [30, 60],
            Self::Gif => [15, 20],
        }
    }

    pub const fn default_fps(self) -> u32 {
        match self {
            Self::Mp4 => 30,
            Self::Gif => 15,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordTarget {
    Region {
        rect: Rect,
        monitor_rect: Rect,
        hmonitor: isize,
    },
    Window {
        hwnd: isize,
    },
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AudioConfig {
    pub system: bool,
    pub mic: bool,
}

impl AudioConfig {
    pub const fn any(self) -> bool {
        self.system || self.mic
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AudioDeviceSelection {
    pub system_id: Option<String>,
    pub mic_id: Option<String>,
}

#[derive(Clone, Debug)]
pub struct RecordConfig {
    pub format: RecordFormat,
    pub fps: u32,
    pub output_dir: PathBuf,
    pub target: RecordTarget,
    pub audio: AudioConfig,
    pub audio_devices: AudioDeviceSelection,
    pub size: RecordSize,
}

#[derive(Clone, Debug)]
pub struct RecordOutput {
    pub path: PathBuf,
    pub thumbnail: Image,
    pub duration_ms: u64,
    pub frames: u64,
    /// Frames skipped because encoding fell behind (the file still plays at real speed).
    pub dropped_frames: u64,
    /// Output size in pixels.
    pub size: (u32, u32),
    pub fps: u32,
    /// `Some(true)` hardware H.264 encoder, `Some(false)` software, `None` for GIF.
    pub hardware_encoder: Option<bool>,
    pub format: RecordFormat,
    /// Sound that was asked for but is not in the file.
    pub lost_sound: Option<LostSound>,
    /// The error that ended the recording before it was stopped.
    pub cut_short: Option<String>,
}

/// Sound sources that could not be opened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LostSound {
    pub sources: AudioConfig,
    /// What Windows said, without device names.
    pub why: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RecordStats {
    pub elapsed_ms: u64,
    pub frames: u64,
    pub paused: bool,
    pub mic_muted: bool,
    pub mic_level_milli: u16,
    /// Desktop-audio RMS in `0..=1000` (0 when not recorded or paused).
    pub system_level_milli: u16,
}

/// Rounds dimensions down to even integers (required by H.264 / NV12), or `None` if `< 16`.
pub const fn even_dimensions(w: u32, h: u32) -> Option<(u32, u32)> {
    let ew = w & !1;
    let eh = h & !1;
    if ew < 16 || eh < 16 {
        None
    } else {
        Some((ew, eh))
    }
}

/// Target average bitrate in bps scaled by resolution and frame rate.
pub fn h264_bitrate(w: u32, h: u32, fps: u32) -> u32 {
    let pixels_per_sec = u64::from(w) * u64::from(h) * u64::from(fps.max(1));
    (pixels_per_sec / 8).clamp(1_500_000, 16_000_000) as u32
}

/// Formats milliseconds as `MM:SS` or `H:MM:SS`.
pub fn format_elapsed(ms: u64) -> String {
    let total_secs = ms / 1000;
    let h = total_secs / 3600;
    let m = (total_secs % 3600) / 60;
    let s = total_secs % 60;
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m:02}:{s:02}")
    }
}

/// Picks a non-colliding timestamped output path inside `dir`.
pub fn next_output_path(dir: &Path, format: RecordFormat) -> PathBuf {
    // SAFETY: plain out-pointer write by Win32 GetLocalTime.
    let st: SYSTEMTIME = unsafe { GetLocalTime() };
    let stem = format!(
        "SnaprKaps_{:04}-{:02}-{:02}_{:02}-{:02}-{:02}",
        st.wYear, st.wMonth, st.wDay, st.wHour, st.wMinute, st.wSecond
    );
    let ext = format.ext();
    let first = dir.join(format!("{stem}.{ext}"));
    if !first.exists() {
        return first;
    }
    for n in 2..=1000 {
        let candidate = dir.join(format!("{stem}_{n}.{ext}"));
        if !candidate.exists() {
            return candidate;
        }
    }
    first
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn even_dimensions_clamps_odd_and_rejects_tiny() {
        assert_eq!(even_dimensions(1921, 1081), Some((1920, 1080)));
        assert_eq!(even_dimensions(16, 17), Some((16, 16)));
        assert_eq!(even_dimensions(15, 20), None);
        assert_eq!(even_dimensions(0, 100), None);
    }

    #[test]
    fn elapsed_formats_minutes_and_hours() {
        assert_eq!(format_elapsed(0), "00:00");
        assert_eq!(format_elapsed(12_900), "00:12");
        assert_eq!(format_elapsed(3_665_000), "1:01:05");
    }

    #[test]
    fn bitrate_scales_with_resolution() {
        let small = h264_bitrate(320, 240, 30);
        let fhd30 = h264_bitrate(1920, 1080, 30);
        let fhd60 = h264_bitrate(1920, 1080, 60);
        assert_eq!(small, 1_500_000);
        assert!(fhd30 > small);
        assert!(fhd60 > fhd30);
    }
}
