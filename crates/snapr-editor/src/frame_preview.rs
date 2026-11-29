//! Synthetic Recordly frame preview drawn in Setup Step 3 and Settings Frame tab.

use egui::{Color32, CornerRadius, Stroke};
use snapr_settings::{FrameAspect, FrameBg, Settings, GRADIENT_PRESETS};

use crate::tokens;

pub fn draw_frame_preview(ui: &mut egui::Ui, settings: &Settings) {
    let (bg_a, bg_b) = preview_colors(&settings.frame.background);
    let (w, h) = match settings.frame.aspect {
        FrameAspect::Ratio16x9 => (256.0_f32, 144.0_f32),
        FrameAspect::Ratio4x3 => (220.0, 165.0),
        FrameAspect::Ratio1x1 => (165.0, 165.0),
        FrameAspect::Auto => (240.0, 150.0),
    };
    let (rect, _) = ui.allocate_exact_size(egui::vec2(w, h), egui::Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(8), bg_a);
    let inset = if settings.frame.enabled {
        (settings.frame.padding as f32 * 0.4).clamp(10.0, 32.0)
    } else {
        4.0
    };
    let card = rect.shrink(inset);
    let rad = if settings.frame.enabled {
        settings.frame.corner_radius.min(18) as u8
    } else {
        2
    };
    if settings.frame.enabled && settings.frame.shadow > 0.01 {
        let alpha = (settings.frame.shadow.clamp(0.0, 1.0) * 180.0) as u8;
        p.rect_filled(
            card.translate(egui::vec2(0.0, 4.0)),
            CornerRadius::same(rad),
            Color32::from_black_alpha(alpha),
        );
    }
    p.rect_filled(card, CornerRadius::same(rad), bg_b);
    if settings.frame.enabled && settings.frame.window_bar {
        let top = card.min + egui::vec2(10.0, 10.0);
        for (i, c) in [
            Color32::from_rgb(255, 95, 86),
            Color32::from_rgb(255, 189, 46),
            Color32::from_rgb(39, 201, 63),
        ]
        .iter()
        .enumerate()
        {
            p.circle_filled(top + egui::vec2(i as f32 * 10.0, 0.0), 3.0, *c);
        }
    }
    p.rect_stroke(
        card,
        CornerRadius::same(rad),
        Stroke::new(1.0_f32, tokens::ACCENT),
        egui::StrokeKind::Inside,
    );
}

fn preview_colors(bg: &FrameBg) -> (Color32, Color32) {
    match bg {
        FrameBg::Gradient(id) => {
            if let Some(&(_, a, b)) = GRADIENT_PRESETS.iter().find(|p| p.0 == id) {
                (
                    parse_hex(a).unwrap_or(tokens::PLATE),
                    parse_hex(b).unwrap_or(tokens::WELL),
                )
            } else {
                (Color32::from_rgb(30, 36, 48), Color32::from_rgb(16, 20, 27))
            }
        }
        FrameBg::Solid([r, g, b, _]) => (Color32::from_rgb(*r, *g, *b), tokens::RAISED),
        FrameBg::Image(_) | FrameBg::Blur => (tokens::PLATE, tokens::GROUND),
    }
}

fn parse_hex(s: &str) -> Option<Color32> {
    let s = s.strip_prefix('#')?;
    if s.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&s[0..2], 16).ok()?;
    let g = u8::from_str_radix(&s[2..4], 16).ok()?;
    let b = u8::from_str_radix(&s[4..6], 16).ok()?;
    Some(Color32::from_rgb(r, g, b))
}
