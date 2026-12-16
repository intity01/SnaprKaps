//! What every glass drawing needs, made once per Direct2D device: fonts, icon shapes, the logo.

use std::collections::HashMap;

use snaprkaps_core::glass_icon::{Cmd, Icon};
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows_core::{w, Result, PCWSTR};
use windows_numerics::Vector2;

use crate::render_init::bitmap_props;

/// The text styles of the bars.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Face {
    /// 14 px, the normal text.
    Body,
    /// 14 px semibold, on the yellow key.
    Strong,
    /// 13 px, notes and tips.
    Small,
    /// 16 px semibold digits of one width.
    Clock,
    /// 12 px semibold digits of one width, on key caps.
    Cap,
    /// 8.5 px bold, the number inside a screen.
    Number,
    /// 13 px bold, an app's first letter.
    Letter,
    /// 150 px semibold, the countdown.
    Digit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Align {
    Left,
    Centre,
    Right,
}

pub struct Kit {
    pub(crate) dwrite: IDWriteFactory,
    pub(crate) brush: ID2D1SolidColorBrush,
    icons: HashMap<Icon, ID2D1PathGeometry>,
    pub(crate) logos: Vec<ID2D1Bitmap1>,
    faces: HashMap<(Face, Align), IDWriteTextFormat>,
}

impl Kit {
    pub fn new(dc: &ID2D1DeviceContext) -> Result<Self> {
        // SAFETY: plain object creation on a live device context.
        let (factory, dwrite, brush) = unsafe {
            (
                dc.GetFactory()?,
                DWriteCreateFactory::<IDWriteFactory>(DWRITE_FACTORY_TYPE_SHARED)?,
                dc.CreateSolidColorBrush(&super::color([1.0; 4]), None)?,
            )
        };
        let mut icons = HashMap::new();
        for icon in Icon::ALL {
            icons.insert(icon, shape(&factory, &icon.lines())?);
        }
        let fonts = Fonts::find(&dwrite);
        let mut faces = HashMap::new();
        for face in [
            Face::Body,
            Face::Strong,
            Face::Small,
            Face::Clock,
            Face::Cap,
            Face::Number,
            Face::Letter,
            Face::Digit,
        ] {
            for align in [Align::Left, Align::Centre, Align::Right] {
                faces.insert((face, align), format(&dwrite, &fonts, face, align)?);
            }
        }
        let logos = LOGOS
            .iter()
            .map(|svg| logo(dc, svg))
            .collect::<Result<Vec<_>>>()?;
        Ok(Self {
            dwrite,
            brush,
            icons,
            logos,
            faces,
        })
    }

    pub(crate) fn icon(&self, icon: Icon) -> Option<&ID2D1PathGeometry> {
        self.icons.get(&icon)
    }

    pub(crate) fn face(&self, face: Face, align: Align) -> Option<&IDWriteTextFormat> {
        self.faces.get(&(face, align))
    }

    /// Width of `text` on one line, in logical pixels.
    pub fn measure(&self, text: &str, face: Face) -> f32 {
        let utf16: Vec<u16> = text.encode_utf16().collect();
        let mut m = DWRITE_TEXT_METRICS::default();
        // SAFETY: the layout borrows the text for this call only; `m` is a live out value.
        let ok = self.face(face, Align::Left).map(|f| unsafe {
            self.dwrite
                .CreateTextLayout(&utf16, f, 4096.0, 64.0)
                .and_then(|l| l.GetMetrics(&mut m))
        });
        match ok {
            Some(Ok(())) => m.widthIncludingTrailingWhitespace,
            // Not measurable: a generous width, so nothing is cut off.
            _ => utf16.len() as f32 * 9.0,
        }
    }
}

struct Fonts {
    text: PCWSTR,
    mono: PCWSTR,
}

impl Fonts {
    /// The mock-up's fonts, or the closest one every Windows has.
    fn find(dwrite: &IDWriteFactory) -> Self {
        let has = |name: PCWSTR| {
            let mut fonts = None;
            let (mut index, mut exists) = (0u32, windows_core::BOOL(0));
            // SAFETY: live factory, static name, live out values.
            unsafe {
                dwrite.GetSystemFontCollection(&mut fonts, false).is_ok()
                    && fonts.is_some_and(|f: IDWriteFontCollection| {
                        f.FindFamilyName(name, &mut index, &mut exists).is_ok()
                    })
                    && exists.as_bool()
            }
        };
        let pick = |first: PCWSTR, other: PCWSTR| if has(first) { first } else { other };
        Self {
            text: pick(w!("Segoe UI Variable Text"), w!("Segoe UI")),
            mono: pick(w!("Cascadia Mono"), w!("Consolas")),
        }
    }
}

