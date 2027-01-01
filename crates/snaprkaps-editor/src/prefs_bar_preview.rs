//! The live picture on Settings > Capture: a sunset screen with the capture bar on it, laid out
//! by the same code as the real bar from the settings as they are now.

use egui::{pos2, vec2, Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke};
use snaprkaps_core::apps_list::{AppGroup, AppWindow};
use snaprkaps_core::bar::{self, BarAction, BarIcon, BarInput, BarItem, BarKeyText, BarLayout};
use snaprkaps_core::glass_icon::Icon;
use snaprkaps_core::{glass as look, CaptureMode, Cut, Monitor, Ratio};
use snaprkaps_settings::BarOptions;

use crate::prefs_bridge::AppCandidate;
use crate::prefs_motion::glide;
use crate::prefs_pins::draw_icon;
use crate::prefs_ui::glass;
use crate::prefs_ui::rows::PICTURE_W;
use crate::tokens;

#[path = "prefs_bar_scene.rs"]
mod scene;

const SIZE: egui::Vec2 = vec2(PICTURE_W, 190.0);
/// The bar against its real size; a bar with many buttons is drawn smaller to fit.
const SCALE: f32 = 0.46;
const MARGIN: f32 = 6.0;
const HINT_H: f32 = 17.0;

/// Stand-ins for apps that are not open now.
const APPS: [[u8; 3]; 6] = [
    [0x5B, 0xA3, 0xF5],
    [0xF2, 0xA1, 0x4E],
    [0x7F, 0xD1, 0x8B],
    [0x8F, 0xA6, 0xFF],
    [0xE5, 0x8B, 0xB5],
    [0x5C, 0xC7, 0xB2],
];

/// The real bar on a PC with two screens, so the choice about screens can be seen.
fn layout(options: &BarOptions) -> BarLayout {
    let count = usize::from(options.max_apps);
    let apps: Vec<AppGroup> = (0..count).map(app).collect();
    let keys = BarKeyText {
        cancel: "Esc".into(),
        ..Default::default()
    };
    let input = BarInput {
        monitor: Monitor {
            rect: snaprkaps_core::Rect::new(0, 0, 1920, 1080),
            dpi: 96,
            primary: true,
        },
        monitor_count: 2,
        mode: CaptureMode::Region,
        apps: &apps,
        thai: false,
        style: bar::BarStyle {
            max_apps: count,
            bottom: options.bottom,
            merge_monitors: options.merge_monitors,
            hint: options.hint,
            at: None,
        },
        keys: &keys,
        extra_items: &[
            extra(BarIcon::Shape(Cut::Rect)),
            extra(BarIcon::Ratio(Ratio::Free)),
            extra(BarIcon::Record),
            extra(BarIcon::Ocr),
        ],
    };
    bar::build_bar(&input, None)
}

fn app(at: usize) -> AppGroup {
    let name = at.to_string();
    AppGroup {
        exe_name: name.clone(),
        display_name: name.clone(),
        windows: vec![AppWindow {
            hwnd: 0,
            exe_name: name.clone(),
            display_name: name,
            title: String::new(),
            z_order: at,
        }],
    }
}

fn extra(icon: BarIcon) -> BarItem {
    BarItem {
        id: 0,
        icon,
        label: String::new(),
        key: String::new(),
        monogram: None,
        exe_name: None,
        window_count: 0,
        active: false,
        separator_before: matches!(icon, BarIcon::Shape(_)),
        action: BarAction::Custom(0),
    }
}

fn scale(layout: &BarLayout) -> f32 {
    SCALE.min((SIZE.x - MARGIN * 2.0) / layout.bar_rect.width() as f32)
}

pub fn show(ui: &mut egui::Ui, bar: &BarOptions, apps: &[&AppCandidate]) {
    let (r, _) = ui.allocate_exact_size(SIZE, Sense::hover());
    let p = ui.painter_at(r);
    scene::sunset(&p, r);

    let layout = layout(bar);
    let s = scale(&layout);
    let height = layout.bar_rect.height() as f32 * s;
    let (bar_top, hint_top) = if bar.bottom {
        let top = r.height() - 12.0 - height;
        (top, top - 7.0 - HINT_H)
    } else {
        (12.0, 12.0 + height + 7.0)
    };
    let bar_top = glide(ui, "bar", bar_top);
    let hint_top = glide(ui, "hint", hint_top);
    let left = r.center().x - layout.bar_rect.width() as f32 * s / 2.0;
    let mini = Mini {
        from: layout.bar_rect,
        to: pos2(left, r.top() + bar_top),
        s,
    };
    ui.scope(|ui| {
        ui.set_clip_rect(r.intersect(ui.clip_rect()));
        if bar.dim_idle {
            ui.set_opacity(0.6);
        }
        mini.draw(ui, &layout, apps);
    });
    if let Some(text) = &layout.hint {
        hint(&p, text, pos2(r.center().x, r.top() + hint_top));
    }
    scene::round_corners(&p, r);
}

/// The real bar's pixels to the picture's.
struct Mini {
    from: snaprkaps_core::Rect,
    to: Pos2,
    s: f32,
}

