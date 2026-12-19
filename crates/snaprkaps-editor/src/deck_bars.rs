//! The editor's bars over the canvas: the tools at the top; history, zoom and everything that
//! finishes the picture at the bottom.

use egui::{Context, CursorIcon, FontId, Id, LayerId, Order, Rect, Sense, Ui, UiBuilder, Vec2};
use snaprkaps_core::glass::{self, BUTTON, GAP, GRIP_W, SEPARATOR};
use snaprkaps_core::glass_icon::Icon;

use crate::canvas::commit_text;
use crate::deck::{self, Plan};
use crate::deck_bar::{Bar, Look};
use crate::deck_plate::{self, Plates, Tip};
use crate::deck_strip;
use crate::output_preview::{active_zoom, active_zoom_mut, enter};
use crate::prefs_ui::fonts::semibold_font;
use crate::prefs_ui::glass::{bear, solid};
use crate::shortcuts::tool_key;
use crate::ui;
use crate::view::View;

/// What one window keeps about its bars.
#[derive(Default)]
pub struct Deck {
    pub plates: Plates,
    /// How far the tools were dragged from their place.
    moved: Vec2,
    pub tip: Option<Tip>,
    last_tip: Option<Tip>,
    /// What the strip shows and since when, for its way in.
    pub strip: Option<(deck_strip::Kind, f64)>,
    /// Solid plates: Windows' transparency effects are off.
    pub solid: bool,
    /// The Frame panel's height, as measured last.
    pub panel_height: f32,
}

impl Deck {
    pub fn new(solid: bool) -> Self {
        Self {
            solid,
            ..Self::default()
        }
    }
}

pub fn plan(v: &View, canvas: Rect) -> Plan {
    deck::plan(canvas, v.palette.len(), v.framing.open, v.deck.moved)
}

/// Draws the bars over the canvas, then the tip and the message.
pub fn show(v: &mut View, ctx: &Context, plan: &Plan) {
    let layer = LayerId::new(Order::Middle, Id::new("deck"));
    let place = UiBuilder::new().layer_id(layer).max_rect(ctx.screen_rect());
    let ui = Ui::new(ctx.clone(), Id::new("deck"), place);
    v.deck.tip = None;
    top(v, &ui, plan);
    deck_strip::show(v, &ui, plan);
    low(v, &ui, plan);
    let tip = v.deck.tip.take();
    deck_plate::tip(ctx, tip, &mut v.deck.last_tip);
    if let Some((message, _)) = &v.note {
        deck_plate::note(ctx, plan.low, message);
    }
}

fn top(v: &mut View, ui: &Ui, plan: &Plan) {
    let mut bar = Bar::new(ui, "deck-tools", plan.tools, true);
    let grip = bar.take(GRIP_W - GAP, BUTTON, GAP);
    let held = ui.interact(grip, Id::new("deck-grip"), Sense::click_and_drag());
    if held.dragged() {
        v.deck.moved += held.drag_delta();
    } else if held.drag_stopped() {
        // Where it stopped, not how far past the window's edge the pointer went.
        let home = deck::plan(plan.canvas, v.palette.len(), false, Vec2::ZERO);
        v.deck.moved = plan.tools.min - home.tools.min;
    }
    if held.double_clicked() {
        v.deck.moved = Vec2::ZERO;
    }
    if held.dragged() {
        ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
    } else if held.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::Grab);
    }
    bar.line(SEPARATOR - GAP, GAP);
    for (tool, icon, name) in deck::TOOLS {
        let on = v.ed.tool == tool && !v.framing.is_inspecting();
        let look = if on { Look::Chosen } else { Look::Plain };
        let key = tool_key(&v.keys, tool).label();
        if bar.button(icon, name, &key, look).clicked() {
            commit_text(v);
            v.framing.exit_preview();
            v.ed.tool = tool;
        }
    }
    bar.finish(v);
    bear(ui, grip.center(), 20.0);
}

fn low(v: &mut View, ui: &Ui, plan: &Plan) {
    let mut bar = Bar::new(ui, "deck-low", plan.low, false);
    let look = Look::usable(v.ed.history.can_undo());
    let key = v.keys.undo.label();
    if bar.button(Icon::Undo, "Undo", &key, look).clicked() {
        v.ed.undo();
    }
    let look = Look::usable(v.ed.history.can_redo());
    let key = v.keys.redo.label();
    if bar.button(Icon::Redo, "Redo", &key, look).clicked() {
        v.ed.redo();
    }
    bar.line(SEPARATOR - GAP, GAP);
    zoom(v, &mut bar);
    bar.line(SEPARATOR - GAP, GAP);
    let seen = v.framing.is_inspecting();
    let (name, key, look) = if seen {
        ("Back to edit", "Esc", Look::Chosen)
    } else {
        ("Preview the result", "", Look::Plain)
    };
    if bar.button(Icon::Eye, name, key, look).clicked() {
        if seen {
            v.framing.exit_preview();
        } else {
            enter(v);
        }
        ui.ctx().request_repaint();
    }
    let look = match (v.framing.open, v.framing.style.enabled) {
        (true, _) => Look::Chosen,
        (false, true) => Look::Lit,
        _ => Look::Plain,
    };
    if bar.button(Icon::Frame, "Frame", "", look).clicked() {
        v.framing.open = !v.framing.open;
        ui.ctx().request_repaint();
    }
    bar.line(SEPARATOR - GAP, GAP);
    let resp = bar.button(Icon::Ocr, "Copy text", "", Look::Plain);
    if resp.clicked() {
        ui::ocr(v);
    }
    let key = v.keys.save.label();
    if bar.button(Icon::Save, "Save", &key, Look::Plain).clicked() {
        ui::save(v);
    }
    let r = bar.take(deck::COPY_W, BUTTON, 0.0);
    let resp = bar.sense(r, "Copy picture", &v.keys.copy.label(), true);
    let font = semibold_font(ui, 14.0);
    bar.key(r, Icon::Copy, "Copy", font, resp.hovered());
    if resp.clicked() {
        ui::copy(v);
    }
    bar.finish(v);
}

fn zoom(v: &mut View, bar: &mut Bar<'_>) {
    let vp = v.viewport;
    let resp = bar.button(Icon::Minus, "Zoom out", "Ctrl+−", Look::Plain);
    if resp.clicked() {
        active_zoom_mut(v).step(vp, false);
    }
    let r = bar.take(deck::PERCENT_W, BUTTON, GAP);
    let now = active_zoom(v);
    let grow = now.fit && now.scale < 0.999;
    let percent = format!("{}%", now.percent());
    let (name, key) = if grow {
        ("Actual size", v.keys.zoom_actual.label())
    } else {
        ("Fit to window", v.keys.zoom_fit.label())
    };
    let resp = bar.sense(r, name, &key, true);
    if resp.hovered() {
        bar.light(r, 0.1);
    }
    let font = FontId::proportional(14.0);
    bar.text(r.center(), percent, font, solid(glass::TEXT));
    if resp.clicked() {
        let zoom = active_zoom_mut(v);
        if grow {
            zoom.actual(vp);
        } else {
            zoom.fit(vp);
        }
    }
    let resp = bar.button(Icon::Plus, "Zoom in", "Ctrl++", Look::Plain);
    if resp.clicked() {
        active_zoom_mut(v).step(vp, true);
    }
}
