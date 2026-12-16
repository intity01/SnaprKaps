//! The open list over the capture bar.

use snaprkaps_core::bar::{BarLayout, PopupItem};
use snaprkaps_core::glass::{self, rgba, MENU_RADIUS, MENU_SOLID};

use super::{area, BarLook, Frame};
use crate::glass::{Align, Area, Face, Painter, Tone};

impl BarLook {
    pub(super) fn menu(&self, p: &Painter<'_>, layout: &BarLayout, whole: Area, f: &Frame<'_>) {
        if let Some((shadow, room)) = self.menu_shadow.made() {
            let at = Area::new(room.x + whole.x, room.y + whole.y, room.w, room.h);
            p.picture(shadow, at, true);
        }
        let solid = f.solid.max(MENU_SOLID);
        if solid < 1.0 {
            self.behind_menu.draw(p, whole, whole, MENU_RADIUS);
        }
        p.plate(whole, MENU_RADIUS, solid);
        for row in &layout.popup_items {
            let hovered = f.hover.is_some_and(|at| row.rect.contains(at));
            self.row(p, row, area(row.rect, layout), hovered);
        }
    }

    fn row(&self, p: &Painter<'_>, row: &PopupItem, cell: Area, hovered: bool) {
        if hovered {
            p.fill(cell, 12.0, [1.0, 1.0, 1.0, 0.11]);
        }
        let icon = Area::new(cell.x + 10.0, cell.y, 24.0, cell.h);
        let app = (row.exe_name.as_deref(), row.monogram);
        self.picture(p, row.icon, icon, Tone::Plain, app);
        let left = icon.x + icon.w + 10.0;
        let right = cell.x + cell.w - 12.0;
        let body = p.kit.measure(&row.label, Face::Body).ceil() + 1.0;
        let room = Area::new(left, cell.y, (right - left).min(body), cell.h);
        p.text(
            &row.label,
            Face::Body,
            Align::Left,
            room,
            rgba(glass::TEXT, 1.0),
        );
        if let Some(note) = &row.sublabel {
            let from = room.x + room.w + 12.0;
            let room = Area::new(from, cell.y, (right - from).max(0.0), cell.h);
            let fits = p.kit.measure(note, Face::Small) <= room.w;
            let side = if fits { Align::Right } else { Align::Left };
            p.text(note, Face::Small, side, room, rgba(glass::NOTE, 1.0));
        }
    }
}
