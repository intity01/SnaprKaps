//! The recording bar's format, frame rate and size picks: read once from `record_picks.txt`,
//! then kept in memory and written back after every recording session.

use std::path::PathBuf;
use std::sync::Mutex;

use snaprkaps_record::{RecordFormat, RecordSize};
use snaprkaps_settings::RecordPicks;

use crate::config;

/// What the bar opens with next time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BarPicks {
    pub format: RecordFormat,
    pub mp4_fps: u32,
    pub gif_fps: u32,
    pub size: RecordSize,
}

impl BarPicks {
    /// The rate last picked for `format`.
    pub fn fps(&self, format: RecordFormat) -> u32 {
        match format {
            RecordFormat::Mp4 => self.mp4_fps,
            RecordFormat::Gif => self.gif_fps,
        }
    }

    /// The rate last picked for the format not picked now.
    pub fn other_fps(&self) -> u32 {
        match self.format {
            RecordFormat::Mp4 => self.gif_fps,
            RecordFormat::Gif => self.mp4_fps,
        }
    }
}

/// `None` until first read from `record_picks.txt`.
static PICKS: Mutex<Option<BarPicks>> = Mutex::new(None);

fn picks_path() -> Option<PathBuf> {
    config::record_devices_path().map(|p| p.with_file_name("record_picks.txt"))
}

/// Bar picks from file text values; anything missing or unknown gets the default.
fn from_text(t: &RecordPicks) -> BarPicks {
    let format = match t.format.as_deref() {
        Some("gif") => RecordFormat::Gif,
        _ => RecordFormat::Mp4,
    };
    BarPicks {
        format,
        // The bar swaps a rate the format does not offer for its default.
        mp4_fps: t.mp4_fps.unwrap_or(RecordFormat::Mp4.default_fps()),
        gif_fps: t.gif_fps.unwrap_or(RecordFormat::Gif.default_fps()),
        size: t
            .size
            .as_deref()
            .and_then(RecordSize::from_key)
            .unwrap_or_default(),
    }
}

fn to_text(p: BarPicks) -> RecordPicks {
    RecordPicks {
        format: Some(match p.format {
            RecordFormat::Mp4 => "mp4".into(),
            RecordFormat::Gif => "gif".into(),
        }),
        mp4_fps: Some(p.mp4_fps),
        gif_fps: Some(p.gif_fps),
        size: Some(p.size.key().into()),
    }
}

pub fn load_bar_picks() -> BarPicks {
    let read = || {
        from_text(
            &picks_path()
                .map(|p| snaprkaps_settings::load_record_picks(&p))
                .unwrap_or_default(),
        )
    };
    match PICKS.lock() {
        Ok(mut g) => *g.get_or_insert_with(read),
        Err(_) => read(),
    }
}

/// The picks as the Settings window edits them.
pub fn load_picks_text() -> RecordPicks {
    to_text(load_bar_picks())
}

/// Saves picks the Settings window changed; the next recording opens with them.
pub fn save_picks_text(t: &RecordPicks) {
    save_bar_picks(from_text(t));
}

pub fn save_bar_picks(picks: BarPicks) {
    if let Ok(mut g) = PICKS.lock() {
        if *g == Some(picks) {
            return;
        }
        *g = Some(picks);
    }
    if let Some(p) = picks_path() {
        let _ = snaprkaps_settings::save_record_picks(&p, &to_text(picks));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn record_size_defaults_to_auto_mp4_30_and_keeps_each_rate() {
        let p = from_text(&RecordPicks::default());
        assert_eq!(
            p,
            BarPicks {
                format: RecordFormat::Mp4,
                mp4_fps: 30,
                gif_fps: 15,
                size: RecordSize::Auto
            }
        );
        let gif = BarPicks {
            format: RecordFormat::Gif,
            mp4_fps: 60,
            gif_fps: 20,
            size: RecordSize::P720,
        };
        assert_eq!(from_text(&to_text(gif)), gif);
    }

    #[test]
    fn settings_record_choices_match_the_recorder() {
        let keys: Vec<&str> = RecordSize::ALL.iter().map(|s| s.key()).collect();
        let shown: Vec<&str> = snaprkaps_settings::RECORD_SIZES
            .iter()
            .map(|(k, _)| *k)
            .collect();
        assert_eq!(keys, shown);
        assert_eq!(RecordFormat::Mp4.fps_options(), snaprkaps_settings::MP4_FPS);
        assert_eq!(RecordFormat::Gif.fps_options(), snaprkaps_settings::GIF_FPS);
        let t = RecordPicks {
            size: Some("720p".into()),
            ..to_text(from_text(&RecordPicks::default()))
        };
        assert_eq!(
            to_text(from_text(&t)),
            t,
            "settings edits survive the round trip"
        );
    }
}
