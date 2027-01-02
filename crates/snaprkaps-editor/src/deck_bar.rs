//! One glass bar being put together: its controls first, then the plate with their marks, then
//! the icons and words on it.

use egui::{pos2, vec2, Align2, Color32, FontId, Id, Pos2, Rect, Response, Sense, Stroke, Ui};
use egui::{StrokeKind, WidgetInfo, WidgetType};
use snaprkaps_core::glass::{self, BUTTON, GAP, PAD};
use snaprkaps_core::glass_icon::Icon;

use crate::deck_bake::Mark;
use crate::deck_plate::{faint, Tip, Wanted};
use crate::prefs_ui::glass as pieces;
use crate::prefs_ui::glass::solid;
use crate::view::View;

/// How a button looks besides its icon.
#[derive(Clone, Copy, PartialEq)]
pub enum Look {
    Plain,
    Chosen,
    /// Something is on, though the button itself is not chosen.
    Lit,
    Off,
}

impl Look {
    /// Plain when it can be used.
    pub fn usable(can: bool) -> Self {
        if can {
            Self::Plain
        } else {
            Self::Off
        }
    }
}

enum Ink {
    Icon(Pos2, f32, Icon, Color32),
    Text(Pos2, String, FontId, Color32),
    Fill(Rect, Color32),
    Focus(Rect),
}

pub struct Bar<'a> {
    pub ui: &'a Ui,
    name: &'static str,
    rect: Rect,
    /// Where the bar is drawn while it is still on its way to `rect`.
    shift: f32,
    /// Tips go under the bar.
    below: bool,
    x: f32,
    marks: Vec<Mark>,
    ink: Vec<Ink>,
    tip: Option<Tip>,
}

impl<'a> Bar<'a> {
    pub fn new(ui: &'a Ui, name: &'static str, rect: Rect, below: bool) -> Self {
        // Keeps presses between the buttons from reaching the canvas.
        ui.interact(rect, Id::new((name, "plate")), Sense::click_and_drag());
        Self {
            ui,
            name,
            rect,
            shift: 0.0,
            below,
            x: rect.left() + PAD,
            marks: Vec::new(),
            ink: Vec::new(),
            tip: None,
        }
    }

    /// Starts `pad` from the end, drawn `shift` below its place.
    pub fn starting(mut self, pad: f32, shift: f32) -> Self {
        self.x = self.rect.left() + pad;
        self.shift = shift;
        self
    }

    /// The next `w` points of the bar, `h` high, then `gap`.
    pub fn take(&mut self, w: f32, h: f32, gap: f32) -> Rect {
        let min = pos2(self.x, self.rect.center().y - h / 2.0);
        self.x += w + gap;
        Rect::from_min_size(min, vec2(w, h))
    }

    fn on_plate(&self, r: Rect) -> Rect {
        r.translate(-self.rect.min.to_vec2())
    }

    /// A separator, `room` wide with the space around it.
    pub fn line(&mut self, room: f32, gap: f32) {
        let r = self.take(room, 0.0, gap);
        let at = self.on_plate(r).center();
        self.marks.push(Mark::Line(at));
    }

    /// A control at `r`; its name and key show in a tip.
    pub fn sense(&mut self, r: Rect, name: &str, key: &str, enabled: bool) -> Response {
        let sense = if enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let resp = self.ui.interact(r, Id::new((self.name, name)), sense);
        resp.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, name));
        if (resp.hovered() && !resp.is_pointer_button_down_on()) || resp.has_focus() {
            self.tip = Some(Tip {
                by: Rect::from_x_y_ranges(r.x_range(), self.rect.y_range()),
                below: self.below,
                name: name.to_owned(),
                key: key.to_owned(),
            });
        }
        if resp.has_focus() {
            self.ink.push(Ink::Focus(r));
        }
        resp
    }

    /// The words on the last control already say what its tip would.
    pub fn no_tip(&mut self) {
        self.tip = None;
    }

    /// White at `a` on the plate.
    pub fn light(&mut self, r: Rect, a: f32) {
        self.marks.push(Mark::Light(self.on_plate(r), a));
    }

    pub fn button(&mut self, icon: Icon, name: &str, key: &str, look: Look) -> Response {
        let r = self.take(BUTTON, BUTTON, GAP);
        self.small(r, icon, name, key, look)
    }

    /// Like [`Bar::button`], at a place already taken; the icon shrinks with it.
    pub fn small(&mut self, r: Rect, icon: Icon, name: &str, key: &str, look: Look) -> Response {
        let resp = self.sense(r, name, key, look != Look::Off);
        if look == Look::Chosen {
            self.marks.push(Mark::Thumb(self.on_plate(r)));
        } else if resp.hovered() && look != Look::Off {
            self.light(r, 0.1);
        }
        let color = match look {
            Look::Plain => solid(glass::TEXT),
            Look::Chosen | Look::Lit => solid(glass::ACCENT),
            Look::Off => faint(0.36),
        };
        let side = (r.width() - 14.0).clamp(18.0, 20.0);
        self.ink.push(Ink::Icon(r.center(), side, icon, color));
        resp
    }

    /// The yellow key, `icon` and `word` on it.
    pub fn key(&mut self, r: Rect, icon: Icon, word: &str, font: FontId, hovered: bool) {
        self.marks.push(Mark::Key(self.on_plate(r), hovered));
        let ink = solid(glass::INK);
        let at = r.left_center() + vec2(23.0, 0.0);
        self.ink.push(Ink::Icon(at, 18.0, icon, ink));
        self.text(r.center() + vec2(12.0, 0.0), word, font, ink);
    }

    pub fn text(&mut self, at: Pos2, text: impl Into<String>, font: FontId, color: Color32) {
        self.ink.push(Ink::Text(at, text.into(), font, color));
    }

    /// A pill, or a dot when it is square.
    pub fn fill(&mut self, r: Rect, color: Color32) {
        self.ink.push(Ink::Fill(r, color));
    }

    /// Draws the plate, then everything on it.
    pub fn finish(self, v: &mut View) {
        let (p, down) = (self.ui.painter(), vec2(0.0, self.shift));
        let want = Wanted {
            name: self.name,
            rect: self.rect.translate(down),
            radius: self.rect.height() / 2.0,
            marks: &self.marks,
        };
        v.plate(p, &want);
        for ink in self.ink {
            match ink {
                Ink::Icon(at, side, icon, color) => pieces::icon(p, at + down, side, icon, color),
                Ink::Text(at, text, font, color) => {
                    p.text(at + down, Align2::CENTER_CENTER, text, font, color);
                }
                Ink::Fill(r, color) => {
                    p.rect_filled(r.translate(down), r.height() / 2.0, color);
                }
                Ink::Focus(r) => {
                    let line = Stroke::new(2.0_f32, solid(glass::ACCENT));
                    let round = r.height() / 2.0;
                    p.rect_stroke(r.translate(down), round, line, StrokeKind::Outside);
                }
            }
        }
        if self.tip.is_some() {
            v.deck.tip = self.tip;
        }
    }
}
