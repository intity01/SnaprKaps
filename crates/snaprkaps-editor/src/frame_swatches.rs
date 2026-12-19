//! Grouped background picker tabs (Image/Wallpaper, Gradient, Color, Blur) for Frame Settings
//! and the editor Frame panel.

use egui::epaint::Mesh;
use egui::{Color32, CornerRadius, CursorIcon, Rect, Sense, Shape, Stroke, StrokeKind, Ui, Vec2};
use snaprkaps_annotate::frame::{FrameBg, DEFAULT_GRADIENT, GRADIENT_PRESETS};

use crate::{icons, tokens, wallpaper};

const COMPACT_SWATCH: Vec2 = Vec2::new(24.0, 24.0);

pub const STUDIO_SOLIDS: [[u8; 4]; 8] = [
    [0x18, 0x18, 0x1B, 0xFF],
    [0x24, 0x26, 0x2C, 0xFF],
    [0x36, 0x36, 0x3C, 0xFF],
    [0x2F, 0x2B, 0x28, 0xFF],
    [0x1E, 0x24, 0x30, 0xFF],
    [0x1B, 0x2B, 0x28, 0xFF],
    [0xE6, 0xE3, 0xDC, 0xFF],
    [0xF4, 0xF2, 0xED, 0xFF],
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BgTab {
    Image,
    Gradient,
    Color,
    Blur,
}

impl BgTab {
    pub fn from_bg(bg: &FrameBg) -> Self {
        match bg {
            FrameBg::Wallpaper | FrameBg::Image(_) => Self::Image,
            FrameBg::Gradient(_) => Self::Gradient,
            FrameBg::Solid(_) => Self::Color,
            FrameBg::Blur => Self::Blur,
        }
    }

    pub fn label(self, thai: bool) -> &'static str {
        match (self, thai) {
            (Self::Image, true) => "ภาพ",
            (Self::Image, false) => "Image",
            (Self::Gradient, true) => "ไล่สี",
            (Self::Gradient, false) => "Gradient",
            (Self::Color, true) => "สีเดียว",
            (Self::Color, false) => "Color",
            (Self::Blur, true) => "เบลอ",
            (Self::Blur, false) => "Blur",
        }
    }

    /// The background a kind starts with.
    pub fn first(self) -> FrameBg {
        match self {
            Self::Image => FrameBg::Wallpaper,
            Self::Gradient => FrameBg::Gradient(DEFAULT_GRADIENT.into()),
            Self::Color => FrameBg::Solid(STUDIO_SOLIDS[0]),
            Self::Blur => FrameBg::Blur,
        }
    }
}

pub fn parse_hex(hex: &str) -> Color32 {
    let s = hex.trim().strip_prefix('#').unwrap_or(hex.trim());
    if s.len() != 6 {
        return tokens::WELL;
    }
    let (Ok(r), Ok(g), Ok(b)) = (
        u8::from_str_radix(&s[0..2], 16),
        u8::from_str_radix(&s[2..4], 16),
        u8::from_str_radix(&s[4..6], 16),
    ) else {
        return tokens::WELL;
    };
    Color32::from_rgb(r, g, b)
}

pub fn gradient_name(id: &str, thai: bool) -> &str {
    let (th, en) = match id {
        "slate_dusk" => ("ชนวนยามค่ำ", "Slate dusk"),
        "graphite_mist" => ("หมอกกราไฟต์", "Graphite mist"),
        "midnight_steel" => ("เหล็กเที่ยงคืน", "Midnight steel"),
        "warm_charcoal" => ("ถ่านอุ่น", "Warm charcoal"),
        "deep_pine" => ("สนเข้ม", "Deep pine"),
        "copper_dusk" => ("ทองแดงยามค่ำ", "Copper dusk"),
        "ash_linen" => ("ลินินเทา", "Ash linen"),
        _ => (id, id),
    };
    if thai {
        th
    } else {
        en
    }
}

