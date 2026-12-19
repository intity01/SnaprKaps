//! What the capture bar remembers from one frame to the next: the idle fade, the sliding key,
//! the press, the rim light and the names. Hover changes show at once, so the highlight never
//! trails the pointer.

use std::time::Instant;

use snaprkaps_core::bar::{self, BarLayout};
use snaprkaps_core::glass::{FADE_IN_MS, RIM_FADE_MS, THUMB_MS, TIP_FADE_MS};
use snaprkaps_core::{Point, Rect};
use windows::Win32::Graphics::Direct2D::ID2D1DeviceContext;

use crate::bar_anim::{tip_alpha, IDLE_OPACITY};
use crate::bar_look::{thumb_home, BarLook, Frame};
use crate::bar_press::Press;
use crate::glass::Tween;

/// What to show this frame.
#[derive(Clone, Copy)]
pub struct BarView<'a> {
    pub layout: &'a BarLayout,
    pub hover: Option<Point>,
    /// Fade the bar until the pointer is on it.
    pub dim_idle: bool,
    pub animate: bool,
    /// The mouse button is down on the bar: the pointed button shows a pressed look.
    pub pressed: bool,
}

pub struct BarLayer {
    opacity: Tween,
    /// 1 until the frozen picture is there to look through, or always when glass is off.
    solid: Tween,
    thumb: Tween,
    rim: Tween,
    rim_at: Point,
    menu_fade: Tween,
    menu_size: Tween,
    pointed: Option<usize>,
    pointed_since: Instant,
    /// The pointed button was clicked: no tooltip until the pointer moves to another button.
    clicked: bool,
    press: Press,
    animate: bool,
    /// The bar as last shown, for the fade-out on closing.
    last: BarLayout,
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

/// Whether this puts a bar with buttons on the screen.
fn shows(layout: &BarLayout, screen: Rect, opacity: f32) -> bool {
    !layout.items.is_empty() && opacity > 0.0 && layout.bar_rect.intersect(&screen).is_some()
}

fn pointed_button(view: &BarView<'_>) -> Option<usize> {
    let p = view.hover?;
    view.layout.items.iter().position(|(_, r)| r.contains(p))
}

impl BarLayer {
    /// The first frame is drawn at its final look.
    pub fn new(view: &BarView<'_>, solid: bool, now: Instant) -> Self {
        let on_bar = view.hover.filter(|p| view.layout.bar_rect.contains(*p));
        Self {
            opacity: Tween::ease(target_opacity(view), TIP_FADE_MS),
            solid: Tween::ease(f32::from(u8::from(solid)), TIP_FADE_MS),
            thumb: Tween::spring(thumb_home(view.layout).unwrap_or(0.0), THUMB_MS),
            rim: Tween::ease(f32::from(u8::from(on_bar.is_some())), RIM_FADE_MS),
            rim_at: on_bar.unwrap_or_default(),
            menu_fade: Tween::ease(1.0, TIP_FADE_MS),
            menu_size: Tween::spring(1.0, FADE_IN_MS),
            pointed: pointed_button(view),
            pointed_since: now,
            clicked: view.pressed,
            press: Press::default(),
            animate: view.animate,
            last: view.layout.clone(),
        }
    }

    /// Updates the fades for the frame about to be drawn.
    pub fn advance(&mut self, view: &BarView<'_>, solid: bool, now: Instant) {
        let animate = view.animate;
        self.animate = animate;
        self.opacity.go(target_opacity(view), now, animate);
        self.solid.go(f32::from(u8::from(solid)), now, animate);
        if let Some(x) = thumb_home(view.layout) {
            self.thumb.go(x, now, animate);
        }
        let on_bar = view.hover.filter(|p| view.layout.bar_rect.contains(*p));
        self.rim
            .go(f32::from(u8::from(on_bar.is_some())), now, animate);
        if let Some(p) = on_bar {
            self.rim_at = p;
        }
        if view.layout.popup_rect.is_some() && view.layout.popup_rect != self.last.popup_rect {
            self.menu_fade.jump(0.0);
            self.menu_fade.go(1.0, now, animate);
            self.menu_size.jump(0.96);
            self.menu_size.go(1.0, now, animate);
        }
        let pointed = pointed_button(view);
        if pointed != self.pointed {
            self.pointed = pointed;
            self.pointed_since = now;
            self.clicked = false;
        }
        self.clicked |= view.pressed;
        self.press.advance(view.pressed, pointed, now);
        if self.last != *view.layout {
            self.last.clone_from(view.layout);
        }
    }

    pub fn running(&self, now: Instant) -> bool {
        let fades = [
            &self.opacity,
            &self.solid,
            &self.thumb,
            &self.rim,
            &self.menu_fade,
            &self.menu_size,
        ];
        fades.iter().any(|t| t.running(now))
            || self.press.running(now, self.animate)
            || (self.pointed.is_some()
                && !self.clicked
                && tip_alpha(self.pointed_since, now, self.animate) < 1.0)
    }

    /// Draws the bar as last given to [`BarLayer::advance`], `fade` times as strong; returns
    /// whether a bar with buttons is on the screen. Call inside an open drawing block.
    pub fn draw(
        &self,
        dc: &ID2D1DeviceContext,
        look: &BarLook,
        hover: Option<Point>,
        origin: Point,
        now: Instant,
        (screen, fade): (Rect, f32),
    ) -> bool {
        let opacity = (self.opacity.value(now) * fade).clamp(0.0, 1.0);
        let tip = if self.clicked {
            0.0
        } else {
            tip_alpha(self.pointed_since, now, self.animate)
        };
        let frame = Frame {
            hover,
            pointed: self.pointed,
            tip,
            thumb: self.thumb.value(now),
            solid: self.solid.value(now),
            rim: (self.rim.value(now), self.rim_at),
            scale_of: &|i| self.press.scale(i, now, self.animate),
            menu: (self.menu_fade.value(now), self.menu_size.value(now)),
            opacity,
        };
        if opacity > 0.0 {
            look.draw(dc, &self.last, &frame, origin);
        }
        shows(&self.last, screen, opacity)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use snaprkaps_core::bar::{BarAction, BarIcon, BarItem};

    #[test]
    fn a_bar_counts_only_when_it_can_be_seen() {
        let item = BarItem {
            id: 1,
            icon: BarIcon::Close,
            label: String::new(),
            key: String::new(),
            monogram: None,
            exe_name: None,
            window_count: 0,
            active: false,
            separator_before: false,
            action: BarAction::Close,
        };
        let surface = Rect::from_size(100, 10, 200, 40);
        let screen = Rect::from_size(0, 0, 1920, 1080);
        let bar = BarLayout {
            bar_rect: surface,
            items: vec![(item, surface)],
            ..Default::default()
        };
        assert!(shows(&bar, screen, 1.0));
        let empty = BarLayout {
            bar_rect: surface,
            ..Default::default()
        };
        assert!(!shows(&empty, screen, 1.0), "no buttons");
        assert!(!shows(&bar, screen, 0.0), "fully transparent");
        let away = Rect::from_size(4000, 10, 200, 40);
        assert!(!shows(&bar, away, 1.0), "off the screen");
    }
}
