//! Keeping the window's canvas pixels and GPU tiles in step with the document, and showing the
//! glass bars what is behind them.

use snaprkaps_annotate::canvas::{Canvas, Dirty};
use snaprkaps_annotate::{export, Cut, Image, Mask, Shape, Zoom};

use super::View;
use crate::deck_plate::{Scene, Wanted};
use crate::nav;
use crate::tiles::Tiles;
use crate::ui::DESK;

impl View {
    /// Turns the picture to match the document after a turn, or after one was undone.
    pub fn follow_turns(&mut self) {
        let quarters = (4 + self.ed.doc.turns - self.base_turns) % 4;
        if quarters == 0 {
            return;
        }
        self.base = self.base.turned(quarters);
        self.base_turns = self.ed.doc.turns;
        (self.cpu, self.canvas, self.rendered) = (None, None, None);
        self.zoom = Zoom::new((self.base.width, self.base.height));
        self.pan = None;
    }

    /// The image as it would be exported now, framed if this window's frame is on.
    pub fn exported(&mut self) -> Image {
        self.follow_turns();
        let picture = export::export(&self.base, &self.ed.doc, self.fonts.as_deref());
        let (framed, warning) = self.framing.apply(picture);
        if let Some(message) = warning {
            self.warn(message);
        }
        framed
    }

    /// Draws the canvas into `rect` at `scale`, rendering it again first if the document
    /// changed. A text shape being edited is hidden: the text box shows it instead.
    pub fn paint_canvas(&mut self, painter: &egui::Painter, rect: egui::Rect, scale: f32) {
        let editing = self.text.as_ref().and_then(|t| t.index);
        let key = (self.ed.revision, editing);
        if self.rendered != Some(key) || self.canvas.is_none() {
            let mut shapes = self.ed.doc.shapes.clone();
            if let Some(i) = editing {
                if let Some(Shape::Text { text, .. }) = shapes.get_mut(i) {
                    text.clear();
                }
            }
            let fonts = self.fonts.as_deref();
            // Only the shapes added on top are drawn, and only their area is uploaded.
            let dirty = match &mut self.cpu {
                Some(c) => c.update(&self.base, &shapes, fonts),
                None => {
                    self.cpu = Some(Canvas::new(&self.base, &shapes, fonts));
                    Dirty::All
                }
            };
            let cpu = self.cpu.as_ref().expect("set just above");
            match &mut self.canvas {
                Some(t) => t.update(cpu, dirty),
                None => self.canvas = Some(Tiles::new(&self.ctx, cpu)),
            }
            self.rendered = Some(key);
        }
        if let Some(t) = &self.canvas {
            t.paint(painter, rect, scale);
        }
    }

    /// Draws a glass plate over the canvas.
    pub fn plate(&mut self, p: &egui::Painter, want: &Wanted<'_>) {
        let mut plates = std::mem::take(&mut self.deck.plates);
        let scene = (!self.deck.solid).then(|| self.scene(p.ctx().pixels_per_point()));
        plates.draw(p, want, scene, &|x, y| {
            scene.map_or([0.0; 3], |s| self.behind(&s, x, y))
        });
        self.deck.plates = plates;
    }

    fn scene(&self, ppp: f32) -> Scene {
        if let Some((made, _, size)) = self.framing.preview.small() {
            let map = nav::map_zoom(&self.framing.preview.zoom, self.viewport, size, ppp);
            return Scene {
                version: (made, None),
                preview: true,
                picture: map.rect * ppp,
                crop: None,
                cut: Cut::Rect,
                spotlight: false,
            };
        }
        let map = nav::map(self, ppp);
        let mask = self.ed.doc.mask;
        let crop = self.ed.crop_preview().or(self.ed.doc.crop);
        Scene {
            version: self.rendered.unwrap_or_default(),
            preview: false,
            picture: map.rect * ppp,
            // Without a crop a shape is cut from the whole picture.
            crop: crop
                .map(|c| map.rect(c) * ppp)
                .or((mask != Mask::default()).then_some(map.rect * ppp)),
            cut: mask.cut,
            spotlight: mask.spotlight,
        }
    }

    /// The colour the canvas shows at a screen pixel.
    fn behind(&self, scene: &Scene, x: f32, y: f32) -> [f32; 3] {
        let at = egui::pos2(x, y);
        let part = |c: [u8; 3]| c.map(|v| f32::from(v) / 255.0);
        let desk = part([DESK.r(), DESK.g(), DESK.b()]);
        if !scene.picture.contains(at) {
            return desk;
        }
        let along = (at - scene.picture.min) / scene.picture.size();
        let cell = |t: f32, n: usize| ((t * n as f32) as usize).min(n.saturating_sub(1));
        if scene.preview {
            let Some((_, small, _)) = self.framing.preview.small() else {
                return desk;
            };
            let [w, h] = small.size;
            let c = small[(cell(along.x, w), cell(along.y, h))];
            return part([c.r(), c.g(), c.b()]);
        }
        let Some(cpu) = &self.cpu else { return desk };
        let (w, h) = (cpu.width() as usize, cpu.height() as usize);
        let c = part(cpu.pixel(cell(along.x, w) as u32, cell(along.y, h) as u32));
        // Outside the crop the picture is dimmed, as dark as `paint::crop` makes it.
        let keep = if scene.spotlight { 0.36 } else { 0.66 };
        match scene.crop {
            Some(crop) if outside(scene.cut, crop, at) => c.map(|v| v * keep),
            _ => c,
        }
    }
}

fn outside(cut: Cut, crop: egui::Rect, at: egui::Pos2) -> bool {
    let p = at - crop.min;
    !crop.contains(at) || cut.coverage(p.x, p.y, crop.width(), crop.height()) < 0.5
}
