//! The pixels of one glass plate: what is behind it, blurred and toned, then tint, rim and the
//! marks on it. All colours mix in gamma as in the mock-up; the renderer mixes in linear light,
//! so a plate is put together here and drawn as one picture.

use egui::{Color32, ColorImage, Pos2, Rect};
use snaprkaps_core::glass::{self, Rgba};

/// Side of one cell of the blurred picture, in points.
const CELL: f32 = 4.0;
/// Cells around the plate that still reach into it.
const PAD: usize = 12;

/// A shape pressed into or lying on the plate, in points from its top-left corner.
#[derive(Clone, Debug, PartialEq)]
pub enum Mark {
    /// White at this opacity.
    Light(Rect, f32),
    /// The light key under the chosen button.
    Thumb(Rect),
    /// The yellow key; `true` while pointed at.
    Key(Rect, bool),
    /// A separator around this point.
    Line(Pos2),
}

/// A picture read at a point of the screen, in pixels: red, green and blue from 0 to 1.
pub type Behind<'a> = &'a dyn Fn(f32, f32) -> [f32; 3];

/// What is behind a plate, small and blurred.
pub struct Blurred {
    across: usize,
    down: usize,
    cells: Vec<[f32; 3]>,
}

impl Blurred {
    /// Reads the picture behind `area` (screen pixels) at `ppp` pixels per point.
    pub fn new(area: Rect, ppp: f32, behind: Behind<'_>) -> Self {
        let side = CELL * ppp;
        let across = (area.width() / side).ceil() as usize + 2 * PAD + 1;
        let down = (area.height() / side).ceil() as usize + 2 * PAD + 1;
        let mut cells = Vec::with_capacity(across * down);
        for row in 0..down {
            for col in 0..across {
                let x = area.left() + (col as f32 - PAD as f32) * side;
                let y = area.top() + (row as f32 - PAD as f32) * side;
                let mut sum = [0.0; 3];
                for i in 0..9 {
                    let at = |n: usize| (n as f32 - 1.0) * side / 3.0;
                    let c = behind(x + at(i % 3), y + at(i / 3));
                    for (s, v) in sum.iter_mut().zip(c) {
                        *s += v / 9.0;
                    }
                }
                cells.push(sum);
            }
        }
        let mut this = Self {
            across,
            down,
            cells,
        };
        this.blur(1, across, down);
        this.blur(across, down, across);
        for c in &mut this.cells {
            *c = glass::tone(*c);
        }
        this
    }

    /// Blurs `lines` rows of `len` cells that are `step` apart.
    fn blur(&mut self, step: usize, len: usize, lines: usize) {
        let sigma = glass::BLUR / CELL;
        let weight = |d: usize| (-((d * d) as f32) / (2.0 * sigma * sigma)).exp();
        let weights: Vec<f32> = (0..=PAD).map(weight).collect();
        let total = weights[0] + 2.0 * weights[1..].iter().sum::<f32>();
        let next = if step == 1 { self.across } else { 1 };
        let mut line = vec![[0.0; 3]; len];
        for l in 0..lines {
            for (i, c) in line.iter_mut().enumerate() {
                *c = self.cells[l * next + i * step];
            }
            for i in 0..len {
                let mut sum = [0.0; 3];
                for (d, w) in weights.iter().enumerate() {
                    let (a, b) = (line[i.saturating_sub(d)], line[(i + d).min(len - 1)]);
                    let w = if d == 0 { w / 2.0 } else { *w };
                    for k in 0..3 {
                        sum[k] += (a[k] + b[k]) * w;
                    }
                }
                self.cells[l * next + i * step] = sum.map(|s| s / total);
            }
        }
    }

    /// The colour at `x`, `y` points from the plate's corner.
    fn at(&self, x: f32, y: f32) -> [f32; 3] {
        let (x, y) = (x / CELL + PAD as f32, y / CELL + PAD as f32);
        let (col, row) = (x as usize, y as usize);
        let (col, row) = (col.min(self.across - 2), row.min(self.down - 2));
        let (fx, fy) = (x - col as f32, y - row as f32);
        let i = row * self.across + col;
        let (a, b) = (self.cells[i], self.cells[i + 1]);
        let (c, d) = (self.cells[i + self.across], self.cells[i + self.across + 1]);
        std::array::from_fn(|k| {
            let top = a[k] + (b[k] - a[k]) * fx;
            let low = c[k] + (d[k] - c[k]) * fx;
            top + (low - top) * fy
        })
    }
}

