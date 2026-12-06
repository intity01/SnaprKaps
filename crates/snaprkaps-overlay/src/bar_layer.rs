//! Puts the cached bar on screen each frame: idle fade, hover cross-fade and tooltip.

use std::time::Instant;

use snaprkaps_core::bar::{self, BarLayout};
use snaprkaps_core::{Point, Rect};
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::DirectWrite::DWRITE_MEASURING_MODE_NATURAL;

use crate::bar_anim::{progress, Tween, IDLE_OPACITY};
use crate::bar_draw::{rel_f, rounded, BarResources};

/// What to show this frame.
#[derive(Clone, Copy)]
pub struct BarView<'a> {
    pub layout: &'a BarLayout,
    pub dpi: u32,
    pub hover: Option<Point>,
    /// Fade the bar until the pointer is on it.
    pub dim_idle: bool,
    pub animate: bool,
}

/// The fade state carried from one frame to the next.
pub struct BarLayer {
    opacity: Tween,
    pointed: Option<usize>,
    pointed_since: Instant,
    /// The button pointed at before, and the bar as it looked then.
    before: Option<(Option<usize>, ID2D1Bitmap1, Rect)>,
    shown: Option<(ID2D1Bitmap1, Rect)>,
}

fn target_opacity(view: &BarView<'_>) -> f32 {
    let on_bar = view.hover.is_some_and(|p| bar::contains(view.layout, p));
    // An open popup keeps the bar solid, so its list stays readable.
    if view.dim_idle && !on_bar && view.layout.popup_rect.is_none() {
        IDLE_OPACITY
    } else {
        1.0
    }
}

/// Whether blitting the bar's picture puts a bar with buttons on the screen.
fn shows(layout: &BarLayout, surface: Rect, screen: Rect, opacity: f32) -> bool {
    !layout.items.is_empty() && opacity > 0.0 && surface.intersect(&screen).is_some()
}

fn pointed_button(view: &BarView<'_>) -> Option<usize> {
    let p = view.hover?;
    view.layout.items.iter().position(|(_, r)| r.contains(p))
}

impl BarLayer {
    /// Updates the fades for the frame about to be drawn. `layer` is `None` on the first frame,
    /// which is drawn at its final look.
    pub fn advance(
        layer: &mut Option<Self>,
        view: &BarView<'_>,
        bitmap: &ID2D1Bitmap1,
        surface: Rect,
        now: Instant,
    ) {
        let (target, pointed) = (target_opacity(view), pointed_button(view));
        match layer {
            None => {
                *layer = Some(Self {
                    opacity: Tween::settled(target, now),
                    pointed,
                    // Long ago, so a tooltip on the very first frame is already opaque.
                    pointed_since: now.checked_sub(crate::bar_anim::FADE).unwrap_or(now),
                    before: None,
                    shown: Some((bitmap.clone(), surface)),
                });
            }
            Some(l) => {
                l.opacity.retarget(target, now, view.animate);
                if pointed != l.pointed {
                    l.before = l.shown.take().map(|(b, s)| (l.pointed, b, s));
                    l.pointed = pointed;
                    l.pointed_since = now;
                }
                l.shown = Some((bitmap.clone(), surface));
            }
        }
    }

    pub fn running(&self, view: &BarView<'_>, now: Instant) -> bool {
        self.opacity.running(now, view.animate)
            || progress(self.pointed_since, now, view.animate) < 1.0
    }

    /// Blits the bar, then fades out what the pointer just left and fades in the tooltip.
    ///
    /// # Safety
    /// Must be called between `BeginDraw` and `EndDraw` on `dc`.
    pub unsafe fn draw(
        &self,
        dc: &ID2D1DeviceContext,
        res: &mut BarResources,
        view: &BarView<'_>,
        origin: Point,
        now: Instant,
        screen: Rect,
    ) -> bool {
        let Some((bitmap, surface)) = &self.shown else {
            return false;
        };
        let opacity = self.opacity.value(now, view.animate);
        let t = progress(self.pointed_since, now, view.animate);
        let dst = rel_f(*surface, origin);
        // SAFETY: the caller guarantees an open drawing block; all resources are alive.
        unsafe {
            dc.DrawBitmap(
                bitmap,
                Some(&dst),
                opacity,
                D2D1_INTERPOLATION_MODE_NEAREST_NEIGHBOR,
                None,
                None,
            );
            if t < 1.0 {
                self.draw_leaving(dc, view, origin, opacity * (1.0 - t));
            }
            if view.layout.popup_rect.is_none() {
                if let Some((item, rect)) = self.pointed.and_then(|i| view.layout.items.get(i)) {
                    draw_tooltip(dc, res, view, &item.label, *rect, origin, t);
                }
            }
        }
        shows(view.layout, *surface, screen, opacity)
    }

