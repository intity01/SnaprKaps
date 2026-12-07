//! Quiet craft GDI rendering for the recording control bar (zero blinking, zero slop).

use snaprkaps_record::{RecordFormat, INK_COLORS};
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Gdi::*;

use super::bar_gdi::*;
use super::bar_icons::draw_icon;
use super::bar_layout::live_row::{GIF_WARN_MS, TIMER_SLOT};
use super::bar_layout::{
    scale_px, timer_text, BarButton, BarLayout, BarPhase, BarViewState, BtnKind,
};
use super::bar_meter::{draw_level_meter, draw_menu_item};

pub fn paint_bar(hdc: HDC, dpi: u32, state: &BarViewState, layout: &BarLayout) {
    let s = |v: i32| scale_px(v, dpi);
    let (w, h) = (layout.width, layout.height);
    // SAFETY: drawing inside active GDI BeginPaint or offscreen DIB DC.
    unsafe {
        let bg = RECT {
            left: 0,
            top: 0,
            right: w,
            bottom: h,
        };
        fill_solid(hdc, bg, BG_SURFACE);

        // Quiet 2-column vertical grip.
        for row in 0..3 {
            for col in 0..2 {
                let (gx, gy) = (s(8) + col * s(4), s(14) + row * s(5));
                fill_solid(
                    hdc,
                    RECT {
                        left: gx,
                        top: gy,
                        right: gx + s(2),
                        bottom: gy + s(2),
                    },
                    0x004A_4343,
                );
            }
        }

        for &t in &layout.tracks {
            fill_round(hdc, t, BG_TRACK, s(6));
        }

        for &dx in &layout.dividers {
            fill_solid(
                hdc,
                RECT {
                    left: dx,
                    top: s(12),
                    right: dx + 1,
                    bottom: s(28),
                },
                LINE_SUBTLE,
            );
        }
        if state.phase == BarPhase::Recording && state.draw_on {
            let y = s(40);
            fill_solid(
                hdc,
                RECT {
                    left: s(8),
                    top: y,
                    right: w - s(8),
                    bottom: y + 1,
                },
                LINE_SUBTLE,
            );
        }

        SetBkMode(hdc, TRANSPARENT);
        match state.phase {
            BarPhase::Recording => draw_status(hdc, dpi, state),
            BarPhase::Saving => {
                let lbl = if state.thai {
                    "กำลังบันทึก…"
                } else {
                    "Saving…"
                };
                let mut tr = RECT {
                    left: s(18),
                    top: 0,
                    right: w - s(8),
                    bottom: h,
                };
                draw_text(hdc, lbl, &mut tr, s(12), 600, TEXT_PRIMARY, "Segoe UI");
            }
            BarPhase::Countdown => {
                let lbl = if state.thai {
                    format!("เริ่มอัดใน {}…", state.countdown)
                } else {
                    format!("Recording in {}…", state.countdown)
                };
                let mut tr = RECT {
                    left: s(18),
                    top: 0,
                    right: s(190),
                    bottom: h,
                };
                draw_text(hdc, &lbl, &mut tr, s(12), 600, TEXT_PRIMARY, "Segoe UI");
            }
            BarPhase::Setup => {}
        }

        for (i, btn) in layout.buttons.iter().enumerate() {
            draw_button(hdc, dpi, btn, state.hover_idx == Some(i));
        }
    }
}

unsafe fn draw_status(hdc: HDC, dpi: u32, state: &BarViewState) {
    let s = |v: i32| scale_px(v, dpi);
    let dot_col = if state.paused {
        ACCENT_YELLOW
    } else {
        STOP_CRIMSON
    };
    let (slot_l, slot_r) = (s(TIMER_SLOT.0), s(TIMER_SLOT.1));
    let (dx, dy, sz) = (slot_l + s(4), s(17), s(6));
    let gif_long = state.format == RecordFormat::Gif && state.elapsed_ms >= GIF_WARN_MS;
    let text_col = if gif_long { WARN_CORAL } else { TEXT_PRIMARY };
    // SAFETY: live DC inside `paint_bar`.
    unsafe {
        fill_round(
            hdc,
            RECT {
                left: dx,
                top: dy,
                right: dx + sz,
                bottom: dy + sz,
            },
            dot_col,
            sz / 2,
        );
        let mut r = RECT {
            left: slot_l + s(12),
            top: 0,
            right: slot_r - s(4),
            bottom: s(40),
        };
        let text = timer_text(state);
        draw_text(hdc, &text, &mut r, s(12), 600, text_col, "Consolas");
    }
}

