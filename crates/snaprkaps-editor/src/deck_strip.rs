//! The strip next to the tools: colours and widths for the tools that use them, the crop's
//! size, or the result's size while it is previewed.

use egui::{Color32, FontId, Rect, Ui, Vec2};
use snaprkaps_annotate::{Rgba, Shape, Tool};
use snaprkaps_core::glass;

use crate::deck::{self, Plan, STRIP_H, STRIP_LINE, STRIP_PAD, STRIP_SPACE, WIDTH_W};
use crate::deck_bar::Bar;
use crate::output_preview::output_dimensions;
use crate::paint;
use crate::prefs_motion::windows_animates;
use crate::prefs_ui::glass::solid;
use crate::ui::WIDTHS;
use crate::view::View;

/// What the strip is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Colours and widths; the words name what a width changes.
    Style(&'static str),
    Crop,
    Result,
}

/// What `tool` needs, or the selected shape while selecting.
fn kind(tool: Tool, selected: Option<&Shape>, inspecting: bool) -> Option<Kind> {
    if inspecting {
        return Some(Kind::Result);
    }
    let word = match (tool, selected) {
        (Tool::Crop, _) => return Some(Kind::Crop),
        (Tool::Blur | Tool::Pixelate, _) | (Tool::Select, None) => return None,
        (Tool::Select, Some(Shape::Blur { .. } | Shape::Pixelate { .. })) => return None,
        (Tool::Text, _) | (Tool::Select, Some(Shape::Text { .. })) => "Text size",
        (Tool::Step, _) | (Tool::Select, Some(Shape::Step { .. })) => "Step size",
        _ => "Width",
    };
    Some(Kind::Style(word))
}

pub fn show(v: &mut View, ui: &Ui, plan: &Plan) {
    let selected = v.ed.selected.and_then(|i| v.ed.doc.shapes.get(i));
    let Some(kind) = kind(v.ed.tool, selected, v.framing.is_inspecting()) else {
        v.deck.strip = None;
        return;
    };
    let shift = way_in(v, ui, kind);
    match kind {
        Kind::Style(word) => style(v, ui, plan, word, shift),
        Kind::Crop => {
            let crop = v.ed.crop_preview().or(v.ed.doc.crop);
            let (w, h) = (v.base.width, v.base.height);
            let (say, button) = match crop.and_then(|c| c.to_pixels(w, h)) {
                Some((_, _, w, h)) => (format!("{w} × {h} px"), "Remove crop"),
                None => ("Drag over the part to keep".to_owned(), ""),
            };
            if words(v, ui, plan, (&say, button, ""), shift) {
                v.ed.clear_crop();
            }
        }
        Kind::Result => {
            let (w, h) = output_dimensions(&v.ed.doc, &v.framing.style);
            let say = format!("{w} × {h} px");
            if words(v, ui, plan, (&say, "Back to edit", "Esc"), shift) {
                v.framing.exit_preview();
                ui.ctx().request_repaint();
            }
        }
    }
}

/// The colour and width the strip marks: those of the selected shape, or of the next one.
fn current(v: &View) -> (Rgba, f32) {
    let selected = v.ed.selected.and_then(|i| v.ed.doc.shapes.get(i));
    match selected {
        Some(
            Shape::Arrow { style, .. }
            | Shape::Rect { style, .. }
            | Shape::Pen { style, .. }
            | Shape::Highlight { style, .. },
        ) if v.ed.tool == Tool::Select => (style.color, style.width),
        Some(Shape::Text { color, size, .. }) if v.ed.tool == Tool::Select => (*color, size / 6.0),
        Some(Shape::Step { color, radius, .. }) if v.ed.tool == Tool::Select => {
            (*color, radius / 4.0)
        }
        _ => (v.ed.color, v.ed.width),
    }
}

/// How far from its place the strip still is: it drops in when it starts to show something new.
fn way_in(v: &mut View, ui: &Ui, kind: Kind) -> f32 {
    let now = ui.input(|i| i.time);
    let group = |k: Kind| match k {
        // From one drawing tool to the next the strip just stays.
        Kind::Style(_) => Kind::Style(""),
        other => other,
    };
    let since = match v.deck.strip {
        Some((was, since)) if group(was) == group(kind) => since,
        _ => now,
    };
    v.deck.strip = Some((kind, since));
    let t = (now - since) as f32 * 1000.0 / glass::MORPH_MS as f32;
    if t >= 1.0 || !windows_animates() {
        return 0.0;
    }
    ui.ctx().request_repaint();
    -10.0 * (1.0 - glass::spring(t))
}

