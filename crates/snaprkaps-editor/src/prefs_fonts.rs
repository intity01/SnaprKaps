//! Type for the Settings and Setup windows: Segoe UI and Cascadia Mono from Windows, at the
//! sizes of the SNAPR-016 board, with Thai as the fallback for names and paths.

use egui::{FontData, FontDefinitions, FontFamily, FontId, RichText, TextStyle};

use super::rows::controls::SEGMENT_ON;
use crate::tokens;

const FOLDER: &str = r"C:\Windows\Fonts";
const SEMIBOLD: &str = "semibold";

/// Segoe UI sits low in egui's rows; this lifts it onto the middle of the controls.
const LIFT: f32 = -0.07;

/// The fonts and text sizes of the window, and its quiet selection: a chosen item is only
/// lighter, because yellow means "on" here.
pub fn apply(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let defaults = fonts.families[&FontFamily::Proportional].clone();
    let semibold = FontFamily::Name(SEMIBOLD.into());
    fonts.families.insert(semibold, defaults);
    let wanted = [
        ("segoeui.ttf", FontFamily::Proportional, true),
        ("seguisb.ttf", FontFamily::Name(SEMIBOLD.into()), true),
        ("CascadiaMono.ttf", FontFamily::Monospace, true),
        ("LeelawUI.ttf", FontFamily::Proportional, false),
        ("LeelawUI.ttf", FontFamily::Monospace, false),
    ];
    for (file, family, first) in wanted {
        if !fonts.font_data.contains_key(file) {
            let Ok(bytes) = std::fs::read(format!("{FOLDER}\\{file}")) else {
                continue;
            };
            let mut data = FontData::from_owned(bytes);
            if file.starts_with("sego") || file.starts_with("segu") {
                data.tweak.y_offset_factor = LIFT;
            }
            fonts.font_data.insert(file.into(), data.into());
        }
        let list = fonts.families.entry(family).or_default();
        list.insert(if first { 0 } else { list.len() }, file.into());
    }
    ctx.set_fonts(fonts);
    ctx.style_mut(|s| {
        for (style, font) in [
            (TextStyle::Body, FontId::proportional(14.0)),
            (TextStyle::Button, FontId::proportional(13.5)),
            (TextStyle::Small, FontId::proportional(12.5)),
            (TextStyle::Monospace, FontId::monospace(13.0)),
        ] {
            s.text_styles.insert(style, font);
        }
        s.spacing.item_spacing = egui::vec2(10.0, 8.0);
        s.spacing.button_padding = egui::vec2(12.0, 4.0);
        s.spacing.interact_size.y = 28.0;
        s.visuals.selection.bg_fill = SEGMENT_ON;
        s.visuals.selection.stroke.color = tokens::TEXT;
        s.visuals.hyperlink_color = tokens::ACCENT;
    });
}

/// Semibold; plain where the family was never installed (the tests' bare contexts).
pub fn semibold_font(ui: &egui::Ui, size: f32) -> FontId {
    let family = FontFamily::Name(SEMIBOLD.into());
    let known = ui.fonts(|f| f.families().contains(&family));
    let family = if known {
        family
    } else {
        FontFamily::Proportional
    };
    FontId::new(size, family)
}

pub fn semibold(ui: &egui::Ui, text: impl Into<String>, size: f32) -> RichText {
    RichText::new(text).font(semibold_font(ui, size))
}
