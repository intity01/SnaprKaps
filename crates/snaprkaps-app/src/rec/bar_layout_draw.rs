//! Secondary Draw-tool row layout for the floating recording bar during active recording.

use snaprkaps_record::InkTool;
use windows::Win32::Foundation::RECT;

use super::{scale_px, BarButton, BarCmd, BarViewState, BtnKind, Row};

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
            if state.thai { "ปากกา" } else { "Pen" },
            s(44),
        ),
        (
            InkTool::Arrow,
            if state.thai {
                "ลูกศร"
            } else {
                "Arrow"
            },
            s(48),
        ),
        (
            InkTool::Rect,
            if state.thai { "กรอบ" } else { "Rect" },
            s(42),
        ),
        (
            InkTool::Laser,
            if state.thai {
                "เลเซอร์"
            } else {
                "Laser"
            },
            s(48),
        ),
    ];
    tracks.push(row.track(s(2), |r| {
        for (tool, lbl, w) in tools {
            r.push(
                w,
                lbl,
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
            kind,
            cmd: BarCmd::SelectColor(idx),
        });
        row.x += chip + s(6);
    }
    row.x += s(4);
    row.push(
        s(44),
        if state.thai {
            "เลิกทำ"
        } else {
            "Undo"
        },
        BtnKind::Ghost,
        BarCmd::Undo,
    );
    row.push(
        s(42),
        if state.thai { "ล้าง" } else { "Clear" },
        BtnKind::Ghost,
        BarCmd::Clear,
    );
}
