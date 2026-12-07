//! Direct2D drawing of the Mode Bar, its popup and the hint (`R6`, `R12`, `R17`).

use snaprkaps_core::bar::{BarIcon, BarItem, BarLayout, PopupItem};
use snaprkaps_core::{Point, Rect};
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::DirectWrite::*;

use crate::bar_icons;
pub use crate::bar_res::BarResources;
use crate::bar_res::Formats;
use crate::bar_shade::{RADIUS_BAR, RADIUS_CELL, RADIUS_PANEL};

/// `r` (virtual-desktop pixels) relative to `origin`, as Direct2D floats.
pub fn rel_f(r: Rect, origin: Point) -> D2D_RECT_F {
    let rel = r.relative_to(origin);
    D2D_RECT_F {
        left: rel.left as f32,
        top: rel.top as f32,
        right: rel.right as f32,
        bottom: rel.bottom as f32,
    }
}

pub fn rounded(rect: D2D_RECT_F, radius: f32) -> D2D1_ROUNDED_RECT {
    D2D1_ROUNDED_RECT {
        rect,
        radiusX: radius,
        radiusY: radius,
    }
}

/// A square of side `side` centred in `cell`, on whole pixels.
fn centred(cell: D2D_RECT_F, side: f32) -> D2D_RECT_F {
    let left = ((cell.left + cell.right - side) * 0.5).round();
    let top = ((cell.top + cell.bottom - side) * 0.5).round();
    D2D_RECT_F {
        left,
        top,
        right: left + side,
        bottom: top + side,
    }
}

unsafe fn text(
    dc: &ID2D1DeviceContext,
    s: &str,
    format: &IDWriteTextFormat,
    rect: &D2D_RECT_F,
    brush: &ID2D1SolidColorBrush,
) {
    let utf16: Vec<u16> = s.encode_utf16().collect();
    // SAFETY: drawing calls inside active BeginDraw/EndDraw on live `dc`.
    unsafe {
        dc.DrawText(
            &utf16,
            format,
            rect,
            brush,
            D2D1_DRAW_TEXT_OPTIONS_CLIP,
            DWRITE_MEASURING_MODE_NATURAL,
        );
    }
}

