//! The mouse pointer on the graphics card: its picture, and where the NV12 shaders draw it.

use snaprkaps_capture::Gpu;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC};
use windows_core::Result;

use super::made;
use crate::pointer::Shot;

pub(crate) struct PointerOnCard {
    device: ID3D11Device,
    /// Left, top, right and bottom on the picture; all 0 = no pointer.
    place: ID3D11Buffer,
    /// The pointer's picture and which pointer it is.
    picture: Option<(ID3D11ShaderResourceView, isize)>,
}

impl PointerOnCard {
    pub fn new(gpu: &Gpu) -> Result<Self> {
        let none = [0i32; 4];
        let desc = D3D11_BUFFER_DESC {
            ByteWidth: size_of_val(&none) as u32,
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32,
            ..Default::default()
        };
        let data = D3D11_SUBRESOURCE_DATA {
            pSysMem: none.as_ptr().cast(),
            ..Default::default()
        };
        let mut place = None;
        // SAFETY: live device, local descriptor and data that outlive the call.
        unsafe {
            gpu.device
                .CreateBuffer(&desc, Some(&data), Some(&mut place))?
        };
        Ok(Self {
            device: gpu.device.clone(),
            place: made(place)?,
            picture: None,
        })
    }

    /// Draws `shot` with its top-left corner at (`left`, `top`) from the next conversion on;
    /// `None` leaves the pointer out.
    pub fn set(
        &mut self,
        context: &ID3D11DeviceContext,
        at: Option<(&Shot, i32, i32)>,
    ) -> Result<()> {
        let mut place = [0i32; 4];
        if let Some((shot, left, top)) = at {
            if self.picture.as_ref().map(|p| p.1) != Some(shot.shape) {
                self.picture = Some((self.upload(shot)?, shot.shape));
            }
            place = [
                left,
                top,
                left + shot.width as i32,
                top + shot.height as i32,
            ];
        }
        // SAFETY: the buffer holds exactly four whole numbers.
        unsafe { context.UpdateSubresource(&self.place, 0, None, place.as_ptr().cast(), 0, 0) };
        Ok(())
    }

    pub fn place(&self) -> &ID3D11Buffer {
        &self.place
    }

    pub fn view(&self) -> Option<ID3D11ShaderResourceView> {
        self.picture.as_ref().map(|p| p.0.clone())
    }

    fn upload(&self, shot: &Shot) -> Result<ID3D11ShaderResourceView> {
        let desc = D3D11_TEXTURE2D_DESC {
            Width: shot.width,
            Height: shot.height,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Usage: D3D11_USAGE_IMMUTABLE,
            BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
            CPUAccessFlags: 0,
            MiscFlags: 0,
        };
        let data = D3D11_SUBRESOURCE_DATA {
            pSysMem: shot.bgra.as_ptr().cast(),
            SysMemPitch: shot.width * 4,
            SysMemSlicePitch: 0,
        };
        let (mut tex, mut view) = (None, None);
        // SAFETY: `bgra` holds `height` rows of `width * 4` bytes and outlives the calls.
        unsafe {
            self.device
                .CreateTexture2D(&desc, Some(&data), Some(&mut tex))?;
            self.device
                .CreateShaderResourceView(&made(tex)?, None, Some(&mut view))?;
        }
        made(view)
    }
}
