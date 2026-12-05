//! Quiet 4 px-grid layout calculation for the unslopped floating recording bar.

#[path = "bar_layout_draw.rs"]
mod draw_row;

use snaprkaps_record::{short_device_name, RecordFormat};
use windows::Win32::Foundation::RECT;

pub use super::bar_cmd::{
    dock_bar, hit_test, timer_text, BarButton, BarCmd, BarLayout, BarPhase, BarViewState, BtnKind,
};
use draw_row::append_draw_row;

pub fn scale_px(logical: i32, dpi: u32) -> i32 {
    (logical * dpi.max(96) as i32 + 48) / 96
}

pub(super) struct Row {
    pub x: i32,
    pub y: i32,
    pub h: i32,
    pub gap: i32,
    pub btns: Vec<BarButton>,
}

impl Row {
    pub fn push(&mut self, w: i32, label: impl Into<String>, kind: BtnKind, cmd: BarCmd) {
        let rect = RECT {
            left: self.x,
            top: self.y,
            right: self.x + w,
            bottom: self.y + self.h,
        };
        self.btns.push(BarButton {
            rect,
            label: label.into(),
            kind,
            cmd,
        });
        self.x += w + self.gap;
    }

    pub fn track(&mut self, pad: i32, f: impl FnOnce(&mut Self)) -> RECT {
        let start = self.x;
        self.x += pad;
        let (saved_y, saved_h) = (self.y, self.h);
        self.y += pad;
        self.h -= pad * 2;
        f(self);
        self.y = saved_y;
        self.h = saved_h;
        let end = self.x - self.gap + pad;
        self.x = end;
        RECT {
            left: start,
            top: saved_y,
            right: end,
            bottom: saved_y + saved_h,
        }
    }
}

/// Computes `BarLayout` on a strict 4 px vertical/horizontal rhythm at `dpi`.
pub fn layout_bar(state: &BarViewState, dpi: u32) -> BarLayout {
    let s = |v: i32| scale_px(v, dpi);
    let (top_h, pad, gap) = (s(40), s(8), s(4));
    let mut tracks = Vec::new();
    let mut dividers = Vec::new();
    let mut row = Row {
        x: s(20),
        y: s(6),
        h: s(28),
        gap,
        btns: Vec::new(),
    };

    match state.phase {
        BarPhase::Setup => {
            if !state.target_label.is_empty() {
                let chars = state.target_label.chars().count() as i32;
                let tw = s((chars * 7 + 20).clamp(68, 152));
                row.push(
                    tw,
                    state.target_label.clone(),
                    BtnKind::Target,
                    BarCmd::Reselect,
                );
                dividers.push(row.x + s(2));
                row.x += s(8);
            }
            tracks.push(row.track(s(2), |r| {
                for (fmt, lbl, w) in [
                    (RecordFormat::Mp4, "MP4", s(42)),
                    (RecordFormat::Gif, "GIF", s(40)),
                ] {
                    r.push(
                        w,
                        lbl,
                        BtnKind::Segment {
                            active: state.format == fmt,
                        },
                        BarCmd::SelectFormat(fmt),
                    );
                }
            }));
            row.x += s(6);
            tracks.push(row.track(s(2), |r| {
                for fps in state.format.fps_options() {
                    r.push(
                        s(34),
                        format!("{fps}"),
                        BtnKind::Segment {
                            active: state.fps == fps,
                        },
                        BarCmd::SelectFps(fps),
                    );
                }
            }));
            dividers.push(row.x + s(6));
            row.x += s(12);
            let mp4 = state.format == RecordFormat::Mp4;
            let (sys_lbl, mic_lbl, rec_lbl) = if state.thai {
                ("เสียงจอ", "ไมค์", "เริ่มอัด")
            } else {
                ("Desktop", "Mic", "Record")
            };
            let (sys_lbl, sys_w) =
                audio_toggle_label(sys_lbl, s(60), state.system_device.as_deref(), dpi);
            let (mic_lbl, mic_w) =
                audio_toggle_label(mic_lbl, s(42), state.mic_device.as_deref(), dpi);
            row.push(
                sys_w,
                sys_lbl,
                BtnKind::Toggle {
                    active: mp4 && state.audio.system,
                    enabled: mp4,
                },
                BarCmd::ToggleSystemAudio,
            );
            row.push(
                mic_w,
                mic_lbl,
                BtnKind::Toggle {
                    active: mp4 && state.audio.mic,
                    enabled: mp4,
                },
                BarCmd::ToggleMicAudio,
            );
            dividers.push(row.x + s(2));
            row.x += s(8);
            row.push(s(68), rec_lbl, BtnKind::Primary, BarCmd::Start);
            row.push(s(24), "×", BtnKind::Ghost, BarCmd::Cancel);
            return BarLayout {
                width: row.x - gap + pad,
                height: top_h,
                tracks,
                dividers,
                buttons: row.btns,
            };
        }
        BarPhase::Saving => {
            return BarLayout {
                width: s(172),
                height: top_h,
                tracks,
                dividers,
                buttons: row.btns,
            };
        }
        BarPhase::Recording => {
            row.x += s(122);
            dividers.push(row.x);
            row.x += s(8);
            let draw_lbl = if state.thai { "วาด" } else { "Draw" };
            let pause_lbl = match (state.paused, state.thai) {
                (true, true) => "ต่อ",
                (true, false) => "Resume",
                (false, true) => "พัก",
                (false, false) => "Pause",
            };
            let stop_lbl = if state.thai { "หยุด" } else { "Stop" };
            row.push(
                s(48),
                draw_lbl,
                BtnKind::Toggle {
                    active: state.draw_on,
                    enabled: true,
                },
                BarCmd::ToggleDraw,
            );
            row.push(
                s(58),
                pause_lbl,
                BtnKind::Toggle {
                    active: state.paused,
                    enabled: true,
                },
                BarCmd::TogglePause,
            );
            if state.format == RecordFormat::Mp4 && state.audio.mic {
                let mic_lbl = match (state.mic_muted, state.thai) {
                    (true, true) => "ปิดไมค์",
                    (true, false) => "Muted",
                    (false, true) => "ไมค์",
                    (false, false) => "Mic",
                };
                row.push(
                    s(52),
                    mic_lbl,
                    BtnKind::MicMute {
                        muted: state.mic_muted,
                        level_milli: state.mic_level_milli,
                    },
                    BarCmd::ToggleMicMute,
                );
            }
            row.x += s(2);
            row.push(s(56), stop_lbl, BtnKind::Stop, BarCmd::Stop);
        }
    }

    let top_w = row.x - gap + pad;
    if !state.draw_on {
        return BarLayout {
            width: top_w,
            height: top_h,
            tracks,
            dividers,
            buttons: row.btns,
        };
    }
    append_draw_row(&mut row, state, dpi, top_h, pad, &mut tracks);
    BarLayout {
        width: top_w.max(row.x - gap + pad),
        height: top_h + s(38),
        tracks,
        dividers,
        buttons: row.btns,
    }
}

fn audio_toggle_label(base: &str, base_w: i32, dev: Option<&str>, dpi: u32) -> (String, i32) {
    let Some(name) = dev.map(str::trim).filter(|n| !n.is_empty()) else {
        return (base.into(), base_w);
    };
    let tag = short_device_name(name, 8);
    if tag.is_empty() {
        return (base.into(), base_w);
    }
    let extra = ((tag.chars().count() as i32) * 7 + 18).clamp(28, 78);
    (format!("{base} · {tag}"), base_w + scale_px(extra, dpi))
}
