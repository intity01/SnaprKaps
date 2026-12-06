//! Grouped background picker tabs (Image/Wallpaper, Gradient, Color, Blur) for Frame Settings
//! and the editor Frame panel.

use egui::epaint::{Mesh, Vertex, WHITE_UV};
use egui::{Color32, CornerRadius, CursorIcon, Rect, Sense, Shape, Stroke, StrokeKind, Ui, Vec2};
use snaprkaps_annotate::frame::{FrameBg, DEFAULT_GRADIENT, GRADIENT_PRESETS};
use windows::Win32::Foundation::HWND;

use crate::{dialogs, icons, tokens, wallpaper};

const COMPACT_SWATCH: Vec2 = Vec2::new(24.0, 24.0);
const TAB_CARD: Vec2 = Vec2::new(48.0, 32.0);
const GRAD_CARD: Vec2 = Vec2::new(32.0, 24.0);

const STUDIO_SOLIDS: [[u8; 4]; 8] = [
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
enum BgTab {
    Image,
    Gradient,
    Color,
    Blur,
}

impl BgTab {
    fn from_bg(bg: &FrameBg) -> Self {
        match bg {
            FrameBg::Wallpaper | FrameBg::Image(_) => Self::Image,
            FrameBg::Gradient(_) => Self::Gradient,
            FrameBg::Solid(_) => Self::Color,
            FrameBg::Blur => Self::Blur,
        }
    }

    fn label(self, thai: bool) -> &'static str {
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

fn gradient_name(id: &str, thai: bool) -> &str {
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
    let v = |pos, color| Vertex {
        pos,
        uv: WHITE_UV,
        color,
    };
    mesh.vertices.extend_from_slice(&[
        v(inner.left_top(), a),
        v(inner.right_top(), mid),
        v(inner.right_bottom(), b),
        v(inner.left_bottom(), mid),
    ]);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    ui.painter().add(Shape::mesh(mesh));
}

fn paint_wallpaper_card(ui: &Ui, inner: Rect, tex: Option<&egui::TextureHandle>) {
    if let Some(tex) = tex {
        let uv = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
        ui.painter().image(tex.id(), inner, uv, Color32::WHITE);
    } else {
        paint_diagonal_gradient(ui, inner, parse_hex("#2A303D"), parse_hex("#14171E"));
        icons::image(ui.painter(), inner, tokens::TEXT_2);
    }
}

pub fn show(ui: &mut Ui, hwnd: Option<HWND>, bg: &mut FrameBg, full_controls: bool, thai: bool) {
    if !full_controls {
        show_compact(ui, bg, thai);
        return;
    }
    let active_tab = BgTab::from_bg(bg);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(4.0, 4.0);
        for tab in [BgTab::Image, BgTab::Gradient, BgTab::Color, BgTab::Blur] {
            let selected = active_tab == tab;
            if ui.selectable_label(selected, tab.label(thai)).clicked() && !selected {
                *bg = match tab {
                    BgTab::Image => FrameBg::Wallpaper,
                    BgTab::Gradient => FrameBg::Gradient(DEFAULT_GRADIENT.into()),
                    BgTab::Color => FrameBg::Solid(STUDIO_SOLIDS[0]),
                    BgTab::Blur => FrameBg::Blur,
                };
            }
        }
    });
    ui.add_space(6.0);
    match BgTab::from_bg(bg) {
        BgTab::Image => show_image_tab(ui, hwnd, bg, thai),
        BgTab::Gradient => show_gradient_row(ui, bg, GRAD_CARD, thai),
        BgTab::Color => show_color_tab(ui, bg),
        BgTab::Blur => {
            let msg = if thai {
                "เบลอภาพที่จับเป็นพื้นหลังแบบนุ่มนวลอัตโนมัติ"
            } else {
                "Softly blurs the captured image behind the card"
            };
            ui.label(egui::RichText::new(msg).color(tokens::TEXT_2));
        }
    }
}

