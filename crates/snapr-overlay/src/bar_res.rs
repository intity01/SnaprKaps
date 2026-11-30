//! Pre-created DirectWrite + Direct2D brush/format/bitmap resources for the Mode Bar.

use std::collections::HashMap;

use snapr_capture::icons::AppIcon;
use windows::core::w;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows_core::Result;

fn color(r: u8, g: u8, b: u8, a: f32) -> D2D1_COLOR_F {
    D2D1_COLOR_F {
        r: r as f32 / 255.0,
        g: g as f32 / 255.0,
        b: b as f32 / 255.0,
        a,
    }
}

/// Text styles for one monitor scaling.
#[derive(Clone)]
pub struct Formats {
    /// Centred: app initials.
    pub center: IDWriteTextFormat,
    /// Left aligned: popup rows.
    pub left: IDWriteTextFormat,
    /// Small and centred: screen numbers and window counts.
    pub digit: IDWriteTextFormat,
    /// Small and centred: tooltips and the hint.
    pub label: IDWriteTextFormat,
}

pub struct BarResources {
    pub dwrite: IDWriteFactory,
    pub formats: HashMap<u32, Formats>,
    pub bar_bg: ID2D1SolidColorBrush,
    pub bar_border: ID2D1SolidColorBrush,
    pub pill_hover: ID2D1SolidColorBrush,
    pub pill_active: ID2D1SolidColorBrush,
    pub text: ID2D1SolidColorBrush,
    pub text_muted: ID2D1SolidColorBrush,
    pub text_on_accent: ID2D1SolidColorBrush,
    pub badge_bg: ID2D1SolidColorBrush,
    pub divider: ID2D1SolidColorBrush,
    pub label_bg: ID2D1SolidColorBrush,
    pub label_border: ID2D1SolidColorBrush,
    pub ground: ID2D1SolidColorBrush,
    pub icons: HashMap<String, ID2D1Bitmap1>,
    pub icons_gen: u64,
}

impl BarResources {
    pub fn new(dc: &ID2D1DeviceContext) -> Result<Self> {
        // SAFETY: DirectWrite shared factory and solid brushes created once on GPU init.
        unsafe {
            let dwrite: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let mut formats = HashMap::new();
            for dpi in [96u32, 120, 144, 168, 192] {
                formats.insert(dpi, make_formats(&dwrite, dpi)?);
            }
            Ok(Self {
                dwrite,
                formats,
                bar_bg: dc.CreateSolidColorBrush(&color(0x1F, 0x1F, 0x23, 0.95), None)?,
                bar_border: dc.CreateSolidColorBrush(&color(0x36, 0x36, 0x3C, 1.0), None)?,
                pill_hover: dc.CreateSolidColorBrush(&color(0x3A, 0x3A, 0x40, 1.0), None)?,
                pill_active: dc.CreateSolidColorBrush(&color(0x7A, 0xA7, 0xFF, 1.0), None)?,
                text: dc.CreateSolidColorBrush(&color(0xE6, 0xE3, 0xDC, 1.0), None)?,
                text_muted: dc.CreateSolidColorBrush(&color(0x9C, 0x99, 0x91, 1.0), None)?,
                text_on_accent: dc.CreateSolidColorBrush(&color(0x1A, 0x1A, 0x1C, 1.0), None)?,
                badge_bg: dc.CreateSolidColorBrush(&color(0x29, 0x29, 0x2E, 1.0), None)?,
                divider: dc.CreateSolidColorBrush(&color(0x36, 0x36, 0x3C, 1.0), None)?,
                label_bg: dc.CreateSolidColorBrush(&color(0x29, 0x29, 0x2E, 1.0), None)?,
                label_border: dc.CreateSolidColorBrush(&color(0x3C, 0x3C, 0x42, 1.0), None)?,
                ground: dc.CreateSolidColorBrush(&color(0x18, 0x18, 0x1B, 1.0), None)?,
                icons: HashMap::new(),
                icons_gen: 0,
            })
        }
    }

