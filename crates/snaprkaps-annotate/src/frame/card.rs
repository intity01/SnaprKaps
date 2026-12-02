//! The card on top of the background: its soft shadow, rounded corners, window bar and the
//! picture itself.

use super::Layout;
use crate::image::Image;

/// How far the shadow reaches beyond the card, and how far below the card it falls.
const SPREAD: f32 = 40.0;
const DROP: f32 = 14.0;
/// Window bar colours, B G R.
const BAR: [u8; 3] = [0x30, 0x2B, 0x2B];
const DOTS: [[u8; 3]; 3] = [[0x57, 0x5F, 0xFF], [0x2E, 0xBC, 0xFE], [0x40, 0xC8, 0x28]];
const DOT_RADIUS: f32 = 6.0;

fn radius_for(at: &Layout, radius: u32) -> u32 {
    radius.min(at.card_width / 2).min(at.card_height / 2)
}

/// Signed distance from a point to a rounded rectangle (negative inside). The point and the
/// half size are relative to the rectangle's centre.
fn distance(x: f32, y: f32, half_w: f32, half_h: f32, radius: f32) -> f32 {
    let qx = x.abs() - (half_w - radius);
    let qy = y.abs() - (half_h - radius);
    let outside = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
    outside + qx.max(qy).min(0.0) - radius
}

/// Darkens the background around and below where the card will be.
pub fn shadow(out: &mut Image, at: &Layout, radius: u32, strength: f32) {
    if strength <= 0.0 {
        return;
    }
    let radius = radius_for(at, radius) as f32;
    let (half_w, half_h) = (at.card_width as f32 / 2.0, at.card_height as f32 / 2.0);
    let (cx, cy) = (at.card_x as f32 + half_w, at.card_y as f32 + half_h);
    let reach = (SPREAD + DROP) as u32;
    let top = at.card_y.saturating_sub(reach);
    let bottom = (at.card_y + at.card_height + reach).min(out.height);
    let left = at.card_x.saturating_sub(reach);
    let right = (at.card_x + at.card_width + reach).min(out.width);
    // Pixels well inside the card are covered by it later, so they are skipped.
    let inset = radius as u32 + 1;
    let hidden_x = at.card_x + inset..(at.card_x + at.card_width).saturating_sub(inset);
    let hidden_y = at.card_y + inset..(at.card_y + at.card_height).saturating_sub(inset);
    let stride = out.width as usize * 4;
    for y in top..bottom {
        let dy = y as f32 + 0.5 - cy - DROP;
        let row = &mut out.data[y as usize * stride..(y as usize + 1) * stride];
        let mut x = left;
        while x < right {
            if hidden_y.contains(&y) && hidden_x.contains(&x) {
                x = hidden_x.end;
                continue;
            }
            let d = distance(x as f32 + 0.5 - cx, dy, half_w, half_h, radius);
            // Full strength inside, fading out quadratically over twice the spread.
            let t = ((SPREAD - d) / (2.0 * SPREAD)).clamp(0.0, 1.0);
            if t > 0.0 {
                let keep = 256 - (strength.min(1.0) * t * t * 256.0) as u32;
                let px = &mut row[x as usize * 4..x as usize * 4 + 3];
                for channel in px {
                    *channel = ((u32::from(*channel) * keep) >> 8) as u8;
                }
            }
            x += 1;
        }
    }
}

/// Draws the window bar (if any) and the picture, with rounded, smoothed corners.
pub fn paint(out: &mut Image, at: &Layout, radius: u32, picture: &Image) {
    let radius = radius_for(at, radius);
    let stride = out.width as usize * 4;
    let width = at.card_width as usize * 4;
    let mut line = vec![255u8; width];
    for y in 0..at.card_height {
        if y < at.bar {
            bar_line(&mut line, y, at.bar);
        } else {
            let start = (y - at.bar) as usize * picture.width as usize * 4;
            line.copy_from_slice(&picture.data[start..start + width]);
            for px in line.chunks_exact_mut(4) {
                px[3] = 255;
            }
        }
        let start = (at.card_y + y) as usize * stride + at.card_x as usize * 4;
        let target = &mut out.data[start..start + width];
        if y >= radius && y < at.card_height - radius {
            target.copy_from_slice(&line);
            continue;
        }
        // A corner row: the ends blend into the background, the middle is copied.
        let edge = radius as usize * 4;
        target[edge..width - edge].copy_from_slice(&line[edge..width - edge]);
        let r = radius as f32;
        let from_edge = y.min(at.card_height - 1 - y) as f32 + 0.5;
        for x in 0..radius {
            let dx = r - (x as f32 + 0.5);
            let dy = r - from_edge;
            let coverage = (r + 0.5 - (dx * dx + dy * dy).sqrt()).clamp(0.0, 1.0);
            for column in [x, at.card_width - 1 - x] {
                let i = column as usize * 4;
                blend(&mut target[i..i + 3], &line[i..i + 3], coverage);
            }
        }
    }
}

fn blend(under: &mut [u8], over: &[u8], coverage: f32) {
    let a = (coverage * 256.0) as u32;
    for (u, &o) in under.iter_mut().zip(over) {
        *u = ((u32::from(o) * a + u32::from(*u) * (256 - a)) >> 8) as u8;
    }
}

/// One row of the window bar: three round dots on a dark strip.
fn bar_line(line: &mut [u8], y: u32, bar: u32) {
    for px in line.chunks_exact_mut(4) {
        px.copy_from_slice(&[BAR[0], BAR[1], BAR[2], 255]);
    }
    let dy = y as f32 + 0.5 - bar as f32 / 2.0;
    for (i, colour) in DOTS.iter().enumerate() {
        let centre = 16.0 + i as f32 * 20.0;
        let first = (centre - DOT_RADIUS - 1.0) as usize;
        let last = (centre + DOT_RADIUS + 1.0) as usize;
        for x in first..=last {
            let Some(px) = line.get_mut(x * 4..x * 4 + 3) else {
                break;
            };
            let dx = x as f32 + 0.5 - centre;
            let coverage = (DOT_RADIUS + 0.5 - (dx * dx + dy * dy).sqrt()).clamp(0.0, 1.0);
            blend(px, colour, coverage);
        }
    }
}
