//! Drawing the glass plates over the canvas: their cached pictures, their shadows, the dark
//! tips and the short messages.

use std::collections::HashMap;

use egui::{pos2, vec2, Align2, Color32, Context, CornerRadius, FontId, Id, LayerId, Order};
use egui::{Painter, Pos2, Rect, Stroke, StrokeKind, TextureHandle, TextureOptions, Vec2};
use snaprkaps_core::{glass, Cut};

use crate::deck_bake::{Behind, Blurred, Mark, Sheet};
use crate::prefs_motion::windows_animates;
use crate::prefs_ui::glass::solid;

/// What the picture behind the plates looks like now; equal means nothing moved or changed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scene {
    /// The document's revision and the text being edited, or the preview's number.
    pub version: (u64, Option<usize>),
    pub preview: bool,
    /// Where the picture and its crop are on the screen, in pixels.
    pub picture: Rect,
    pub crop: Option<Rect>,
    pub cut: Cut,
    pub spotlight: bool,
}

struct Plate {
    area: Rect,
    ppp: f32,
    scene: Option<Scene>,
    marks: Vec<Mark>,
    sheet: Sheet,
    blurred: Option<Blurred>,
    texture: TextureHandle,
}

/// The plates of one window, by name.
#[derive(Default)]
pub struct Plates {
    made: HashMap<&'static str, Plate>,
}

/// One plate to draw.
pub struct Wanted<'a> {
    pub name: &'static str,
    pub rect: Rect,
    pub radius: f32,
    pub marks: &'a [Mark],
}

impl Plates {
    /// Draws the plate with its shadow. The picture behind is read only when it changed;
    /// without a `scene` the plate is solid.
    pub fn draw(&mut self, p: &Painter, want: &Wanted<'_>, scene: Option<Scene>, see: Behind<'_>) {
        let ppp = p.ctx().pixels_per_point();
        // On whole pixels, so the rim stays sharp.
        let min = (want.rect.min.to_vec2() * ppp).round().to_pos2();
        let size = (want.rect.size() * ppp).round().max(Vec2::splat(1.0));
        let area = Rect::from_min_size(min, size);
        let old = self.made.remove(want.name);
        let same = |o: &Plate| o.area == area && o.ppp == ppp && o.scene == scene;
        let plate = match old {
            Some(o) if same(&o) && o.marks == want.marks => o,
            old => {
                let solid = scene.is_none();
                // The same plate over another picture, or the same picture under other marks.
                let fits = old.as_ref().is_some_and(|o| {
                    let like = o.area.size() == size && o.ppp == ppp && o.marks == want.marks;
                    like && o.scene.is_none() == solid
                });
                let unmoved = old.as_ref().is_some_and(same);
                let (sheet, kept, texture) = match old {
                    Some(o) => (
                        fits.then_some(o.sheet),
                        o.blurred.filter(|_| unmoved),
                        Some(o.texture),
                    ),
                    None => (None, None, None),
                };
                let blurred = kept.or_else(|| scene.map(|_| Blurred::new(area, ppp, see)));
                let pixels = [size.x as usize, size.y as usize];
                let sheet = sheet
                    .unwrap_or_else(|| Sheet::new(pixels, ppp, want.radius, solid, want.marks));
                let image = sheet.over(blurred.as_ref());
                let texture = match texture {
                    Some(mut t) => {
                        t.set(image, TextureOptions::NEAREST);
                        t
                    }
                    None => p
                        .ctx()
                        .load_texture(want.name, image, TextureOptions::NEAREST),
                };
                Plate {
                    area,
                    ppp,
                    scene,
                    marks: want.marks.to_vec(),
                    sheet,
                    blurred,
                    texture,
                }
            }
        };
        let at = Rect::from_min_size((min.to_vec2() / ppp).to_pos2(), size / ppp);
        shadow(p, at, want.radius);
        let uv = Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0));
        p.image(plate.texture.id(), at, uv, Color32::WHITE);
        self.made.insert(want.name, plate);
    }
}

/// Black that darkens like this opacity does in CSS; the renderer mixes in linear light.
pub fn black(a: f32) -> Color32 {
    Color32::from_black_alpha(((1.0 - (1.0 - a).powf(2.2)) * 255.0).round() as u8)
}

/// The text colour at `a` of its strength on glass, for a button that cannot be used.
pub fn faint(a: f32) -> Color32 {
    let part = |v: u8| (43.0 + (f32::from(v) - 43.0) * a).round() as u8;
    solid(glass::TEXT.map(part))
}

