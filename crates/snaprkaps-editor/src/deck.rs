//! Where the editor's glass bars are (`docs/design/snapr-020/BUILD.md`): tools at the top with
//! their colours beside or under them, everything else at the bottom, the Frame panel at the
//! right. Pure numbers in points; drawing is in `deck_bars.rs` and `frame_panel.rs`.

use egui::{pos2, vec2, Rect, Vec2};
use snaprkaps_annotate::Tool;
use snaprkaps_core::glass::{BAR_H, BUTTON, GAP, GRIP_W, PAD, SEPARATOR};
use snaprkaps_core::glass_icon::Icon;

/// The tools in their order on the bar.
pub const TOOLS: [(Tool, Icon, &str); 10] = [
    (Tool::Select, Icon::Select, "Select"),
    (Tool::Arrow, Icon::Arrow, "Arrow"),
    (Tool::Rect, Icon::Rect, "Box"),
    (Tool::Pen, Icon::Pen, "Pen"),
    (Tool::Highlight, Icon::Marker, "Highlighter"),
    (Tool::Text, Icon::Text, "Text"),
    (Tool::Step, Icon::Step, "Step number"),
    (Tool::Blur, Icon::Blur, "Blur"),
    (Tool::Pixelate, Icon::Mosaic, "Pixelate"),
    (Tool::Crop, Icon::Crop, "Crop"),
];

/// From the canvas's edge to a bar, and from a bar to the fitted picture.
const MARGIN: f32 = 14.0;
/// Beside the fitted picture.
pub const SIDE: f32 = 24.0;
pub const STRIP_H: f32 = 44.0;
const STRIP_GAP: f32 = 8.0;
/// Inside the strip, at its ends and between its controls.
pub const STRIP_PAD: f32 = 10.0;
pub const STRIP_SPACE: f32 = 2.0;
pub const COLOR_W: f32 = 30.0;
pub const WIDTH_W: f32 = 36.0;
/// A separator in the strip with the space around it.
pub const STRIP_LINE: f32 = 13.0;
/// The crop strip: four outlines | two ratios | spotlight, two turns, remove.
pub const CROP_ITEM: f32 = 33.0;
pub const CROP_ITEMS: usize = 10;
pub const CROP_W: f32 = 2.0 * STRIP_PAD
    + CROP_ITEMS as f32 * (CROP_ITEM + STRIP_SPACE)
    + 2.0 * (STRIP_LINE + STRIP_SPACE)
    - STRIP_SPACE;

pub const PERCENT_W: f32 = 56.0;
pub const COPY_W: f32 = 92.0;
pub const PANEL_W: f32 = 284.0;
const PANEL_MARGIN: f32 = 16.0;
/// How much the panel takes from the picture's width.
pub const PANEL_ROOM: f32 = PANEL_W + 2.0 * PANEL_MARGIN - SIDE;

const TOOLS_W: f32 = 2.0 * PAD + GRIP_W + SEPARATOR + TOOLS.len() as f32 * (BUTTON + GAP) - GAP;
/// Undo, redo | out, percent, in | preview, frame | text, save, Copy.
const LOW_W: f32 = 2.0 * PAD + 8.0 * (BUTTON + GAP) + PERCENT_W + GAP + COPY_W + 3.0 * SEPARATOR;

/// The smallest window the bars fit in.
pub const MIN_SIZE: Vec2 = vec2(LOW_W + 2.0 * PANEL_MARGIN, 400.0);

/// The strip's width with `colors` colours and the three widths.
pub fn style_width(colors: usize, color_w: f32) -> f32 {
    let items = colors as f32 * color_w + STRIP_LINE + 3.0 * WIDTH_W;
    2.0 * STRIP_PAD + items + (colors + 3) as f32 * STRIP_SPACE
}

/// How wide each of `colors` colours can be in a strip no wider than `room`.
pub fn color_width(colors: usize, room: f32) -> f32 {
    let rest = room - style_width(colors, 0.0);
    (rest / colors.max(1) as f32).clamp(8.0, COLOR_W)
}

fn group_width(colors: usize) -> f32 {
    TOOLS_W + STRIP_GAP + style_width(colors, COLOR_W)
}

/// The strip stands beside the tools in a window this wide; otherwise under them.
fn beside(width: f32, colors: usize) -> bool {
    width >= group_width(colors) + 2.0 * PANEL_MARGIN
}

