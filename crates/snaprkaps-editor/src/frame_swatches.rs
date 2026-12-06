//! Compact 24x24 visual background swatches for Frame Settings and Frame Panel.

use egui::epaint::{Mesh, Vertex, WHITE_UV};
use egui::{Color32, CornerRadius, CursorIcon, Rect, Sense, Shape, Stroke, StrokeKind, Ui};
use snaprkaps_annotate::frame::{FrameBg, GRADIENT_PRESETS};
use windows::Win32::Foundation::HWND;

use crate::{dialogs, icons, tokens};

const SWATCH: f32 = 24.0;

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

fn swatch_slot(ui: &mut Ui, selected: bool) -> (Rect, egui::Response) {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(SWATCH, SWATCH), Sense::click());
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
    let base = mesh.vertices.len() as u32;
    mesh.vertices.extend_from_slice(&[
        Vertex {
            pos: inner.left_top(),
            uv: WHITE_UV,
            color: a,
        },
        Vertex {
            pos: inner.right_top(),
            uv: WHITE_UV,
            color: mid,
        },
        Vertex {
            pos: inner.right_bottom(),
            uv: WHITE_UV,
            color: b,
        },
        Vertex {
            pos: inner.left_bottom(),
            uv: WHITE_UV,
            color: mid,
        },
    ]);
    mesh.add_triangle(base, base + 1, base + 2);
    mesh.add_triangle(base, base + 2, base + 3);
    ui.painter().add(Shape::mesh(mesh));
}

pub fn show(ui: &mut Ui, hwnd: Option<HWND>, bg: &mut FrameBg, full_controls: bool, thai: bool) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
        for &(id, start, end) in GRADIENT_PRESETS {
            let selected = *bg == FrameBg::Gradient(id.into());
            let (inner, resp) = swatch_slot(ui, selected);
            paint_diagonal_gradient(ui, inner, parse_hex(start), parse_hex(end));
            if resp.on_hover_text(gradient_name(id, thai)).clicked() {
                *bg = FrameBg::Gradient(id.into());
            }
        }
        if full_controls {
            let solid_sel = matches!(bg, FrameBg::Solid(_));
            let (inner, resp) = swatch_slot(ui, solid_sel);
            let solid_color = match bg {
                FrameBg::Solid([r, g, b, _]) => Color32::from_rgb(*r, *g, *b),
                _ => Color32::from_rgb(32, 36, 48),
            };
            ui.painter()
                .rect_filled(inner, CornerRadius::same(2), solid_color);
            let solid_tip = if thai {
                "สีเดียว"
            } else {
                "Solid color"
            };
            if resp.on_hover_text(solid_tip).clicked() && !solid_sel {
                *bg = FrameBg::Solid([32, 36, 48, 255]);
            }

            let blur_sel = matches!(bg, FrameBg::Blur);
            let (inner, resp) = swatch_slot(ui, blur_sel);
            ui.painter()
                .rect_filled(inner, CornerRadius::same(2), tokens::RAISED);
            icons::blur(ui.painter(), inner, tokens::TEXT);
            let blur_tip = if thai {
                "พื้นหลังเบลอ"
            } else {
                "Blur background"
            };
            if resp.on_hover_text(blur_tip).clicked() {
                *bg = FrameBg::Blur;
            }

            if let Some(owner) = hwnd {
                let img_sel = matches!(bg, FrameBg::Image(_));
                let (inner, resp) = swatch_slot(ui, img_sel);
                ui.painter()
                    .rect_filled(inner, CornerRadius::same(2), tokens::RAISED);
                icons::image(ui.painter(), inner, tokens::TEXT);
                let img_tip = if thai {
                    "เลือกภาพพื้นหลัง..."
                } else {
                    "Background image..."
                };
                if resp.on_hover_text(img_tip).clicked() {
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
        }
    });
    if full_controls {
        if let FrameBg::Solid(ref mut rgba) = bg {
            let mut c = Color32::from_rgba_unmultiplied(rgba[0], rgba[1], rgba[2], rgba[3]);
            ui.horizontal(|ui| {
                if ui.color_edit_button_srgba(&mut c).changed() {
                    *rgba = [c.r(), c.g(), c.b(), c.a()];
                }
            });
        }
    }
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
