//! What opens over the recording bar: sizes and frame rates, sound devices, drawing tools.

use snaprkaps_core::glass::{GAP, MENU_RADIUS, MENU_ROW, MENU_W, PAD};
use snaprkaps_core::glass_icon::Icon;
use snaprkaps_overlay::glass::{Area, Face, Tone};
use snaprkaps_record::{InkTool, RecordFormat, RecordSize, INK_COLORS};

use super::bar_cmd::{BarCmd, BarPhase, BarViewState, DeviceMenu, Menu, MAX_MENU_DEVICES, SIZES};
use super::sheet::{Measure, Part, Row, Sheet, What};

const ROW_GAP: f32 = 2.0;
/// Room of a level line, with the space above and below it.
const RULE: f32 = 11.0;

/// The panel that belongs to `view`, if one is open.
pub fn panel(view: &BarViewState, measure: Measure<'_>) -> Option<Sheet> {
    match (view.phase, &view.menu) {
        (BarPhase::Setup, Some(Menu::Video)) => Some(video(view)),
        (BarPhase::Setup, Some(Menu::Devices(menu))) => Some(devices(menu, measure)),
        (BarPhase::Recording, _) if view.draw_on => Some(tools(view, measure)),
        _ => None,
    }
}

/// The same panel in another state keeps its place; another one opens anew.
pub fn same(a: &BarViewState, b: &BarViewState) -> bool {
    let kind = |v: &BarViewState| match &v.menu {
        Some(Menu::Devices(m)) => 1 + u8::from(m.loopback),
        Some(Menu::Video) => 3,
        None => 0,
    };
    a.phase == b.phase && kind(a) == kind(b)
}

struct List {
    y: f32,
    sheet: Sheet,
}

impl List {
    fn new(w: f32) -> Self {
        let sheet = Sheet {
            w,
            radius: MENU_RADIUS,
            ..Sheet::default()
        };
        Self { y: PAD, sheet }
    }

    fn line(&mut self, words: &str, note: &str, on: bool, cmd: BarCmd) {
        let area = Area::new(PAD, self.y, self.sheet.w - 2.0 * PAD, MENU_ROW);
        self.sheet.parts.push(Part {
            area,
            what: What::Line {
                words: words.into(),
                note: note.into(),
                on,
            },
            cmd: Some(cmd),
            more: None,
            name: String::new(),
            key: "",
        });
        self.y += MENU_ROW + ROW_GAP;
    }

    fn rule(&mut self) {
        self.sheet.rules.push(self.y + RULE / 2.0);
        self.y += RULE + ROW_GAP;
    }

    fn finish(mut self) -> Sheet {
        self.sheet.h = self.y - ROW_GAP + PAD;
        self.sheet
    }
}

fn video(view: &BarViewState) -> Sheet {
    let gif = view.format == RecordFormat::Gif;
    let mut list = List::new(MENU_W);
    for size in SIZES {
        let (words, note) = match size {
            RecordSize::Auto if gif => ("Auto", "up to 720p"),
            RecordSize::Auto => ("Auto", "1080p, or 720p"),
            RecordSize::P1080 => ("1080p", ""),
            RecordSize::P720 => ("720p", ""),
            RecordSize::Original => ("Full size", "never shrinks"),
        };
        list.line(words, note, view.size == size, BarCmd::SelectSize(size));
    }
    list.rule();
    for fps in view.format.fps_options() {
        let words = format!("{fps} fps");
        list.line(&words, "", view.fps == fps, BarCmd::SelectFps(fps));
    }
    list.finish()
}

fn devices(menu: &DeviceMenu, measure: Measure<'_>) -> Sheet {
    let widest = menu.names.iter().map(|n| measure(n, Face::Body));
    let w = widest.fold(MENU_W, |w, n| w.max(n + 2.0 * (PAD + 12.0)));
    let mut list = List::new(w.min(420.0).ceil());
    let note = if menu.loopback { "speakers" } else { "mic" };
    let on = menu.selected.is_none();
    list.line("Windows default", note, on, BarCmd::PickDevice(0));
    if !menu.names.is_empty() {
        list.rule();
    }
    for (i, name) in menu.names.iter().take(MAX_MENU_DEVICES).enumerate() {
        let on = menu.selected == Some(i);
        list.line(name, "", on, BarCmd::PickDevice(i + 1));
    }
    list.finish()
}

fn tools(view: &BarViewState, measure: Measure<'_>) -> Sheet {
    let mut row = Row::new(measure);
    let tools = [
        (InkTool::Pen, Icon::Pen, "Pen"),
        (InkTool::Arrow, Icon::Arrow, "Arrow"),
        (InkTool::Rect, Icon::Rect, "Box"),
        (InkTool::Laser, Icon::Laser, "Laser, fades away"),
    ];
    row.track(&tools.map(|(tool, icon, name)| {
        let on = view.tool == tool;
        (Some(icon), "", name, on, BarCmd::SelectTool(tool))
    }));
    row.separator();
    let names = ["Red", "Yellow", "Green", "Blue", "White"];
    for (index, name) in names.into_iter().enumerate().take(INK_COLORS.len()) {
        let on = view.color_idx == index;
        let part = row.add(30.0, What::Colour { index, on });
        (part.name, part.cmd) = (name.into(), Some(BarCmd::SelectColor(index)));
        row.tighten(GAP);
    }
    row.tighten(-GAP);
    row.separator();
    row.icon(Icon::Undo, Tone::Plain, "Undo", BarCmd::Undo);
    let clear = "Clear everything drawn";
    row.icon(Icon::Trash, Tone::Plain, clear, BarCmd::Clear);
    row.finish()
}
