//! Quiet 4 px-grid layout calculation for the unslopped floating recording bar.

#[path = "bar_layout_draw.rs"]
mod draw_row;
#[path = "bar_layout_live.rs"]
pub mod live_row;
#[path = "bar_layout_menu.rs"]
mod menu_rows;
#[path = "bar_layout_setup.rs"]
mod setup_row;

use windows::Win32::Foundation::RECT;

pub use super::bar_cmd::{
    dock_bar, hit_test, timer_text, BarButton, BarCmd, BarIcon, BarLayout, BarPhase, BarViewState,
    BtnKind, DeviceMenu, MAX_MENU_DEVICES,
};
use draw_row::append_draw_row;
use live_row::append_live_row;
use menu_rows::append_device_menu;
use setup_row::append_setup_row;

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
    pub fn push(
        &mut self,
        w: i32,
        label: impl Into<String>,
        tooltip: impl Into<String>,
        kind: BtnKind,
        cmd: BarCmd,
    ) {
        self.push_full(w, label.into(), None, tooltip.into(), kind, cmd);
    }

    pub fn push_icon(
        &mut self,
        w: i32,
        icon: BarIcon,
        label: impl Into<String>,
        tooltip: impl Into<String>,
        kind: BtnKind,
        cmd: BarCmd,
    ) {
        self.push_full(w, label.into(), Some(icon), tooltip.into(), kind, cmd);
    }

    fn push_full(
        &mut self,
        w: i32,
        label: String,
        icon: Option<BarIcon>,
        tooltip: String,
        kind: BtnKind,
        cmd: BarCmd,
    ) {
        let rect = RECT {
            left: self.x,
            top: self.y,
            right: self.x + w,
            bottom: self.y + self.h,
        };
        self.btns.push(BarButton {
            rect,
            label,
            icon,
            tooltip,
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
            append_setup_row(&mut row, state, dpi, &mut tracks, &mut dividers);
            let (mut width, mut height) = (row.x - gap + pad, top_h);
            if let Some(menu) = &state.device_menu {
                (width, height) =
                    append_device_menu(menu, state.thai, dpi, width, top_h, &mut row.btns);
            }
            return BarLayout {
                width,
                height,
                tracks,
                dividers,
                buttons: row.btns,
            };
        }
        BarPhase::Countdown => {
            row.x = s(196);
            let tip = if state.thai {
                "กลับไปตั้งค่า (Esc)"
            } else {
                "Back to setup (Esc)"
            };
            row.push_icon(
                s(28),
                BarIcon::Close,
                "",
                tip,
                BtnKind::Ghost,
                BarCmd::Cancel,
            );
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
        BarPhase::Recording => append_live_row(&mut row, state, dpi, &mut dividers),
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