fn swatch_slot(ui: &mut Ui, size: Vec2, selected: bool) -> (Rect, egui::Response) {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let stroke = if selected {
        Stroke::new(2.0_f32, tokens::ACCENT)
    } else if resp.hovered() {
        Stroke::new(1.0_f32, tokens::TEXT_2)
    } else {
        Stroke::new(1.0_f32, tokens::LINE)
    };
    ui.painter()
        .rect_stroke(rect, CornerRadius::same(4), stroke, StrokeKind::Inside);
    (rect.shrink(2.0), resp)
}

fn paint_diagonal_gradient(ui: &Ui, inner: Rect, a: Color32, b: Color32) {
    let mid = Color32::from_rgb(
        ((u16::from(a.r()) + u16::from(b.r())) / 2) as u8,
        ((u16::from(a.g()) + u16::from(b.g())) / 2) as u8,
        ((u16::from(a.b()) + u16::from(b.b())) / 2) as u8,
    );
    let mut mesh = Mesh::default();
    mesh.colored_vertex(inner.left_top(), a);
    mesh.colored_vertex(inner.right_top(), mid);
    mesh.colored_vertex(inner.right_bottom(), b);
    mesh.colored_vertex(inner.left_bottom(), mid);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    ui.painter().add(Shape::mesh(mesh));
}

fn wallpaper_swatch(
    ui: &mut Ui,
    size: Vec2,
    thumb: Option<&egui::TextureHandle>,
    bg: &mut FrameBg,
    thai: bool,
) {
    let (inner, resp) = swatch_slot(ui, size, matches!(bg, FrameBg::Wallpaper));
    if let Some(tex) = thumb {
        let uv = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
        ui.painter().image(tex.id(), inner, uv, Color32::WHITE);
    } else {
        paint_diagonal_gradient(ui, inner, parse_hex("#2A303D"), parse_hex("#14171E"));
        icons::image(ui.painter(), inner, tokens::TEXT_2);
    }
    let tip = if thai {
        "ภาพพื้นหลังหน้าจอ (ค่าเริ่มต้น)"
    } else {
        "Desktop wallpaper (default)"
    };
    if resp.on_hover_text(tip).clicked() {
        *bg = FrameBg::Wallpaper;
    }
}

fn gradient_swatches(ui: &mut Ui, size: Vec2, bg: &mut FrameBg, thai: bool) {
    for &(id, start, end) in GRADIENT_PRESETS {
        let selected = matches!(bg, FrameBg::Gradient(cur) if cur == id);
        let (inner, resp) = swatch_slot(ui, size, selected);
        paint_diagonal_gradient(ui, inner, parse_hex(start), parse_hex(end));
        if resp.on_hover_text(gradient_name(id, thai)).clicked() {
            *bg = FrameBg::Gradient(id.into());
        }
    }
}

/// Setup's one row of backgrounds.
pub fn show(ui: &mut Ui, bg: &mut FrameBg, thai: bool) {
    let thumb = wallpaper::wallpaper_thumbnail(ui.ctx());
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
        wallpaper_swatch(ui, COMPACT_SWATCH, thumb.as_ref(), bg, thai);
        gradient_swatches(ui, COMPACT_SWATCH, bg, thai);
        let (inner, resp) = swatch_slot(ui, COMPACT_SWATCH, matches!(bg, FrameBg::Blur));
        ui.painter()
            .rect_filled(inner, CornerRadius::same(2), tokens::RAISED);
        icons::blur(ui.painter(), inner, tokens::TEXT);
        if resp
            .on_hover_text(if thai {
                "พื้นหลังเบลอ"
            } else {
                "Blur background"
            })
            .clicked()
        {
            *bg = FrameBg::Blur;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_hex_handles_valid_and_invalid_inputs() {
        assert_eq!(parse_hex("#1E2430"), Color32::from_rgb(0x1E, 0x24, 0x30));
        assert_eq!(parse_hex("ff8800"), Color32::from_rgb(0xFF, 0x88, 0x00));
        assert_eq!(parse_hex("#bad"), tokens::WELL);
        assert_eq!(parse_hex("#zzzzzz"), tokens::WELL);
    }
}
