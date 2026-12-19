//! The Settings window's top toolbar: six icon + label tabs, like a Mac preferences window
//! (Dusk & Frost, SNAPR-016). The chosen tab is accent text on a faint white plate that wears
//! two small "ears"; the icons are one sharp family on a 20 grid with a 1.5 stroke.

use egui::emath::GuiRounding as _;
use egui::{pos2, vec2, Color32, CornerRadius, Painter, Pos2, Rect, Sense, Shape, Stroke};

use crate::prefs_ui::titlebar::over_glass;
use crate::prefs_ui::SettingsTab;
use crate::tokens;

/// The sections in toolbar order.
pub const TABS: [(SettingsTab, &str); 6] = [
    (SettingsTab::Capture, "Capture"),
    (SettingsTab::Record, "Record"),
    (SettingsTab::Editor, "Editor"),
    (SettingsTab::Shortcuts, "Shortcuts"),
    (SettingsTab::General, "General"),
    (SettingsTab::About, "About"),
];

/// White at 9% (the chosen tab and its ears) and 5% (hover) over the window's fill, as solid
/// colours: the renderer blends in linear light, where those alphas all but vanish.
pub const PLATE: Color32 = Color32::from_rgb(0x41, 0x41, 0x46);
pub const HOVER: Color32 = Color32::from_rgb(0x38, 0x38, 0x3D);
const TAB_W: f32 = 80.0;
const TAB_H: f32 = 60.0;
const GAP: f32 = 4.0;
const BELOW: f32 = 10.0;
/// An ear's radius, and how far its middle is from the plate's side: past the round corner, so
/// the ear stands on the flat edge.
const EAR: f32 = 7.0;
const EAR_IN: f32 = 16.0;
/// The toolbar with the space under it.
pub const HEIGHT: f32 = TAB_H + BELOW;

/// The chosen tab and the hovered one. On the glass they are the same 9% and 5% white, over the
/// band's veil.
fn plates(glass: bool) -> [Color32; 2] {
    if glass {
        [over_glass(34, 23), over_glass(22, 13)]
    } else {
        [PLATE, HOVER]
    }
}

/// Draws the toolbar and switches `current` when a tab is clicked. `glass` says the window is
/// see-through behind it.
pub fn show(ui: &mut egui::Ui, current: &mut SettingsTab, glass: bool) {
    let [plate, hover] = plates(glass);
    let total = TABS.len() as f32 * (TAB_W + GAP) - GAP;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = GAP;
        ui.add_space(((ui.available_width() - total) / 2.0).max(0.0));
        for (tab, label) in TABS {
            let (r, resp) = ui.allocate_exact_size(vec2(TAB_W, TAB_H), Sense::click());
            let on = *current == tab;
            resp.widget_info(|| {
                egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, on, label)
            });
            let p = ui.painter();
            if on {
                draw_chosen(p, r, plate);
            } else if resp.hovered() {
                p.rect_filled(r, CornerRadius::same(9), hover);
            }
            let fg = if on { tokens::ACCENT } else { tokens::TEXT_2 };
            let icon =
                Rect::from_center_size(pos2(r.center().x, r.top() + 6.0 + 15.0), vec2(20.0, 20.0));
            draw_icon(p, icon, tab, fg);
            p.text(
                pos2(r.center().x, r.bottom() - 6.0),
                egui::Align2::CENTER_BOTTOM,
                label,
                egui::FontId::proportional(12.5),
                fg,
            );
            if resp.has_focus() {
                let ring = Stroke::new(1.0_f32, tokens::TEXT);
                p.rect_stroke(r, CornerRadius::same(9), ring, egui::StrokeKind::Inside);
            }
            if resp.clicked() {
                *current = tab;
            }
            resp.on_hover_cursor(egui::CursorIcon::PointingHand);
        }
    });
    ui.add_space(BELOW);
}

/// The chosen tab's plate and ears as one shape. The fill is see-through on the glass, so the
/// ears are cut off where the plate starts: drawn over it they would show as two brighter discs.
fn draw_chosen(p: &Painter, r: Rect, plate: Color32) {
    let r = r.round_to_pixels(p.pixels_per_point());
    let above = Rect::from_min_max(pos2(r.left(), r.top() - 2.0 * EAR), r.right_top());
    let ears = p.with_clip_rect(above.intersect(p.clip_rect()));
    for x in [r.left() + EAR_IN, r.right() - EAR_IN] {
        ears.circle_filled(pos2(x, r.top() + 1.0), EAR, plate);
    }
    p.rect_filled(r, CornerRadius::same(9), plate);
}

