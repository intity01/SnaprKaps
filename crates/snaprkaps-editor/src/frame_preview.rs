//! Frame previews, made by the same renderer as the real output. Setup and Settings use a
//! sample picture drawn here; the screen is never captured for it.

use std::sync::{Arc, Mutex};

use egui::{ColorImage, TextureHandle, TextureOptions};
use snaprkaps_annotate::frame::{FrameSettings, Framer};
use snaprkaps_annotate::Image;

const SAMPLE: (u32, u32) = (360, 220);
const SHOWN_WIDTH: f32 = 260.0;

/// A stand-in screenshot: a page with a title and three lines of "text".
fn sample() -> Image {
    const PAGE: [u8; 4] = [0xEA, 0xF1, 0xF4, 0xFF]; // B G R A
    const TITLE: [u8; 4] = [0x52, 0x48, 0x4A, 0xFF];
    const LINE: [u8; 4] = [0xAD, 0xB8, 0xBD, 0xFF];
    let (width, height) = SAMPLE;
    let data = (0..width * height)
        .flat_map(|i| match (i % width, i / width) {
            (25..=166, 22..=38) => TITLE,
            (25..=334, 53..=61 | 76..=84) | (25..=210, 99..=107) => LINE,
            _ => PAGE,
        })
        .collect();
    Image {
        width,
        height,
        data,
    }
}

/// `picture` averaged down until its width is at most about `pixels`, as an egui image.
pub fn shrunk(picture: &Image, pixels: u32) -> ColorImage {
    let factor = picture.width.div_ceil(pixels.max(1)).max(1);
    let factor = factor.min(picture.width).min(picture.height).max(1);
    let (width, height) = (picture.width / factor, picture.height / factor);
    let mut rgba = Vec::with_capacity(width as usize * height as usize * 4);
    for y in 0..height {
        for x in 0..width {
            let mut sum = [0u32; 3];
            for dy in 0..factor {
                for dx in 0..factor {
                    let p = picture.pixel(x * factor + dx, y * factor + dy);
                    for c in 0..3 {
                        sum[c] += u32::from(p[c]);
                    }
                }
            }
            let [b, g, r] = sum.map(|s| (s / (factor * factor)) as u8);
            rgba.extend_from_slice(&[r, g, b, 255]);
        }
    }
    ColorImage::from_rgba_unmultiplied([width as usize, height as usize], &rgba)
}

/// Shows a preview texture no wider than the space there is.
pub fn show_fitted(ui: &mut egui::Ui, texture: &TextureHandle) {
    let size = texture.size_vec2();
    let width = ui.available_width().clamp(1.0, SHOWN_WIDTH);
    let height = width * size.y / size.x.max(1.0);
    ui.add(egui::Image::new((texture.id(), egui::vec2(width, height))));
}

/// Shows a clickable preview texture framed with a quiet border that highlights on hover or while active.
pub fn show_fitted_clickable(
    ui: &mut egui::Ui,
    texture: &TextureHandle,
    active: bool,
) -> egui::Response {
    let size = texture.size_vec2();
    let width = ui.available_width().clamp(1.0, SHOWN_WIDTH);
    let height = width * size.y / size.x.max(1.0);
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::click());
    ui.painter().image(
        texture.id(),
        rect,
        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
        egui::Color32::WHITE,
    );
    let stroke = if active {
        egui::Stroke::new(1.5_f32, crate::tokens::ACCENT)
    } else if resp.hovered() {
        egui::Stroke::new(1.0_f32, crate::tokens::ACCENT)
    } else {
        egui::Stroke::new(1.0_f32, crate::tokens::LINE)
    };
    ui.painter()
        .rect_stroke(rect, 4.0, stroke, egui::StrokeKind::Outside);
    if rect.width() > 36.0 && rect.height() > 36.0 {
        let sz = egui::vec2(22.0, 22.0);
        let badge = egui::Rect::from_min_size(rect.right_bottom() - sz - egui::vec2(6.0, 6.0), sz);
        ui.painter().rect_filled(
            badge,
            4.0,
            egui::Color32::from_rgba_unmultiplied(24, 24, 27, 215),
        );
        let b_col = if active || resp.hovered() {
            crate::tokens::ACCENT
        } else {
            crate::tokens::LINE
        };
        ui.painter().rect_stroke(
            badge,
            4.0,
            egui::Stroke::new(1.0_f32, b_col),
            egui::StrokeKind::Inside,
        );
        if active {
            crate::icons::back(ui.painter(), badge, crate::tokens::ACCENT);
        } else {
            crate::icons::expand(ui.painter(), badge, crate::tokens::TEXT);
        }
    }
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

#[derive(Default)]
struct Cache {
    framer: Framer,
    shown: Option<(FrameSettings, TextureHandle)>,
}

/// Shows the sample picture in `style` (plain while the frame is off).
pub fn draw_frame_preview(ui: &mut egui::Ui, style: &FrameSettings) {
    if let Some(texture) = sample_texture(ui, style) {
        show_fitted(ui, &texture);
    }
}

/// The sample picture in `style`, rendered only when the style changes.
pub fn sample_texture(ui: &egui::Ui, style: &FrameSettings) -> Option<TextureHandle> {
    let id = egui::Id::new("snaprkaps-frame-sample");
    let cache: Arc<Mutex<Cache>> = ui
        .ctx()
        .data_mut(|d| d.get_temp_mut_or_default::<Arc<Mutex<Cache>>>(id).clone());
    let mut cache = cache.lock().ok()?;
    if cache.shown.as_ref().is_none_or(|(was, _)| was != style) {
        let sys_wp = crate::wallpaper::desktop_wallpaper_path();
        let picture = if style.enabled {
            cache
                .framer
                .apply_with_wallpaper(&sample(), style, sys_wp.as_deref())
                .0
        } else {
            sample()
        };
        let image = shrunk(&picture, SHOWN_WIDTH as u32 * 2);
        let texture = ui
            .ctx()
            .load_texture("frame-sample", image, TextureOptions::LINEAR);
        cache.shown = Some((style.clone(), texture));
    }
    cache.shown.as_ref().map(|(_, texture)| texture.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shrinking_averages_blocks_and_swaps_to_rgb() {
        let picture = Image::filled(100, 40, [10, 20, 30, 0]);
        let small = shrunk(&picture, 30);
        assert_eq!(small.size, [25, 10]);
        assert_eq!(small.pixels[0], egui::Color32::from_rgb(30, 20, 10));
        assert_eq!(shrunk(&picture, 1000).size, [100, 40]);
        assert_eq!(shrunk(&Image::filled(900, 2, [0; 4]), 100).size, [450, 1]);
    }
}
