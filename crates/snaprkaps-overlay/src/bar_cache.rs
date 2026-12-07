//! Two-slot offscreen bitmap cache and startup warmup for the Mode Bar.

use snaprkaps_core::bar::BarLayout;
use snaprkaps_core::{Point, Rect};
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::DirectWrite::DWRITE_MEASURING_MODE_NATURAL;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows_core::Result;

use crate::bar_draw::{self, BarResources};

const CLEAR: D2D1_COLOR_F = D2D1_COLOR_F {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 0.0,
};

const WARMUP_CHARS: &str =
    "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789 ·…(),พื้นที่หน้าต่างเต็มจอทุกลากเพื่อคลิกยกเลิกซ่อนแถบ";

struct CachedBar {
    dpi: u32,
    icons_gen: u64,
    has_apps: bool,
    hovered_pill: Option<usize>,
    hovered_popup: Option<usize>,
    layout: BarLayout,
    bitmap: ID2D1Bitmap1,
}

impl CachedBar {
    fn matches(
        &self,
        dpi: u32,
        icons_gen: u64,
        hovered_pill: Option<usize>,
        hovered_popup: Option<usize>,
        layout: &BarLayout,
    ) -> bool {
        self.dpi == dpi
            && self.hovered_pill == hovered_pill
            && self.hovered_popup == hovered_popup
            && (!self.has_apps || self.icons_gen == icons_gen)
            && layout_matches(&self.layout, layout)
    }
}

/// Caches the rendered Mode Bar in offscreen premultiplied bitmaps so frames blit cheaply.
#[derive(Default)]
pub struct BarCache {
    static_slot: Option<CachedBar>,
    dynamic_slot: Option<CachedBar>,
}

