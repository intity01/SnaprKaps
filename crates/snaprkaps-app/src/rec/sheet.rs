//! The recording bar as a list of parts with their places, in logical pixels. Pure: the window
//! asks it what is under the pointer and the painter draws it.

use snaprkaps_core::glass::{self, BAR_H, BUTTON, CHOICE_W, GAP, GRIP_W, PAD, SEPARATOR};
use snaprkaps_core::glass_icon::Icon;
use snaprkaps_overlay::glass::{Area, Face, Tone};

use super::bar_cmd::BarCmd;

/// Width of a text in a face, from the kit that draws it.
pub type Measure<'a> = &'a dyn Fn(&str, Face) -> f32;

#[derive(Clone, Debug, PartialEq)]
pub enum What {
    Grip,
    Button {
        icon: Option<(Icon, f32)>,
        /// The red dot of the Record key.
        dot: bool,
        words: String,
        /// A small icon after the words.
        after: Option<Icon>,
        tone: Tone,
    },
    /// One of the choices in a track.
    Choice {
        icon: Option<Icon>,
        words: String,
        on: bool,
    },
    Clock {
        words: String,
        paused: bool,
        warn: bool,
    },
    Meter,
    /// The clip's first frame.
    Picture,
    Say {
        title: String,
        note: String,
    },
    /// A line of a menu.
    Line {
        words: String,
        note: String,
        on: bool,
    },
    Colour {
        index: usize,
        on: bool,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub area: Area,
    pub what: What,
    /// What a click asks for.
    pub cmd: Option<BarCmd>,
    /// What a right click asks for.
    pub more: Option<BarCmd>,
    pub name: String,
    pub key: &'static str,
}

/// One piece of glass: the bar, or the panel that belongs to it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sheet {
    pub w: f32,
    pub h: f32,
    pub radius: f32,
    pub parts: Vec<Part>,
    pub tracks: Vec<Area>,
    /// Upright lines between groups.
    pub lines: Vec<f32>,
    /// Level lines between groups of a menu.
    pub rules: Vec<f32>,
}

impl Sheet {
    /// The part at `at` that does something.
    pub fn hit(&self, at: (f32, f32)) -> Option<usize> {
        self.parts
            .iter()
            .position(|p| p.cmd.is_some() && p.area.contains(at))
    }

    /// The part at `at` that has a name to show.
    pub fn named(&self, at: (f32, f32)) -> Option<usize> {
        self.parts
            .iter()
            .position(|p| !p.name.is_empty() && p.area.contains(at))
    }

    /// Where the light key of each track rests: left edge and width.
    pub fn thumbs(&self) -> Vec<(f32, f32)> {
        let chosen = |p: &&Part| matches!(p.what, What::Choice { on: true, .. });
        let spots = self.parts.iter().filter(chosen);
        spots.map(|p| (p.area.x, p.area.w)).collect()
    }
}

/// Lays parts out from left to right, the way the mock-up's row does.
pub struct Row<'a> {
    pub measure: Measure<'a>,
    x: f32,
    sheet: Sheet,
}

impl<'a> Row<'a> {
    pub fn new(measure: Measure<'a>) -> Self {
        Self {
            measure,
            x: PAD,
            sheet: Sheet {
                h: BAR_H,
                radius: glass::BAR_RADIUS,
                ..Sheet::default()
            },
        }
    }

    pub fn finish(mut self) -> Sheet {
        self.sheet.w = (self.x - GAP + PAD).ceil();
        self.sheet
    }

    /// Adds a part `w` wide; the last one added can still be given a name and commands.
    pub fn add(&mut self, w: f32, what: What) -> &mut Part {
        let area = Area::new(self.x, PAD, w, BUTTON);
        self.x += w + GAP;
        self.sheet.parts.push(Part {
            area,
            what,
            cmd: None,
            more: None,
            name: String::new(),
            key: "",
        });
        let last = self.sheet.parts.len() - 1;
        &mut self.sheet.parts[last]
    }

    /// Moves what comes next `by` closer.
    pub fn tighten(&mut self, by: f32) {
        self.x -= by;
    }

