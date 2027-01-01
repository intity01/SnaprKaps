//! The controls on the glass: buttons, the track with its light key, the yellow key, tips.

use snaprkaps_core::glass::{self, rgba, Rgba};
use snaprkaps_core::glass_icon::Icon;
use windows::Win32::Graphics::Direct2D::ID2D1Bitmap1;

use super::{Align, Area, Face, Kit, Painter};

const WHITE: Rgba = [1.0; 4];

fn white(a: f32) -> Rgba {
    [1.0, 1.0, 1.0, a]
}

fn black(a: f32) -> Rgba {
    [0.0, 0.0, 0.0, a]
}

/// What a button says about itself with its colour.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tone {
    #[default]
    Plain,
    /// Turned off, as a muted microphone.
    Off,
    /// Turned on, as drawing on the screen.
    On,
    /// Asks for a second click.
    Armed,
    /// On the yellow key.
    Key,
    /// A choice in a track that is not the chosen one.
    Other,
}

impl Tone {
    pub fn colour(self) -> Rgba {
        rgba(
            match self {
                Self::Plain => glass::TEXT,
                Self::Off => glass::OFF,
                Self::On => glass::ACCENT,
                Self::Armed => [255, 255, 255],
                Self::Key => glass::INK,
                Self::Other => glass::TEXT_2,
            },
            1.0,
        )
    }
}

