//! Setup-phase row layout for the floating recording bar.

use snaprkaps_record::{short_device_name, RecordFormat};
use windows::Win32::Foundation::RECT;

use super::{scale_px, BarCmd, BarIcon, BarViewState, BtnKind, Row};

pub(super) fn append_setup_row(
    row: &mut Row,
    state: &BarViewState,
    dpi: u32,
    tracks: &mut Vec<RECT>,
    dividers: &mut Vec<i32>,
) {
    let s = |v: i32| scale_px(v, dpi);
    if !state.target_label.is_empty() {
        let chars = state.target_label.chars().count() as i32;
        let tw = s((chars * 7 + 20).clamp(68, 152));
        let target_tip = if state.thai {
            "เปลี่ยนพื้นที่/หน้าต่างเป้าหมาย"
        } else {
            "Change target"
        };
        row.push(
            tw,
            state.target_label.clone(),
            target_tip,
            BtnKind::Target,
            BarCmd::Reselect,
        );
        dividers.push(row.x + s(2));
        row.x += s(8);
    }
    tracks.push(row.track(s(2), |r| {
        for (fmt, lbl, w, tip) in [
            (
                RecordFormat::Mp4,
                "MP4",
                s(42),
                if state.thai {
                    "วิดีโอ MP4 (รองรับเสียง)"
                } else {
                    "MP4 video with audio"
                },
            ),
            (
                RecordFormat::Gif,
                "GIF",
                s(40),
                if state.thai {
                    "ภาพเคลื่อนไหว GIF (ไม่เกิน 60 วิ)"
                } else {
                    "Animated GIF (up to 60 s)"
                },
            ),
        ] {
            r.push(
                w,
                lbl,
                tip,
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
                format!("{fps} FPS"),
                BtnKind::Segment {
                    active: state.fps == fps,
                },
                BarCmd::SelectFps(fps),
            );
        }
    }));
    row.x += s(6);
    tracks.push(row.track(s(2), |r| {
        r.push(
            s(if state.thai { 62 } else { 50 }),
            state.size.label(state.thai),
            size_tooltip(state),
            BtnKind::Segment { active: false },
            BarCmd::CycleSize,
        );
    }));
    dividers.push(row.x + s(6));
    row.x += s(12);
    let mp4 = state.format == RecordFormat::Mp4;
    let (sys_tag, sys_w) = audio_tag_and_width(state.system_device.as_deref(), dpi);
    let (mic_tag, mic_w) = audio_tag_and_width(state.mic_device.as_deref(), dpi);
    let sys_tip = audio_tooltip(
        if state.thai {
            "เสียงคอม (คลิกขวาเลือกอุปกรณ์)"
        } else {
            "Desktop audio (right-click for devices)"
        },
        state.system_device.as_deref(),
    );
    let mic_tip = audio_tooltip(
        if state.thai {
            "ไมค์ (คลิกขวาเลือกอุปกรณ์)"
        } else {
            "Mic (right-click for devices)"
        },
        state.mic_device.as_deref(),
    );
    row.push_icon(
        sys_w,
        BarIcon::Speaker,
        sys_tag,
        sys_tip,
        BtnKind::Toggle {
            active: mp4 && state.audio.system,
            enabled: mp4,
        },
        BarCmd::ToggleSystemAudio,
    );
    row.push_icon(
        mic_w,
        BarIcon::Mic,
        mic_tag,
        mic_tip,
        BtnKind::Toggle {
            active: mp4 && state.audio.mic,
            enabled: mp4,
        },
        BarCmd::ToggleMicAudio,
    );
    dividers.push(row.x + s(2));
    row.x += s(8);
    let rec_lbl = if state.thai {
        "เริ่มอัด"
    } else {
        "Record"
    };
    if state.low_disk {
        let lbl = if state.thai {
            "ดิสก์ไม่พอ"
        } else {
            "Low disk"
        };
        row.push(s(84), lbl, "", BtnKind::Blocked, BarCmd::Start);
    } else {
        row.push(s(68), rec_lbl, "", BtnKind::Primary, BarCmd::Start);
    }
    row.push_icon(
        s(28),
        BarIcon::Close,
        "",
        if state.thai {
            "ยกเลิก (Esc)"
        } else {
            "Cancel (Esc)"
        },
        BtnKind::Ghost,
        BarCmd::Cancel,
    );
}

fn audio_tag_and_width(dev: Option<&str>, dpi: u32) -> (String, i32) {
    let base_w = scale_px(30, dpi);
    let Some(name) = dev.map(str::trim).filter(|n| !n.is_empty()) else {
        return (String::new(), base_w);
    };
    let tag = short_device_name(name, 8);
    if tag.is_empty() {
        return (String::new(), base_w);
    }
    let extra = ((tag.chars().count() as i32) * 7 + 12).clamp(24, 72);
    (tag, base_w + scale_px(extra, dpi))
}

fn audio_tooltip(base: &str, dev: Option<&str>) -> String {
    match dev.map(str::trim).filter(|n| !n.is_empty()) {
        Some(name) => format!("{base} · {name}"),
        None => base.to_string(),
    }
}

/// What the size button does, with what Auto means for the format picked.
fn size_tooltip(state: &BarViewState) -> String {
    let auto = match (state.format, state.thai) {
        (RecordFormat::Mp4, true) => "อัตโนมัติ = 1080p ถ้าการ์ดจอเข้ารหัสวิดีโอได้ ไม่งั้น 720p",
        (RecordFormat::Mp4, false) => "Auto = 1080p with a GPU video encoder, else 720p",
        (RecordFormat::Gif, true) => "อัตโนมัติ = ไม่เกิน 720p",
        (RecordFormat::Gif, false) => "Auto = up to 720p",
    };
    if state.thai {
        format!("ขนาดไฟล์ (คลิกเพื่อเปลี่ยน) · {auto} · ไม่ขยายเกินขนาดจริง")
    } else {
        format!("Output size (click to change) · {auto} · never enlarged")
    }
}
