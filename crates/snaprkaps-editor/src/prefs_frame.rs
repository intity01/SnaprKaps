//! Settings > Editor: the default frame beside a live picture of it, then the pens the editor
//! starts with.

use egui::{vec2, Color32, CornerRadius, Rect, RichText, Sense, Stroke, StrokeKind};
use snaprkaps_annotate::frame::{FrameBg, GRADIENT_PRESETS};
use snaprkaps_settings::{
    FrameAspect, FrameSettings, Settings, CORNER_RANGE, PADDING_RANGE, SHADOW_RANGE,
    WALLPAPER_BLUR_RANGE, WIDTH_RANGE,
};
use windows::Win32::Foundation::HWND;

use crate::frame_preview::sample_texture;
use crate::frame_swatches::{gradient_name, parse_hex, BgTab, STUDIO_SOLIDS};
use crate::prefs_pickers::{color, level, picture_button};
use crate::prefs_ui::rows::{beside_picture, check, heading, line, segmented, PICTURE_W};
use crate::{dialogs, fields, tokens, wallpaper};

const STAGE: egui::Vec2 = vec2(PICTURE_W, 214.0);
/// The tallest the picture gets on the stage, with the frame and without.
const FRAMED_H: f32 = 190.0;
const PLAIN_H: f32 = 150.0;

pub fn show_editor_tab(ui: &mut egui::Ui, hwnd: HWND, settings: &mut Settings) {
    let now = settings.frame.clone();
    beside_picture(
        ui,
        |ui| stage(ui, &now),
        |ui| frame_lines(ui, hwnd, &mut settings.frame),
    );
    ui.add_space(13.0);
    ui.spacing_mut().item_spacing = vec2(8.0, 0.0);
    heading(ui, "Drawing");
    ui.add_space(2.0);
    line(ui, "Line width", |ui| {
        fields::drawn(ui, "width");
        level(ui, &mut settings.width, WIDTH_RANGE, 0..=1, " px");
    });
    line(ui, "Colors", |ui| {
        fields::drawn(ui, "palette");
        ui.spacing_mut().item_spacing.x = 8.0;
        for rgba in &mut settings.palette {
            color(ui, rgba, vec2(26.0, 26.0));
        }
        let usual = Settings::default().palette;
        if settings.palette != usual && ui.button("Reset colors").clicked() {
            settings.palette = usual;
        }
    });
}

/// The sample picture in the frame as it is now, on a dark stage.
fn stage(ui: &mut egui::Ui, style: &FrameSettings) {
    let (r, _) = ui.allocate_exact_size(STAGE, Sense::hover());
    let round = CornerRadius::same(13);
    let edge = Stroke::new(1.0_f32, Color32::from_rgb(0x2B, 0x2B, 0x31));
    let ground = Color32::from_rgb(0x15, 0x15, 0x18);
    ui.painter().rect_filled(r, round, ground);
    if let Some(texture) = sample_texture(ui, style) {
        let (tallest, radius) = if style.enabled {
            (FRAMED_H, 8)
        } else {
            (PLAIN_H, 0)
        };
        let size = texture.size_vec2();
        let size = size * (STAGE.x / size.x).min(tallest / size.y);
        let at = Rect::from_center_size(r.center(), size);
        egui::Image::new((texture.id(), size))
            .corner_radius(CornerRadius::same(radius))
            .paint_at(ui, at);
    }
    ui.painter().rect_stroke(r, round, edge, StrokeKind::Inside);
}

/// The frame's controls; while the frame is off there is only the switch and what it does.
fn frame_lines(ui: &mut egui::Ui, hwnd: HWND, style: &mut FrameSettings) {
    line(ui, "Frame", |ui| {
        fields::drawn(ui, "frame.enabled");
        check(ui, &mut style.enabled, "Frame every capture");
    });
    if !style.enabled {
        line(ui, "", |ui| {
            let what = "Captures keep their own edges. Turn this on to add a background, \
                        corners and a shadow.";
            let what = RichText::new(what).size(13.0).color(tokens::MUTED);
            ui.add(egui::Label::new(what).wrap());
        });
        return;
    }
    line(ui, "Shape", |ui| {
        fields::drawn(ui, "frame.aspect");
        let choices = [
            (FrameAspect::Auto, "Auto"),
            (FrameAspect::Ratio16x9, "16:9"),
            (FrameAspect::Ratio4x3, "4:3"),
            (FrameAspect::Ratio1x1, "1:1"),
        ];
        segmented(ui, &mut style.aspect, &choices);
    });
    line(ui, "Background", |ui| {
        fields::drawn(ui, "frame.background");
        let kinds = [BgTab::Image, BgTab::Gradient, BgTab::Color, BgTab::Blur];
        let choices = kinds.map(|kind| (kind, kind.label(false)));
        let was = BgTab::from_bg(&style.background);
        let mut kind = was;
        segmented(ui, &mut kind, &choices);
        if kind != was {
            style.background = kind.first();
        }
    });
    line(ui, "", |ui| backgrounds(ui, hwnd, &mut style.background));
    if matches!(style.background, FrameBg::Wallpaper | FrameBg::Image(_)) {
        line(ui, "Blur", |ui| {
            fields::drawn(ui, "frame.wallpaper_blur");
            let blur = &mut style.wallpaper_blur;
            level(ui, blur, WALLPAPER_BLUR_RANGE, 0..=0, " px");
        });
    }
    line(ui, "Padding", |ui| {
        fields::drawn(ui, "frame.padding");
        level(ui, &mut style.padding, PADDING_RANGE, 0..=0, "");
    });
    line(ui, "Corners", |ui| {
        fields::drawn(ui, "frame.corner_radius");
        level(ui, &mut style.corner_radius, CORNER_RANGE, 0..=0, "");
    });
    line(ui, "Shadow", |ui| {
        fields::drawn(ui, "frame.shadow");
        level(ui, &mut style.shadow, SHADOW_RANGE, 2..=2, "");
    });
    line(ui, "", |ui| {
        fields::drawn(ui, "frame.window_bar");
        check(ui, &mut style.window_bar, "Window bar");
    });
}