/// The bar, its open popup and, when nothing is being pointed at, the hint.
pub fn draw_bar(
    dc: &ID2D1DeviceContext,
    res: &mut BarResources,
    origin: Point,
    dpi: u32,
    layout: &BarLayout,
    hover: Option<Point>,
) {
    let scale = dpi.max(96) as f32 / 96.0;
    let formats = res.formats_for(dpi);
    let pointed = hover.is_some_and(|p| layout.items.iter().any(|(_, r)| r.contains(p)));

    // SAFETY: drawing calls inside active BeginDraw/EndDraw block on `dc`.
    unsafe {
        dc.SetAntialiasMode(D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
        let bar = rounded(rel_f(layout.bar_rect, origin), RADIUS_BAR * scale);
        crate::bar_shade::draw_shadow(dc, res, &bar, scale, 1.0);
        // The popup's shadow goes under the bar too, so it never darkens the buttons.
        if let Some(popup) = layout.popup_rect {
            let panel = rounded(rel_f(popup, origin), RADIUS_PANEL * scale);
            crate::bar_shade::draw_shadow(dc, res, &panel, scale, 1.6);
        }
        dc.FillRoundedRectangle(&bar, &res.bar_bg);
        dc.DrawRoundedRectangle(&bar, &res.bar_border, 1.0 * scale, None);

        for (i, (item, rect)) in layout.items.iter().enumerate() {
            let cell = rel_f(*rect, origin);
            if i > 0 && item.separator_before {
                let x = (cell.left - 5.0 * scale).round();
                let line = D2D_RECT_F {
                    left: x,
                    top: cell.top + 7.0 * scale,
                    right: x + scale.round(),
                    bottom: cell.bottom - 7.0 * scale,
                };
                dc.FillRectangle(&line, &res.divider);
            }
            let hovered = hover.is_some_and(|p| rect.contains(p));
            draw_button(dc, res, &formats, scale, item, cell, hovered);
        }

        if let Some(popup) = layout.popup_rect {
            let panel = rounded(rel_f(popup, origin), RADIUS_PANEL * scale);
            dc.FillRoundedRectangle(&panel, &res.bar_bg);
            dc.DrawRoundedRectangle(&panel, &res.bar_border, 1.0 * scale, None);
            for row in &layout.popup_items {
                let hovered = hover.is_some_and(|p| row.rect.contains(p));
                let cell = rel_f(row.rect, origin);
                draw_popup_row(dc, res, &formats, scale, row, cell, hovered);
            }
        } else if !pointed {
            if let (Some(hint), Some(room)) = (&layout.hint, layout.hint_rect) {
                let room = rel_f(room, origin);
                draw_hint(dc, res, &formats, scale, hint, room);
            }
        }
        dc.SetAntialiasMode(D2D1_ANTIALIAS_MODE_ALIASED);
    }
}

unsafe fn draw_hint(
    dc: &ID2D1DeviceContext,
    res: &BarResources,
    formats: &Formats,
    scale: f32,
    hint: &str,
    room: D2D_RECT_F,
) {
    let utf16: Vec<u16> = hint.encode_utf16().collect();
    let width = (res.measure(&utf16, &formats.label) + 20.0 * scale)
        .ceil()
        .min(room.right - room.left);
    let left = ((room.left + room.right - width) * 0.5).round();
    let pill = D2D_RECT_F {
        left,
        right: left + width,
        ..room
    };
    // SAFETY: drawing calls inside active BeginDraw/EndDraw on live `dc`.
    unsafe {
        dc.FillRoundedRectangle(&rounded(pill, RADIUS_CELL * scale), &res.bar_bg);
        text(dc, hint, &formats.label, &pill, &res.text_muted);
    }
}

unsafe fn draw_button(
    dc: &ID2D1DeviceContext,
    res: &BarResources,
    formats: &Formats,
    scale: f32,
    item: &BarItem,
    cell: D2D_RECT_F,
    hovered: bool,
) {
    // No plate until the button is selected or pointed at, so the bar stays quiet.
    let plate = if item.active {
        Some(&res.pill_active)
    } else if hovered {
        Some(&res.pill_hover)
    } else {
        None
    };
    // SAFETY: drawing calls inside active BeginDraw/EndDraw on live `dc`.
    unsafe {
        if let Some(fill) = plate {
            dc.FillRoundedRectangle(&rounded(cell, RADIUS_CELL * scale), fill);
        }
        let brush = if item.active {
            &res.text_on_accent
        } else {
            &res.text
        };
        if item.icon != BarIcon::App {
            bar_icons::draw(dc, brush, &formats.digit, cell, scale, item.icon);
            return;
        }
        let dst = centred(cell, (20.0 * scale).round());
        draw_app_icon(
            dc,
            res,
            formats,
            dst,
            item.monogram,
            item.exe_name.as_deref(),
        );
        if item.window_count > 1 {
            let w = 11.0 * scale;
            let badge = D2D_RECT_F {
                left: cell.right - w - scale,
                top: cell.bottom - w - scale,
                right: cell.right - scale,
                bottom: cell.bottom - scale,
            };
            dc.FillRoundedRectangle(&rounded(badge, 3.0 * scale), &res.ground);
            let count = item.window_count.min(99).to_string();
            text(dc, &count, &formats.digit, &badge, &res.text);
        }
    }
}

unsafe fn draw_popup_row(
    dc: &ID2D1DeviceContext,
    res: &BarResources,
    formats: &Formats,
    scale: f32,
    row: &PopupItem,
    cell: D2D_RECT_F,
    hovered: bool,
) {
    let icon = D2D_RECT_F {
        left: cell.left + 8.0 * scale,
        top: ((cell.top + cell.bottom) * 0.5 - 9.0 * scale).round(),
        right: cell.left + 26.0 * scale,
        bottom: ((cell.top + cell.bottom) * 0.5 + 9.0 * scale).round(),
    };
    // SAFETY: drawing calls inside active BeginDraw/EndDraw on live `dc`.
    unsafe {
        if hovered {
            dc.FillRoundedRectangle(&rounded(cell, 5.0 * scale), &res.pill_hover);
        }
        let brush = if hovered { &res.text } else { &res.text_muted };
        if row.icon == BarIcon::App {
            draw_app_icon(
                dc,
                res,
                formats,
                icon,
                row.monogram,
                row.exe_name.as_deref(),
            );
        } else {
            bar_icons::draw(dc, brush, &formats.digit, icon, scale, row.icon);
        }
        let label = D2D_RECT_F {
            left: icon.right + 8.0 * scale,
            top: cell.top,
            right: cell.right - 8.0 * scale,
            bottom: cell.bottom,
        };
        let full = match &row.sublabel {
            Some(sub) => format!("{} — {sub}", row.label),
            None => row.label.clone(),
        };
        text(dc, &full, &formats.left, &label, brush);
    }
}

/// The app's icon, or a circle with its first letter while the icon is still loading.
unsafe fn draw_app_icon(
    dc: &ID2D1DeviceContext,
    res: &BarResources,
    formats: &Formats,
    dst: D2D_RECT_F,
    monogram: Option<char>,
    exe_name: Option<&str>,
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
        let radius = (dst.right - dst.left) * 0.5;
        dc.FillRoundedRectangle(&rounded(dst, radius), &res.badge_bg);
        if let Some(ch) = monogram {
            text(dc, &ch.to_string(), &formats.center, &dst, &res.text_muted);
        }
    }
}
