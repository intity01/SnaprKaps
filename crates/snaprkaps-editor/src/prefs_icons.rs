//! Small icons of the Settings window, from the same 20-unit, 1.5-stroke paths as the board.

use std::f32::consts::{FRAC_PI_2, PI};

use egui::{pos2, Color32, Painter, Pos2, Rect, Shape, Stroke};

#[derive(Clone, Copy)]
pub enum Icon {
    Region,
    Speaker,
    Mic,
    Folder,
    UpDown,
    Left,
    Right,
    Up,
    Down,
    Refresh,
}

/// Points on a circle from angle `from` to `to` (radians, y down).
fn arc(cx: f32, cy: f32, r: f32, from: f32, to: f32) -> Vec<(f32, f32)> {
    (0..=12)
        .map(|i| from + (to - from) * i as f32 / 12.0)
        .map(|a| (cx + r * a.cos(), cy + r * a.sin()))
        .collect()
}

/// Draws `icon` in `r`; `crossed` strikes it through (a source that is off).
pub fn draw(p: &Painter, r: Rect, icon: Icon, crossed: bool, c: Color32) {
    let s = r.width() / 20.0;
    let at = |(x, y): (f32, f32)| -> Pos2 { pos2(r.left() + x * s, r.top() + y * s) };
    let st = Stroke::new((1.5 * s).max(1.2), c);
    let line = |pts: &[(f32, f32)]| {
        p.add(Shape::line(pts.iter().copied().map(at).collect(), st));
    };
    let closed = |pts: &[(f32, f32)]| {
        p.add(Shape::closed_line(
            pts.iter().copied().map(at).collect(),
            st,
        ));
    };
    match icon {
        Icon::Region => {
            line(&[(3.0, 7.0), (3.0, 3.0), (7.0, 3.0)]);
            line(&[(13.0, 3.0), (17.0, 3.0), (17.0, 7.0)]);
            line(&[(17.0, 13.0), (17.0, 17.0), (13.0, 17.0)]);
            line(&[(7.0, 17.0), (3.0, 17.0), (3.0, 13.0)]);
        }
        Icon::Speaker => {
            let cone = [
                (3.0, 7.5),
                (6.0, 7.5),
                (10.0, 4.0),
                (10.0, 16.0),
                (6.0, 12.5),
                (3.0, 12.5),
            ];
            closed(&cone);
            line(&arc(10.35, 10.0, 4.0, -0.85, 0.85));
            line(&arc(9.9, 10.0, 7.5, -0.82, 0.82));
        }
        Icon::Mic => {
            let mut body = arc(10.0, 5.5, 2.5, PI, 2.0 * PI);
            body.extend(arc(10.0, 9.5, 2.5, 0.0, PI));
            closed(&body);
            line(&arc(10.0, 9.5, 5.5, 0.0, PI));
            line(&[(10.0, 15.0), (10.0, 18.0)]);
        }
        Icon::Folder => closed(&[
            (2.5, 5.0),
            (8.0, 5.0),
            (10.0, 7.0),
            (17.5, 7.0),
            (17.5, 16.0),
            (2.5, 16.0),
        ]),
        Icon::UpDown => {
            line(&[(7.0, 8.0), (10.0, 5.0), (13.0, 8.0)]);
            line(&[(7.0, 12.0), (10.0, 15.0), (13.0, 12.0)]);
        }
        Icon::Left => line(&[(12.5, 5.0), (7.5, 10.0), (12.5, 15.0)]),
        Icon::Right => line(&[(7.5, 5.0), (12.5, 10.0), (7.5, 15.0)]),
        Icon::Up => line(&[(5.0, 12.5), (10.0, 7.5), (15.0, 12.5)]),
        Icon::Down => line(&[(5.0, 7.5), (10.0, 12.5), (15.0, 7.5)]),
        Icon::Refresh => {
            line(&arc(10.0, 10.0, 6.5, 0.0, 1.7 * PI));
            line(&[(14.0, 1.8), (14.0, 5.4), (10.2, 5.4)]);
        }
    }
    if crossed {
        line(&[(3.0, 3.0), (17.0, 17.0)]);
    }
}

/// The outline of a rounded rectangle, for shapes whose fill is not one colour.
pub fn rounded(r: Rect, radius: f32) -> Vec<Pos2> {
    let corners = [
        (r.right_bottom() - egui::vec2(radius, radius), 0.0),
        (r.left_bottom() + egui::vec2(radius, -radius), FRAC_PI_2),
        (r.left_top() + egui::vec2(radius, radius), PI),
        (r.right_top() + egui::vec2(-radius, radius), PI + FRAC_PI_2),
    ];
    corners
        .iter()
        .flat_map(|&(c, a)| arc(c.x, c.y, radius, a, a + FRAC_PI_2))
        .map(|(x, y)| pos2(x, y))
        .collect()
}