/// The size of one of `count` swatches that share the rest of the row.
fn swatch(ui: &mut egui::Ui, count: usize) -> egui::Vec2 {
    let gap = if count > 4 { 6.0 } else { 8.0 };
    ui.spacing_mut().item_spacing.x = gap;
    let room = ui.available_width() - 2.0 - gap * (count as f32 - 1.0);
    vec2((room / count as f32).floor().clamp(16.0, 38.0), 26.0)
}

/// The backgrounds of the chosen kind.
pub fn backgrounds(ui: &mut egui::Ui, hwnd: HWND, bg: &mut FrameBg) {
    match BgTab::from_bg(bg) {
        BgTab::Image => {
            let size = swatch(ui, 2);
            let wallpaper = wallpaper::wallpaper_thumbnail(ui.ctx());
            let chosen = matches!(bg, FrameBg::Wallpaper);
            let picture = wallpaper.as_ref().map(egui::TextureHandle::id);
            let colors = [parse_hex("#2A303D"), parse_hex("#14171E")];
            if picture_button(ui, size, chosen, colors, picture, "Desktop wallpaper").clicked() {
                *bg = FrameBg::Wallpaper;
            }
            let (chosen, name) = match bg {
                FrameBg::Image(path) => {
                    let name = path.file_name().unwrap_or(path.as_os_str());
                    (true, name.to_string_lossy().into_owned())
                }
                _ => (false, String::new()),
            };
            if ui.button("Choose image").clicked() {
                if let Some(path) = dialogs::pick_image(hwnd, "Choose a background image") {
                    *bg = FrameBg::Image(path);
                }
            }
            if chosen {
                let shown = RichText::new(&name).size(13.0).color(tokens::TEXT_2);
                ui.add(egui::Label::new(shown).truncate())
                    .on_hover_text(name);
            }
        }
        BgTab::Gradient => {
            let size = swatch(ui, GRADIENT_PRESETS.len());
            for &(id, from, to) in GRADIENT_PRESETS {
                let chosen = matches!(bg, FrameBg::Gradient(now) if now == id);
                let (colors, name) = ([parse_hex(from), parse_hex(to)], gradient_name(id, false));
                if picture_button(ui, size, chosen, colors, None, name).clicked() {
                    *bg = FrameBg::Gradient(id.into());
                }
            }
        }
        BgTab::Color => {
            let size = swatch(ui, STUDIO_SOLIDS.len() + 1);
            for rgba in STUDIO_SOLIDS {
                let [r, g, b, _] = rgba;
                let (chosen, fill) = (*bg == FrameBg::Solid(rgba), Color32::from_rgb(r, g, b));
                let name = format!("#{r:02X}{g:02X}{b:02X}");
                if picture_button(ui, size, chosen, [fill; 2], None, &name).clicked() {
                    *bg = FrameBg::Solid(rgba);
                }
            }
            if let FrameBg::Solid(rgba) = bg {
                color(ui, rgba, size).on_hover_text("Your own color");
            }
        }
        BgTab::Blur => {
            let what = "The capture itself, softly blurred";
            ui.label(RichText::new(what).size(13.0).color(tokens::MUTED));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The settings keys the tab draws with the frame on or off.
    fn drawn(enabled: bool) -> Vec<&'static str> {
        let mut settings = Settings::default();
        settings.frame.enabled = enabled;
        fields::tests::drawn_by(|ui| show_editor_tab(ui, HWND::default(), &mut settings))
    }

    #[test]
    fn looking_at_the_tab_changes_no_setting() {
        let mut settings = Settings::default();
        settings.frame.enabled = true;
        settings.frame.shadow = 0.333;
        settings.width = 2.55;
        settings.palette[0] = [10, 20, 30, 40];
        let before = settings.clone();
        fields::tests::drawn_by(|ui| show_editor_tab(ui, HWND::default(), &mut settings));
        assert_eq!(settings, before);
    }

    #[test]
    fn frame_off_hides_the_frames_controls() {
        let framed = |keys: &[&'static str]| {
            let frame = keys.iter().filter(|k| k.starts_with("frame."));
            frame.copied().collect::<Vec<_>>()
        };
        assert_eq!(framed(&drawn(false)), ["frame.enabled"]);
        assert_eq!(framed(&drawn(true)).len(), 8);
        for keys in [drawn(false), drawn(true)] {
            assert!(keys.contains(&"width") && keys.contains(&"palette"));
        }
    }
}