fn style(v: &mut View, ui: &Ui, plan: &Plan, word: &str, shift: f32) {
    let (color, width) = current(v);
    let count = v.palette.len();
    let color_w = deck::color_width(count, plan.strip_room());
    let rect = plan.strip(deck::style_width(count, color_w));
    let mut bar = Bar::new(ui, "deck-strip", rect, true).starting(STRIP_PAD, shift);
    for (i, c) in v.palette.clone().into_iter().enumerate() {
        let r = bar.take(color_w, STRIP_H, STRIP_SPACE);
        let resp = bar.sense(r, &format!("Color {}", i + 1), "", true);
        let side = 18.0_f32.min(color_w - 2.0);
        let dot = |grow: f32| Rect::from_center_size(r.center(), Vec2::splat(side + grow));
        if (color.0, color.1, color.2) == (c.0, c.1, c.2) {
            bar.fill(dot(8.0), Color32::WHITE);
            bar.fill(dot(4.0), Color32::from_rgb(0x2A, 0x29, 0x2F));
        } else if resp.hovered() {
            bar.light(dot(8.0), 0.16);
        }
        // A thin light edge, so black shows on the dark glass.
        let part = |v: u8| v + ((255 - v) as f32 * 0.3) as u8;
        bar.fill(dot(0.0), Color32::from_rgb(part(c.0), part(c.1), part(c.2)));
        bar.fill(dot(-2.0), paint::color(c).to_opaque());
        if resp.clicked() {
            v.ed.set_color(c);
            if let Some(tb) = &mut v.text {
                tb.color = c;
            }
        }
    }
    bar.line(STRIP_LINE, STRIP_SPACE);
    for w in WIDTHS {
        let r = bar.take(WIDTH_W, 32.0, STRIP_SPACE);
        let resp = bar.sense(r, &format!("{word} {w}"), "", true);
        if (width - w).abs() < 0.01 {
            bar.light(r, 0.22);
        } else if resp.hovered() {
            bar.light(r, 0.1);
        }
        let sample = Rect::from_center_size(r.center(), egui::vec2(20.0, w));
        bar.fill(sample, solid(glass::TEXT));
        if resp.clicked() {
            v.ed.set_width(w);
        }
    }
    bar.finish(v);
}

/// A few words, then a button with its key if it has words too. Returns whether it was clicked.
fn words(
    v: &mut View,
    ui: &Ui,
    plan: &Plan,
    (say, button, key): (&str, &str, &str),
    shift: f32,
) -> bool {
    let (font, color) = (FontId::proportional(13.5), solid(glass::TEXT));
    let wide = |text: &str| {
        let text = ui
            .painter()
            .layout_no_wrap(text.to_owned(), font.clone(), color);
        text.size().x.ceil()
    };
    let text_w = wide(say) + 16.0;
    let button_w = wide(button) + 24.0;
    let mut width = 2.0 * STRIP_PAD + text_w;
    if !button.is_empty() {
        width += STRIP_SPACE + button_w;
    }
    let rect = plan.strip(width);
    let mut bar = Bar::new(ui, "deck-strip", rect, true).starting(STRIP_PAD, shift);
    let at = bar.take(text_w, 32.0, STRIP_SPACE).center();
    bar.text(at, say, font.clone(), color);
    let mut clicked = false;
    if !button.is_empty() {
        let r = bar.take(button_w, 32.0, 0.0);
        let resp = bar.sense(r, button, key, true);
        if key.is_empty() {
            bar.no_tip();
        }
        bar.light(r, if resp.hovered() { 0.22 } else { 0.14 });
        bar.text(r.center(), button, font, color);
        clicked = resp.clicked();
    }
    bar.finish(v);
    clicked
}

#[cfg(test)]
mod tests {
    use super::*;
    use snaprkaps_annotate::shape::{Pt, RectF};

    #[test]
    fn colours_show_only_for_tools_that_use_them() {
        for tool in Tool::ALL {
            let shown = kind(tool, None, false);
            let style = matches!(shown, Some(Kind::Style(_)));
            match tool {
                Tool::Select | Tool::Blur | Tool::Pixelate => assert_eq!(shown, None),
                Tool::Crop => assert_eq!(shown, Some(Kind::Crop)),
                _ => assert!(style, "{tool:?}"),
            }
            assert_eq!(kind(tool, None, true), Some(Kind::Result));
        }
    }

    #[test]
    fn a_selected_shape_brings_its_own_controls() {
        let rect = RectF::from_points(Pt::new(0.0, 0.0), Pt::new(9.0, 9.0));
        let blur = Shape::Blur { rect };
        assert_eq!(kind(Tool::Select, Some(&blur), false), None);
        let text = Shape::Text {
            at: Pt::new(0.0, 0.0),
            text: String::new(),
            size: 12.0,
            color: snaprkaps_annotate::Rgba(1, 2, 3, 255),
        };
        let size = Some(Kind::Style("Text size"));
        assert_eq!(kind(Tool::Select, Some(&text), false), size);
    }
}
