//! The editor's egui frame: toolbar, canvas with pointer handling, the text box, shortcuts.

use std::time::{Duration, Instant};

use egui::Color32;
use snaprkaps_annotate::Rgba;

use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_CLOSE};

use crate::frame_panel;
use crate::output;
use crate::output_preview;
use crate::shortcuts::{self, Command};
use crate::toolbar;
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
    toolbar::show(v, ctx);
    frame_panel::show(v, ctx);
    egui::CentralPanel::default()
        .frame(egui::Frame::new().fill(Color32::from_rgb(18, 18, 21)))
        .show(ctx, |ui| {
            if v.framing.is_inspecting() {
                output_preview::show(v, ui);
            } else {
                canvas(v, ui);
                frame_panel::open_button(v, ui);
            }
        });
}

fn shortcuts(v: &mut View, ctx: &egui::Context) {
    if ctx.wants_keyboard_input() {
        return;
    }
    for (modifiers, key, command) in shortcuts::bindings(&v.keys) {
        if ctx.input_mut(|i| i.consume_key(modifiers, key)) {
            run(v, command);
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
    let n = toolbar::names();
    let (msg, ms) = match output::ocr(v.hwnd, &img) {
        Ok(output::OcrOutcome::Copied) => {
            (n.pick("Copied text", "คัดลอกข้อความแล้ว").to_string(), 1500)
        }
        Ok(output::OcrOutcome::Empty) => (n.pick("No text found", "ไม่พบข้อความ").to_string(), 2000),
        Err(e) => (format!("{}: {e}", n.pick("OCR failed", "OCR ล้มเหลว")), 4000),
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
