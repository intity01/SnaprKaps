//! Quiet craft GDI rendering for the recording control bar (zero blinking, zero slop).

use snaprkaps_record::INK_COLORS;
use windows::Win32::Foundation::{COLORREF, RECT};
use windows::Win32::Graphics::Gdi::*;

use super::bar_gdi::*;
use super::bar_layout::{
    scale_px, timer_text, BarButton, BarLayout, BarPhase, BarViewState, BtnKind,
};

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
                draw_text(hdc, lbl, &mut tr, s(12), 700, TEXT_PRIMARY, "Segoe UI");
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
    let (dx, dy, sz) = (s(21), s(17), s(6));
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
            left: s(32),
            top: 0,
            right: s(138),
            bottom: s(40),
        };
        draw_text(
            hdc,
            &timer_text(state),
            &mut r,
            s(12),
            700,
            TEXT_PRIMARY,
            "Consolas",
        );
    }
}

fn button_style(kind: BtnKind, hovered: bool) -> (Option<u32>, u32, bool, i32) {
    let hv = |idle| if hovered { BG_HOVER } else { idle };
    match kind {
        BtnKind::Target => (Some(hv(BG_TRACK)), TEXT_PRIMARY, false, 400),
        BtnKind::Segment { active: true } => (Some(BG_SEGMENT), TEXT_PRIMARY, false, 700),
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
            700,
        ),
        BtnKind::Stop => (
            Some(if hovered { STOP_HOVER } else { STOP_CRIMSON }),
            0x00FF_FFFF,
            false,
            700,
        ),
        BtnKind::Ghost => (
            hovered.then_some(BG_HOVER),
            if hovered { TEXT_PRIMARY } else { TEXT_MUTED },
            false,
            400,
        ),
        BtnKind::ColorChip { .. } => (None, TEXT_PRIMARY, false, 400),
    }
}

unsafe fn stroke_round(hdc: HDC, r: RECT, width: i32, color: u32, radius: i32) {
    // SAFETY: draws rounded outline with temporary pen and cleans up GDI objects.
    unsafe {
        let pen = CreatePen(PS_SOLID, width, COLORREF(color));
        let (old_p, old_b) = (
            SelectObject(hdc, pen.into()),
            SelectObject(hdc, GetStockObject(NULL_BRUSH)),
        );
        let _ = RoundRect(hdc, r.left, r.top, r.right, r.bottom, radius, radius);
        SelectObject(hdc, old_b);
        SelectObject(hdc, old_p);
        let _ = DeleteObject(pen.into());
    }
}

unsafe fn draw_button(hdc: HDC, dpi: u32, btn: &BarButton, hovered: bool) {
    let s = |v: i32| scale_px(v, dpi);
    let r = btn.rect;
    // SAFETY: live DC inside `paint_bar`.
    unsafe {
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
        } = btn.kind
        {
            draw_mic_meter(hdc, dpi, r, level_milli);
        }
        let mut tr = r;
        draw_text(hdc, &btn.label, &mut tr, s(12), weight, fg, "Segoe UI");
    }
}

unsafe fn fill_solid(hdc: HDC, r: RECT, color: u32) {
    // SAFETY: creates, fills, and deletes solid GDI brush in one call.
    unsafe {
        let brush = CreateSolidBrush(COLORREF(color));
        FillRect(hdc, &r, brush);
        let _ = DeleteObject(brush.into());
    }
}

unsafe fn draw_mic_meter(hdc: HDC, dpi: u32, r: RECT, level_milli: u16) {
    let s = |v: i32| scale_px(v, dpi);
    let (left, right, top) = (r.left + s(6), r.right - s(6), r.bottom - s(2));
    let max_w = right - left;
    if max_w <= 0 {
        return;
    }
    // SAFETY: live DC inside `paint_bar`.
    unsafe {
        fill_solid(
            hdc,
            RECT {
                left,
                top,
                right,
                bottom: r.bottom,
            },
            LINE_SUBTLE,
        );
        if level_milli > 0 {
            let ratio = (f32::from(level_milli.min(1000)) / 1000.0).sqrt();
            let fill_w = ((max_w as f32 * ratio).round() as i32).clamp(s(2), max_w);
            fill_solid(
                hdc,
                RECT {
                    left,
                    top,
                    right: left + fill_w,
                    bottom: r.bottom,
                },
                ACCENT_YELLOW,
            );
        }
    }
}

#[cfg(test)]
#[path = "bar_preview_tests.rs"]
mod tests;
