//! Viewfinder drawing (solid `2 DIP` warm white line + outer dark hairline, `3 DIP` `#FFC93C`
//! corner marks, and a top-left graphite dimension pill badge).

use snaprkaps_core::{a2, Cut, Rect};
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::DirectWrite::DWRITE_MEASURING_MODE_NATURAL;
use windows_core::Result;
use windows_numerics::Vector2;

use crate::labels::Labels;
use crate::render_init::LastSelection;
use crate::sel_anim::{format_badge, place_badge, RectF};

/// What to highlight on the overlay this frame.
#[derive(Clone, Copy, Debug)]
pub struct SelectionView<'a> {
    pub rect: Rect,
    pub dragging: bool,
    pub label: Option<&'a str>,
    /// A click would take the whole monitor (the pointer is over the desktop background).
    /// The dim stays on, so passing a gap between windows does not flash the screen bright.
    pub whole_screen: bool,
    /// The outline the region will be cut to.
    pub cut: Cut,
}

pub struct ViewfinderBrushes {
    pub halo: ID2D1SolidColorBrush,
    pub line: ID2D1SolidColorBrush,
    pub accent: ID2D1SolidColorBrush,
    pub pill_bg: ID2D1SolidColorBrush,
    pub pill_border: ID2D1SolidColorBrush,
    pub pill_text: ID2D1SolidColorBrush,
}

fn color_f([r, g, b]: a2::Rgb, a: f32) -> D2D1_COLOR_F {
    D2D1_COLOR_F {
        r: f32::from(r) / 255.0,
        g: f32::from(g) / 255.0,
        b: f32::from(b) / 255.0,
        a,
    }
}

impl ViewfinderBrushes {
    pub fn new(dc: &ID2D1DeviceContext) -> Result<Self> {
        // SAFETY: creating six solid-color brushes on our live Direct2D context.
        unsafe {
            Ok(Self {
                halo: dc.CreateSolidColorBrush(&color_f(a2::GROUND, 1.0), None)?,
                line: dc.CreateSolidColorBrush(&color_f(a2::TEXT, 1.0), None)?,
                accent: dc.CreateSolidColorBrush(&color_f(a2::ACCENT, 1.0), None)?,
                pill_bg: dc.CreateSolidColorBrush(&color_f(a2::RAISED, 1.0), None)?,
                pill_border: dc.CreateSolidColorBrush(&color_f(a2::LINE_STRONG, 1.0), None)?,
                pill_text: dc.CreateSolidColorBrush(&color_f(a2::TEXT, 1.0), None)?,
            })
        }
    }
}

