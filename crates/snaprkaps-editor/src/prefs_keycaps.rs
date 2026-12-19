//! The pieces of Settings > Shortcuts: key caps that record a new shortcut when clicked, and
//! the folds that keep the less used keys away (SNAPR-018 mock-up).

use egui::{pos2, vec2, Align2, Color32, CornerRadius, FontId, Galley, Pos2, Rect, Response};
use egui::{Sense, Stroke};
use snaprkaps_settings::Hotkey;

use crate::prefs_pickers::shaded;
use crate::prefs_ui::fonts::semibold;
use crate::prefs_ui::rows::controls::focus_ring;
use crate::prefs_ui::rows::controls::icons::{self, Icon};
use crate::tokens;

const CAP_H: f32 = 23.0;
const CAP_GAP: f32 = 5.0;
/// Space round the caps that lights up under the pointer.
const PAD: f32 = 6.0;
const CAP_TOP: [f32; 3] = [69.0, 68.0, 75.0];
const CAP_BOTTOM: [f32; 3] = [50.0, 49.0, 55.0];
const LINE: Color32 = Color32::from_rgb(0x2C, 0x2C, 0x31);

/// The line under a row.
pub fn separator(ui: &mut egui::Ui) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter()
        .hline(r.x_range(), r.center().y, Stroke::new(1.0_f32, LINE));
}

/// "Ctrl", "Alt", "S" for Ctrl+Alt+S.
fn names(key: Hotkey) -> Vec<String> {
    let held = [
        (key.ctrl, "Ctrl"),
        (key.alt, "Alt"),
        (key.shift, "Shift"),
        (key.win, "Win"),
    ];
    let last = Hotkey {
        ctrl: false,
        alt: false,
        shift: false,
        win: false,
        ..key
    };
    let held = held.iter().filter(|(on, _)| *on).map(|(_, n)| (*n).into());
    held.chain([last.label()]).collect()
}

fn cap(ui: &egui::Ui, r: Rect, text: std::sync::Arc<Galley>) {
    let p = ui.painter();
    let round = CornerRadius::same(6);
    let drop = Color32::from_rgb(0x10, 0x10, 0x12);
    p.rect_filled(r.translate(vec2(0.0, 1.0)), round, drop);
    shaded(ui, r, 6.0, |at: Pos2| {
        let t = ((at.y - r.top()) / r.height()).clamp(0.0, 1.0);
        let [red, green, blue] =
            [0, 1, 2].map(|i| (CAP_TOP[i] + (CAP_BOTTOM[i] - CAP_TOP[i]) * t) as u8);
        Color32::from_rgb(red, green, blue)
    });
    let light = Stroke::new(1.0_f32, Color32::from_rgb(0x68, 0x67, 0x6E));
    p.hline(r.left() + 5.0..=r.right() - 5.0, r.top() + 0.5, light);
    let at = Align2::CENTER_CENTER.align_size_within_rect(text.size(), r);
    // Drawn twice, a hair apart: Windows has no semibold of this face as a file of its own.
    p.galley(
        at.min + vec2(0.4, -0.5),
        std::sync::Arc::clone(&text),
        tokens::TEXT,
    );
    p.galley(at.min + vec2(0.0, -0.5), text, tokens::TEXT);
}

/// The shortcut of `name` as key caps; a click starts recording, shown by a yellow pill.
pub fn key_button(ui: &mut egui::Ui, name: &str, key: Option<Hotkey>, recording: bool) -> Response {
    let font = if recording || key.is_none() {
        FontId::proportional(13.0)
    } else {
        FontId::monospace(12.0)
    };
    let texts = match (recording, key) {
        (true, _) => vec!["Press keys".to_owned()],
        (_, None) => vec!["None".to_owned()],
        (_, Some(key)) => names(key),
    };
    let caps = !recording && key.is_some();
    let galleys: Vec<_> = texts
        .into_iter()
        .map(|t| {
            ui.painter()
                .layout_no_wrap(t, font.clone(), Color32::PLACEHOLDER)
        })
        .collect();
    let width = |g: &Galley| (g.size().x + 14.0).max(21.0);
    let wide: f32 = galleys.iter().map(|g| width(g)).sum();
    let wide = wide + CAP_GAP * (galleys.len() as f32 - 1.0) + PAD * 2.0;
    let (r, resp) = ui.allocate_exact_size(vec2(wide, 32.0), Sense::click());
    let says = match (recording, key) {
        (true, _) => format!("{name}: press the new keys"),
        (_, None) => format!("Change {name}, not set"),
        (_, Some(key)) => format!("Change {name}, {}", key.label()),
    };
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &says));
    let round = CornerRadius::same(9);
    if recording {
        ui.painter()
            .rect_filled(r.shrink2(vec2(0.0, 2.0)), round, tokens::ACCENT);
    } else if resp.hovered() {
        ui.painter().rect_filled(r, round, tokens::CONTROL);
    }
    if resp.has_focus() {
        focus_ring(ui, r.shrink(2.0), 8);
    }
    let mut x = r.left() + PAD;
    for text in galleys {
        let size = vec2(width(&text), CAP_H);
        let at = Rect::from_min_size(pos2(x, r.center().y - CAP_H / 2.0), size);
        x += size.x + CAP_GAP;
        if caps {
            cap(ui, at, text);
        } else {
            let color = if recording {
                tokens::ON_ACCENT
            } else {
                tokens::MUTED
            };
            let at = Align2::CENTER_CENTER.align_size_within_rect(text.size(), at);
            ui.painter().galley(at.min, text, color);
        }
    }
    resp
}

/// The header of a fold: its name, how many keys it has, and in red how many need fixing, so a
/// conflict is seen while the fold is closed.
pub fn fold_header(
    ui: &mut egui::Ui,
    title: &str,
    keys: usize,
    to_fix: usize,
    open: bool,
) -> Response {
    let size = vec2(ui.available_width(), 51.0);
    let (r, resp) = ui.allocate_exact_size(size, Sense::click());
    let count = format!("{keys} keys");
    let fix = (to_fix > 0).then(|| format!("{to_fix} to fix"));
    let says = format!("{title}, {count}, {}", fix.as_deref().unwrap_or_default());
    let kind = egui::WidgetType::CollapsingHeader;
    resp.widget_info(|| egui::WidgetInfo::selected(kind, true, open, &says));
    if resp.has_focus() {
        focus_ring(ui, r.shrink2(vec2(0.0, 6.0)), 6);
    }
    let mut x = r.left();
    let title = semibold(ui, title, 15.0);
    let small = |text: String| egui::RichText::new(text).size(13.0);
    let parts = [
        Some((title, tokens::TEXT)),
        Some((small(count), tokens::MUTED)),
        fix.map(|text| (small(text), tokens::ERROR)),
    ];
    for (text, color) in parts.into_iter().flatten() {
        let style = egui::TextStyle::Body;
        let wrap = Some(egui::TextWrapMode::Extend);
        let text = egui::WidgetText::from(text).into_galley(ui, wrap, f32::INFINITY, style);
        let at = pos2(x, r.center().y - text.size().y / 2.0);
        x += text.size().x + 12.0;
        ui.painter().galley(at, text, color);
    }
    let color = if resp.hovered() {
        tokens::TEXT
    } else {
        tokens::TEXT_2
    };
    let at = Rect::from_center_size(pos2(r.right() - 16.0, r.center().y), vec2(16.0, 16.0));
    let icon = if open { Icon::Up } else { Icon::Down };
    icons::draw(ui.painter(), at, icon, false, color);
    resp
}
