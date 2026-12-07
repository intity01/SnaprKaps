//! Weight for the Mode Bar: its drop shadow and the pressed look of a button.

use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;

use crate::bar_draw::rounded;
use crate::bar_res::BarResources;

/// How dark a pressed button gets, as the opacity of the ground colour laid over it.
const PRESSED_SHADE: f32 = 0.25;

/// Darkens a pressed bar button (`cell`, relative to the overlay) so a click is felt.
/// Call between `BeginDraw` and `EndDraw` on `dc`.
pub(crate) unsafe fn draw_pressed(
    dc: &ID2D1DeviceContext,
    res: &BarResources,
    cell: D2D_RECT_F,
    dpi: u32,
    opacity: f32,
) {
    let scale = dpi.max(96) as f32 / 96.0;
    // SAFETY: the caller guarantees an open drawing block; the brush lives in `res`.
    unsafe {
        let before = res.ground.GetOpacity();
        res.ground.SetOpacity(PRESSED_SHADE * opacity);
        dc.SetAntialiasMode(D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
        dc.FillRoundedRectangle(&rounded(cell, RADIUS_CELL * scale), &res.ground);
        dc.SetAntialiasMode(D2D1_ANTIALIAS_MODE_ALIASED);
        res.ground.SetOpacity(before);
    }
}

/// Corner radii, in pixels at 96 DPI: the bar, a panel that opens from it, a button or tooltip.
pub(crate) const RADIUS_BAR: f32 = 10.0;
pub(crate) const RADIUS_PANEL: f32 = 8.0;
pub(crate) const RADIUS_CELL: f32 = 6.0;

/// Space around the bar kept for its shadow, in pixels at 96 DPI.
pub(crate) const SHADOW_ROOM: f32 = 10.0;

/// A soft shadow under the bar (grow, drop, opacity per layer), so it sits on the screen with
/// some weight instead of floating flat. `depth` scales the darkness: a popup that opens from
/// the bar uses more, so it reads as lifted above it.
pub(crate) unsafe fn draw_shadow(
    dc: &ID2D1DeviceContext,
    res: &BarResources,
    bar: &D2D1_ROUNDED_RECT,
    s: f32,
    depth: f32,
) {
    // SAFETY: reading the shared brush's opacity, restored at the end.
    let before = unsafe { res.ground.GetOpacity() };
    for (grow, drop, alpha) in [(4.0, 6.0, 0.14), (2.0, 3.0, 0.22), (0.5, 1.5, 0.35)] {
        let r = &bar.rect;
        let layer = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: r.left - grow * s,
                top: r.top - grow * s + drop * s,
                right: r.right + grow * s,
                bottom: r.bottom + grow * s + drop * s,
            },
            radiusX: bar.radiusX + grow * s,
            radiusY: bar.radiusY + grow * s,
        };
        // SAFETY: the caller holds an open drawing block; the brush lives in `res`.
        unsafe {
            res.ground.SetOpacity((alpha * depth).min(1.0));
            dc.FillRoundedRectangle(&layer, &res.ground);
        }
    }
    // SAFETY: restoring the shared brush's opacity.
    unsafe { res.ground.SetOpacity(before) };
}
