//! The outline a capture is cut to (rectangle, rounded, ellipse, circle) and the ratio its
//! sides are held to. Shared by the capture overlay and the picture editor.

/// The outline inside a picture's bounding rectangle.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Cut {
    #[default]
    Rect,
    Rounded,
    Ellipse,
    /// An ellipse whose sides are always held equal.
    Circle,
}

/// The ratio of width to height a selection is held to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Ratio {
    #[default]
    Free,
    Square,
    /// 16:9.
    Wide,
}

impl Cut {
    pub const ALL: [Cut; 4] = [Cut::Rect, Cut::Rounded, Cut::Ellipse, Cut::Circle];

    /// The next one in [`Cut::ALL`], round and round.
    pub fn next(self) -> Cut {
        let i = Self::ALL.iter().position(|c| *c == self).unwrap_or(0);
        Self::ALL[(i + 1) % Self::ALL.len()]
    }

    /// The ratio that applies when the user chose `chosen`: a circle is always square.
    pub fn ratio(self, chosen: Ratio) -> Ratio {
        match self {
            Cut::Circle => Ratio::Square,
            _ => chosen,
        }
    }

    /// Corner radius of [`Cut::Rounded`] on a `w` x `h` picture.
    pub fn corner_radius(w: f32, h: f32) -> f32 {
        let short = w.min(h);
        (short * 0.12).clamp(6.0, 48.0).min(short / 2.0)
    }

    /// How much of the pixel centred at `(x, y)` is inside the outline of a `w` x `h` picture:
    /// 0 outside, 1 inside, in between on the edge.
    pub fn coverage(self, x: f32, y: f32, w: f32, h: f32) -> f32 {
        let (half_w, half_h) = (w / 2.0, h / 2.0);
        let (dx, dy) = ((x - half_w).abs(), (y - half_h).abs());
        let distance = match self {
            Cut::Rect => return f32::from(dx <= half_w && dy <= half_h),
            Cut::Rounded => {
                let r = Self::corner_radius(w, h);
                let (qx, qy) = (dx - half_w + r, dy - half_h + r);
                qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - r
            }
            Cut::Ellipse | Cut::Circle => {
                let near = (dx / half_w).hypot(dy / half_h);
                let slope = (dx / (half_w * half_w)).hypot(dy / (half_h * half_h));
                if slope <= f32::EPSILON {
                    return 1.0;
                }
                near * (near - 1.0) / slope
            }
        };
        (0.5 - distance).clamp(0.0, 1.0)
    }

    /// Calls `each(x, y, coverage)` for every pixel of a `w` x `h` picture that is not wholly
    /// inside the outline. The outlines are symmetric, so each row is walked from both ends.
    pub fn for_each_outside(self, w: u32, h: u32, mut each: impl FnMut(u32, u32, f32)) {
        if self == Cut::Rect {
            return;
        }
        for y in 0..h {
            for x in 0..w.div_ceil(2) {
                let c = self.coverage(x as f32 + 0.5, y as f32 + 0.5, w as f32, h as f32);
                if c >= 1.0 {
                    break;
                }
                each(x, y, c);
                let mirrored = w - 1 - x;
                if mirrored != x {
                    each(mirrored, y, c);
                }
            }
        }
    }
}

impl Ratio {
    pub const ALL: [Ratio; 3] = [Ratio::Free, Ratio::Square, Ratio::Wide];

    /// The next one in [`Ratio::ALL`], round and round.
    pub fn next(self) -> Ratio {
        let i = Self::ALL.iter().position(|r| *r == self).unwrap_or(0);
        Self::ALL[(i + 1) % Self::ALL.len()]
    }

    /// Width over height, or `None` when the sides are free.
    pub fn value(self) -> Option<f32> {
        match self {
            Ratio::Free => None,
            Ratio::Square => Some(1.0),
            Ratio::Wide => Some(16.0 / 9.0),
        }
    }

    /// The size nearest to `w` x `h` that has this ratio, reaches the pointer on the longer
    /// side, and stays inside `room`.
    pub fn fit(self, w: f32, h: f32, room: (f32, f32)) -> (f32, f32) {
        let Some(r) = self.value() else {
            return (w.min(room.0), h.min(room.1));
        };
        let wide = w.max(h * r).min(room.0).min(room.1 * r).max(0.0);
        (wide, wide / r)
    }
}

#[cfg(test)]
#[path = "cut_tests.rs"]
mod tests;