fn show_compact(ui: &mut Ui, bg: &mut FrameBg, thai: bool) {
    let thumb = wallpaper::wallpaper_thumbnail(ui.ctx());
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
        let (inner, resp) = swatch_slot(ui, COMPACT_SWATCH, matches!(bg, FrameBg::Wallpaper));
        paint_wallpaper_card(ui, inner, thumb.as_ref());
        let wp_tip = if thai {
            "ภาพพื้นหลังหน้าจอ (ค่าเริ่มต้น)"
        } else {
            "Desktop wallpaper (default)"
        };
        if resp.on_hover_text(wp_tip).clicked() {
            *bg = FrameBg::Wallpaper;
        }
        for &(id, start, end) in GRADIENT_PRESETS {
            let (inner, r) = swatch_slot(ui, COMPACT_SWATCH, *bg == FrameBg::Gradient(id.into()));
            paint_diagonal_gradient(ui, inner, parse_hex(start), parse_hex(end));
            if r.on_hover_text(gradient_name(id, thai)).clicked() {
                *bg = FrameBg::Gradient(id.into());
            }
        }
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

fn show_image_tab(ui: &mut Ui, hwnd: Option<HWND>, bg: &mut FrameBg, thai: bool) {
    let thumb = wallpaper::wallpaper_thumbnail(ui.ctx());
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(8.0, 6.0);
        let (inner, wp_resp) = swatch_slot(ui, TAB_CARD, matches!(bg, FrameBg::Wallpaper));
        paint_wallpaper_card(ui, inner, thumb.as_ref());
        let wp_tip = if thai {
            "ภาพพื้นหลังหน้าจอ (ค่าเริ่มต้น)"
        } else {
            "Desktop wallpaper (default)"
        };
        if wp_resp.on_hover_text(wp_tip).clicked() {
            *bg = FrameBg::Wallpaper;
        }
        if let Some(owner) = hwnd {
            let (inner, img_resp) = swatch_slot(ui, TAB_CARD, matches!(bg, FrameBg::Image(_)));
            ui.painter()
                .rect_filled(inner, CornerRadius::same(2), tokens::RAISED);
            icons::image(ui.painter(), inner, tokens::TEXT);
            let tip = match bg {
                FrameBg::Image(p) => p
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| p.display().to_string()),
                _ if thai => "เลือกภาพพื้นหลังเอง...".into(),
                _ => "Choose image...".into(),
            };
            if img_resp.on_hover_text(tip).clicked() {
                let title = if thai {
                    "เลือกภาพพื้นหลัง"
                } else {
                    "Choose a background image"
                };
                if let Some(p) = dialogs::pick_image(owner, title) {
                    *bg = FrameBg::Image(p);
                }
            }
        }
    });
}

fn show_gradient_row(ui: &mut Ui, bg: &mut FrameBg, size: Vec2, thai: bool) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
        for &(id, start, end) in GRADIENT_PRESETS {
            let (inner, resp) = swatch_slot(ui, size, *bg == FrameBg::Gradient(id.into()));
            paint_diagonal_gradient(ui, inner, parse_hex(start), parse_hex(end));
            if resp.on_hover_text(gradient_name(id, thai)).clicked() {
                *bg = FrameBg::Gradient(id.into());
            }
        }
    });
}

fn show_color_tab(ui: &mut Ui, bg: &mut FrameBg) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
        for rgba in STUDIO_SOLIDS {
            let (inner, resp) = swatch_slot(ui, COMPACT_SWATCH, *bg == FrameBg::Solid(rgba));
            let col = Color32::from_rgba_unmultiplied(rgba[0], rgba[1], rgba[2], rgba[3]);
            ui.painter().rect_filled(inner, CornerRadius::same(2), col);
            if resp.clicked() {
                *bg = FrameBg::Solid(rgba);
            }
        }
        if let FrameBg::Solid(ref mut rgba) = bg {
            let mut c = Color32::from_rgba_unmultiplied(rgba[0], rgba[1], rgba[2], rgba[3]);
            if ui.color_edit_button_srgba(&mut c).changed() {
                *rgba = [c.r(), c.g(), c.b(), c.a()];
            }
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