fn shadow(p: &Painter, r: Rect, radius: f32) {
    for (y, blur, spread, a) in [(26, 54, -8.0, 0.42), (8, 18, 0.0, 0.24), (1, 2, 0.0, 0.4)] {
        let shape = r.expand(spread);
        let round = CornerRadius::same((radius + spread) as u8);
        let shadow = egui::epaint::Shadow {
            offset: [0, y],
            // A wider one than the shape leaves dark lines in egui's corners.
            blur: (blur as f32).min(shape.height() - 2.0) as u8,
            spread: 0,
            color: black(a),
        };
        p.add(shadow.as_shape(shape, round));
    }
}

/// The name of the control under the pointer, with its key.
#[derive(Clone, Debug, PartialEq)]
pub struct Tip {
    pub by: Rect,
    /// Under the control (the top bars) or over it.
    pub below: bool,
    pub name: String,
    pub key: String,
}

fn top_layer(ctx: &Context) -> Painter {
    ctx.layer_painter(LayerId::new(Order::Tooltip, Id::new("deck-tip")))
}

fn pill(p: &Painter, r: Rect, radius: u8) {
    let round = CornerRadius::same(radius);
    p.rect_filled(r, round, solid(glass::TIP_BG));
    let line = Stroke::new(1.0_f32, solid(glass::TIP_LINE));
    p.rect_stroke(r, round, line, StrokeKind::Outside);
}

/// Shows `tip`, fading in and out; `last` keeps it while it fades.
pub fn tip(ctx: &Context, tip: Option<Tip>, last: &mut Option<Tip>) {
    let time = if windows_animates() {
        glass::TIP_FADE_MS as f32 / 1000.0
    } else {
        0.0
    };
    let shown = ctx.animate_bool_with_time(Id::new("deck-tip"), tip.is_some(), time);
    if tip.is_some() {
        *last = tip;
    }
    let Some(tip) = last.as_ref().filter(|_| shown > 0.0) else {
        return;
    };
    let mut p = top_layer(ctx);
    p.set_opacity(shown);
    let color = solid(glass::TEXT);
    let name = p.layout_no_wrap(tip.name.clone(), FontId::proportional(13.0), color);
    let key = p.layout_no_wrap(tip.key.clone(), FontId::monospace(12.0), color);
    let (cap, gap) = if tip.key.is_empty() {
        (0.0, 0.0)
    } else {
        (key.size().x + 14.0, 8.0)
    };
    let size = vec2(20.0 + name.size().x + gap + cap, glass::TIP_H);
    let y = if tip.below {
        tip.by.bottom() + glass::TIP_GAP
    } else {
        tip.by.top() - glass::TIP_GAP - size.y
    };
    let screen = ctx.screen_rect();
    let x = (tip.by.center().x - size.x / 2.0).min(screen.right() - size.x - 8.0);
    let r = Rect::from_min_size(pos2(x.max(8.0), y), size);
    pill(&p, r, 9);
    let (middle, width) = (r.center().y, name.size().x);
    let at = pos2(r.left() + 10.0, middle - name.size().y / 2.0);
    p.galley(at, name, color);
    if cap > 0.0 {
        let at = pos2(r.left() + 10.0 + width + gap, middle - 11.0);
        let cap = Rect::from_min_size(at, vec2(cap, 22.0));
        let round = CornerRadius::same(6);
        p.rect_filled(cap.translate(vec2(0.0, 1.0)), round, Color32::BLACK);
        p.rect_filled(cap, round, solid(glass::CAP.0));
        p.galley(cap.center() - key.size() / 2.0, key, color);
    }
}

/// A short message ("Copied", "Save failed: …") centred over the bottom bar.
pub fn note(ctx: &Context, over: Rect, message: &str) {
    let p = top_layer(ctx);
    let room = (ctx.screen_rect().width() - 64.0).max(80.0);
    let color = solid(glass::TEXT);
    let text = p.layout(message.to_owned(), FontId::proportional(13.0), color, room);
    let size = text.size() + vec2(28.0, 14.0);
    let foot = pos2(over.center().x, over.top() - glass::TIP_GAP);
    let r = Align2::CENTER_BOTTOM.anchor_size(foot, size);
    pill(&p, r, (size.y / 2.0).min(16.0) as u8);
    p.galley(r.min + vec2(14.0, 7.0), text, color);
}
