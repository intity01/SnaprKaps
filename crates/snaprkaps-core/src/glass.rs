//! The glass look of both bars (`docs/design/snapr-018/BUILD.md`): sizes in logical pixels,
//! colours, the light profile of a plate and the spring. Pure numbers; drawing is elsewhere.

use crate::a2::Rgb;

pub const BAR_H: f32 = 56.0;
pub const BAR_RADIUS: f32 = 28.0;
pub const PAD: f32 = 8.0;
pub const GAP: f32 = 4.0;
pub const BUTTON: f32 = 40.0;
pub const GRIP_W: f32 = 38.0;
/// Narrowest choice in a track.
pub const CHOICE_W: f32 = 46.0;
/// What a separator adds to the gap: its line and 6 px on each side, plus one more gap.
pub const SEPARATOR: f32 = 17.0;
pub const SEPARATOR_H: f32 = 22.0;
pub const MENU_W: f32 = 248.0;
pub const MENU_RADIUS: f32 = 20.0;
pub const MENU_ROW: f32 = 38.0;
pub const MENU_GAP: f32 = 12.0;
pub const TIP_H: f32 = 32.0;
pub const TIP_GAP: f32 = 10.0;
/// Blur of what is behind a frozen plate.
pub const BLUR: f32 = 16.0;
/// How far the shadow reaches past a plate.
pub const SHADOW_ROOM: f32 = 72.0;

pub const TEXT: Rgb = [0xF0, 0xED, 0xE6];
pub const TEXT_2: Rgb = [0xC9, 0xC6, 0xBF];
/// Small notes and the stopped clock. The mock-up's greys fall below 4.5 : 1 on glass over a
/// white page; this one stays above it.
pub const NOTE: Rgb = [0xDA, 0xD7, 0xD0];
/// A sound or microphone button that is off.
pub const OFF: Rgb = [0xB9, 0xB6, 0xB0];
pub const ACCENT: Rgb = [0xFF, 0xC9, 0x3C];
pub const INK: Rgb = [0x1A, 0x1A, 0x1C];
pub const LIVE: Rgb = [0xFF, 0x7A, 0x66];
pub const PAUSED: Rgb = [0x8D, 0x8A, 0x84];
pub const OK: Rgb = [0x6C, 0xD9, 0x9A];
/// The discard button while it asks "Discard?".
pub const ARMED: Rgb = [0x8F, 0x2F, 0x24];
pub const REC_DOT: Rgb = [0xCC, 0x33, 0x22];
pub const TIP_BG: Rgb = [0x13, 0x13, 0x16];
pub const TIP_LINE: Rgb = [0x3A, 0x3A, 0x41];
pub const KEY: (Rgb, Rgb) = ([0xFF, 0xD9, 0x64], [0xFF, 0xC2, 0x2B]);
pub const KEY_HOVER: (Rgb, Rgb) = ([0xFF, 0xE0, 0x7E], [0xFF, 0xCB, 0x45]);
pub const CAP: (Rgb, Rgb) = ([0x45, 0x44, 0x4B], [0x32, 0x31, 0x37]);
pub const SOLID: (Rgb, Rgb) = ([0x33, 0x32, 0x38], [0x23, 0x22, 0x27]);
const TINT: (Rgb, f32, Rgb, f32) = ([60, 57, 66], 0.5, [25, 24, 29], 0.62);

/// How much denser a menu is than a bar, so its yellow and grey rows read over a white page.
pub const MENU_SOLID: f32 = 0.4;
/// The dark of a track's groove.
pub const GROOVE: f32 = 0.26;

/// What the glass does to the picture behind it, besides blurring it.
pub const SATURATE: f32 = 1.7;
pub const BRIGHTNESS: f32 = 0.56;

/// A colour from 0 to 1 per part, not premultiplied.
pub type Rgba = [f32; 4];

pub fn rgba([r, g, b]: Rgb, a: f32) -> Rgba {
    [
        f32::from(r) / 255.0,
        f32::from(g) / 255.0,
        f32::from(b) / 255.0,
        a,
    ]
}

/// `top` painted over `under`.
pub fn over(top: Rgba, under: Rgba) -> Rgba {
    let a = top[3] + under[3] * (1.0 - top[3]);
    if a <= 0.0 {
        return [0.0; 4];
    }
    let mix = |i: usize| (top[i] * top[3] + under[i] * under[3] * (1.0 - top[3])) / a;
    [mix(0), mix(1), mix(2), a]
}