fn format(
    dwrite: &IDWriteFactory,
    fonts: &Fonts,
    face: Face,
    align: Align,
) -> Result<IDWriteTextFormat> {
    let (family, size, weight) = match face {
        Face::Body => (fonts.text, 14.0, DWRITE_FONT_WEIGHT_NORMAL),
        Face::Strong => (fonts.text, 14.0, DWRITE_FONT_WEIGHT_SEMI_BOLD),
        Face::Small => (fonts.text, 13.0, DWRITE_FONT_WEIGHT_NORMAL),
        Face::Clock => (fonts.mono, 16.0, DWRITE_FONT_WEIGHT_SEMI_BOLD),
        Face::Cap => (fonts.mono, 12.0, DWRITE_FONT_WEIGHT_SEMI_BOLD),
        Face::Number => (fonts.text, 8.5, DWRITE_FONT_WEIGHT_BOLD),
        Face::Letter => (fonts.text, 13.0, DWRITE_FONT_WEIGHT_BOLD),
        Face::Digit => (fonts.text, 150.0, DWRITE_FONT_WEIGHT_SEMI_BOLD),
    };
    // SAFETY: static font names; sets up one single-line, vertically centred format.
    unsafe {
        let f = dwrite.CreateTextFormat(
            family,
            None,
            weight,
            DWRITE_FONT_STYLE_NORMAL,
            DWRITE_FONT_STRETCH_NORMAL,
            size,
            w!("en-us"),
        )?;
        f.SetTextAlignment(match align {
            Align::Left => DWRITE_TEXT_ALIGNMENT_LEADING,
            Align::Centre => DWRITE_TEXT_ALIGNMENT_CENTER,
            Align::Right => DWRITE_TEXT_ALIGNMENT_TRAILING,
        })?;
        f.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
        f.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
        let dots = dwrite.CreateEllipsisTrimmingSign(&f)?;
        let trim = DWRITE_TRIMMING {
            granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
            ..Default::default()
        };
        f.SetTrimming(&trim, &dots)?;
        Ok(f)
    }
}

fn shape(factory: &ID2D1Factory, lines: &[Cmd]) -> Result<ID2D1PathGeometry> {
    let v = |x: f32, y: f32| Vector2 { X: x, Y: y };
    // SAFETY: the sink is filled and closed before the geometry is used.
    unsafe {
        let geometry = factory.CreatePathGeometry()?;
        let sink = geometry.Open()?;
        let mut open = false;
        for c in lines {
            match *c {
                Cmd::Move(x, y) => {
                    if open {
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                    }
                    sink.BeginFigure(v(x, y), D2D1_FIGURE_BEGIN_HOLLOW);
                    open = true;
                }
                Cmd::Line(x, y) => sink.AddLine(v(x, y)),
                Cmd::Arc {
                    radius,
                    large,
                    clockwise,
                    to,
                } => sink.AddArc(&D2D1_ARC_SEGMENT {
                    point: v(to.0, to.1),
                    size: D2D_SIZE_F {
                        width: radius,
                        height: radius,
                    },
                    rotationAngle: 0.0,
                    sweepDirection: if clockwise {
                        D2D1_SWEEP_DIRECTION_CLOCKWISE
                    } else {
                        D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE
                    },
                    arcSize: if large {
                        D2D1_ARC_SIZE_LARGE
                    } else {
                        D2D1_ARC_SIZE_SMALL
                    },
                }),
                Cmd::Close => {
                    sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                    open = false;
                }
            }
        }
        if open {
            sink.EndFigure(D2D1_FIGURE_END_OPEN);
        }
        sink.Close()?;
        Ok(geometry)
    }
}

/// The bear for 100 %, 125 % and 150 % and up: pixel art, drawn anew for each size.
const LOGOS: [&str; 3] = [
    include_str!("../../../../assets/icon/snaprkaps-20.svg"),
    include_str!("../../../../assets/icon/snaprkaps-24.svg"),
    include_str!("../../../../assets/icon/snaprkaps-32.svg"),
];

/// Reads our own logo files, which hold nothing but one-colour squares.
pub(crate) fn logo_pixels(svg: &str) -> (u32, Vec<u8>) {
    let value = |tag: &str, name: &str| {
        let from = tag.find(&format!("{name}=\""))? + name.len() + 2;
        tag[from..].split('"').next().map(str::to_string)
    };
    let num = |tag: &str, name: &str| value(tag, name).and_then(|v| v.parse::<u32>().ok());
    let side = value(svg, "viewBox")
        .and_then(|v| v.split(' ').nth(2).and_then(|n| n.parse::<u32>().ok()))
        .unwrap_or(20);
    let mut px = vec![0u8; (side * side * 4) as usize];
    for tag in svg.split("<rect ").skip(1) {
        let rgb = value(tag, "fill").and_then(|v| u32::from_str_radix(v.get(1..7)?, 16).ok());
        let (Some(x), Some(y), Some(rgb)) = (num(tag, "x"), num(tag, "y"), rgb) else {
            continue;
        };
        let (w, h) = (
            num(tag, "width").unwrap_or(1),
            num(tag, "height").unwrap_or(1),
        );
        for (py, px_x) in
            (y..(y + h).min(side)).flat_map(|r| (x..(x + w).min(side)).map(move |c| (r, c)))
        {
            let at = ((py * side + px_x) * 4) as usize;
            px[at..at + 4].copy_from_slice(&[rgb as u8, (rgb >> 8) as u8, (rgb >> 16) as u8, 255]);
        }
    }
    (side, px)
}

fn logo(dc: &ID2D1DeviceContext, svg: &str) -> Result<ID2D1Bitmap1> {
    let (side, px) = logo_pixels(svg);
    let props = bitmap_props(D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_BITMAP_OPTIONS_NONE);
    let size = D2D_SIZE_U {
        width: side,
        height: side,
    };
    // SAFETY: `px` holds `side * side` BGRA pixels.
    unsafe { dc.CreateBitmap(size, Some(px.as_ptr().cast()), side * 4, &props) }
}