/// Distance from `p` to the edge of a rounded box; negative inside.
fn edge(p: Pos2, r: Rect, radius: f32) -> f32 {
    let q = (p - r.center()).abs() - r.size() / 2.0 + egui::Vec2::splat(radius);
    let outside = q.max(egui::Vec2::ZERO).length();
    outside + q.x.max(q.y).min(0.0) - radius
}

struct Sheet {
    width: usize,
    height: usize,
    ppp: f32,
    pixels: Vec<[f32; 3]>,
}

impl Sheet {
    /// Paints `color(point)` over every pixel within `r`.
    fn paint(&mut self, r: Rect, color: impl Fn(Pos2) -> Rgba) {
        let low = |v: f32| (v * self.ppp).floor().max(0.0) as usize;
        let high = |v: f32, most: usize| ((v * self.ppp).ceil().max(0.0) as usize).min(most);
        for row in low(r.top())..high(r.bottom(), self.height) {
            for col in low(r.left())..high(r.right(), self.width) {
                let at = Pos2::new(col as f32 + 0.5, row as f32 + 0.5) / self.ppp;
                let [red, green, blue, a] = color(at);
                let under = &mut self.pixels[row * self.width + col];
                for (u, c) in under.iter_mut().zip([red, green, blue]) {
                    *u += (c - *u) * a;
                }
            }
        }
    }

    /// How much of the pixel at `p` the rounded box covers.
    fn cover(&self, p: Pos2, r: Rect, radius: f32) -> f32 {
        (0.5 - edge(p, r, radius) * self.ppp).clamp(0.0, 1.0)
    }

    fn mark(&mut self, mark: &Mark) {
        const WHITE: [f32; 3] = [1.0; 3];
        let with = |[r, g, b]: [f32; 3], a: f32| [r, g, b, a];
        let ppp = self.ppp;
        let cover = move |p: Pos2, r: Rect| {
            (0.5 - edge(p, r, r.height().min(r.width()) / 2.0) * ppp).clamp(0.0, 1.0)
        };
        let down = |r: Rect, y: f32| r.translate(egui::vec2(0.0, y));
        // A line of light inside the top edge, or of shade inside the bottom one.
        let inset = |p: Pos2, r: Rect, y: f32| cover(p, r) * (1.0 - cover(p, down(r, y)));
        let shadow = |p: Pos2, r: Rect, y: f32, blur: f32, a: f32| {
            let d = edge(p, down(r, y), r.height() / 2.0);
            [
                0.0,
                0.0,
                0.0,
                a * glass::falloff(d, blur / 2.0) * (1.0 - cover(p, r)),
            ]
        };
        match *mark {
            Mark::Light(r, a) => self.paint(r, |p| with(WHITE, a * cover(p, r))),
            Mark::Thumb(r) => {
                self.paint(r.expand(5.0), |p| shadow(p, r, 1.0, 3.0, 0.42));
                self.paint(r, |p| {
                    let t = (p.y - r.top()) / r.height();
                    with(WHITE, (0.27 - 0.13 * t) * cover(p, r))
                });
                self.paint(r, |p| with(WHITE, 0.38 * inset(p, r, 1.0)));
            }
            Mark::Key(r, hover) => {
                let (top, low) = if hover { glass::KEY_HOVER } else { glass::KEY };
                self.paint(r.expand(5.0), |p| shadow(p, r, 1.0, 2.0, 0.4));
                self.paint(r.expand(14.0), |p| shadow(p, r, 4.0, 10.0, 0.26));
                self.paint(r, |p| {
                    let t = (p.y - r.top()) / r.height();
                    let c = glass::mix(glass::rgba(top, 1.0), glass::rgba(low, 1.0), t);
                    [c[0], c[1], c[2], cover(p, r)]
                });
                self.paint(r, |p| with(WHITE, 0.7 * inset(p, r, 1.0)));
                let brown = [120.0 / 255.0, 74.0 / 255.0, 0.0];
                self.paint(r, |p| with(brown, 0.35 * inset(p, r, -1.0)));
            }
            Mark::Line(at) => {
                // On a whole pixel, so it stays one sharp line.
                let x = (at.x * ppp).floor() / ppp;
                let half = glass::SEPARATOR_H / 2.0;
                let min = Pos2::new(x, at.y - half);
                let r = Rect::from_min_size(min, egui::vec2(ppp.round() / ppp, 2.0 * half));
                self.paint(r, |p| {
                    let from_end = (half - (p.y - at.y).abs()) / (2.0 * half);
                    with(WHITE, 0.28 * (from_end / 0.25).clamp(0.0, 1.0))
                });
            }
        }
    }
}

