//! Draws the capture bar, its open list, its hint and its names with the shared glass kit.

use std::collections::HashMap;

use snaprkaps_capture::icons::AppIcon;
use snaprkaps_core::bar::{self, BarAction, BarIcon, BarItem, BarLayout};
use snaprkaps_core::glass::{self, BAR_RADIUS, MENU_RADIUS, SEPARATOR, TIP_H};
use snaprkaps_core::glass_icon::Icon;
use snaprkaps_core::{Cut, Point, Ratio, Rect};
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows_core::Result;

use crate::glass::{tip_width, Area, Backdrop, Kit, Painter, Shadow, Tone};
use crate::render_init::{bitmap_props, DIM_MAX_ALPHA};

#[path = "bar_list.rs"]
mod list;

/// What moves or lights up this frame.
pub struct Frame<'a> {
    pub hover: Option<Point>,
    /// Index of the button under the pointer.
    pub pointed: Option<usize>,
    /// Strength of the pointed button's name.
    pub tip: f32,
    /// Left edge of the light key, in logical pixels from the bar's left edge.
    pub thumb: f32,
    /// 0 = glass, 1 = closed.
    pub solid: f32,
    /// Light on the rim and the place it comes from.
    pub rim: (f32, Point),
    pub scale_of: &'a dyn Fn(usize) -> f32,
    /// Strength and size of the open list.
    pub menu: (f32, f32),
    pub opacity: f32,
}

pub struct BarLook {
    kit: Kit,
    icons: HashMap<String, ID2D1Bitmap1>,
    behind_bar: Backdrop,
    behind_menu: Backdrop,
    bar_shadow: Shadow,
    menu_shadow: Shadow,
}

fn scale(dpi: u32) -> f32 {
    dpi.max(96) as f32 / 96.0
}

/// Physical `r` in logical pixels from the bar's top left corner.
pub(super) fn area(r: Rect, layout: &BarLayout) -> Area {
    let s = scale(layout.dpi);
    let r = r.relative_to(layout.bar_rect.top_left());
    let px = |v: i32| v as f32 / s;
    Area::new(px(r.left), px(r.top), px(r.width()), px(r.height()))
}

/// Where the light key rests for this layout.
pub fn thumb_home(layout: &BarLayout) -> Option<f32> {
    let (_, r) = layout
        .items
        .iter()
        .find(|(it, _)| it.active && matches!(it.action, BarAction::SetMode(_)))?;
    Some(area(*r, layout).x)
}

impl BarLook {
    pub fn new(dc: &ID2D1DeviceContext) -> Result<Self> {
        Ok(Self {
            kit: Kit::new(dc)?,
            icons: HashMap::new(),
            behind_bar: Backdrop::default(),
            behind_menu: Backdrop::default(),
            bar_shadow: Shadow::default(),
            menu_shadow: Shadow::default(),
        })
    }

    pub fn has_icon(&self, exe_name: &str) -> bool {
        self.icons.contains_key(exe_name)
    }

    pub fn set_icons(&mut self, dc: &ID2D1DeviceContext, icons: &[AppIcon]) {
        if self.icons.len() + icons.len() > 64 {
            self.icons.clear();
        }
        let props = bitmap_props(D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_BITMAP_OPTIONS_NONE);
        for ic in icons {
            let (width, height) = (ic.width, ic.height);
            if self.icons.contains_key(&ic.exe_name)
                || ic.bgra.len() < (width * height * 4) as usize
            {
                continue;
            }
            let size = D2D_SIZE_U { width, height };
            let data = Some(ic.bgra.as_ptr().cast());
            // SAFETY: `ic.bgra` holds at least `width * height * 4` bytes, checked above.
            if let Ok(bmp) = unsafe { dc.CreateBitmap(size, data, width * 4, &props) } {
                self.icons.insert(ic.exe_name.clone(), bmp);
            }
        }
    }

    /// The frozen picture changed or went away.
    pub fn forget_picture(&mut self) {
        self.behind_bar.clear();
        self.behind_menu.clear();
    }

    /// Blurs the picture behind the bar and its list, and makes their shadows; cheap when
    /// nothing moved. Call outside `BeginDraw`. `origin` is the picture's top left corner.
    pub fn prepare(
        &mut self,
        dc: &ID2D1DeviceContext,
        picture: Option<&ID2D1Bitmap1>,
        layout: &BarLayout,
        origin: Point,
    ) -> Result<()> {
        let s = scale(layout.dpi);
        if let Some(picture) = picture {
            let part = layout.bar_rect.relative_to(origin);
            self.behind_bar
                .prepare(dc, picture, part, s, DIM_MAX_ALPHA)?;
            if let Some(menu) = layout.popup_rect {
                let part = menu.relative_to(origin);
                self.behind_menu
                    .prepare(dc, picture, part, s, DIM_MAX_ALPHA)?;
            }
        }
        self.bar_shadow
            .get(dc, &[(size_of(layout.bar_rect, s), BAR_RADIUS)], s)?;
        if let Some(menu) = layout.popup_rect {
            self.menu_shadow
                .get(dc, &[(size_of(menu, s), MENU_RADIUS)], s)?;
        }
        Ok(())
    }