fn button_style(kind: BtnKind, hovered: bool) -> (Option<u32>, u32, bool, i32) {
    let hv = |idle| if hovered { BG_HOVER } else { idle };
    match kind {
        BtnKind::Target => (Some(hv(BG_TRACK)), TEXT_PRIMARY, false, 400),
        BtnKind::Segment { active: true } => (Some(BG_SEGMENT), TEXT_PRIMARY, false, 600),
        BtnKind::Segment { active: false } => {
            (hovered.then_some(BG_HOVER), TEXT_SECONDARY, false, 400)
        }
        BtnKind::Toggle { enabled: false, .. } => (None, TEXT_DISABLED, false, 400),
        BtnKind::Toggle {
            active: true,
            enabled: true,
        } => (Some(hv(BG_SEGMENT)), TEXT_PRIMARY, true, 400),
        BtnKind::Toggle {
            active: false,
            enabled: true,
        } => (hovered.then_some(BG_HOVER), TEXT_SECONDARY, false, 400),
        BtnKind::MicMute { muted: true, .. } => (Some(hv(BG_TRACK)), TEXT_MUTED, false, 400),
        BtnKind::MicMute { muted: false, .. } => (Some(hv(BG_SEGMENT)), TEXT_PRIMARY, false, 400),
        BtnKind::Primary => (
            Some(if hovered { ACCENT_HOVER } else { ACCENT_YELLOW }),
            TEXT_ON_ACCENT,
            false,
            600,
        ),
        BtnKind::Stop => (
            Some(if hovered { STOP_HOVER } else { STOP_CRIMSON }),
            0x00FF_FFFF,
            false,
            600,
        ),
        BtnKind::Ghost => (
            hovered.then_some(BG_HOVER),
            if hovered { TEXT_PRIMARY } else { TEXT_MUTED },
            false,
            400,
        ),
        BtnKind::ColorChip { .. } | BtnKind::MenuItem { .. } => (None, TEXT_PRIMARY, false, 400),
        BtnKind::Level { .. } => (None, TEXT_SECONDARY, false, 400),
        BtnKind::Discard { armed: true } => (Some(STOP_CRIMSON), 0x00FF_FFFF, false, 600),
        BtnKind::Discard { armed: false } => {
            (hovered.then_some(BG_HOVER), TEXT_SECONDARY, false, 400)
        }
        BtnKind::Blocked => (Some(BG_TRACK), WARN_CORAL, false, 600),
    }
}

unsafe fn draw_button(hdc: HDC, dpi: u32, btn: &BarButton, hovered: bool) {
    let s = |v: i32| scale_px(v, dpi);
    let r = btn.rect;
    // SAFETY: live DC inside `paint_bar`.
    unsafe {
        if let BtnKind::MenuItem { selected } = btn.kind {
            draw_menu_item(hdc, dpi, btn, selected, hovered);
            return;
        }
        if let BtnKind::ColorChip {
            color_idx,
            selected,
        } = btn.kind
        {
            let [cr, cg, cb, _] = INK_COLORS[color_idx % INK_COLORS.len()];
            let rgb = u32::from(cr) | (u32::from(cg) << 8) | (u32::from(cb) << 16);
            fill_round(hdc, r, rgb, s(3));
            if selected || hovered {
                let pad = s(2);
                let ring = RECT {
                    left: r.left - pad,
                    top: r.top - pad,
                    right: r.right + pad,
                    bottom: r.bottom + pad,
                };
                let col = if selected { TEXT_PRIMARY } else { TEXT_MUTED };
                stroke_round(hdc, ring, if selected { 2 } else { 1 }, col, s(4));
            }
            return;
        }
        let (fill, fg, underline, weight) = button_style(btn.kind, hovered);
        if let Some(col) = fill {
            fill_round(hdc, r, col, s(4));
        }
        if matches!(btn.kind, BtnKind::Target) {
            let col = if hovered { ACCENT_YELLOW } else { LINE_SUBTLE };
            stroke_round(hdc, r, 1, col, s(4));
        }
        if underline {
            let bar = RECT {
                left: r.left + s(6),
                top: r.bottom - s(2),
                right: r.right - s(6),
                bottom: r.bottom,
            };
            fill_solid(hdc, bar, ACCENT_YELLOW);
        }
        if let BtnKind::MicMute {
            muted: false,
            level_milli,
        }
        | BtnKind::Level { level_milli } = btn.kind
        {
            draw_level_meter(hdc, dpi, r, level_milli);
        }
        if let Some(icon) = btn.icon {
            if btn.label.is_empty() {
                draw_icon(hdc, r, dpi, icon, fg);
            } else {
                let icon_box = RECT {
                    left: r.left + s(3),
                    top: r.top,
                    right: r.left + s(25),
                    bottom: r.bottom,
                };
                draw_icon(hdc, icon_box, dpi, icon, fg);
                let mut tr = RECT {
                    left: r.left + s(24),
                    top: r.top,
                    right: r.right - s(4),
                    bottom: r.bottom,
                };
                draw_text(hdc, &btn.label, &mut tr, s(12), weight, fg, "Segoe UI");
            }
        } else {
            let mut tr = r;
            draw_text(hdc, &btn.label, &mut tr, s(12), weight, fg, "Segoe UI");
        }
    }
}

#[cfg(test)]
#[path = "bar_preview_tests.rs"]
mod tests;
