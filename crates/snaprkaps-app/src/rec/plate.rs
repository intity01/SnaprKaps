//! One piece of live glass on the desktop: a window exactly as large as the glass, which takes
//! the mouse, and over it a click-through one that holds its shadow and the names of its
//! buttons.

use std::time::Instant;

use snaprkaps_core::glass::{SHADOW_ROOM, TIP_GAP, TIP_H};
use snaprkaps_core::Rect;
use snaprkaps_overlay::glass::{tip_width, Area, Shadow};
use snaprkaps_overlay::live::{Pane, Stage};
use windows_core::Result;

use super::motion::{Frame, Motion};
use super::paint::{self, Extras};
use super::sheet::Sheet;
use super::win::Win;

/// How far the width spring swings past its target, as a share of the way.
const OVERSHOOT: f32 = 0.17;

/// Next even number: an even window keeps its middle on a whole pixel.
pub(super) fn even(v: f32) -> i32 {
    let v = v.ceil() as i32;
    v + (v & 1)
}

/// Where a piece `w` wide may have its middle, as near to `middle` as `work` allows.
pub(super) fn clamp_middle(middle: i32, w: i32, work: Rect) -> i32 {
    let (from, to) = (work.left + w / 2, work.right - w / 2);
    middle.clamp(from, to.max(from))
}

pub struct Plate {
    pub win: Win,
    halo: Win,
    /// Glass and halo; gone while the graphics device is lost.
    panes: Option<(Pane, Pane)>,
    shadow: Shadow,
    pub sheet: Sheet,
    pub motion: Motion,
    pub scale: f32,
    /// Middle and top of the glass at rest, in desktop pixels.
    pub middle: i32,
    pub top: i32,
    /// 1 = no glass, 0 = as clear as the bar.
    solid: f32,
    /// Grows from its lower edge when it opens.
    pub above: bool,
    tips_below: bool,
    work: Rect,
    last: Option<Frame>,
    last_halo: Option<(f32, f32, Option<usize>)>,
    /// Drawings made so far.
    pub drawn: u32,
}

/// What a new [`Plate`] needs to know.
pub struct Spot {
    pub scale: f32,
    pub middle: i32,
    pub top: i32,
    pub work: Rect,
    /// A panel over the bar, as opposed to the bar.
    pub panel: bool,
    pub above: bool,
}

impl Plate {
    pub fn new(
        stage: &Stage,
        sheet: Sheet,
        spot: &Spot,
        solid: f32,
        animate: bool,
    ) -> Result<Self> {
        let scale = spot.scale;
        let w = even(sheet.w * scale);
        let middle = clamp_middle(spot.middle, w, spot.work);
        let now = Instant::now();
        let width = w as f32 / scale;
        let motion = Motion::new(&sheet, width, middle, spot.panel, animate, now);
        let mut plate = Self {
            win: Win::new(Rect::from_size(middle, spot.top, 2, 2), false)?,
            halo: Win::new(Rect::from_size(middle, spot.top, 2, 2), true)?,
            panes: None,
            shadow: Shadow::default(),
            sheet,
            motion,
            scale,
            middle,
            top: spot.top,
            solid,
            above: spot.above,
            tips_below: false,
            work: spot.work,
            last: None,
            last_halo: None,
            drawn: 0,
        };
        plate.dress(stage)?;
        plate.step(stage, &Extras::default(), now)?;
        plate.win.show();
        plate.halo.show();
        Ok(plate)
    }

    /// Makes the windows' content, or makes it anew after the graphics device was lost.
    pub fn dress(&mut self, stage: &Stage) -> Result<()> {
        // A window holds one target at a time: let go of the old ones first.
        self.panes = None;
        self.shadow = Shadow::default();
        let glass = stage.pane(self.win.0, self.glass_size(), self.solid < 1.0)?;
        if !glass.is_glass() {
            self.solid = 1.0;
        }
        let halo = stage.pane(self.halo.0, self.halo_size(stage), false)?;
        self.panes = Some((glass, halo));
        (self.last, self.last_halo) = (None, None);
        Ok(())
    }

    /// Nothing to draw on until [`Plate::dress`].
    pub fn undress(&mut self) {
        self.panes = None;
    }

    fn height(&self) -> i32 {
        (self.sheet.h * self.scale).round() as i32
    }

    fn glass_size(&self) -> (i32, i32) {
        let w = self.motion.width_target() * self.scale;
        (even(w.round()), self.height())
    }

    /// Room for the widest bar or name so far; it only grows, so nothing jumps.
    fn halo_size(&self, stage: &Stage) -> (i32, i32) {
        let names = self.sheet.parts.iter().filter(|p| !p.name.is_empty());
        let names = names.map(|p| tip_width(stage.kit(), &p.name, p.key) + 32.0);
        let w = names.fold(self.sheet.w + 2.0 * SHADOW_ROOM, f32::max);
        let had = self.panes.as_ref().map_or(0, |(_, halo)| halo.size().0);
        let h = self.sheet.h + 2.0 * SHADOW_ROOM;
        (even(w * self.scale).max(had), even(h * self.scale))
    }

    /// Shows another sheet, and moves to `middle` as far as the screen lets it. `step` as in
    /// [`Motion::change`].
    pub fn change(&mut self, stage: &Stage, sheet: Sheet, step: bool, now: Instant) -> Result<()> {
        let before = self.motion.frame(now).width;
        let w = even(sheet.w * self.scale);
        let width = w as f32 / self.scale;
        self.sheet = sheet;
        let middle = clamp_middle(self.middle, w, self.work);
        self.motion.change(&self.sheet, width, middle, step, now);
        (self.last, self.last_halo) = (None, None);
        let mut room = w;
        if !self.motion.settled(now) {
            let way = (width - before).abs() * OVERSHOOT;
            room = even((width.max(before) + way) * self.scale);
        }
        let (h, halo) = (self.height(), self.halo_size(stage));
        if let Some((glass, around)) = &mut self.panes {
            glass.resize((room, h))?;
            around.resize(halo)?;
        }
        Ok(())
    }