impl Mini {
    fn at(&self, r: snaprkaps_core::Rect) -> Rect {
        let x = |v: i32| self.to.x + (v - self.from.left) as f32 * self.s;
        let y = |v: i32| self.to.y + (v - self.from.top) as f32 * self.s;
        Rect::from_min_max(pos2(x(r.left), y(r.top)), pos2(x(r.right), y(r.bottom)))
    }

    fn draw(&self, ui: &egui::Ui, layout: &BarLayout, apps: &[&AppCandidate]) {
        let (p, s) = (ui.painter(), self.s);
        let plate = self.at(layout.bar_rect);
        glass::plate(p, plate);
        if let Some(track) = layout.track() {
            glass::groove(p, self.at(track));
        }
        glass::bear(ui, self.at(layout.grip_rect).center(), 22.0 * s);
        let mut app = 0;
        for (item, cell) in &layout.items {
            let cell = self.at(*cell);
            if item.separator_before {
                let x = cell.left() - (look::SEPARATOR + look::GAP) / 2.0 * s;
                glass::line(p, x, plate.center().y, look::SEPARATOR_H * s);
            }
            if item.active {
                glass::chosen(p, cell.shrink(2.0 * s));
            }
            if item.icon == BarIcon::App {
                let square = Rect::from_center_size(cell.center(), vec2(28.0, 28.0) * s);
                draw_app(ui, square, app, apps);
                app += 1;
                continue;
            }
            if let BarIcon::Screen(n) = item.icon {
                let at = cell.center() - vec2(0.0, 1.0 * s);
                let font = FontId::proportional(13.0 * s);
                p.text(at, Align2::CENTER_CENTER, n, font, tokens::TEXT);
            }
            let (icon, color) = (picture(item.icon), glass::solid(look::TEXT));
            glass::icon(p, cell.center(), 22.0 * s, icon, color);
        }
    }
}

fn picture(icon: BarIcon) -> Icon {
    match icon {
        BarIcon::Region => Icon::Region,
        BarIcon::Window => Icon::Window,
        BarIcon::Fullscreen => Icon::FullScreen,
        BarIcon::Screen(_) => Icon::Screen,
        BarIcon::AllScreens => Icon::AllScreens,
        BarIcon::ScreenMenu => Icon::ScreenMenu,
        BarIcon::More | BarIcon::App => Icon::More,
        BarIcon::Close => Icon::Close,
        BarIcon::Record => Icon::Video,
        BarIcon::Ocr => Icon::Ocr,
        BarIcon::Shape(_) => Icon::Rect,
        BarIcon::Ratio(_) => Icon::Ratio,
    }
}

fn draw_app(ui: &egui::Ui, square: Rect, at: usize, apps: &[&AppCandidate]) {
    if let Some(app) = apps.get(at) {
        return draw_icon(ui, square, app);
    }
    let [r, g, b] = APPS[at % APPS.len()];
    let round = CornerRadius::same((square.width() * 0.28) as u8);
    let color = Color32::from_rgb(r, g, b);
    ui.painter().rect_filled(square, round, color);
}

fn hint(p: &egui::Painter, text: &str, top: Pos2) {
    let text = p.layout_no_wrap(text.to_owned(), FontId::proportional(9.5), tokens::TEXT);
    let size = vec2(text.size().x + 14.0, HINT_H);
    let chip = Rect::from_min_size(top - vec2(size.x / 2.0, 0.0), size);
    p.rect_filled(chip, CornerRadius::same(6), glass::solid(look::TIP_BG));
    let line = Stroke::new(1.0_f32, glass::solid(look::TIP_LINE));
    p.rect_stroke(chip, CornerRadius::same(6), line, egui::StrokeKind::Inside);
    let at = Align2::CENTER_CENTER.align_size_within_rect(text.size(), chip);
    p.galley(at.min, text, tokens::TEXT);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bar_preview_follows_the_apps_and_the_screens_button() {
        let count = |bar: &BarOptions, wanted: fn(&BarIcon) -> bool| {
            let items = layout(bar).items;
            items.iter().filter(|(i, _)| wanted(&i.icon)).count()
        };
        let apps = |i: &BarIcon| *i == BarIcon::App;
        let screens = |i: &BarIcon| {
            use BarIcon::{AllScreens, Screen, ScreenMenu};
            matches!(i, Screen(_) | AllScreens | ScreenMenu)
        };
        let mut bar = BarOptions {
            max_apps: 6,
            merge_monitors: false,
            hint: true,
            ..Default::default()
        };
        assert_eq!((count(&bar, apps), count(&bar, screens)), (6, 3));
        let full = layout(&bar);
        assert!(full.hint.is_some(), "the real bar's hint");
        let drawn = full.bar_rect.width() as f32 * scale(&full);
        assert!(drawn <= SIZE.x - MARGIN * 2.0 + 0.1, "{drawn}");
        bar.max_apps = 0;
        bar.merge_monitors = true;
        bar.hint = false;
        assert_eq!((count(&bar, apps), count(&bar, screens)), (0, 1));
        assert!(layout(&bar).hint.is_none());
        assert_eq!(scale(&layout(&bar)), SCALE, "a short bar keeps its size");
    }
}