impl Painter<'_> {
    /// The bear: hold it to move the bar.
    pub fn grip(&self, area: Area) {
        // Pixel art stays crisp only at whole steps: take the file that fits the screen.
        let want = 20.0 * self.scale;
        let fits = |side: f32| (want / side - (want / side).round()).abs();
        let side = |b: &ID2D1Bitmap1| {
            // SAFETY: plain getter on a live bitmap.
            unsafe { b.GetPixelSize() }.width as f32
        };
        let best = self
            .kit
            .logos
            .iter()
            .min_by(|a, b| fits(side(a)).total_cmp(&fits(side(b))));
        if let Some(logo) = best {
            let px = side(logo) * (want / side(logo)).round().max(1.0) / self.scale;
            let at = area.middle(px, px);
            let snap = |v: f32| (v * self.scale).round() / self.scale;
            self.picture(logo, Area::new(snap(at.x), snap(at.y), px, px), true);
        }
    }

    /// The quiet plate under a pointed or armed button.
    pub fn button_plate(&self, area: Area, tone: Tone, hovered: bool) {
        match tone {
            Tone::Armed => self.fill(area, 20.0, rgba(glass::ARMED, 1.0)),
            Tone::Key => self.key(area, hovered),
            _ if hovered => self.fill(area, 20.0, white(0.1)),
            _ => {}
        }
    }

    /// The one yellow key of a bar.
    fn key(&self, area: Area, hovered: bool) {
        self.ring_shadow(area, 20.0, 1.0, 1.0, 0.4);
        self.ring_shadow(area, 20.0, 4.0, 5.0, 0.26);
        let (top, bottom) = if hovered {
            glass::KEY_HOVER
        } else {
            glass::KEY
        };
        let (top, bottom) = (rgba(top, 1.0), rgba(bottom, 1.0));
        let line = 1.0 / area.h;
        let lit = glass::over(white(0.7), top);
        let dark = glass::over([120.0 / 255.0, 74.0 / 255.0, 0.0, 0.35], bottom);
        let stops = [
            (0.0, lit),
            (line, lit),
            (line * 1.6, top),
            (1.0 - line * 1.6, bottom),
            (1.0 - line, dark),
            (1.0, dark),
        ];
        self.fill_down(area, 20.0, &stops);
    }

    /// The groove of a track of choices.
    pub fn track(&self, area: Area) {
        let shade = |d: f32| {
            let soft = glass::falloff(d - 1.0, 1.5) * 0.45;
            black(1.0 - (1.0 - glass::GROOVE) * (1.0 - soft))
        };
        let mut stops: Vec<(f32, Rgba)> = (0..7)
            .map(|y| (y as f32 / area.h, shade(y as f32)))
            .collect();
        stops.push((1.0, black(glass::GROOVE)));
        self.fill_down(area, 20.0, &stops);
        self.frame(area, 20.0, 1.0, black(0.12));
        let edge = [(0.0, white(0.0)), (0.86, white(0.0)), (1.0, white(0.07))];
        let (from, to) = ((0.0, area.y), (0.0, area.y + area.h));
        if let Ok(brush) = self.gradient(from, to, &edge) {
            let r = area.inset(0.5).rounded(19.5);
            // SAFETY: the caller holds an open drawing block.
            unsafe { self.dc.DrawRoundedRectangle(&r, &brush, 1.0, None) };
        }
    }

    /// The light key on the chosen one. `choice` is that button's whole box.
    pub fn thumb(&self, choice: Area) {
        let area = choice.inset(3.0);
        self.ring_shadow(area, 17.0, 1.0, 1.5, 0.42);
        self.ring_shadow(area, 17.0, 3.0, 4.0, 0.2);
        let line = 1.0 / area.h;
        let top = glass::over(white(0.38), white(0.27));
        let stops = [
            (0.0, top),
            (line, top),
            (line * 1.6, white(0.268)),
            (1.0, white(0.14)),
        ];
        self.fill_down(area, 17.0, &stops);
    }

    /// The line between two groups, centred on `x`.
    pub fn separator(&self, x: f32, middle: f32) {
        let h = glass::SEPARATOR_H;
        let area = Area::new(x - 0.5, middle - h / 2.0, 1.0, h);
        let (mid, none) = (white(0.28), white(0.0));
        self.fill_down(
            area,
            0.0,
            &[(0.0, none), (0.25, mid), (0.75, mid), (1.0, none)],
        );
    }

    /// An app's own icon, or a plate with its first letter until the icon is there.
    pub fn app(&self, area: Area, icon: Option<&ID2D1Bitmap1>, letter: Option<char>) {
        if let Some(bmp) = icon {
            return self.picture(bmp, area, false);
        }
        self.fill(area, 8.0, white(0.16));
        if let Some(c) = letter {
            let c = c.to_string();
            self.text(
                &c,
                Face::Letter,
                Align::Centre,
                area,
                rgba(glass::TEXT, 1.0),
            );
        }
    }

    /// A small number on a dark plate in the lower right corner of `button`.
    pub fn badge(&self, button: Area, count: usize) {
        let w = if count > 9 { 17.0 } else { 14.0 };
        let area = Area::new(
            button.x + button.w - w - 3.0,
            button.y + button.h - 17.0,
            w,
            14.0,
        );
        self.fill(area, 7.0, rgba(glass::TIP_BG, 1.0));
        let n = count.min(99).to_string();
        self.text(&n, Face::Number, Align::Centre, area, WHITE);
    }

    /// The number inside a screen icon.
    pub fn screen_number(&self, button: Area, n: u8, c: Rgba) {
        let (cx, cy) = button.centre();
        let area = Area::new(cx - 10.0, cy - 6.5, 20.0, 11.0);
        self.text(&n.to_string(), Face::Number, Align::Centre, area, c);
    }

    /// A short word in place of an icon.
    pub fn word(&self, button: Area, word: &str, c: Rgba) {
        let area = Area::new(button.x, button.y - 0.5, button.w, button.h);
        self.text(word, Face::Cap, Align::Centre, area, c);
    }

    /// A name with its key, on an opaque dark plate.
    pub fn tip(&self, area: Area, name: &str, key: &str) {
        self.ring_shadow(area.inset(-1.0), 10.0, 5.0, 6.0, 0.4);
        self.fill(area.inset(-1.0), 10.0, rgba(glass::TIP_LINE, 1.0));
        self.fill(area, 9.0, rgba(glass::TIP_BG, 1.0));
        let text = Area::new(area.x + 10.0, area.y - 0.5, area.w, area.h);
        self.text(name, Face::Small, Align::Left, text, rgba(glass::TEXT, 1.0));
        if !key.is_empty() {
            let w = cap_width(self.kit, key);
            let cap = Area::new(area.x + area.w - 10.0 - w, area.y, w, area.h);
            self.key_cap(cap.middle(w, 22.0), key);
        }
    }

    fn key_cap(&self, area: Area, key: &str) {
        let (top, bottom) = (rgba(glass::CAP.0, 1.0), rgba(glass::CAP.1, 1.0));
        let under = Area::new(area.x, area.y + 1.0, area.w, area.h);
        self.fill(under, 6.0, rgba([0x05, 0x05, 0x07], 1.0));
        let line = 1.0 / area.h;
        let lit = glass::over(white(0.22), top);
        let stops = [(0.0, lit), (line, lit), (line * 1.6, top), (1.0, bottom)];
        self.fill_down(area, 6.0, &stops);
        self.text(key, Face::Cap, Align::Centre, area, rgba(glass::TEXT, 1.0));
    }

    /// Icon and words of a button, centred as one piece.
    pub fn face(&self, area: Area, icon: Option<(Icon, f32)>, words: &str, tone: Tone) {
        let c = tone.colour();
        let font = if tone == Tone::Key {
            Face::Strong
        } else {
            Face::Body
        };
        let text_w = if words.is_empty() {
            0.0
        } else {
            self.kit.measure(words, font)
        };
        let icon_w = icon.map_or(0.0, |(_, size)| size);
        let gap = if words.is_empty() || icon.is_none() {
            0.0
        } else {
            8.0
        };
        let mut row = area.middle(icon_w + gap + text_w, area.h);
        if let Some((icon, size)) = icon {
            let cell = Area::new(row.x, row.y, size, row.h);
            self.icon(icon, cell, size, c);
            row.x += size + gap;
        }
        if !words.is_empty() {
            // Capitals and digits sit in the middle half a pixel higher than the line does.
            let text = Area::new(row.x, row.y - 0.5, text_w + 2.0, row.h);
            self.text(words, font, Align::Left, text, c);
        }
    }
}

fn cap_width(kit: &Kit, key: &str) -> f32 {
    (kit.measure(key, Face::Cap) + 14.0).ceil()
}

/// Width of [`Painter::tip`] for this name and key.
pub fn tip_width(kit: &Kit, name: &str, key: &str) -> f32 {
    let cap = if key.is_empty() {
        0.0
    } else {
        8.0 + cap_width(kit, key)
    };
    (kit.measure(name, Face::Small) + 20.0 + cap).ceil()
}