/// Draws the anti-aliased viewfinder outline, subtle yellow corner L-brackets, and size pill.
///
/// # Safety
/// Must be called inside an open `BeginDraw` / `EndDraw` block on `dc`.
pub unsafe fn draw_viewfinder(
    dc: &ID2D1DeviceContext,
    labels: &mut Labels,
    brushes: &ViewfinderBrushes,
    sel: &LastSelection,
    screen: RectF,
    alpha: f32,
) {
    let rf = sel.rect;
    let (w, h) = (rf.width(), rf.height());
    if w < 2.0 || h < 2.0 || alpha <= 0.0 {
        return;
    }
    let scale = sel.dpi.max(96) as f32 / 96.0;
    let corner = if sel.dragging {
        0.0
    } else {
        (6.0 * scale).min(w * 0.25).min(h * 0.25)
    };
    let radius = match sel.cut {
        Cut::Rect => (corner, corner),
        cut => radii(cut, w, h),
    };
    let stroke_w = 2.0 * scale;
    let halo_w = 1.0 * scale;
    let frame = D2D_RECT_F {
        left: rf.left + stroke_w * 0.5,
        top: rf.top + stroke_w * 0.5,
        right: rf.right - stroke_w * 0.5,
        bottom: rf.bottom - stroke_w * 0.5,
    };
    let halo_rect = D2D_RECT_F {
        left: (rf.left - halo_w * 0.5).max(screen.left),
        top: (rf.top - halo_w * 0.5).max(screen.top),
        right: (rf.right + halo_w * 0.5).min(screen.right),
        bottom: (rf.bottom + halo_w * 0.5).min(screen.bottom),
    };
    let label = (!sel.label.is_empty()).then_some(sel.label.as_str());
    // SAFETY: live Direct2D draw calls inside caller's BeginDraw block.
    unsafe {
        dc.SetAntialiasMode(D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
        brushes.halo.SetOpacity(0.6 * alpha);
        brushes.line.SetOpacity(alpha);
        brushes.accent.SetOpacity(alpha);
        dc.DrawRoundedRectangle(&rounded(halo_rect, radius), &brushes.halo, halo_w, None);
        dc.DrawRoundedRectangle(&rounded(frame, radius), &brushes.line, stroke_w, None);
        // Around a cut shape they mark the rectangle it sits in.
        draw_corners(dc, &frame, corner, scale, w.min(h), &brushes.accent);
        // A whole screen needs no size badge: it would only sit in the screen corner.
        if sel.exact.width() > 0 && sel.exact.height() > 0 && !sel.whole_screen {
            draw_pill(
                dc,
                labels,
                brushes,
                sel,
                &format_badge(label, sel.exact.width(), sel.exact.height()),
                screen,
                alpha,
            );
        }
        dc.SetAntialiasMode(D2D1_ANTIALIAS_MODE_ALIASED);
    }
}

unsafe fn draw_corners(
    dc: &ID2D1DeviceContext,
    f: &D2D_RECT_F,
    radius: f32,
    scale: f32,
    min_side: f32,
    accent: &ID2D1SolidColorBrush,
) {
    let arm = (16.0 * scale).min(min_side * 0.25);
    let w = 3.0 * scale;
    let r = radius.min(arm);
    for (cx, cy, sx, sy) in [
        (f.left, f.top, 1.0_f32, 1.0_f32),
        (f.right, f.top, -1.0, 1.0),
        (f.right, f.bottom, -1.0, -1.0),
        (f.left, f.bottom, 1.0, -1.0),
    ] {
        let pt = |x, y| Vector2 { X: x, Y: y };
        let p0 = pt(cx + sx * r, cy);
        let p1 = pt(cx + sx * (r + arm), cy);
        let q0 = pt(cx, cy + sy * r);
        let q1 = pt(cx, cy + sy * (r + arm));
        // SAFETY: live Direct2D draw calls inside caller's BeginDraw block.
        unsafe {
            dc.DrawLine(p0, p1, accent, w, None);
            dc.DrawLine(q0, q1, accent, w, None);
            if r <= 0.5 {
                dc.DrawLine(
                    pt(cx, cy),
                    pt(cx + sx * 0.5, cy + sy * 0.5),
                    accent,
                    w,
                    None,
                );
            }
        }
    }
}

/// The corner radii that turn a `w` x `h` rounded rectangle into `cut`.
pub fn radii(cut: Cut, w: f32, h: f32) -> (f32, f32) {
    match cut {
        Cut::Rect => (0.0, 0.0),
        Cut::Rounded => {
            let r = Cut::corner_radius(w, h);
            (r, r)
        }
        Cut::Ellipse | Cut::Circle => (w / 2.0, h / 2.0),
    }
}

pub fn rounded(rect: D2D_RECT_F, (rx, ry): (f32, f32)) -> D2D1_ROUNDED_RECT {
    D2D1_ROUNDED_RECT {
        rect,
        radiusX: rx,
        radiusY: ry,
    }
}

unsafe fn draw_pill(
    dc: &ID2D1DeviceContext,
    labels: &mut Labels,
    brushes: &ViewfinderBrushes,
    sel: &LastSelection,
    text: &str,
    screen: RectF,
    alpha: f32,
) {
    let scale = sel.dpi.max(96) as f32 / 96.0;
    let Ok(format) = labels.format(sel.dpi) else {
        return;
    };
    let utf16: Vec<u16> = text.encode_utf16().collect();
    let pill_w = labels.measure(&utf16, &format).ceil() + 20.0 * scale;
    let rect = place_badge(sel.rect, pill_w, 24.0 * scale, scale, screen);
    let rr = rounded(rect, (6.0 * scale, 6.0 * scale));
    // SAFETY: live Direct2D draw calls inside caller's BeginDraw block.
    unsafe {
        brushes.pill_bg.SetOpacity(alpha);
        brushes.pill_border.SetOpacity(alpha);
        brushes.pill_text.SetOpacity(alpha);
        dc.FillRoundedRectangle(&rr, &brushes.pill_bg);
        dc.DrawRoundedRectangle(&rr, &brushes.pill_border, 1.0 * scale, None);
        dc.DrawText(
            &utf16,
            &format,
            &rect,
            &brushes.pill_text,
            D2D1_DRAW_TEXT_OPTIONS_CLIP,
            DWRITE_MEASURING_MODE_NATURAL,
        );
    }
}