/// What the bars take above and below the fitted picture, in a window `width` wide.
pub fn room(width: f32, colors: usize) -> (f32, f32) {
    let bar = BAR_H + 2.0 * MARGIN;
    let strip = if beside(width, colors) {
        0.0
    } else {
        STRIP_GAP + STRIP_H
    };
    (bar + strip, bar)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plan {
    pub tools: Rect,
    pub low: Rect,
    /// Where the fitted picture goes.
    pub picture: Rect,
    /// The room the Frame panel can use.
    pub panel: Rect,
    /// The whole area under the title band.
    pub canvas: Rect,
    beside: bool,
}

/// Places everything on `canvas`, the window under its title band. `moved` is how far the user
/// dragged the tools from their place.
pub fn plan(canvas: Rect, colors: usize, panel: bool, moved: Vec2) -> Plan {
    let beside = beside(canvas.width(), colors);
    let wide = if beside { group_width(colors) } else { TOOLS_W };
    let (top, bottom) = room(canvas.width(), colors);
    let middle = canvas.center().x;
    let home = pos2(middle - wide / 2.0, canvas.top() + MARGIN).round();
    let strip = top - BAR_H - 2.0 * MARGIN;
    let last = canvas.right_bottom() - vec2(wide, BAR_H + strip);
    let at = home + moved;
    let at = pos2(
        at.x.min(last.x).max(canvas.left()),
        at.y.min(last.y).max(canvas.top()),
    );
    let low = Rect::from_min_size(
        pos2(middle - LOW_W / 2.0, canvas.bottom() - MARGIN - BAR_H).round(),
        vec2(LOW_W, BAR_H),
    );
    let mut picture = Rect::from_min_max(
        canvas.min + vec2(SIDE, top),
        canvas.max - vec2(SIDE, bottom),
    );
    let left = canvas.right() - PANEL_MARGIN - PANEL_W;
    if panel {
        picture.max.x = left - PANEL_MARGIN;
    }
    // A picture always has some room, however small the window.
    picture.max = picture.max.max(picture.min + vec2(40.0, 40.0));
    let floor = if low.right() + STRIP_GAP > left {
        low.top() - STRIP_GAP
    } else {
        canvas.bottom() - MARGIN
    };
    let panel = Rect::from_min_max(
        pos2(left, canvas.top() + top - 2.0),
        pos2(left + PANEL_W, floor),
    );
    Plan {
        tools: Rect::from_min_size(at, vec2(TOOLS_W, BAR_H)),
        low,
        picture,
        panel,
        beside,
        canvas,
    }
}

impl Plan {
    /// Where a strip `width` wide goes: after the tools, or centred under them.
    pub fn strip(&self, width: f32) -> Rect {
        let size = vec2(width, STRIP_H);
        if self.beside {
            let y = self.tools.center().y - STRIP_H / 2.0;
            return Rect::from_min_size(pos2(self.tools.right() + STRIP_GAP, y), size);
        }
        let x = self.tools.center().x - width / 2.0;
        let x = x.min(self.canvas.right() - width - STRIP_GAP);
        let x = x.max(self.canvas.left() + STRIP_GAP);
        Rect::from_min_size(pos2(x, self.tools.bottom() + STRIP_GAP), size)
    }

    /// The widest the strip can be.
    pub fn strip_room(&self) -> f32 {
        let start = if self.beside {
            self.tools.right()
        } else {
            self.canvas.left()
        };
        self.canvas.right() - start - 2.0 * STRIP_GAP
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn canvas(w: f32, h: f32) -> Rect {
        Rect::from_min_size(pos2(0.0, 34.0), vec2(w, h))
    }

    fn all(c: Rect, panel: bool) -> (Plan, Rect) {
        let p = plan(c, 8, panel, Vec2::ZERO);
        (p, p.strip(style_width(8, COLOR_W)))
    }

    #[test]
    fn a_fitted_picture_is_never_covered() {
        for (w, h) in [(1200.0, 714.0), (900.0, 600.0), (MIN_SIZE.x, 366.0)] {
            for open in [false, true] {
                let (p, strip) = all(canvas(w, h), open);
                for bar in [p.tools, p.low, strip] {
                    assert!(canvas(w, h).contains_rect(bar), "{w} {bar:?}");
                    assert!(!bar.intersects(p.picture), "{w} {open} {bar:?}");
                }
                assert!(!open || !p.panel.intersects(p.picture), "{w}");
                assert!(!strip.intersects(p.tools) && !p.panel.intersects(p.low));
                assert!(p.strip_room() >= CROP_W, "{w}: {}", p.strip_room());
                assert!(!p.panel.intersects(strip) && p.panel.height() > 140.0);
            }
        }
    }

    #[test]
    fn the_strip_moves_under_the_tools_in_a_narrow_window() {
        let (wide, beside) = all(canvas(1200.0, 700.0), false);
        assert!(beside.left() > wide.tools.right() && beside.right() < 1200.0);
        let (narrow, under) = all(canvas(900.0, 700.0), false);
        assert!(under.top() > narrow.tools.bottom());
        assert!(room(900.0, 8).0 > room(1200.0, 8).0);
    }

    #[test]
    fn dragged_tools_stay_inside_the_window() {
        let c = canvas(1200.0, 700.0);
        for far in [vec2(-9000.0, -9000.0), vec2(9000.0, 9000.0)] {
            let p = plan(c, 8, false, far);
            assert!(c.contains_rect(p.tools));
            assert!(c.contains_rect(p.strip(style_width(8, COLOR_W))));
            assert_eq!(p.picture, plan(c, 8, false, Vec2::ZERO).picture);
        }
    }

    #[test]
    fn many_colours_get_narrower_instead_of_leaving_the_window() {
        assert_eq!(color_width(8, 600.0), COLOR_W);
        let w = color_width(20, 600.0);
        assert!(w < COLOR_W && style_width(20, w) <= 600.0);
    }

    #[test]
    fn every_tool_is_on_the_bar_once() {
        for tool in Tool::ALL {
            assert_eq!(TOOLS.iter().filter(|t| t.0 == tool).count(), 1);
        }
    }
}