    pub fn has_icon(&self, exe_name: &str) -> bool {
        self.icons.contains_key(exe_name)
    }

    pub fn set_icons(&mut self, dc: &ID2D1DeviceContext, icons: &[AppIcon]) {
        let mut changed = false;
        if self.icons.len() + icons.len() > 64 {
            self.icons.clear();
            changed = true;
        }
        let props = D2D1_BITMAP_PROPERTIES1 {
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
            },
            dpiX: 96.0,
            dpiY: 96.0,
            bitmapOptions: D2D1_BITMAP_OPTIONS_NONE,
            colorContext: std::mem::ManuallyDrop::new(None),
        };
        for ic in icons {
            if self.icons.contains_key(&ic.exe_name) {
                continue;
            }
            let size = D2D_SIZE_U {
                width: ic.width,
                height: ic.height,
            };
            // SAFETY: `ic.bgra` holds `width * height * 4` premultiplied BGRA bytes.
            if let Ok(bmp) = unsafe {
                dc.CreateBitmap(size, Some(ic.bgra.as_ptr().cast()), ic.width * 4, &props)
            } {
                self.icons.insert(ic.exe_name.clone(), bmp);
                changed = true;
            }
        }
        if changed {
            self.icons_gen = self.icons_gen.wrapping_add(1);
        }
    }

    pub fn formats_for(&mut self, dpi: u32) -> Formats {
        self.formats
            .entry(dpi)
            .or_insert_with(|| make_formats(&self.dwrite, dpi).expect("DirectWrite format"))
            .clone()
    }

    /// Width in pixels of `text` on one line.
    pub fn measure(&self, text: &[u16], format: &IDWriteTextFormat) -> f32 {
        let mut metrics = DWRITE_TEXT_METRICS::default();
        // SAFETY: the layout borrows `text` only for this call; `metrics` is a live out value.
        let measured = unsafe {
            self.dwrite
                .CreateTextLayout(text, format, 4096.0, 64.0)
                .and_then(|layout| layout.GetMetrics(&mut metrics))
        };
        match measured {
            Ok(()) => metrics.widthIncludingTrailingWhitespace,
            // Not measurable: reserve a generous width so nothing is clipped.
            Err(_) => text.len() as f32 * 9.0,
        }
    }
}

fn make_format(
    dwrite: &IDWriteFactory,
    size: f32,
    weight: DWRITE_FONT_WEIGHT,
    align: DWRITE_TEXT_ALIGNMENT,
) -> Result<IDWriteTextFormat> {
    // SAFETY: static font strings; configures one single-line, vertically centred format.
    unsafe {
        let format = dwrite.CreateTextFormat(
            w!("Segoe UI"),
            None,
            weight,
            DWRITE_FONT_STYLE_NORMAL,
            DWRITE_FONT_STRETCH_NORMAL,
            size,
            w!(""),
        )?;
        let _ = format.SetTextAlignment(align);
        let _ = format.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
        let _ = format.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
        Ok(format)
    }
}

fn make_formats(dwrite: &IDWriteFactory, dpi: u32) -> Result<Formats> {
    let scale = dpi.max(96) as f32 / 96.0;
    let make = |size: f32, weight, align| make_format(dwrite, size * scale, weight, align);
    Ok(Formats {
        center: make(
            12.0,
            DWRITE_FONT_WEIGHT_MEDIUM,
            DWRITE_TEXT_ALIGNMENT_CENTER,
        )?,
        left: make(
            12.5,
            DWRITE_FONT_WEIGHT_NORMAL,
            DWRITE_TEXT_ALIGNMENT_LEADING,
        )?,
        digit: make(
            9.0,
            DWRITE_FONT_WEIGHT_SEMI_BOLD,
            DWRITE_TEXT_ALIGNMENT_CENTER,
        )?,
        label: make(
            12.0,
            DWRITE_FONT_WEIGHT_NORMAL,
            DWRITE_TEXT_ALIGNMENT_CENTER,
        )?,
    })
}
