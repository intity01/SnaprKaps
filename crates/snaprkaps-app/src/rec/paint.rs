//! Draws a [`Sheet`] on its glass.

use snaprkaps_core::glass::{self, mix, rgba};
use snaprkaps_overlay::glass::{Align, Area, Face, Painter, Tone};
use snaprkaps_record::INK_COLORS;
use windows::Win32::Graphics::Direct2D::ID2D1Bitmap1;

use super::motion::Frame;
use super::sheet::{Part, Sheet, What};

/// Bars of the sound meter.
pub const LEVELS: usize = 7;

/// What a sheet shows besides its own parts.
#[derive(Clone, Default)]
pub struct Extras {
    /// The last sound levels, oldest first, from 0 to 1.
    pub levels: [f32; LEVELS],
    /// The saved clip's first frame.
    pub picture: Option<ID2D1Bitmap1>,
}

/// Draws the parts of `s` with its left edge at `dx`.
pub fn sheet(p: &Painter<'_>, s: &Sheet, dx: f32, f: &Frame, extras: &Extras) {
    let at = |a: Area| Area::new(a.x + dx, a.y, a.w, a.h);
    for track in &s.tracks {
        p.track(at(*track));
        let thumb = Area::new(f.thumb.0, track.y, f.thumb.1, track.h);
        p.thumb(at(thumb));
    }
    for x in &s.lines {
        p.separator(x + dx, s.h / 2.0);
    }
    for y in &s.rules {
        let line = Area::new(20.0, y - 0.5, s.w - 40.0, 1.0);
        p.fill(at(line), 0.0, [1.0, 1.0, 1.0, 0.16]);
    }
    for (i, part) in s.parts.iter().enumerate() {
        let pointed = f.pointed == Some(i) && part.cmd.is_some();
        let area = at(part.area);
        let held = f.held.filter(|(h, _)| *h == i).map_or(1.0, |(_, z)| z);
        p.faded(room_for(part, s.w, f.width), |p| {
            p.zoomed(area.centre(), held, |p| {
                one(p, part, area, pointed, extras);
            });
        });
    }
}

/// Strength of a part while the glass is still `now` wide on its way to `full`: what has no room
/// yet comes in when it fits, instead of being cut by the edge.
fn room_for(part: &Part, full: f32, now: f32) -> f32 {
    if now >= full {
        return 1.0;
    }
    let right = part.area.x + part.area.w;
    ((now - right) / (glass::PAD / 2.0)).clamp(0.0, 1.0)
}

fn one(p: &Painter<'_>, part: &Part, area: Area, pointed: bool, extras: &Extras) {
    let text = rgba(glass::TEXT, 1.0);
    let note = rgba(glass::NOTE, 1.0);
    match &part.what {
        What::Grip => p.grip(area),
        What::Button {
            icon,
            dot,
            words,
            after,
            tone,
        } => {
            p.button_plate(area, *tone, pointed);
            let mut room = area;
            if *tone == Tone::Key {
                // As in the mock-up: 14 before the dot or icon, 18 after the word.
                room = Area::new(area.x - 2.0, area.y, area.w, area.h);
            }
            if *dot {
                let x = area.x + 14.0;
                p.dot((x + 5.0, area.centre().1), 5.0, rgba(glass::REC_DOT, 1.0));
                room = Area::new(x + 18.0, area.y, area.w - 50.0, area.h);
            }
            if let Some(after) = after {
                let cell = Area::new(area.x + area.w - 28.0, area.y, 14.0, area.h);
                p.icon(*after, cell, 14.0, tone.colour());
                room = Area::new(area.x, area.y, area.w - 22.0, area.h);
            }
            p.face(room, *icon, words, *tone);
        }
        What::Choice { icon, words, on } => {
            let tone = if *on || pointed {
                Tone::Plain
            } else {
                Tone::Other
            };
            p.face(area, icon.map(|i| (i, 20.0)), words, tone);
        }
        What::Clock {
            words,
            paused,
            warn,
        } => {
            let dot = if *paused { glass::PAUSED } else { glass::LIVE };
            if *warn {
                // Coral words are too faint over a white page; a red plate is not.
                p.button_plate(area, Tone::Armed, false);
            }
            let y = area.centre().1;
            p.dot((area.x + 13.0, y), 5.0, rgba(dot, 1.0));
            let ink = match (warn, paused) {
                (true, _) => Tone::Armed.colour(),
                (_, true) => note,
                _ => text,
            };
            let room = Area::new(area.x + 27.0, area.y - 0.5, area.w - 27.0, area.h);
            p.text(words, Face::Clock, Align::Left, room, ink);
        }
        What::Meter => {
            for (i, level) in extras.levels.iter().enumerate() {
                let h = 22.0 * (0.2 + 0.8 * level.clamp(0.0, 1.0));
                let x = area.x + 2.0 + i as f32 * 5.5;
                let bar = Area::new(x, area.centre().1 - h / 2.0, 3.0, h);
                p.fill(bar, 1.5, rgba(glass::OK, 1.0));
            }
        }
        What::Picture => {
            let frame = area.middle(60.0, 36.0);
            match &extras.picture {
                Some(bmp) => p.photo(bmp, frame, 11.0),
                None => p.fill(frame, 11.0, [1.0, 1.0, 1.0, 0.16]),
            }
            let edge = if pointed { 0.8 } else { 0.3 };
            p.frame(frame, 11.0, 1.0, [1.0, 1.0, 1.0, edge]);
        }
        What::Say { title, note: small } => {
            let room = Area::new(area.x + 8.0, area.y - 0.5, area.w - 8.0, area.h);
            if small.is_empty() {
                return p.text(title, Face::Body, Align::Left, room, text);
            }
            let top = Area::new(room.x, area.y + 3.0, room.w, 17.0);
            p.text(title, Face::Body, Align::Left, top, text);
            let low = Area::new(room.x, area.y + 20.5, room.w, 16.0);
            p.text(small, Face::Small, Align::Left, low, note);
        }
        What::Line {
            words,
            note: small,
            on,
        } => {
            if pointed {
                p.fill(area, 12.0, [1.0, 1.0, 1.0, 0.11]);
            }
            let ink = if *on { rgba(glass::ACCENT, 1.0) } else { text };
            let room = Area::new(area.x + 12.0, area.y - 0.5, area.w - 24.0, area.h);
            p.text(words, Face::Body, Align::Left, room, ink);
            p.text(small, Face::Small, Align::Right, room, note);
        }
        What::Colour { index, on } => {
            let Some([r, g, b, _]) = INK_COLORS.get(*index) else {
                return;
            };
            let c = rgba([*r, *g, *b], 1.0);
            let middle = area.centre();
            if *on || pointed {
                let ring = if *on { 1.0 } else { 0.4 };
                let ring = mix([1.0, 1.0, 1.0, 0.0], [1.0; 4], ring);
                p.frame(area.middle(26.0, 26.0), 13.0, 2.0, ring);
            }
            p.dot(middle, 9.0, c);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::steps::{bar, tests::ready_view};
    use super::*;

    #[test]
    fn bar_never_shows_a_cut_button_while_it_grows() {
        let s = bar(&ready_view(), &|s, _| s.chars().count() as f32 * 7.0);
        for part in &s.parts {
            let right = part.area.x + part.area.w;
            assert_eq!(room_for(part, s.w, right - 1.0), 0.0, "cut: not there");
            assert_eq!(room_for(part, s.w, s.w), 1.0, "at rest: all there");
            // The spring dips a little under its end; that must not flicker.
            assert_eq!(room_for(part, s.w, s.w - 2.0), 1.0);
        }
    }
}