    /// Blits the last shown bar bitmap scaled by `fade` (`0.0..=1.0`) during overlay close.
    ///
    /// # Safety
    /// Must be called between `BeginDraw` and `EndDraw` on `dc`.
    pub unsafe fn draw_fade_out(
        &self,
        dc: &ID2D1DeviceContext,
        origin: Point,
        now: Instant,
        fade: f32,
    ) {
        let Some((bitmap, surface)) = &self.shown else {
            return;
        };
        let opacity = (self.opacity.value(now, true) * fade).clamp(0.0, 1.0);
        if opacity <= 0.0 {
            return;
        }
        let dst = rel_f(*surface, origin);
        // SAFETY: the caller guarantees an open drawing block; `bitmap` lives in `self.shown`.
        unsafe {
            dc.DrawBitmap(
                bitmap,
                Some(&dst),
                opacity,
                D2D1_INTERPOLATION_MODE_NEAREST_NEIGHBOR,
                None,
                None,
            );
        }
    }

    /// Lays the previous look of the two buttons that changed over the new one.
    unsafe fn draw_leaving(
        &self,
        dc: &ID2D1DeviceContext,
        view: &BarView<'_>,
        origin: Point,
        opacity: f32,
    ) {
        let Some((was, old, old_surface)) = &self.before else {
            return;
        };
        let Some((_, surface)) = &self.shown else {
            return;
        };
        // A different size means a different bar (popup opened, apps changed): just swap.
        if old_surface != surface {
            return;
        }
        for index in [*was, self.pointed].into_iter().flatten() {
            let Some((_, rect)) = view.layout.items.get(index) else {
                continue;
            };
            let src = rel_f(*rect, surface.top_left());
            let dst = rel_f(*rect, origin);
            // SAFETY: inside the caller's drawing block; both bitmaps are alive.
            unsafe {
                dc.DrawBitmap(
                    old,
                    Some(&dst),
                    opacity,
                    D2D1_INTERPOLATION_MODE_NEAREST_NEIGHBOR,
                    Some(&src),
                    None,
                );
            }
        }
    }
}

unsafe fn draw_tooltip(
    dc: &ID2D1DeviceContext,
    res: &mut BarResources,
    view: &BarView<'_>,
    label: &str,
    anchor: Rect,
    origin: Point,
    opacity: f32,
) {
    let formats = res.formats_for(view.dpi);
    let utf16: Vec<u16> = label.encode_utf16().collect();
    let width = res.measure(&utf16, &formats.label).ceil() as i32 + view.layout.px(18.0);
    let place = bar::place_label(view.layout, anchor, width, view.layout.px(24.0));
    let rect = rel_f(place, origin);
    let scale = view.dpi.max(96) as f32 / 96.0;
    let brushes = [&res.label_bg, &res.label_border, &res.text];
    // SAFETY: inside the caller's drawing block; brush opacity is restored before returning.
    unsafe {
        for brush in brushes {
            brush.SetOpacity(opacity);
        }
        dc.SetAntialiasMode(D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
        let panel = rounded(rect, 6.0 * scale);
        dc.FillRoundedRectangle(&panel, &res.label_bg);
        dc.DrawRoundedRectangle(&panel, &res.label_border, 1.0 * scale, None);
        dc.DrawText(
            &utf16,
            &formats.label,
            &rect,
            &res.text,
            D2D1_DRAW_TEXT_OPTIONS_CLIP,
            DWRITE_MEASURING_MODE_NATURAL,
        );
        dc.SetAntialiasMode(D2D1_ANTIALIAS_MODE_ALIASED);
        for brush in brushes {
            brush.SetOpacity(1.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bar_counts_only_when_it_can_be_seen() {
        let item = snaprkaps_core::bar::BarItem {
            id: 1,
            icon: snaprkaps_core::bar::BarIcon::Close,
            label: String::new(),
            monogram: None,
            exe_name: None,
            window_count: 0,
            active: false,
            separator_before: false,
            action: snaprkaps_core::bar::BarAction::Close,
        };
        let surface = Rect::from_size(100, 10, 200, 40);
        let screen = Rect::from_size(0, 0, 1920, 1080);
        let bar = BarLayout {
            items: vec![(item, surface)],
            ..Default::default()
        };
        assert!(shows(&bar, surface, screen, 1.0));
        assert!(
            !shows(&BarLayout::default(), surface, screen, 1.0),
            "no buttons"
        );
        assert!(!shows(&bar, surface, screen, 0.0), "fully transparent");
        let away = Rect::from_size(4000, 10, 200, 40);
        assert!(!shows(&bar, away, screen, 1.0), "off the screen");
    }
}