    /// Same glass on a screen with another scaling, or on a new device.
    pub fn rescale(&mut self, stage: &Stage, scale: f32) -> Result<()> {
        self.panes = None;
        self.scale = scale;
        let w = even(self.sheet.w * scale);
        self.middle = clamp_middle(self.middle, w, self.work);
        let now = Instant::now();
        self.motion
            .change(&self.sheet, w as f32 / scale, self.middle, false, now);
        self.motion.settle(self.middle);
        self.dress(stage)
    }

    /// The glass was dragged here.
    pub fn move_to(&mut self, middle: i32, top: i32, work: Rect) {
        (self.middle, self.top, self.work) = (middle, top, work);
        self.motion.settle(middle);
        self.last = None;
    }

    /// Draws what has changed since the last time, if anything.
    pub fn step(&mut self, stage: &Stage, extras: &Extras, now: Instant) -> Result<()> {
        let f = self.motion.frame(now);
        if self.last.as_ref() == Some(&f) {
            return Ok(());
        }
        let (full, scale) = (
            (self.motion.width_target() * self.scale).round(),
            self.scale,
        );
        let h = self.height();
        let Some((glass, halo)) = &mut self.panes else {
            return Ok(());
        };
        if self.motion.settled(now) && glass.size().0 != even(full) {
            glass.resize((even(full), h))?;
        }
        let (ww, hh) = glass.size();
        let top = self.top;
        let place = |w: i32, up: i32, h: i32| {
            Rect::from_size((f.middle - w as f32 / 2.0).round() as i32, top - up, w, h)
        };
        let (aw, ah) = halo.size();
        let up = (SHADOW_ROOM * scale).round() as i32;
        self.win.place(place(ww, 0, hh));
        self.halo.place(place(aw, up, ah));

        let edge = |w: i32| (w as f32 / scale - f.width) / 2.0;
        let whole = Area::new(edge(ww), 0.0, f.width, h as f32 / scale);
        let radius = self.sheet.radius;
        glass.shape(f.width * scale, h as f32, radius * scale)?;
        let (alpha, zoom) = f.open;
        let foot = if self.above { h as f32 } else { 0.0 };
        glass.appear(alpha, zoom, (ww as f32 / 2.0, foot))?;
        halo.appear(alpha, zoom, (aw as f32 / 2.0, up as f32 + foot))?;
        let (sheet, solid) = (&self.sheet, self.solid);
        glass.draw(stage, scale, |p| {
            p.plate(whole, radius, solid);
            let at = (f.rim.1 .0 + whole.x, f.rim.1 .1);
            p.rim_light(whole, radius, at, f.rim.0);
            p.clipped(whole, |p| {
                p.faded(f.words, |p| paint::sheet(p, sheet, whole.x, &f, extras));
            });
        })?;
        self.drawn += 1;

        let around = (f.width, f.tip, f.pointed.filter(|_| f.tip > 0.0));
        if self.last_halo != Some(around) {
            let up = up as f32 / scale;
            let at = Area::new(edge(aw), up, whole.w, whole.h);
            stage.cast(&mut self.shadow, &[(at, radius)], scale)?;
            let part = around.2.and_then(|i| sheet.parts.get(i));
            let tip = part.map(|part| {
                let w = tip_width(stage.kit(), &part.name, part.key);
                let left = f.middle - aw as f32 / 2.0;
                let side = |x: i32| (x as f32 - left) / scale;
                let from = side(self.work.left).max(0.0) + 8.0;
                let to = side(self.work.right).min(aw as f32 / scale) - 8.0 - w;
                let x = at.x + part.area.centre().0 - w / 2.0;
                let y = if self.tips_below {
                    at.y + at.h + TIP_GAP
                } else {
                    at.y - TIP_GAP - TIP_H
                };
                (Area::new(x.min(to).max(from), y, w, TIP_H), part)
            });
            let shadow = self.shadow.made();
            halo.draw(stage, scale, |p| {
                if let Some((bmp, area)) = shadow {
                    p.picture(bmp, area, true);
                }
                if let Some((area, part)) = tip {
                    p.faded(f.tip, |p| p.tip(area, &part.name, part.key));
                }
            })?;
            self.last_halo = Some(around);
        }
        self.last = Some(f);
        Ok(())
    }

    /// Names of buttons show under the glass instead of over it.
    pub fn name_below(&mut self, below: bool) {
        if below != self.tips_below {
            self.tips_below = below;
            (self.last, self.last_halo) = (None, None);
        }
    }

    /// Draw again even if nothing moved, for a new level or picture.
    pub fn touch(&mut self) {
        self.last = None;
    }

    /// A point of the window (pixels) on the sheet (logical pixels).
    pub fn at(&self, x: i32, y: i32, now: Instant) -> (f32, f32) {
        let ww = self.panes.as_ref().map_or(0, |(glass, _)| glass.size().0);
        let edge = (ww as f32 / self.scale - self.motion.frame(now).width) / 2.0;
        (x as f32 / self.scale - edge, y as f32 / self.scale)
    }

    /// The glass at rest, in desktop pixels.
    pub fn rect(&self) -> Rect {
        let (w, h) = self.glass_size();
        Rect::from_size(self.middle - w / 2, self.top, w, h)
    }

    pub fn raise(&self) {
        self.win.raise();
        self.halo.raise();
    }
}
