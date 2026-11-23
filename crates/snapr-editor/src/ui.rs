//! The editor's egui frame: toolbar, canvas with pointer handling, the text box, shortcuts.

use std::time::{Duration, Instant};

use egui::{Color32, Key, Modifiers};
use snapr_annotate::{Rgba, Tool};

use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_CLOSE};

use crate::output;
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
    let vp = v.viewport;
    if take(Modifiers::COMMAND, Key::Num0) {
        v.zoom.fit(vp);
    }
    if take(Modifiers::COMMAND, Key::Num1) {
        v.zoom.actual(vp);
    }
    if take(Modifiers::COMMAND, Key::Plus) || take(Modifiers::COMMAND | Modifiers::SHIFT, Key::Plus)
    {
        v.zoom.step(vp, true);
    }
    if take(Modifiers::COMMAND, Key::Minus) {
        v.zoom.step(vp, false);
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

/// Saves through the dialog. Saved: hands the file to snapr (for its toast) and closes the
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
