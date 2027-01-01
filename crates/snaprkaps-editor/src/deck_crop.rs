//! The strip while cropping: the crop's outline, its ratio, the spotlight, quarter turns and
//! the way back to the whole picture. Also the crop's size, shown at the crop itself.

use egui::{pos2, vec2, Align2, Color32, FontId, Painter, Rect, Ui};
use snaprkaps_annotate::{Cut, Mask, Ratio};
use snaprkaps_core::glass;
use snaprkaps_core::glass_icon::Icon;

use crate::deck::{Plan, CROP_ITEM, CROP_ITEMS, CROP_W, STRIP_LINE, STRIP_PAD, STRIP_SPACE};
use crate::deck_bar::{Bar, Look};
use crate::paint::Map;
use crate::prefs_ui::glass::solid;
use crate::view::View;

const CUTS: [(Cut, Icon, &str); 4] = [
    (Cut::Rect, Icon::Rect, "Rectangle"),
    (Cut::Rounded, Icon::Rounded, "Rounded corners"),
    (Cut::Ellipse, Icon::Ellipse, "Ellipse"),
    (Cut::Circle, Icon::Circle, "Circle"),
];
const RATIOS: [(Ratio, &str, &str); 2] = [
    (Ratio::Square, "1:1", "Keep it square"),
    (Ratio::Wide, "16:9", "Keep it 16:9"),
];
const HINT: &str = "Drag over the part to keep";
const HINT_W: f32 = 196.0;

/// One thing the user asked for.
enum Ask {
    Cut(Cut),
    Ratio(Ratio),
    Spotlight,
    Turn(bool),
    Reset,
}

pub fn strip(v: &mut View, ui: &Ui, plan: &Plan, shift: f32) {
    let (mask, ratio) = (v.ed.doc.mask, v.ed.crop_ratio());
    let cropped = v.ed.crop_preview().is_some() || v.ed.doc.crop.is_some();
    let hint = !cropped && plan.strip_room() >= CROP_W + HINT_W;
    let width = if hint { CROP_W + HINT_W } else { CROP_W };
    let mut bar = Bar::new(ui, "deck-strip", plan.strip(width), true).starting(STRIP_PAD, shift);
    let mut ask = None;
    for (cut, icon, name) in CUTS {
        if item(&mut bar, icon, name, "", chosen(mask.cut == cut)) {
            ask = Some(Ask::Cut(cut));
        }
    }
    bar.line(STRIP_LINE, STRIP_SPACE);
    for (r, word, name) in RATIOS {
        let at = bar.take(CROP_ITEM, 32.0, STRIP_SPACE);
        let resp = bar.sense(at, name, "", true);
        let on = ratio == r;
        if on || resp.hovered() {
            bar.light(at, if on { 0.22 } else { 0.1 });
        }
        let ink = if on { glass::ACCENT } else { glass::TEXT };
        bar.text(at.center(), word, FontId::proportional(13.0), solid(ink));
        if resp.clicked() {
            // Pressed again it lets go.
            ask = Some(Ask::Ratio(if on { Ratio::Free } else { r }));
        }
    }
    bar.line(STRIP_LINE, STRIP_SPACE);
    let look = chosen(mask.spotlight);
    if item(
        &mut bar,
        Icon::Spotlight,
        "Spotlight: darken the rest",
        "",
        look,
    ) {
        ask = Some(Ask::Spotlight);
    }
    if item(
        &mut bar,
        Icon::TurnLeft,
        "Turn left",
        "Ctrl+Shift+R",
        Look::Plain,
    ) {
        ask = Some(Ask::Turn(false));
    }
    if item(
        &mut bar,
        Icon::TurnRight,
        "Turn right",
        "Ctrl+R",
        Look::Plain,
    ) {
        ask = Some(Ask::Turn(true));
    }
    let look = Look::usable(cropped || mask != Mask::default());
    if item(&mut bar, Icon::Close, "Remove crop", "", look) {
        ask = Some(Ask::Reset);
    }
    if hint {
        let at = bar.take(HINT_W, 32.0, 0.0).center();
        bar.text(at, HINT, FontId::proportional(13.5), solid(glass::TEXT));
    }
    bar.finish(v);
    let Some(ask) = ask else { return };
    match ask {
        Ask::Cut(cut) => v.ed.set_cut(cut),
        Ask::Ratio(ratio) => v.ed.set_ratio(ratio),
        Ask::Spotlight => v.ed.set_spotlight(!mask.spotlight),
        Ask::Turn(clockwise) => v.ed.turn(clockwise),
        Ask::Reset => v.ed.clear_crop(),
    }
    // The picture was painted before the strip.
    ui.ctx().request_repaint();
}

fn chosen(on: bool) -> Look {
    if on {
        Look::Lit
    } else {
        Look::Plain
    }
}

fn item(bar: &mut Bar<'_>, icon: Icon, name: &str, key: &str, look: Look) -> bool {
    let r = bar.take(CROP_ITEM, 32.0, STRIP_SPACE);
    bar.small(r, icon, name, key, look).clicked()
}

/// The size of the crop in a small dark label under it, or inside when there is no room.
pub fn size_label(p: &Painter, m: Map, crop: Rect, (w, h): (u32, u32)) {
    let text = format!("{w} × {h}");
    let font = FontId::proportional(12.5);
    let ink = p.layout_no_wrap(text, font, Color32::WHITE);
    let size = ink.size() + vec2(14.0, 6.0);
    let below = crop.bottom() + 8.0;
    let y = if below + size.y > p.clip_rect().bottom().min(m.rect.bottom()) {
        crop.bottom() - size.y - 8.0
    } else {
        below
    };
    let plate = Rect::from_min_size(pos2(crop.center().x - size.x / 2.0, y), size);
    p.rect_filled(plate, size.y / 2.0, Color32::from_black_alpha(200));
    let at = Align2::CENTER_CENTER.align_size_within_rect(ink.size(), plate);
    p.galley(at.min, ink, Color32::WHITE);
}

/// How many fixed controls the strip has, for its width.
const _: () = assert!(CUTS.len() + RATIOS.len() + 4 == CROP_ITEMS);
