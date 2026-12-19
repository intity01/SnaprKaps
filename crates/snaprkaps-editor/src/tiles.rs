//! The canvas on the GPU as 512-pixel tiles, each its own egui texture.
//!
//! egui-directx11 0.8 cannot update part of a colour texture (its partial-update path handles
//! only the font atlas and hits `unreachable!` otherwise, which aborts SnaprKaps), and replacing
//! one big 1920×1080 texture costs several milliseconds. With tiles, a new stroke replaces only
//! the few tiles it touches. Every tile texture carries a 1-pixel border copied from its
//! neighbours, so bilinear sampling at tile edges looks the same as one big texture. At the
//! image's own edges the border repeats the outermost pixels: the sampler would blend in white.

use egui::{Color32, ColorImage, Context, Painter, Pos2, Rect, TextureHandle, TextureOptions};
use snaprkaps_annotate::canvas::{Canvas, Dirty};
use snaprkaps_annotate::Image;

pub const TILE: u32 = 512;

/// One tile: the image pixels it shows (`x, y, w, h`) and the larger area its texture holds
/// (the same plus up to one pixel of border on each side, inside the image).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Area {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

impl Area {
    fn intersects(&self, o: &Area) -> bool {
        self.x < o.x + o.w && o.x < self.x + self.w && self.y < o.y + o.h && o.y < self.y + self.h
    }
}

/// The tiles of a `width × height` image, row by row.
pub fn layout(width: u32, height: u32) -> Vec<Area> {
    let mut out = Vec::new();
    for y in (0..height).step_by(TILE as usize) {
        for x in (0..width).step_by(TILE as usize) {
            out.push(Area {
                x,
                y,
                w: TILE.min(width - x),
                h: TILE.min(height - y),
            });
        }
    }
    out
}

/// The texture area of `shown`: one more pixel on each side where the image has one.
pub fn with_border(shown: Area, width: u32, height: u32) -> Area {
    let x0 = shown.x.saturating_sub(1);
    let y0 = shown.y.saturating_sub(1);
    let x1 = (shown.x + shown.w + 1).min(width);
    let y1 = (shown.y + shown.h + 1).min(height);
    Area {
        x: x0,
        y: y0,
        w: x1 - x0,
        h: y1 - y0,
    }
}

/// Texture coordinates of `shown` inside its texture.
pub fn uv(shown: Area) -> Rect {
    let (u, v) = (1.0 / (shown.w + 2) as f32, 1.0 / (shown.h + 2) as f32);
    Rect::from_min_max(Pos2::new(u, v), Pos2::new(1.0 - u, 1.0 - v))
}

/// The texture of `shown`, one pixel larger on every side, from the `pixels` of the area `held`.
fn bordered(shown: Area, held: Area, pixels: &ColorImage) -> ColorImage {
    let (w, h) = (shown.w as usize + 2, shown.h as usize + 2);
    // Where the image ends, the first and last pixels are used twice.
    let left = (shown.x == held.x) as usize;
    let top = (shown.y == held.y) as usize;
    let mut out = Vec::with_capacity(w * h);
    for y in 0..h {
        let y = y.saturating_sub(top).min(held.h as usize - 1);
        let row = &pixels.pixels[y * held.w as usize..][..held.w as usize];
        out.extend((0..w).map(|x| row[x.saturating_sub(left).min(row.len() - 1)]));
    }
    ColorImage {
        size: [w, h],
        pixels: out,
    }
}

struct Tile {
    shown: Area,
    tex_area: Area,
    tex: TextureHandle,
}

impl Tile {
    fn new(
        ctx: &Context,
        name: &str,
        shown: Area,
        (w, h): (u32, u32),
        read: impl Fn(Area) -> ColorImage,
    ) -> Self {
        let tex_area = with_border(shown, w, h);
        let image = bordered(shown, tex_area, &read(tex_area));
        let tex = ctx.load_texture(name, image, TextureOptions::LINEAR);
        Self {
            shown,
            tex_area,
            tex,
        }
    }
}

pub struct Tiles {
    tiles: Vec<Tile>,
    size: (u32, u32),
}

fn image(cpu: &Canvas, a: Area) -> ColorImage {
    ColorImage::from_rgba_unmultiplied([a.w as usize, a.h as usize], &cpu.rgba(a.x, a.y, a.w, a.h))
}

fn image_from_bgra(img: &Image, a: Area) -> ColorImage {
    let stride = img.width as usize * 4;
    let mut rgba = Vec::with_capacity(a.w as usize * a.h as usize * 4);
    for row in a.y..a.y + a.h {
        let start = row as usize * stride + a.x as usize * 4;
        for px in img.data[start..start + a.w as usize * 4].chunks_exact(4) {
            rgba.extend_from_slice(&[px[2], px[1], px[0], 0xFF]);
        }
    }
    ColorImage::from_rgba_unmultiplied([a.w as usize, a.h as usize], &rgba)
}

