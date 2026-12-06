//! Secondary Draw-tool row layout for the floating recording bar during active recording.

use snaprkaps_record::InkTool;
use windows::Win32::Foundation::RECT;

use super::{scale_px, BarButton, BarCmd, BarIcon, BarViewState, BtnKind, Row};

pub(super) fn append_draw_row(
    row: &mut Row,
    state: &BarViewState,
    dpi: u32,
    top_h: i32,
    pad: i32,
    tracks: &mut Vec<RECT>,
) {
    let s = |v: i32| scale_px(v, dpi);
    row.y = top_h + s(5);
    row.x = pad;
    let tools = [
        (
            InkTool::Pen,
            BarIcon::Pen,
            if state.thai { "ปากกา" } else { "Pen" },
        ),
        (
            InkTool::Arrow,
            BarIcon::Arrow,
            if state.thai {
                "ลูกศร"
            } else {
                "Arrow"
            },
        ),
        (
            InkTool::Rect,
            BarIcon::Rect,
            if state.thai { "กรอบ" } else { "Rect" },
        ),
        (
            InkTool::Laser,
            BarIcon::Laser,
            if state.thai {
                "เลเซอร์"
            } else {
                "Laser"
            },
        ),
    ];
    tracks.push(row.track(s(2), |r| {
        for (tool, icon, tip) in tools {
            r.push_icon(
                s(28),
                icon,
                "",
                tip,
                BtnKind::Segment {
                    active: state.tool == tool,
                },
                BarCmd::SelectTool(tool),
            );
        }
    }));
    row.x += s(8);
    let chip = s(14);
    let chip_y = row.y + (row.h - chip) / 2;
    for idx in 0..5 {
        let rect = RECT {
            left: row.x,
            top: chip_y,
            right: row.x + chip,
            bottom: chip_y + chip,
        };
        let kind = BtnKind::ColorChip {
            color_idx: idx,
            selected: state.color_idx == idx,
        };
        row.btns.push(BarButton {
            rect,
            label: String::new(),
            icon: None,
            tooltip: String::new(),
            kind,
            cmd: BarCmd::SelectColor(idx),
        });
        row.x += chip + s(6);
    }
    row.x += s(4);
    row.push_icon(
        s(28),
        BarIcon::Undo,
        "",
        if state.thai {
            "เลิกทำ"
        } else {
            "Undo"
        },
        BtnKind::Ghost,
        BarCmd::Undo,
    );
    row.push_icon(
        s(28),
        BarIcon::Trash,
        "",
        if state.thai {
            "ล้างเส้นวาดทั้งหมด"
        } else {
            "Clear all"
        },
        BtnKind::Ghost,
        BarCmd::Clear,
    );
}