    pub fn grip(&mut self) {
        self.add(GRIP_W, What::Grip);
    }

    pub fn separator(&mut self) {
        self.sheet
            .lines
            .push(self.x - GAP + (SEPARATOR + GAP) / 2.0);
        self.x += SEPARATOR;
    }

    pub fn icon(&mut self, icon: Icon, tone: Tone, name: impl Into<String>, cmd: BarCmd) {
        let what = What::Button {
            icon: Some((icon, 20.0)),
            dot: false,
            words: String::new(),
            after: None,
            tone,
        };
        let part = self.add(BUTTON, what);
        (part.name, part.cmd) = (name.into(), Some(cmd));
    }

    /// A button with words; `cmd` is `None` when it cannot be used now.
    pub fn words(
        &mut self,
        words: &str,
        after: Option<Icon>,
        tone: Tone,
        name: &str,
        cmd: Option<BarCmd>,
    ) {
        let tail = after.map_or(0.0, |_| 8.0 + 14.0);
        let w = (self.measure)(words, Face::Body) + tail + 28.0;
        let what = What::Button {
            icon: None,
            dot: false,
            words: words.into(),
            after,
            tone,
        };
        let part = self.add(w.ceil(), what);
        (part.name, part.cmd) = (name.into(), cmd);
    }

    /// The trash after its first click.
    pub fn armed(&mut self, words: &str, name: &str, cmd: BarCmd) {
        let w = 14.0 + 20.0 + 8.0 + (self.measure)(words, Face::Body) + 14.0;
        let what = What::Button {
            icon: Some((Icon::Trash, 20.0)),
            dot: false,
            words: words.into(),
            after: None,
            tone: Tone::Armed,
        };
        let part = self.add(w.ceil(), what);
        (part.name, part.cmd) = (name.into(), Some(cmd));
    }

    /// The keyboard key of the part added last.
    pub fn shortcut(&mut self, key: &'static str) {
        if let Some(part) = self.sheet.parts.last_mut() {
            part.key = key;
        }
    }

    /// What a right click on the part added last asks for.
    pub fn right_click(&mut self, cmd: BarCmd) {
        if let Some(part) = self.sheet.parts.last_mut() {
            part.more = Some(cmd);
        }
    }

    /// The bar's one yellow key, with a red dot or an icon before its word.
    pub fn key(&mut self, icon: Option<Icon>, words: &str, name: &str, cmd: BarCmd) {
        let lead = if icon.is_some() { 18.0 } else { 10.0 };
        let w = 14.0 + lead + 8.0 + (self.measure)(words, Face::Strong) + 18.0;
        let what = What::Button {
            icon: icon.map(|i| (i, 18.0)),
            dot: icon.is_none(),
            words: words.into(),
            after: None,
            tone: Tone::Key,
        };
        let part = self.add(w.ceil(), what);
        (part.name, part.cmd) = (name.into(), Some(cmd));
    }

    /// A track of choices: icon or word, name, chosen, command.
    pub fn track(&mut self, choices: &[(Option<Icon>, &str, &str, bool, BarCmd)]) {
        let from = self.x;
        for (icon, words, name, on, cmd) in choices {
            let w = if words.is_empty() {
                CHOICE_W
            } else {
                ((self.measure)(words, Face::Body) + 28.0).max(CHOICE_W)
            };
            let what = What::Choice {
                icon: *icon,
                words: (*words).into(),
                on: *on,
            };
            let part = self.add(w.ceil(), what);
            (part.name, part.cmd) = ((*name).into(), Some(*cmd));
            self.x -= GAP;
        }
        let track = Area::new(from, PAD, self.x - from, BUTTON);
        self.sheet.tracks.push(track);
        self.x += GAP;
    }

    /// Words with an optional second line.
    pub fn say(&mut self, title: &str, note: &str) -> &mut Part {
        let title_w = (self.measure)(title, Face::Body);
        let w = title_w.max((self.measure)(note, Face::Small)) + 20.0;
        let what = What::Say {
            title: title.into(),
            note: note.into(),
        };
        self.add(w.ceil(), what)
    }
}
