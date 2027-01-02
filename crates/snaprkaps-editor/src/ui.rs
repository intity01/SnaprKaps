//! The editor's egui frame: title band, canvas, the glass bars over it, and the shortcuts.

use std::time::{Duration, Instant};

use egui::Color32;
use snaprkaps_annotate::Rgba;

use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_CLOSE};

use crate::deck_bars;
use crate::frame_panel;
use crate::output;
use crate::output_preview;
use crate::prefs_ui::titlebar;
use crate::shortcuts::{self, Command};
use crate::view::View;

use crate::canvas::canvas;
pub use crate::canvas::TextBox;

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

/// Around the picture.
pub const DESK: Color32 = Color32::from_rgb(0x15, 0x15, 0x18);

pub fn frame(v: &mut View, ctx: &egui::Context) {
    v.follow_turns();
    shortcuts(v, ctx);
    let mut plan = None;
    egui::CentralPanel::default()
        .frame(egui::Frame::NONE)
        .show(ctx, |ui| {
            let mut area = ui.max_rect();
            if v.banded {
                let band = area.with_max_y(area.top() + titlebar::HEIGHT);
                ui.painter().rect_filled(band, 0.0, titlebar::veil());
                titlebar::draw(ui, band, "SnaprKaps");
                area.min.y = band.bottom();
            }
            ui.painter().rect_filled(area, 0.0, DESK);
            let bars = deck_bars::plan(v, area);
            let place = egui::UiBuilder::new().max_rect(area);
            ui.allocate_new_ui(place, |ui| {
                if v.framing.is_inspecting() {
                    output_preview::show(v, ui, bars.picture);
                } else {
                    canvas(v, ui, bars.picture);
                }
            });
            plan = Some(bars);
        });
    if let Some(plan) = plan {
        frame_panel::show(v, ctx, &plan);
        let before = v.ed.revision;
        deck_bars::show(v, ctx, &plan);
        // The picture was painted before the bars: a button that changed it needs another frame.
        if v.ed.revision != before {
            v.follow_turns();
            ctx.request_repaint();
        }
    }
}

fn shortcuts(v: &mut View, ctx: &egui::Context) {
    if ctx.wants_keyboard_input() {
        return;
    }
    for (modifiers, key, command) in shortcuts::bindings(&v.keys) {
        if ctx.input_mut(|i| i.consume_key(modifiers, key)) {
            run(v, command);
            v.follow_turns();
        }
    }
}

fn run(v: &mut View, command: Command) {
    let vp = v.viewport;
    match command {
        Command::Tool(t) => {
            v.framing.exit_preview();
            v.ed.tool = t;
        }
        Command::Undo => {
            v.ed.undo();
        }
        Command::Redo => {
            v.ed.redo();
        }
        Command::Copy => copy(v),
        Command::Save => save(v),
        Command::ZoomFit => output_preview::active_zoom_mut(v).fit(vp),
        Command::ZoomActual => output_preview::active_zoom_mut(v).actual(vp),
        Command::ZoomIn => output_preview::active_zoom_mut(v).step(vp, true),
        Command::ZoomOut => output_preview::active_zoom_mut(v).step(vp, false),
        Command::Turn(clockwise) => {
            crate::canvas::commit_text(v);
            v.ed.turn(clockwise);
        }
        Command::Delete => {
            v.ed.delete_selected();
        }
        Command::Deselect => {
            if v.framing.is_inspecting() {
                v.framing.exit_preview();
            } else {
                v.ed.selected = None;
            }
        }
    }
}

/// With auto-save on, keeps a copy of what was just copied or saved.
fn autosave(v: &View, img: snaprkaps_annotate::Image) {
    if let Some(s) = &v.saver {
        s.save(img, output::default_name("_edited"));
    }
}

pub fn copy(v: &mut View) {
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

/// Recognizes text from the annotated/cropped canvas (without frame padding) and copies it.
pub fn ocr(v: &mut View) {
    crate::canvas::commit_text(v);
    let img = snaprkaps_annotate::export::export(&v.base, &v.ed.doc, v.fonts.as_deref());
    let (msg, ms) = match output::ocr(v.hwnd, &img) {
        Ok(output::OcrOutcome::Copied) => ("Copied text".to_string(), 1500),
        Ok(output::OcrOutcome::Empty) => ("No text found".to_string(), 2000),
        Err(e) => (format!("OCR failed: {e}"), 4000),
    };
    v.note = Some((msg, Instant::now() + Duration::from_millis(ms)));
}

/// Saves through the dialog. Saved: hands the file to SnaprKaps (for its toast) and closes the
/// window. Failed: the window stays and says why.
pub fn save(v: &mut View) {
    let img = v.exported();
    let msg = match output::save_dialog(v.hwnd, &img) {
        Ok(Some(path)) => {
            autosave(v, img.clone());
            if let Some(hook) = &v.saved {
                hook(path, img);
            }
            // SAFETY: posting to our own window; it closes on the next frame.
            let _ = unsafe { PostMessageW(Some(v.hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)) };
            return;
        }
        Ok(None) => return,
        Err(e) => format!("Save failed: {e}"),
    };
    v.note = Some((msg, Instant::now() + Duration::from_millis(6000)));
}
