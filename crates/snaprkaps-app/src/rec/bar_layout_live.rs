//! Recording-phase row: a minimal pill of Stop · timer · Pause · Trash, then Draw and the
//! audio meters after a divider.

use snaprkaps_record::RecordFormat;

use super::{scale_px, BarCmd, BarIcon, BarViewState, BtnKind, Row};

/// Logical x range of the timer slot between Stop and Pause (dot + `mm:ss`).
pub const TIMER_SLOT: (i32, i32) = (58, 128);
/// GIF recordings warn (timer turns coral) after this long...
pub const GIF_WARN_MS: u64 = 30_000;
/// ...and stop and save on their own at this length.
pub const GIF_MAX_MS: u64 = 60_000;

pub(super) fn append_live_row(
    row: &mut Row,
    state: &BarViewState,
    dpi: u32,
    dividers: &mut Vec<i32>,
) {
    let s = |v: i32| scale_px(v, dpi);
    let t = |th: &'static str, en: &'static str| if state.thai { th } else { en };
    row.push_icon(
        s(34),
        BarIcon::Stop,
        "",
        t("หยุดและบันทึก", "Stop & save"),
        BtnKind::Stop,
        BarCmd::Stop,
    );
    row.x = s(TIMER_SLOT.1);
    let (pause_icon, pause_tip) = if state.paused {
        (BarIcon::Play, t("อัดต่อ", "Resume"))
    } else {
        (BarIcon::Pause, t("พักการอัด", "Pause"))
    };
    row.push_icon(
        s(30),
        pause_icon,
        "",
        pause_tip,
        BtnKind::Toggle {
            active: state.paused,
            enabled: true,
        },
        BarCmd::TogglePause,
    );
    let trash_tip = if state.trash_armed {
        t("กดอีกครั้งเพื่อทิ้งคลิปนี้", "Click again to discard")
    } else {
        t("ทิ้งคลิปนี้ (ไม่บันทึก)", "Discard (don't save)")
    };
    row.push_icon(
        s(30),
        BarIcon::Trash,
        "",
        trash_tip,
        BtnKind::Discard {
            armed: state.trash_armed,
        },
        BarCmd::Discard,
    );
    dividers.push(row.x + s(2));
    row.x += s(8);
    row.push_icon(
        s(30),
        BarIcon::Pen,
        "",
        t("วาดบนหน้าจอ", "Draw on screen"),
        BtnKind::Toggle {
            active: state.draw_on,
            enabled: true,
        },
        BarCmd::ToggleDraw,
    );
    let mp4 = state.format == RecordFormat::Mp4;
    if mp4 && state.audio.system {
        row.push_icon(
            s(30),
            BarIcon::Speaker,
            "",
            t("ระดับเสียงคอม", "Desktop audio level"),
            BtnKind::Level {
                level_milli: state.system_level_milli,
            },
            // Never fires: level meters are not clickable.
            BarCmd::ToggleSystemAudio,
        );
    }
    if mp4 && state.audio.mic {
        let (mic_icon, mic_tip) = if state.mic_muted {
            (BarIcon::MicOff, t("เปิดไมค์", "Unmute mic"))
        } else {
            (BarIcon::Mic, t("ปิดไมค์", "Mute mic"))
        };
        row.push_icon(
            s(32),
            mic_icon,
            "",
            mic_tip,
            BtnKind::MicMute {
                muted: state.mic_muted,
                level_milli: state.mic_level_milli,
            },
            BarCmd::ToggleMicMute,
        );
    }
}