    /// Call between `BeginDraw` and `EndDraw` on `dc`, after [`BarLook::prepare`].
    pub fn draw(&self, dc: &ID2D1DeviceContext, layout: &BarLayout, f: &Frame<'_>, origin: Point) {
        let at = layout.bar_rect.relative_to(origin);
        let at = (at.left as f32, at.top as f32);
        let p = Painter::new(dc, &self.kit, scale(layout.dpi), at);
        p.faded(f.opacity, |p| {
            self.bar(p, layout, f);
            if let Some(menu) = layout.popup_rect {
                let menu = area(menu, layout);
                let near = (
                    menu.centre().0,
                    if layout.bottom {
                        menu.y + menu.h
                    } else {
                        menu.y
                    },
                );
                p.zoomed(near, f.menu.1, |p| {
                    p.faded(f.menu.0, |p| self.menu(p, layout, menu, f));
                });
            } else if let Some((item, r)) = f.pointed.and_then(|i| layout.items.get(i)) {
                p.faded(f.tip, |p| self.name(p, layout, item, *r));
            } else if let (Some(hint), Some(room)) = (&layout.hint, layout.hint_rect) {
                let room = area(room, layout);
                let w = tip_width(&self.kit, hint, "").min(room.w);
                p.tip(room.middle(w, room.h), hint, "");
            }
        });
        p.end();
    }

    fn bar(&self, p: &Painter<'_>, layout: &BarLayout, f: &Frame<'_>) {
        let whole = area(layout.bar_rect, layout);
        if let Some((shadow, room)) = self.bar_shadow.made() {
            p.picture(shadow, room, true);
        }
        if f.solid < 1.0 {
            self.behind_bar.draw(p, whole, whole, BAR_RADIUS);
        }
        p.plate(whole, BAR_RADIUS, f.solid);
        if let Some(track) = layout.track() {
            let track = area(track, layout);
            p.track(track);
            p.thumb(Area::new(f.thumb, track.y, glass::CHOICE_W, track.h));
        }
        p.grip(area(layout.grip_rect, layout));
        for (i, (item, r)) in layout.items.iter().enumerate() {
            let cell = area(*r, layout);
            if item.separator_before && i > 0 {
                let x = cell.x - (SEPARATOR + glass::GAP) / 2.0;
                p.separator(x, whole.h / 2.0);
            }
            let hovered = f.pointed == Some(i);
            p.zoomed(cell.centre(), (f.scale_of)(i), |p| {
                self.button(p, item, cell, hovered);
            });
        }
        let light = f.rim.1;
        let s = scale(layout.dpi);
        let light = Point::new(
            light.x - layout.bar_rect.left,
            light.y - layout.bar_rect.top,
        );
        let light = (light.x as f32 / s, light.y as f32 / s);
        p.rim_light(whole, BAR_RADIUS, light, f.rim.0);
    }

    fn button(&self, p: &Painter<'_>, item: &BarItem, cell: Area, hovered: bool) {
        let choice = matches!(item.action, BarAction::SetMode(_));
        // Record and Copy text stay lit while the next drag records or reads text.
        let on = item.active && !choice;
        let tone = if on {
            Tone::On
        } else if choice && !item.active && !hovered {
            Tone::Other
        } else {
            Tone::Plain
        };
        p.button_plate(cell, tone, (hovered && !choice) || on);
        self.picture(
            p,
            item.icon,
            cell,
            tone,
            (item.exe_name.as_deref(), item.monogram),
        );
        if item.window_count > 1 {
            p.badge(cell, item.window_count);
        }
    }

    pub(super) fn picture(
        &self,
        p: &Painter<'_>,
        icon: BarIcon,
        cell: Area,
        tone: Tone,
        app: (Option<&str>, Option<char>),
    ) {
        let icon = match icon {
            BarIcon::App => {
                let bmp = app.0.and_then(|e| self.icons.get(e));
                let side = 28.0_f32.min(cell.w);
                return p.app(cell.middle(side, side), bmp, app.1);
            }
            BarIcon::Screen(n) => {
                p.screen_number(cell, n, tone.colour());
                Icon::Screen
            }
            BarIcon::Region => Icon::Region,
            BarIcon::Window => Icon::Window,
            BarIcon::Fullscreen => Icon::FullScreen,
            BarIcon::AllScreens => Icon::AllScreens,
            BarIcon::ScreenMenu => Icon::ScreenMenu,
            BarIcon::More => Icon::More,
            BarIcon::Close => Icon::Close,
            BarIcon::Record => Icon::Video,
            BarIcon::Ocr => Icon::Ocr,
            BarIcon::Shape(Cut::Rect) => Icon::Rect,
            BarIcon::Shape(Cut::Rounded) => Icon::Rounded,
            BarIcon::Shape(Cut::Ellipse) => Icon::Ellipse,
            BarIcon::Shape(Cut::Circle) => Icon::Circle,
            BarIcon::Ratio(Ratio::Free) => Icon::Ratio,
            BarIcon::Ratio(Ratio::Square) => return p.word(cell, "1:1", tone.colour()),
            BarIcon::Ratio(Ratio::Wide) => return p.word(cell, "16:9", tone.colour()),
        };
        p.icon(icon, cell, 20.0, tone.colour());
    }

    fn name(&self, p: &Painter<'_>, layout: &BarLayout, item: &BarItem, anchor: Rect) {
        let w = layout.px(tip_width(&self.kit, &item.label, &item.key));
        let place = bar::place_label(layout, anchor, w, layout.px(TIP_H));
        p.tip(area(place, layout), &item.label, &item.key);
    }
}

fn size_of(r: Rect, s: f32) -> Area {
    Area::new(0.0, 0.0, r.width() as f32 / s, r.height() as f32 / s)
}