impl BarCache {
    /// Warms DirectWrite glyph atlases, D2D rounded-rect shaders, and the initial static bar.
    pub fn warm_up(
        &mut self,
        dc: &ID2D1DeviceContext,
        swap_target: &ID2D1Bitmap1,
        res: &mut BarResources,
        layout: &BarLayout,
        dpi: u32,
    ) -> Result<()> {
        let tmp = create_target_bitmap(dc, 256, 64)?;
        let formats = res.formats_for(dpi);
        let utf16: Vec<u16> = WARMUP_CHARS.encode_utf16().collect();
        let rect = D2D_RECT_F {
            left: 4.0,
            top: 4.0,
            right: 252.0,
            bottom: 60.0,
        };
        let rr = D2D1_ROUNDED_RECT {
            rect,
            radiusX: 8.0,
            radiusY: 8.0,
        };
        draw_to_offscreen(dc, swap_target, &tmp, |dc| {
            // SAFETY: drawing calls inside BeginDraw/EndDraw with live D2D resources.
            unsafe {
                dc.SetAntialiasMode(D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
                dc.FillRoundedRectangle(&rr, &res.bar_bg);
                dc.DrawRoundedRectangle(&rr, &res.bar_border, 1.0, None);
                dc.DrawText(
                    &utf16,
                    &formats.label,
                    &rect,
                    &res.text,
                    D2D1_DRAW_TEXT_OPTIONS_CLIP,
                    DWRITE_MEASURING_MODE_NATURAL,
                );
                dc.DrawText(
                    &utf16,
                    &formats.left,
                    &rect,
                    &res.text_muted,
                    D2D1_DRAW_TEXT_OPTIONS_CLIP,
                    DWRITE_MEASURING_MODE_NATURAL,
                );
                dc.SetAntialiasMode(D2D1_ANTIALIAS_MODE_ALIASED);
            }
        })?;
        let _ = self.ensure_cached(dc, swap_target, res, dpi, layout, None)?;
        Ok(())
    }

    /// Returns a matching cached Mode Bar bitmap and its virtual-desktop surface rect.
    pub fn ensure_cached(
        &mut self,
        dc: &ID2D1DeviceContext,
        swap_target: &ID2D1Bitmap1,
        res: &mut BarResources,
        dpi: u32,
        layout: &BarLayout,
        hover: Option<Point>,
    ) -> Result<(ID2D1Bitmap1, Rect)> {
        let (hovered_pill, hovered_popup) = hover_indices(layout, hover);
        let surf = surface_rect(layout, dpi);
        let slot = if is_static_bar(layout, hovered_pill) {
            &mut self.static_slot
        } else {
            &mut self.dynamic_slot
        };
        if let Some(c) = slot.as_ref() {
            if c.matches(dpi, res.icons_gen, hovered_pill, hovered_popup, layout) {
                return Ok((c.bitmap.clone(), surf));
            }
        }
        let bmp =
            create_target_bitmap(dc, surf.width().max(1) as u32, surf.height().max(1) as u32)?;
        draw_to_offscreen(dc, swap_target, &bmp, |dc| {
            bar_draw::draw_bar(dc, res, surf.top_left(), dpi, layout, hover);
        })?;
        *slot = Some(CachedBar {
            dpi,
            icons_gen: res.icons_gen,
            has_apps: layout.items.iter().any(|(it, _)| it.exe_name.is_some())
                || !layout.popup_items.is_empty(),
            hovered_pill,
            hovered_popup,
            layout: layout.clone(),
            bitmap: bmp.clone(),
        });
        Ok((bmp, surf))
    }
}

fn create_target_bitmap(dc: &ID2D1DeviceContext, width: u32, height: u32) -> Result<ID2D1Bitmap1> {
    let props = D2D1_BITMAP_PROPERTIES1 {
        pixelFormat: D2D1_PIXEL_FORMAT {
            format: DXGI_FORMAT_B8G8R8A8_UNORM,
            alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
        },
        dpiX: 96.0,
        dpiY: 96.0,
        bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET,
        colorContext: std::mem::ManuallyDrop::new(None),
    };
    // SAFETY: valid device context and descriptor; no initial pixel data.
    unsafe { dc.CreateBitmap(D2D_SIZE_U { width, height }, None, 0, &props) }
}

fn draw_to_offscreen(
    dc: &ID2D1DeviceContext,
    swap_target: &ID2D1Bitmap1,
    bmp: &ID2D1Bitmap1,
    body: impl FnOnce(&ID2D1DeviceContext),
) -> Result<()> {
    // SAFETY: target switching happens strictly outside BeginDraw/EndDraw and always restores.
    unsafe {
        dc.SetTarget(bmp);
        dc.BeginDraw();
        dc.Clear(Some(&CLEAR));
        body(dc);
        let end = dc.EndDraw(None, None);
        dc.SetTarget(swap_target);
        end
    }
}

pub fn surface_rect(layout: &BarLayout, dpi: u32) -> Rect {
    let mut u = layout.bar_rect;
    // The hint's room is included even while the hint is hidden, so the size stays the same.
    for p in [layout.popup_rect, layout.hint_rect].into_iter().flatten() {
        u = Rect::new(
            u.left.min(p.left),
            u.top.min(p.top),
            u.right.max(p.right),
            u.bottom.max(p.bottom),
        );
    }
    // Room for the bar's drop shadow (`bar_shade::draw_shadow`).
    let pad = (crate::bar_shade::SHADOW_ROOM * dpi.max(96) as f32 / 96.0).ceil() as i32;
    Rect::new(u.left - pad, u.top - pad, u.right + pad, u.bottom + pad)
}

pub fn hover_indices(layout: &BarLayout, hover: Option<Point>) -> (Option<usize>, Option<usize>) {
    let Some(p) = hover else {
        return (None, None);
    };
    let pill = layout.items.iter().position(|(_, r)| r.contains(p));
    let popup = layout.popup_items.iter().position(|pi| pi.rect.contains(p));
    (pill, popup)
}

/// The bar as a first frame draws it: nothing pointed at and no popup open.
pub fn is_static_bar(layout: &BarLayout, hovered_pill: Option<usize>) -> bool {
    hovered_pill.is_none() && layout.popup_rect.is_none()
}

pub fn layout_matches(a: &BarLayout, b: &BarLayout) -> bool {
    if a.bar_rect.width() != b.bar_rect.width()
        || a.bar_rect.height() != b.bar_rect.height()
        || a.items.len() != b.items.len()
        || a.popup_items.len() != b.popup_items.len()
    {
        return false;
    }
    let (ao, bo) = (a.bar_rect.top_left(), b.bar_rect.top_left());
    if a.popup_rect.map(|r| r.relative_to(ao)) != b.popup_rect.map(|r| r.relative_to(bo)) {
        return false;
    }
    let items_eq = a.items.iter().zip(&b.items).all(|((ia, ra), (ib, rb))| {
        ia.label == ib.label
            && ia.icon == ib.icon
            && ia.window_count == ib.window_count
            && ia.monogram == ib.monogram
            && ia.exe_name == ib.exe_name
            && ia.active == ib.active
            && ia.separator_before == ib.separator_before
            && ra.relative_to(ao) == rb.relative_to(bo)
    });
    items_eq
        && a.hint == b.hint
        && a.hint_rect.map(|r| r.relative_to(ao)) == b.hint_rect.map(|r| r.relative_to(bo))
        && a.popup_items.iter().zip(&b.popup_items).all(|(pa, pb)| {
            pa.label == pb.label
                && pa.icon == pb.icon
                && pa.sublabel == pb.sublabel
                && pa.monogram == pb.monogram
                && pa.exe_name == pb.exe_name
                && pa.rect.relative_to(ao) == pb.rect.relative_to(bo)
        })
}

#[cfg(test)]
#[path = "bar_cache_tests.rs"]
mod tests;
