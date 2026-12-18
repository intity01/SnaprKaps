//! The colour step of the live glass, as an effect description Windows Composition accepts.

use std::cell::RefCell;

use snaprkaps_core::glass;
use windows::core::{implement, Interface, Result, GUID, HSTRING, PCWSTR};
use windows::Foundation::{IPropertyValue, PropertyValue};
use windows::Graphics::Effects::{
    IGraphicsEffect, IGraphicsEffectSource, IGraphicsEffectSource_Impl, IGraphicsEffect_Impl,
};
use windows::Win32::Foundation::{E_INVALIDARG, E_NOTIMPL};
use windows::Win32::Graphics::Direct2D::{
    CLSID_D2D1ColorMatrix, Common::D2D1_COLORMATRIX_ALPHA_MODE_PREMULTIPLIED,
};
use windows::Win32::System::WinRT::Graphics::Direct2D::{
    IGraphicsEffectD2D1Interop, IGraphicsEffectD2D1Interop_Impl, GRAPHICS_EFFECT_PROPERTY_MAPPING,
};

#[implement(IGraphicsEffect, IGraphicsEffectSource, IGraphicsEffectD2D1Interop)]
struct Toned {
    source: IGraphicsEffectSource,
    name: RefCell<HSTRING>,
}

/// `source` with the glass's saturation and brightness.
pub fn toned(source: IGraphicsEffectSource) -> IGraphicsEffect {
    Toned {
        source,
        name: RefCell::default(),
    }
    .into()
}

/// [`glass::tone_matrix`] the way Direct2D wants it: five rows of four, one row per input.
fn matrix() -> [f32; 20] {
    let m = glass::tone_matrix();
    let mut out = [0.0; 20];
    for input in 0..3 {
        for output in 0..3 {
            out[input * 4 + output] = m[output][input];
        }
    }
    out[15] = 1.0;
    out
}

impl IGraphicsEffectSource_Impl for Toned_Impl {}

impl IGraphicsEffect_Impl for Toned_Impl {
    fn Name(&self) -> Result<HSTRING> {
        Ok(self.name.borrow().clone())
    }

    fn SetName(&self, name: &HSTRING) -> Result<()> {
        *self.name.borrow_mut() = name.clone();
        Ok(())
    }
}

impl IGraphicsEffectD2D1Interop_Impl for Toned_Impl {
    fn GetEffectId(&self) -> Result<GUID> {
        Ok(CLSID_D2D1ColorMatrix)
    }

    fn GetNamedPropertyMapping(
        &self,
        _name: &PCWSTR,
        _index: *mut u32,
        _mapping: *mut GRAPHICS_EFFECT_PROPERTY_MAPPING,
    ) -> Result<()> {
        Err(E_NOTIMPL.into())
    }

    fn GetPropertyCount(&self) -> Result<u32> {
        Ok(3)
    }

    fn GetProperty(&self, index: u32) -> Result<IPropertyValue> {
        match index {
            0 => PropertyValue::CreateSingleArray(&matrix())?.cast(),
            1 => {
                let mode = D2D1_COLORMATRIX_ALPHA_MODE_PREMULTIPLIED.0 as u32;
                PropertyValue::CreateUInt32(mode)?.cast()
            }
            2 => PropertyValue::CreateBoolean(true)?.cast(),
            _ => Err(E_INVALIDARG.into()),
        }
    }

    fn GetSource(&self, _index: u32) -> Result<IGraphicsEffectSource> {
        Ok(self.source.clone())
    }

    fn GetSourceCount(&self) -> Result<u32> {
        Ok(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glass_look_live_blur_gets_the_same_tone_as_the_frozen_one() {
        let m = matrix();
        for c in [[0.9, 0.4, 0.2], [0.1, 0.3, 0.8], [1.0, 1.0, 1.0]] {
            let want = glass::tone(c);
            for (out, want) in want.iter().enumerate() {
                let got: f32 = (0..3).map(|i| c[i] * m[i * 4 + out]).sum();
                assert!((got.clamp(0.0, 1.0) - want).abs() < 1e-5);
            }
        }
    }
}