/// The finished plate, `size` pixels large. Colours are not multiplied by the alpha: the
/// renderer does that. Without a `blurred` picture the plate has its solid fill.
pub fn plate(
    size: [usize; 2],
    ppp: f32,
    radius: f32,
    blurred: Option<&Blurred>,
    marks: &[Mark],
) -> ColorImage {
    let [width, height] = size;
    let (w, h) = (width as f32 / ppp, height as f32 / ppp);
    let stops = glass::plate_stops(h, if blurred.is_some() { 0.0 } else { 1.0 });
    let mut sheet = Sheet {
        width,
        height,
        ppp,
        pixels: Vec::with_capacity(width * height),
    };
    for row in 0..height {
        let y = (row as f32 + 0.5) / ppp;
        let t = y / h;
        let next = stops.partition_point(|s| s.0 < t).clamp(1, stops.len() - 1);
        let ((t0, a), (t1, b)) = (stops[next - 1], stops[next]);
        let tint = glass::mix(a, b, (t - t0) / (t1 - t0));
        for col in 0..width {
            let under = blurred.map_or([0.0; 3], |b| b.at((col as f32 + 0.5) / ppp, y));
            let mixed = std::array::from_fn(|k| under[k] + (tint[k] - under[k]) * tint[3]);
            sheet.pixels.push(mixed);
        }
    }
    for mark in marks {
        sheet.mark(mark);
    }
    let all = Rect::from_min_size(Pos2::ZERO, egui::vec2(w, h));
    let (from, to) = glass::gradient_line(w, h, 160.0);
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let mut image = ColorImage::new(size, Color32::TRANSPARENT);
    for (i, c) in sheet.pixels.iter().enumerate() {
        let p = Pos2::new((i % width) as f32 + 0.5, (i / width) as f32 + 0.5) / ppp;
        let d = edge(p, all, radius);
        let mut c = *c;
        // Only pixels near the edge can be in the rim or cut by the corner.
        let mut a = 1.0;
        if d > -2.0 {
            a = sheet.cover(p, all, radius);
            let t = ((p.x - from.0) * dx + (p.y - from.1) * dy) / (dx * dx + dy * dy);
            let rim = rim(t) * (0.5 + (d + 1.0) * ppp).clamp(0.0, 1.0);
            c = c.map(|v| v + (1.0 - v) * rim);
        }
        let [r, g, b] = c.map(|v| (v * 255.0).round() as u8);
        let a = (a * 255.0).round() as u8;
        image.pixels[i] = Color32::from_rgba_premultiplied(r, g, b, a);
    }
    image
}

/// How white the rim is at `t` along its light.
fn rim(t: f32) -> f32 {
    let next = glass::RIM.partition_point(|s| s.0 < t);
    let next = next.clamp(1, glass::RIM.len() - 1);
    let ((t0, a), (t1, b)) = (glass::RIM[next - 1], glass::RIM[next]);
    a[3] + (b[3] - a[3]) * ((t - t0) / (t1 - t0)).clamp(0.0, 1.0)
}

#[cfg(test)]
#[path = "deck_bake_tests.rs"]
mod tests;
