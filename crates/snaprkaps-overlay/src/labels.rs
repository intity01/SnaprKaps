//! The text style of the selection's label, one per monitor scaling.

use std::collections::HashMap;

use windows::core::w;
use windows::Win32::Graphics::DirectWrite::*;
use windows_core::Result;

pub struct Labels {
    dwrite: IDWriteFactory,
    formats: HashMap<u32, IDWriteTextFormat>,
}

impl Labels {
    pub fn new() -> Result<Self> {
        Ok(Self {
            // SAFETY: plain creation of the shared DirectWrite factory.
            dwrite: unsafe { DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)? },
            formats: HashMap::new(),
        })
    }

    pub fn format(&mut self, dpi: u32) -> Result<IDWriteTextFormat> {
        if let Some(f) = self.formats.get(&dpi) {
            return Ok(f.clone());
        }
        let size = 12.0 * dpi.max(96) as f32 / 96.0;
        // SAFETY: static font strings; configures one single-line, centred format.
        let format = unsafe {
            let format = self.dwrite.CreateTextFormat(
                w!("Segoe UI"),
                None,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                size,
                w!(""),
            )?;
            format.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER)?;
            format.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
            format.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
            format
        };
        self.formats.insert(dpi, format.clone());
        Ok(format)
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