pub fn mix(a: Rgba, b: Rgba, t: f32) -> Rgba {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

/// How much of a blurred half-plane is left `d` px past its edge (`sigma` is the blur).
pub fn falloff(d: f32, sigma: f32) -> f32 {
    // Abramowitz-Stegun 7.1.26 for the error function; good to 1e-4, far below one shade.
    let x = d / (sigma.max(0.01) * std::f32::consts::SQRT_2);
    let t = 1.0 / (1.0 + 0.3275911 * x.abs());
    let poly =
        t * (0.2548296 + t * (-0.28449674 + t * (1.4214137 + t * (-1.4531521 + t * 1.0614054))));
    let tail = poly * (-x * x).exp() * 0.5;
    if x >= 0.0 {
        tail
    } else {
        1.0 - tail
    }
}

/// The fill of a plate of height `h` from top to bottom: its tint (or the solid colour), the
/// light caught inside the top edge and the shade inside the bottom edge, as one gradient so
/// the plate is painted once.
pub fn plate_stops(h: f32, solid: f32) -> Vec<(f32, Rgba)> {
    const N: usize = 28;
    let h = h.max(1.0);
    // Half of the stops go to the two edges, where the colour changes fastest.
    let at = |i: usize| {
        let t = i as f32 / N as f32;
        let edge = (20.0 / h).min(0.5);
        if t < 0.4 {
            t / 0.4 * edge
        } else if t > 0.6 {
            1.0 - (1.0 - t) / 0.4 * edge
        } else {
            edge + (t - 0.4) / 0.2 * (1.0 - 2.0 * edge)
        }
    };
    (0..=N)
        .map(|i| {
            let t = at(i);
            let y = t * h;
            let tint = mix(rgba(TINT.0, TINT.1), rgba(TINT.2, TINT.3), t);
            let full = mix(rgba(SOLID.0, 1.0), rgba(SOLID.1, 1.0), t);
            let base = mix(tint, full, solid);
            let shade = over([0.0, 0.0, 0.0, 0.5 * falloff(h - y, 8.0)], base);
            let light = [1.0, 1.0, 1.0, 0.2 * falloff(y, 7.0)];
            (t, over(light, shade))
        })
        .collect()
}

/// The rim: light comes from the top left. Fractions along a 160 degree CSS gradient line.
pub const RIM: [(f32, Rgba); 4] = [
    (0.0, [1.0, 1.0, 1.0, 0.72]),
    (0.28, [1.0, 1.0, 1.0, 0.2]),
    (0.58, [1.0, 1.0, 1.0, 0.07]),
    (1.0, [1.0, 1.0, 1.0, 0.34]),
];

/// Start and end of a CSS gradient line at `degrees` across a `w` x `h` box.
pub fn gradient_line(w: f32, h: f32, degrees: f32) -> ((f32, f32), (f32, f32)) {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let half = (w * sin.abs() + h * cos.abs()) * 0.5;
    let (dx, dy) = (sin * half, -cos * half);
    ((w / 2.0 - dx, h / 2.0 - dy), (w / 2.0 + dx, h / 2.0 + dy))
}

/// The picture behind the glass after blurring, as CSS `saturate() brightness()` does it.
pub fn tone([r, g, b]: [f32; 3]) -> [f32; 3] {
    let m = tone_matrix();
    std::array::from_fn(|i| (m[i][0] * r + m[i][1] * g + m[i][2] * b).clamp(0.0, 1.0))
}

/// Rows give red, green and blue of the result from red, green and blue of the picture.
pub fn tone_matrix() -> [[f32; 3]; 3] {
    let luma = [0.213, 0.715, 0.072];
    std::array::from_fn(|row| {
        std::array::from_fn(|col| {
            let own = if row == col { SATURATE } else { 0.0 };
            BRIGHTNESS * (luma[col] * (1.0 - SATURATE) + own)
        })
    })
}

/// WCAG contrast between two opaque colours.
pub fn contrast(a: [f32; 3], b: [f32; 3]) -> f32 {
    let lum = |c: [f32; 3]| {
        let lin = c.map(|v| {
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        });
        0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2]
    };
    let (la, lb) = (lum(a), lum(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// Width changes of a plate.
pub const MORPH_MS: u64 = 520;
/// The light key of a track.
pub const THUMB_MS: u64 = 500;
/// New controls come in after the plate started to move.
pub const FADE_IN_MS: u64 = 260;
pub const TIP_FADE_MS: u64 = 120;
pub const RIM_FADE_MS: u64 = 250;

/// The mock-up's `--spring`: progress at time `t`, both from 0 to 1. It swings past 1 and back.
pub fn spring(t: f32) -> f32 {
    const CURVE: [(f32, f32); 25] = [
        (0.0, 0.0),
        (0.0105, 0.009),
        (0.021, 0.035),
        (0.044, 0.141),
        (0.067, 0.281),
        (0.129, 0.723),
        (0.167, 0.938),
        (0.186, 1.017),
        (0.205, 1.077),
        (0.224, 1.121),
        (0.243, 1.149),
        (0.257, 1.159),
        (0.271, 1.163),
        (0.285, 1.161),
        (0.299, 1.154),
        (0.328, 1.129),
        (0.396, 1.051),
        (0.431, 1.017),
        (0.4705, 0.991),
        (0.51, 0.977),
        (0.538, 0.974),
        (0.571, 0.975),
        (0.698, 0.997),
        (0.838, 1.004),
        (1.0, 1.0),
    ];
    if t >= 1.0 {
        return 1.0;
    }
    let t = t.max(0.0);
    for pair in CURVE.windows(2) {
        let ((t0, v0), (t1, v1)) = (pair[0], pair[1]);
        if t <= t1 {
            return v0 + (v1 - v0) * (t - t0) / (t1 - t0);
        }
    }
    1.0
}

#[cfg(test)]
#[path = "glass_tests.rs"]
mod tests;
