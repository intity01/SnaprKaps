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
        let bg = CreateSolidBrush(COLORREF(BG_SURFACE));
        FillRect(
            hdc,
            &RECT {
                left: 0,
                top: 0,
                right: w,
                bottom: h,
            },
            bg,
        );
        let _ = DeleteObject(bg.into());

        // Quiet 2-column vertical grip.
        let grip = CreateSolidBrush(COLORREF(0x004A_4343));
        for row in 0..3 {
            for col in 0..2 {
                let (gx, gy) = (s(8) + col * s(4), s(14) + row * s(5));
                FillRect(
                    hdc,
                    &RECT {
                        left: gx,
                        top: gy,
                        right: gx + s(2),
                        bottom: gy + s(2),
                    },
                    grip,
                );
            }
        }
        let _ = DeleteObject(grip.into());

        for &t in &layout.tracks {
            fill_round(hdc, t, BG_TRACK, s(6));
        }

        let div_brush = CreateSolidBrush(COLORREF(LINE_SUBTLE));
        for &dx in &layout.dividers {
            FillRect(
                hdc,
                &RECT {
                    left: dx,
                    top: s(12),
                    right: dx + 1,
                    bottom: s(28),
                },
                div_brush,
            );
        }
        if state.phase == BarPhase::Recording && state.draw_on {
            let y = s(40);
            FillRect(
                hdc,
                &RECT {
                    left: s(8),
                    top: y,
                    right: w - s(8),
                    bottom: y + 1,
                },
                div_brush,
            );
        }
        let _ = DeleteObject(div_brush.into());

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
            let col = u32::from(cr) | (u32::from(cg) << 8) | (u32::from(cb) << 16);
            fill_round(hdc, r, col, s(3));
            if selected || hovered {
                let ring_col = if selected { TEXT_PRIMARY } else { TEXT_MUTED };
                let ring = CreatePen(PS_SOLID, if selected { 2 } else { 1 }, COLORREF(ring_col));
                let old_p = SelectObject(hdc, ring.into());
                let old_b = SelectObject(hdc, GetStockObject(NULL_BRUSH));
                let _ = RoundRect(
                    hdc,
                    r.left - s(2),
                    r.top - s(2),
                    r.right + s(2),
                    r.bottom + s(2),
                    s(4),
                    s(4),
                );
                SelectObject(hdc, old_b);
                SelectObject(hdc, old_p);
                let _ = DeleteObject(ring.into());
            }
            return;
        }

        let (fill, fg, underline, weight) = match btn.kind {
            BtnKind::Target => (
                Some(if hovered { BG_HOVER } else { BG_TRACK }),
                TEXT_PRIMARY,
                false,
                400,
            ),
            BtnKind::Segment { active: true } => (Some(BG_SEGMENT), TEXT_PRIMARY, false, 700),
            BtnKind::Segment { active: false } => {
                (hovered.then_some(BG_HOVER), TEXT_SECONDARY, false, 400)
            }
            BtnKind::Toggle { enabled: false, .. } => (None, TEXT_DISABLED, false, 400),
            BtnKind::Toggle {
                active: true,
                enabled: true,
            } => (
                Some(if hovered { BG_HOVER } else { BG_SEGMENT }),
                TEXT_PRIMARY,
                true,
                400,
            ),
            BtnKind::Toggle {
                active: false,
                enabled: true,
            } => (hovered.then_some(BG_HOVER), TEXT_SECONDARY, false, 400),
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
        };
        if let Some(col) = fill {
            fill_round(hdc, r, col, s(4));
        }
        if matches!(btn.kind, BtnKind::Target) {
            let border_col = if hovered { ACCENT_YELLOW } else { LINE_SUBTLE };
            let pen = CreatePen(PS_SOLID, 1, COLORREF(border_col));
            let old_p = SelectObject(hdc, pen.into());
            let old_b = SelectObject(hdc, GetStockObject(NULL_BRUSH));
            let _ = RoundRect(hdc, r.left, r.top, r.right, r.bottom, s(4), s(4));
            SelectObject(hdc, old_b);
            SelectObject(hdc, old_p);
            let _ = DeleteObject(pen.into());
        }
        if underline {
            let line = CreateSolidBrush(COLORREF(ACCENT_YELLOW));
            FillRect(
                hdc,
                &RECT {
                    left: r.left + s(6),
                    top: r.bottom - s(2),
                    right: r.right - s(6),
                    bottom: r.bottom,
                },
                line,
            );
            let _ = DeleteObject(line.into());
        }
        let mut tr = r;
        draw_text(hdc, &btn.label, &mut tr, s(12), weight, fg, "Segoe UI");
    }
}

#[cfg(test)]
#[path = "bar_preview_tests.rs"]
mod tests;
