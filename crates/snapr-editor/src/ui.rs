//! The editor's egui frame: toolbar, canvas with pointer handling, the text box, shortcuts.

use std::time::{Duration, Instant};

use egui::{Color32, Key, Modifiers, Sense};
use phantom_kit::theme::{ACCENT, BG_CARD, BG_WINDOW, TEXT_PRIMARY, TEXT_SECONDARY};
use snapr_annotate::{Rgba, Tool};

use crate::output;
use crate::paint;
use crate::view::View;

use crate::canvas::canvas;
pub use crate::canvas::{commit_text, TextBox};

pub const PALETTE: [Rgba; 8] = [
    Rgba(255, 59, 48, 255),
    Rgba(255, 159, 10, 255),
    Rgba(255, 214, 10, 255),
    Rgba(48, 209, 88, 255),
    Rgba(10, 132, 255, 255),
    Rgba(191, 90, 242, 255),
    Rgba(0, 0, 0, 255),
    Rgba(255, 255, 255, 255),
];
pub const WIDTHS: [f32; 3] = [2.0, 4.0, 8.0];
/// Toolbar height in points (also used to size the window).
pub const TOOLBAR: f32 = 48.0;
/// Narrowest client width, in points, that fits every toolbar item without overlap.
pub const MIN_WIDTH: f32 = 980.0;

pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    if let Ok(thai) = std::fs::read(r"C:\Windows\Fonts\LeelawUI.ttf") {
        fonts
            .font_data
            .insert("thai".into(), egui::FontData::from_owned(thai).into());
        for fam in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
            fonts.families.entry(fam).or_default().push("thai".into());
        }
    }
    ctx.set_fonts(fonts);
}

pub fn frame(v: &mut View, ctx: &egui::Context) {
    shortcuts(v, ctx);
    egui::TopBottomPanel::top("toolbar")
        .exact_height(TOOLBAR)
        .frame(
            egui::Frame::new()
                .fill(BG_WINDOW)
                .inner_margin(egui::Margin::symmetric(10, 8)),
        )
        .show(ctx, |ui| ui.horizontal_centered(|ui| toolbar(v, ui)));
    egui::CentralPanel::default()
        .frame(egui::Frame::new().fill(Color32::from_rgb(18, 18, 21)))
        .show(ctx, |ui| canvas(v, ui));
}

fn shortcuts(v: &mut View, ctx: &egui::Context) {
    if ctx.wants_keyboard_input() {
        return;
    }
    let take = |m: Modifiers, k: Key| ctx.input_mut(|i| i.consume_key(m, k));
    if take(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z) || take(Modifiers::COMMAND, Key::Y) {
        v.ed.redo();
    } else if take(Modifiers::COMMAND, Key::Z) {
        v.ed.undo();
    }
    if take(Modifiers::COMMAND, Key::C) {
        copy(v);
    }
    if take(Modifiers::COMMAND, Key::S) {
        save(v);
    }
    if take(Modifiers::NONE, Key::Delete) || take(Modifiers::NONE, Key::Backspace) {
        v.ed.delete_selected();
    }
    if take(Modifiers::NONE, Key::Escape) {
        v.ed.selected = None;
    }
    for t in Tool::ALL {
        if let Some(k) = Key::from_name(&t.key().to_string()) {
            if take(Modifiers::NONE, k) {
                v.ed.tool = t;
            }
        }
    }
}

/// With auto-save on, keeps a copy of what was just copied or saved.
fn autosave(v: &View, img: snapr_annotate::Image) {
    if let Some(s) = &v.saver {
        s.save(img, output::default_name("_edited"));
    }
}

fn copy(v: &mut View) {
    let img = v.exported();
    let msg = match output::copy(v.hwnd, &img) {
        Ok(()) => {
            autosave(v, img);
            "Copied".to_string()
        }
        Err(e) => format!("Copy failed: {e}"),
    };
    v.note = Some((msg, Instant::now() + Duration::from_millis(1500)));
}

fn save(v: &mut View) {
    let img = v.exported();
    let msg = match output::save_dialog(v.hwnd, &img) {
        Ok(Some(path)) => {
            autosave(v, img);
            format!("Saved {}", path.display())
        }
        Ok(None) => return,
        Err(e) => format!("Save failed: {e}"),
    };
    v.note = Some((msg, Instant::now() + Duration::from_millis(2500)));
}

fn tool_button(ui: &mut egui::Ui, tool: Tool, on: bool) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(egui::vec2(32.0, 32.0), Sense::click());
    let bg = if on {
        ACCENT
    } else if resp.hovered() {
        BG_CARD
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(r, 8.0, bg);
    let fg = if on { Color32::WHITE } else { TEXT_PRIMARY };
    paint::tool_icon(ui.painter(), r, tool, fg);
    resp.on_hover_text(format!("{} ({})", tool.name(), tool.key()))
}

fn toolbar(v: &mut View, ui: &mut egui::Ui) {
    ui.spacing_mut().item_spacing.x = 4.0;
    for t in Tool::ALL {
        if tool_button(ui, t, v.ed.tool == t).clicked() {
            commit_text(v);
            v.ed.tool = t;
        }
    }
    ui.add_space(10.0);
    for c in v.palette.clone() {
        let (r, resp) = ui.allocate_exact_size(egui::vec2(20.0, 20.0), Sense::click());
        ui.painter().circle_filled(r.center(), 8.0, paint::color(c));
        if v.ed.color == c {
            ui.painter()
                .circle_stroke(r.center(), 10.0, egui::Stroke::new(1.5_f32, TEXT_PRIMARY));
        }
        if resp.clicked() {
            v.ed.set_color(c);
            if let Some(tb) = &mut v.text {
                tb.color = c;
            }
        }
    }
    ui.add_space(8.0);
    for w in WIDTHS {
        let (r, resp) = ui.allocate_exact_size(egui::vec2(24.0, 24.0), Sense::click());
        let on = (v.ed.width - w).abs() < 0.01;
        if on || resp.hovered() {
            ui.painter().rect_filled(r, 6.0, BG_CARD);
        }
        ui.painter()
            .circle_filled(r.center(), w / 2.0 + 1.0, TEXT_PRIMARY);
        if resp.on_hover_text(format!("Width {w}")).clicked() {
            v.ed.set_width(w);
        }
    }
    ui.add_space(8.0);
    if ui
        .add_enabled(v.ed.history.can_undo(), egui::Button::new("Undo"))
        .clicked()
    {
        v.ed.undo();
    }
    if ui
        .add_enabled(v.ed.history.can_redo(), egui::Button::new("Redo"))
        .clicked()
    {
        v.ed.redo();
    }
    if v.ed.doc.crop.is_some() && ui.button("Uncrop").clicked() {
        v.ed.clear_crop();
    }
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        if phantom_kit::widgets::primary_button(ui, "Copy", false).clicked() {
            copy(v);
        }
        if phantom_kit::widgets::quiet_button(ui, "Save").clicked() {
            save(v);
        }
        if let Some((msg, _)) = &v.note {
            ui.colored_label(TEXT_SECONDARY, msg);
        }
    });
}