/// The tab's icon, drawn from the same 20-unit paths as the SNAPR-016 board.
pub fn draw_icon(p: &Painter, r: Rect, tab: SettingsTab, c: Color32) {
    let s = r.width() / 20.0;
    let at = |x: f32, y: f32| -> Pos2 { pos2(r.left() + x * s, r.top() + y * s) };
    let st = Stroke::new(1.5_f32, c);
    let open = |pts: &[(f32, f32)]| {
        p.add(Shape::line(
            pts.iter().map(|&(x, y)| at(x, y)).collect(),
            st,
        ));
    };
    let closed = |pts: &[(f32, f32)]| {
        p.add(Shape::closed_line(
            pts.iter().map(|&(x, y)| at(x, y)).collect(),
            st,
        ));
    };
    match tab {
        SettingsTab::Capture => {
            open(&[(3.0, 7.0), (3.0, 3.0), (7.0, 3.0)]);
            open(&[(13.0, 3.0), (17.0, 3.0), (17.0, 7.0)]);
            open(&[(17.0, 13.0), (17.0, 17.0), (13.0, 17.0)]);
            open(&[(7.0, 17.0), (3.0, 17.0), (3.0, 13.0)]);
        }
        SettingsTab::Record => {
            closed(&[(2.5, 5.0), (13.5, 5.0), (13.5, 15.0), (2.5, 15.0)]);
            open(&[(13.5, 8.5), (17.5, 6.0), (17.5, 14.0), (13.5, 11.5)]);
        }
        SettingsTab::Editor => {
            closed(&[
                (4.0, 16.0),
                (5.0, 12.0),
                (13.5, 3.5),
                (16.5, 6.5),
                (8.0, 15.0),
            ]);
            open(&[(11.5, 5.5), (14.5, 8.5)]);
        }
        SettingsTab::Shortcuts => {
            closed(&[(2.0, 5.0), (18.0, 5.0), (18.0, 15.0), (2.0, 15.0)]);
            for x in [5.0, 9.0, 13.0] {
                open(&[(x, 8.0), (x + 2.0, 8.0)]);
            }
            open(&[(6.0, 12.0), (14.0, 12.0)]);
        }
        SettingsTab::General => {
            p.circle_stroke(at(10.0, 10.0), 3.0 * s, st);
            for (a, b) in [
                ((10.0, 2.0), (10.0, 5.0)),
                ((10.0, 15.0), (10.0, 18.0)),
                ((2.0, 10.0), (5.0, 10.0)),
                ((15.0, 10.0), (18.0, 10.0)),
                ((4.3, 4.3), (6.4, 6.4)),
                ((13.6, 13.6), (15.7, 15.7)),
                ((4.3, 15.7), (6.4, 13.6)),
                ((13.6, 6.4), (15.7, 4.3)),
            ] {
                open(&[a, b]);
            }
        }
        SettingsTab::About => {
            p.circle_stroke(at(10.0, 10.0), 7.0 * s, st);
            open(&[(10.0, 9.0), (10.0, 14.0)]);
            open(&[(10.0, 6.0), (10.0, 7.5)]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefs_tabs_are_the_six_sections_in_board_order() {
        let names: Vec<&str> = TABS.iter().map(|(_, n)| *n).collect();
        assert_eq!(
            names,
            [
                "Capture",
                "Record",
                "Editor",
                "Shortcuts",
                "General",
                "About"
            ]
        );
    }

    #[test]
    fn prefs_tabs_switch_on_click_and_every_icon_draws() {
        let ctx = egui::Context::default();
        let mut tab = SettingsTab::Capture;
        let mut shapes = 0;
        for click in [false, true] {
            let mut input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(780.0, 120.0))),
                ..Default::default()
            };
            if click {
                // The Record tab is the second of six centred 80-point tabs.
                let x = (780.0 - (6.0 * (TAB_W + GAP) - GAP)) / 2.0 + TAB_W + GAP + 40.0;
                let at = pos2(x, 40.0);
                input.events.push(egui::Event::PointerMoved(at));
                for pressed in [true, false] {
                    input.events.push(egui::Event::PointerButton {
                        pos: at,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: Default::default(),
                    });
                }
            }
            let out = ctx.run(input, |ctx| {
                egui::CentralPanel::default()
                    .frame(egui::Frame::new())
                    .show(ctx, |ui| show(ui, &mut tab, false));
            });
            shapes = out.shapes.len();
        }
        assert_eq!(tab, SettingsTab::Record);
        assert!(shapes > 6 * 2, "icons and labels drew: {shapes}");
    }
}