impl Tiles {
    pub fn from_image(ctx: &Context, img: &Image) -> Self {
        let (w, h) = (img.width, img.height);
        let tiles = layout(w, h)
            .into_iter()
            .map(|shown| {
                Tile::new(ctx, "output-preview", shown, (w, h), |a| {
                    image_from_bgra(img, a)
                })
            })
            .collect();
        let size = (w, h);
        Self { tiles, size }
    }

    pub fn new(ctx: &Context, cpu: &Canvas) -> Self {
        let (w, h) = (cpu.width(), cpu.height());
        let tiles = layout(w, h)
            .into_iter()
            .map(|shown| Tile::new(ctx, "canvas", shown, (w, h), |a| image(cpu, a)))
            .collect();
        let size = (w, h);
        Self { tiles, size }
    }

    /// Replaces the tiles whose texture (border included) overlaps what changed.
    pub fn update(&mut self, cpu: &Canvas, dirty: Dirty) {
        let changed = match dirty {
            Dirty::None => return,
            Dirty::All => Area {
                x: 0,
                y: 0,
                w: self.size.0,
                h: self.size.1,
            },
            Dirty::Area { x, y, w, h } => Area { x, y, w, h },
        };
        for t in self
            .tiles
            .iter_mut()
            .filter(|t| t.tex_area.intersects(&changed))
        {
            let pixels = bordered(t.shown, t.tex_area, &image(cpu, t.tex_area));
            t.tex.set(pixels, TextureOptions::LINEAR);
        }
    }

    /// Draws the image into `rect` (the whole image, on screen) at `scale` points per pixel.
    pub fn paint(&self, painter: &Painter, rect: Rect, scale: f32) {
        for t in &self.tiles {
            let s = t.shown;
            let min = rect.min + egui::vec2(s.x as f32, s.y as f32) * scale;
            let max = rect.min + egui::vec2((s.x + s.w) as f32, (s.y + s.h) as f32) * scale;
            let at = Rect::from_min_max(min, max);
            painter.image(t.tex.id(), at, uv(s), Color32::WHITE);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_covers_the_image_exactly() {
        let tiles = layout(1920, 1080);
        assert_eq!(tiles.len(), 4 * 3);
        let area: u32 = tiles.iter().map(|t| t.w * t.h).sum();
        assert_eq!(area, 1920 * 1080);
        assert_eq!(
            tiles[3],
            Area {
                x: 1536,
                y: 0,
                w: 384,
                h: 512
            }
        );
        assert_eq!(
            layout(10, 10),
            vec![Area {
                x: 0,
                y: 0,
                w: 10,
                h: 10
            }]
        );
    }

    #[test]
    fn borders_stay_inside_and_uv_points_at_the_shown_part() {
        let shown = Area {
            x: 512,
            y: 0,
            w: 512,
            h: 512,
        };
        let tex = with_border(shown, 1920, 1080);
        assert_eq!(
            tex,
            Area {
                x: 511,
                y: 0,
                w: 514,
                h: 513
            }
        );
        let r = uv(shown);
        assert!((r.min.x - 1.0 / 514.0).abs() < 1e-6);
        assert!((r.max.y - 513.0 / 514.0).abs() < 1e-6);
        let whole = Area {
            x: 0,
            y: 0,
            w: 10,
            h: 10,
        };
        assert_eq!(with_border(whole, 10, 10), whole);
    }

    #[test]
    fn the_image_edge_is_repeated_in_the_border() {
        // Three pixels wide; the tile shows the last two, so only its left side has a neighbour.
        let area = |x, w| Area { x, y: 0, w, h: 1 };
        let pixels = ColorImage::from_gray([3, 1], &[10, 20, 30]);
        let out = bordered(area(1, 2), area(0, 3), &pixels);
        assert_eq!(out.size, [4, 3]);
        for y in 0..3 {
            let row: Vec<u8> = (0..4).map(|x| out[(x, y)].r()).collect();
            assert_eq!(row, [10, 20, 30, 30]);
        }
    }

    #[test]
    fn a_change_next_to_a_tile_edge_refreshes_both_tiles() {
        let tiles = layout(1024, 512);
        let changed = Area {
            x: 512,
            y: 10,
            w: 1,
            h: 1,
        };
        let hit: Vec<bool> = tiles
            .iter()
            .map(|t| with_border(*t, 1024, 512).intersects(&changed))
            .collect();
        assert_eq!(hit, vec![true, true]);
    }

    #[test]
    fn image_from_bgra_swaps_subrect_to_opaque_rgba() {
        let mut data = vec![0u8; 4 * 3 * 4];
        // Pixel at (2, 1) -> B=10, G=20, R=30, A=0
        let i = (4 + 2) * 4;
        data[i..i + 4].copy_from_slice(&[10, 20, 30, 0]);
        let img = Image::from_bgra(4, 3, data).unwrap();
        let tile = image_from_bgra(
            &img,
            Area {
                x: 2,
                y: 1,
                w: 2,
                h: 2,
            },
        );
        assert_eq!(tile.size, [2, 2]);
        assert_eq!(tile.pixels[0], Color32::from_rgb(30, 20, 10));
    }
}
