//! Monitors and the virtual desktop they form, with per-monitor DPI.
//!
//! In a per-monitor-DPI-aware (v2) process every monitor rectangle is in physical pixels, and
//! Windows lays them out so they never overlap. The virtual desktop is their bounding box; it
//! can have holes where no monitor is (for example a portrait screen next to a landscape one).

use crate::geometry::{Point, Rect};

/// The DPI at 100 % scaling.
pub const BASE_DPI: u32 = 96;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Monitor {
    /// Monitor bounds in physical pixels, virtual-desktop coordinates.
    pub rect: Rect,
    /// Effective DPI (96 = 100 %, 144 = 150 %).
    pub dpi: u32,
    pub primary: bool,
}

impl Monitor {
    /// Scale factor relative to 100 %.
    pub fn scale(&self) -> f32 {
        self.dpi as f32 / BASE_DPI as f32
    }

    /// Size of `logical` device-independent pixels on this monitor, in physical pixels,
    /// rounded to the nearest pixel and never below one. Used to size borders and handles.
    pub fn px(&self, logical: f32) -> i32 {
        ((logical * self.scale()).round() as i32).max(1)
    }
}

/// The set of monitors at one moment. Build a new one whenever displays or DPI change.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Desktop {
    monitors: Vec<Monitor>,
    bounds: Rect,
}

impl Desktop {
    pub fn new(monitors: Vec<Monitor>) -> Self {
        let bounds = monitors
            .iter()
            .fold(Rect::default(), |acc, m| acc.union(&m.rect));
        Self { monitors, bounds }
    }

    pub fn monitors(&self) -> &[Monitor] {
        &self.monitors
    }

    /// Bounding box of all monitors (the virtual screen).
    pub fn bounds(&self) -> Rect {
        self.bounds
    }

    /// Top-left of the virtual screen. Canvas pixel (0,0) is this point.
    pub fn origin(&self) -> Point {
        self.bounds.top_left()
    }

    /// The monitor that contains `p`, if any.
    pub fn monitor_at(&self, p: Point) -> Option<&Monitor> {
        self.monitors.iter().find(|m| m.rect.contains(p))
    }

    /// The monitor that contains `p`, or the nearest one when `p` is in a hole or off-screen.
    pub fn nearest_monitor(&self, p: Point) -> Option<&Monitor> {
        self.monitor_at(p).or_else(|| {
            self.monitors.iter().min_by_key(|m| {
                let c = m.rect.clamp(p);
                let (dx, dy) = ((c.x - p.x) as i64, (c.y - p.y) as i64);
                dx * dx + dy * dy
            })
        })
    }

    /// Where each monitor lands on a canvas whose (0,0) is the virtual-screen origin.
    /// The capture code copies each monitor's image to these spots.
    pub fn canvas_placements(&self) -> Vec<(Monitor, Point)> {
        let o = self.origin();
        self.monitors
            .iter()
            .map(|m| (*m, Point::new(m.rect.left - o.x, m.rect.top - o.y)))
            .collect()
    }

    /// A selection in virtual-desktop coordinates, clipped to the virtual screen and moved into
    /// canvas coordinates. `None` when nothing of it is on screen.
    pub fn to_canvas(&self, selection: Rect) -> Option<Rect> {
        selection
            .intersect(&self.bounds)
            .map(|r| r.relative_to(self.origin()))
    }

    /// The parts of `selection` that each monitor shows, as (monitor index, piece) pairs.
    /// Pieces over holes between monitors are not returned.
    pub fn split(&self, selection: Rect) -> Vec<(usize, Rect)> {
        self.monitors
            .iter()
            .enumerate()
            .filter_map(|(i, m)| m.rect.intersect(&selection).map(|r| (i, r)))
            .collect()
    }
}

#[cfg(test)]
#[path = "monitor_tests.rs"]
mod tests;
