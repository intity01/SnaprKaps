//! Live recording annotations (Pen, Arrow, Rect, fading Laser) and frame compositing.

use tiny_skia::Pixmap;

#[path = "ink_draw.rs"]
mod draw;
use draw::{draw_laser, draw_shape, InkShape, LaserPoint, Pt};

/// Default recording pen colors (RGBA): Red, Bear Yellow, Green, Blue, White.
pub const INK_COLORS: [[u8; 4]; 5] = [
    [255, 59, 48, 255],
    [255, 201, 60, 255],
    [48, 209, 88, 255],
    [10, 132, 255, 255],
    [255, 255, 255, 255],
];

/// How long a laser trail stays visible before fading out completely.
pub const LASER_TTL_MS: u64 = 1200;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InkTool {
    #[default]
    Pen,
    Arrow,
    Rect,
    Laser,
}

#[derive(Default)]
pub struct InkBoard {
    strokes: Vec<InkShape>,
    active: Option<InkShape>,
    laser: Vec<Vec<LaserPoint>>,
    active_laser: Option<Vec<LaserPoint>>,
    version: u64,
}

impl InkBoard {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn version(&self) -> u64 {
        self.version
    }

    pub fn has_content(&self) -> bool {
        !self.strokes.is_empty()
            || self.active.is_some()
            || !self.laser.is_empty()
            || self.active_laser.is_some()
    }

    pub fn has_laser(&self) -> bool {
        !self.laser.is_empty() || self.active_laser.is_some()
    }

    pub fn begin_stroke(&mut self, tool: InkTool, color: [u8; 4], x: f32, y: f32, now_ms: u64) {
        let pt = Pt { x, y };
        match tool {
            InkTool::Pen => {
                self.active = Some(InkShape::Pen {
                    pts: vec![pt],
                    color,
                    width: 3.5,
                })
            }
            InkTool::Arrow => {
                self.active = Some(InkShape::Arrow {
                    start: pt,
                    end: pt,
                    color,
                    width: 3.5,
                })
            }
            InkTool::Rect => {
                self.active = Some(InkShape::Rect {
                    start: pt,
                    end: pt,
                    color,
                    width: 3.0,
                })
            }
            InkTool::Laser => self.active_laser = Some(vec![LaserPoint { x, y, t_ms: now_ms }]),
        }
        self.version = self.version.wrapping_add(1);
    }

    pub fn move_stroke(&mut self, x: f32, y: f32, now_ms: u64) {
        if let Some(trail) = &mut self.active_laser {
            if trail.last().is_none_or(|p| (p.x - x).hypot(p.y - y) >= 2.0) {
                trail.push(LaserPoint { x, y, t_ms: now_ms });
                self.version = self.version.wrapping_add(1);
            }
            return;
        }
        let Some(shape) = &mut self.active else {
            return;
        };
        match shape {
            InkShape::Pen { pts, .. } => {
                if pts.last().is_none_or(|p| (p.x - x).hypot(p.y - y) >= 1.5) {
                    pts.push(Pt { x, y });
                }
            }
            InkShape::Arrow { end, .. } | InkShape::Rect { end, .. } => *end = Pt { x, y },
        }
        self.version = self.version.wrapping_add(1);
    }

    pub fn end_stroke(&mut self) {
        if let Some(trail) = self.active_laser.take() {
            if !trail.is_empty() {
                self.laser.push(trail);
                self.version = self.version.wrapping_add(1);
            }
        }
        if let Some(shape) = self.active.take() {
            self.strokes.push(shape);
            self.version = self.version.wrapping_add(1);
        }
    }

    pub fn undo(&mut self) -> bool {
        if self.strokes.pop().is_some() {
            self.version = self.version.wrapping_add(1);
            true
        } else {
            false
        }
    }

    pub fn clear(&mut self) -> bool {
        if !self.has_content() {
            return false;
        }
        self.strokes.clear();
        self.active = None;
        self.laser.clear();
        self.active_laser = None;
        self.version = self.version.wrapping_add(1);
        true
    }

    pub fn prune_laser(&mut self, now_ms: u64) -> bool {
        let before = self.laser.len();
        for trail in &mut self.laser {
            trail.retain(|p| now_ms.saturating_sub(p.t_ms) < LASER_TTL_MS);
        }
        self.laser.retain(|t| !t.is_empty());
        if let Some(active) = &mut self.active_laser {
            if active.len() > 24 {
                active.retain(|p| now_ms.saturating_sub(p.t_ms) < LASER_TTL_MS);
            }
        }
        let changed = self.laser.len() != before || self.has_laser();
        if changed {
            self.version = self.version.wrapping_add(1);
        }
        changed
    }

    pub fn render_layer(&self, w: u32, h: u32, now_ms: u64) -> Option<Pixmap> {
        if w == 0 || h == 0 || !self.has_content() {
            return None;
        }
        let mut pm = Pixmap::new(w, h)?;
        for s in &self.strokes {
            draw_shape(&mut pm, s);
        }
        if let Some(s) = &self.active {
            draw_shape(&mut pm, s);
        }
        for trail in &self.laser {
            draw_laser(&mut pm, trail, now_ms);
        }
        if let Some(trail) = &self.active_laser {
            draw_laser(&mut pm, trail, now_ms);
        }
        Some(pm)
    }

    /// Premultiplied BGRA for `UpdateLayeredWindow`; `capture_input` sets alpha=1 on empty px.
    pub fn render_overlay_bgra(&self, w: u32, h: u32, now_ms: u64, capture_input: bool) -> Vec<u8> {
        let mut out = vec![0u8; w as usize * h as usize * 4];
        if capture_input {
            for px in out.chunks_exact_mut(4) {
                px[3] = 1;
            }
        }
        let Some(pm) = self.render_layer(w, h, now_ms) else {
            return out;
        };
        for (src, dst) in pm.data().chunks_exact(4).zip(out.chunks_exact_mut(4)) {
            let a = src[3];
            if a > 0 {
                dst[0] = src[2];
                dst[1] = src[1];
                dst[2] = src[0];
                dst[3] = a;
            }
        }
        out
    }

    /// Alpha-composites active annotations onto an opaque top-down BGRA recording frame.
    pub fn composite_onto_bgra(&self, dst_bgra: &mut [u8], w: u32, h: u32, now_ms: u64) {
        let Some(pm) = self.render_layer(w, h, now_ms) else {
            return;
        };
        for (src, dst) in pm.data().chunks_exact(4).zip(dst_bgra.chunks_exact_mut(4)) {
            let sa = src[3] as u16;
            if sa == 0 {
                continue;
            }
            if sa == 255 {
                dst[0] = src[2];
                dst[1] = src[1];
                dst[2] = src[0];
                continue;
            }
            let inv = 255 - sa;
            dst[0] = (src[2] as u16 + (dst[0] as u16 * inv) / 255).min(255) as u8;
            dst[1] = (src[1] as u16 + (dst[1] as u16 * inv) / 255).min(255) as u8;
            dst[2] = (src[0] as u16 + (dst[2] as u16 * inv) / 255).min(255) as u8;
        }
    }
}

#[cfg(test)]
#[path = "ink_tests.rs"]
mod tests;
