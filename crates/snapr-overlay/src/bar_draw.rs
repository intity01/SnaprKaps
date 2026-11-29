//! Direct2D + DirectWrite Mode Bar & popup drawing (`R6`, `R12`).

use snapr_core::bar::{BarItem, BarLayout, PopupItem};
use snapr_core::{Point, Rect};
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::DirectWrite::*;

pub use crate::bar_res::BarResources;

fn rrect(r: Rect, origin: Point, rad: f32) -> D2D1_ROUNDED_RECT {
    let rel = r.relative_to(origin);
    D2D1_ROUNDED_RECT {
        rect: D2D_RECT_F {
            left: rel.left as f32,
            top: rel.top as f32,
            right: rel.right as f32,
            bottom: rel.bottom as f32,
        },
        radiusX: rad,
        radiusY: rad,
    }
}

pub fn draw_bar(
    dc: &ID2D1DeviceContext,
    res: &mut BarResources,
    origin: Point,
    dpi: u32,
    layout: &BarLayout,
    hover: Option<Point>,
) {
    let scale = dpi.max(96) as f32 / 96.0;
    let (center_fmt, left_fmt) = res.formats_for(dpi);

    // SAFETY: drawing calls inside active BeginDraw/EndDraw block on `dc`.
    unsafe {
        dc.SetAntialiasMode(D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
        let bar_rr = rrect(layout.bar_rect, origin, 10.0 * scale);
        dc.FillRoundedRectangle(&bar_rr, &res.bar_bg);
        dc.DrawRoundedRectangle(&bar_rr, &res.bar_border, 1.0 * scale, None);

        for (i, (item, rect)) in layout.items.iter().enumerate() {
            if i > 0 && item.separator_before {
                let rel = rect.relative_to(origin);
                let sx = rel.left as f32 - 6.0 * scale;
                let sep = D2D_RECT_F {
                    left: sx,
                    top: rel.top as f32 + 4.0 * scale,
                    right: sx + 1.0 * scale,
                    bottom: rel.bottom as f32 - 4.0 * scale,
                };
                dc.FillRectangle(&sep, &res.divider);
            }
            let is_hover = hover.is_some_and(|p| rect.contains(p));
            draw_pill(
                dc,
                res,
                origin,
                scale,
                item,
                *rect,
                is_hover,
                &center_fmt,
                &left_fmt,
            );
        }

        if let Some(pop_r) = layout.popup_rect {
            let pop_rr = rrect(pop_r, origin, 8.0 * scale);
            dc.FillRoundedRectangle(&pop_rr, &res.bar_bg);
            dc.DrawRoundedRectangle(&pop_rr, &res.bar_border, 1.0 * scale, None);
            for pi in &layout.popup_items {
                let is_hover = hover.is_some_and(|p| pi.rect.contains(p));
                draw_popup_row(dc, res, origin, scale, pi, is_hover, &center_fmt, &left_fmt);
            }
        }
        dc.SetAntialiasMode(D2D1_ANTIALIAS_MODE_ALIASED);
    }
}

#[allow(clippy::too_many_arguments)]
unsafe fn draw_pill(
    dc: &ID2D1DeviceContext,
    res: &BarResources,
    origin: Point,
    scale: f32,
    item: &BarItem,
    rect: Rect,
    hovered: bool,
    center_fmt: &IDWriteTextFormat,
    left_fmt: &IDWriteTextFormat,
) {
    let fill = if item.active {
        &res.pill_active
    } else if hovered {
        &res.pill_hover
    } else {
        &res.pill_bg
    };
    let rr = rrect(rect, origin, 6.0 * scale);
    // SAFETY: drawing calls inside active BeginDraw/EndDraw on live `dc`.
    unsafe {
        dc.FillRoundedRectangle(&rr, fill);
        let text_brush = if item.active {
            &res.text_on_accent
        } else {
            &res.text
        };
        let rel = rect.relative_to(origin);
        let mut text_rect = D2D_RECT_F {
            left: rel.left as f32 + 6.0 * scale,
            top: rel.top as f32,
            right: rel.right as f32 - 6.0 * scale,
            bottom: rel.bottom as f32,
        };
        let fmt = if let Some(ch) = item.monogram {
            let icon_sz = 16.0 * scale;
            let icon_rect = D2D_RECT_F {
                left: rel.left as f32 + 6.0 * scale,
                top: rel.top as f32 + (rel.height() as f32 - icon_sz) * 0.5,
                right: rel.left as f32 + 6.0 * scale + icon_sz,
                bottom: rel.top as f32 + (rel.height() as f32 + icon_sz) * 0.5,
            };
            draw_icon_or_monogram(dc, res, icon_rect, ch, item.exe_name.as_deref(), center_fmt);
            text_rect.left = icon_rect.right + 5.0 * scale;
            left_fmt
        } else {
            center_fmt
        };
        let utf16: Vec<u16> = item.label.encode_utf16().collect();
        dc.DrawText(
            &utf16,
            fmt,
            &text_rect,
            text_brush,
            D2D1_DRAW_TEXT_OPTIONS_CLIP,
            DWRITE_MEASURING_MODE_NATURAL,
        );
    }
}

#[allow(clippy::too_many_arguments)]
unsafe fn draw_popup_row(
    dc: &ID2D1DeviceContext,
    res: &BarResources,
    origin: Point,
    scale: f32,
    pi: &PopupItem,
    hovered: bool,
    center_fmt: &IDWriteTextFormat,
    left_fmt: &IDWriteTextFormat,
) {
    let rr = rrect(pi.rect, origin, 5.0 * scale);
    let fill = if hovered {
        &res.pill_hover
    } else {
        &res.bar_bg
    };
    // SAFETY: drawing calls inside active BeginDraw/EndDraw on live `dc`.
    unsafe {
        dc.FillRoundedRectangle(&rr, fill);
        let rel = pi.rect.relative_to(origin);
        let icon_sz = 16.0 * scale;
        let icon_rect = D2D_RECT_F {
            left: rel.left as f32 + 8.0 * scale,
            top: rel.top as f32 + (rel.height() as f32 - icon_sz) * 0.5,
            right: rel.left as f32 + 8.0 * scale + icon_sz,
            bottom: rel.top as f32 + (rel.height() as f32 + icon_sz) * 0.5,
        };
        if let Some(ch) = pi.monogram {
            draw_icon_or_monogram(dc, res, icon_rect, ch, pi.exe_name.as_deref(), center_fmt);
        }
        let text_rect = D2D_RECT_F {
            left: icon_rect.right + 8.0 * scale,
            top: rel.top as f32,
            right: rel.right as f32 - 8.0 * scale,
            bottom: rel.bottom as f32,
        };
        let full = match &pi.sublabel {
            Some(sub) => format!("{} — {sub}", pi.label),
            None => pi.label.clone(),
        };
        let utf16: Vec<u16> = full.encode_utf16().collect();
        let brush = if hovered { &res.text } else { &res.text_muted };
        dc.DrawText(
            &utf16,
            left_fmt,
            &text_rect,
            brush,
            D2D1_DRAW_TEXT_OPTIONS_CLIP,
            DWRITE_MEASURING_MODE_NATURAL,
        );
    }
}

unsafe fn draw_icon_or_monogram(
    dc: &ID2D1DeviceContext,
    res: &BarResources,
    dst: D2D_RECT_F,
    ch: char,
    exe_name: Option<&str>,
    center_fmt: &IDWriteTextFormat,
) {
    // SAFETY: drawing calls inside active BeginDraw/EndDraw on live `dc`.
    unsafe {
        if let Some(bmp) = exe_name.and_then(|e| res.icons.get(e)) {
            dc.DrawBitmap(
                bmp,
                Some(&dst),
                1.0,
                D2D1_INTERPOLATION_MODE_LINEAR,
                None,
                None,
            );
            return;
        }
        let rad = (dst.right - dst.left) * 0.5;
        dc.FillRoundedRectangle(
            &D2D1_ROUNDED_RECT {
                rect: dst,
                radiusX: rad,
                radiusY: rad,
            },
            &res.badge_bg,
        );
        let u = [ch as u16];
        dc.DrawText(
            &u,
            center_fmt,
            &dst,
            &res.text_muted,
            D2D1_DRAW_TEXT_OPTIONS_CLIP,
            DWRITE_MEASURING_MODE_NATURAL,
        );
    }
}
