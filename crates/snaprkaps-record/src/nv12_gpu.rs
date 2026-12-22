//! Colour conversion on the graphics card that captures the screen. The finished NV12 picture is
//! less than half the size of the captured one, so far less has to be read back.
//!
//! Two small shaders of our own do it, not the card's video processor: AMD's takes the colour of
//! one pixel in four and drops the rest, which spoils thin coloured lines and text.

use snaprkaps_capture::Gpu;
use windows::Win32::Graphics::Direct3D::D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_FORMAT, DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_FORMAT_R8G8_UINT, DXGI_FORMAT_R8_UINT,
    DXGI_SAMPLE_DESC,
};
use windows_core::Result;

use crate::nv12::matrix_for;
use crate::pointer::Shot;
use pointer::PointerOnCard;

#[path = "nv12_gpu_pointer.rs"]
mod pointer;

/// One plane of the result: the shader that draws it and where it goes.
struct Plane {
    shader: ID3D11PixelShader,
    drawn: ID3D11Texture2D,
    target: ID3D11RenderTargetView,
    staging: ID3D11Texture2D,
    width: u32,
    height: u32,
}

pub(crate) struct Nv12Gpu {
    context: ID3D11DeviceContext,
    whole: ID3D11VertexShader,
    matrix: ID3D11Buffer,
    /// The last captured picture, so it can be read again when ink comes over a still screen.
    picture: ID3D11Texture2D,
    view: ID3D11ShaderResourceView,
    planes: [Plane; 2],
    pointer: PointerOnCard,
    width: u32,
    height: u32,
}

impl Nv12Gpu {
    /// For pictures of `width` x `height` (even).
    pub fn new(gpu: &Gpu, width: u32, height: u32) -> Result<Self> {
        let bgra = DXGI_FORMAT_B8G8R8A8_UNORM;
        let seen = D3D11_BIND_SHADER_RESOURCE;
        let picture = texture(gpu, (width, height), bgra, Some(seen))?;
        let matrix = matrix_for(width, height).for_shader();
        let matrix_desc = D3D11_BUFFER_DESC {
            ByteWidth: size_of_val(&matrix) as u32,
            Usage: D3D11_USAGE_IMMUTABLE,
            BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32,
            ..Default::default()
        };
        let matrix_data = D3D11_SUBRESOURCE_DATA {
            pSysMem: matrix.as_ptr().cast(),
            ..Default::default()
        };
        let (mut whole, mut buffer, mut view) = (None, None, None);
        // SAFETY: live device, local descriptors and out-pointers, and data that outlives the calls.
        unsafe {
            let code = include_bytes!("shaders/nv12_whole.bin");
            gpu.device
                .CreateVertexShader(code, None, Some(&mut whole))?;
            gpu.device
                .CreateBuffer(&matrix_desc, Some(&matrix_data), Some(&mut buffer))?;
            gpu.device
                .CreateShaderResourceView(&picture, None, Some(&mut view))?;
        }
        let bright = include_bytes!("shaders/nv12_bright.bin");
        let colour = include_bytes!("shaders/nv12_colour.bin");
        Ok(Self {
            context: gpu.context.clone(),
            whole: made(whole)?,
            matrix: made(buffer)?,
            picture,
            view: made(view)?,
            planes: [
                Plane::new(gpu, bright, DXGI_FORMAT_R8_UINT, (width, height))?,
                Plane::new(gpu, colour, DXGI_FORMAT_R8G8_UINT, (width / 2, height / 2))?,
            ],
            pointer: PointerOnCard::new(gpu)?,
            width,
            height,
        })
    }

    /// Keeps the part of `from` that starts at `(left, top)`; it must reach the full size.
    pub fn keep(&self, from: &ID3D11Texture2D, left: u32, top: u32) {
        let part = D3D11_BOX {
            left,
            top,
            front: 0,
            right: left + self.width,
            bottom: top + self.height,
            back: 1,
        };
        // SAFETY: both textures belong to this device and have the same format.
        unsafe {
            self.context
                .CopySubresourceRegion(&self.picture, 0, 0, 0, 0, from, 0, Some(&part));
        }
    }

    /// Draws `shot` with its top-left corner at (`left`, `top`) over the picture in every
    /// conversion from now on; `None` leaves the pointer out. The kept picture is not changed.
    pub fn point(&mut self, at: Option<(&Shot, i32, i32)>) -> Result<()> {
        self.pointer.set(&self.context, at)
    }

    /// The kept picture, unchanged.
    pub fn picture(&self) -> &ID3D11Texture2D {
        &self.picture
    }

    /// The kept picture as NV12, the same bytes as [`crate::nv12::bgra_to_nv12`] makes.
    pub fn convert(&self, out: &mut Vec<u8>) -> Result<()> {
        let c = &self.context;
        // SAFETY: every object is live and of this device.
        unsafe {
            c.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            c.VSSetShader(&self.whole, None);
            let place = self.pointer.place().clone();
            c.PSSetConstantBuffers(0, Some(&[Some(self.matrix.clone()), Some(place)]));
            c.PSSetShaderResources(0, Some(&[Some(self.view.clone()), self.pointer.view()]));
            for p in &self.planes {
                c.RSSetViewports(Some(&[D3D11_VIEWPORT {
                    Width: p.width as f32,
                    Height: p.height as f32,
                    MaxDepth: 1.0,
                    ..Default::default()
                }]));
                c.OMSetRenderTargets(Some(&[Some(p.target.clone())]), None);
                c.PSSetShader(&p.shader, None);
                c.Draw(3, 0);
                c.CopyResource(&p.staging, &p.drawn);
            }
            // `keep` writes to the picture next, so it must not stay bound for reading.
            c.PSSetShaderResources(0, Some(&[None, None]));
            c.OMSetRenderTargets(None, None);
        }
        let row = self.width as usize;
        let bright = row * self.height as usize;
        out.resize(bright * 3 / 2, 0);
        let (y, uv) = out.split_at_mut(bright);
        self.planes[0].read(c, y, row)?;
        self.planes[1].read(c, uv, row)
    }
}

impl Plane {
    fn new(gpu: &Gpu, code: &[u8], format: DXGI_FORMAT, size: (u32, u32)) -> Result<Self> {
        let drawn = texture(gpu, size, format, Some(D3D11_BIND_RENDER_TARGET))?;
        let (mut shader, mut target) = (None, None);
        // SAFETY: live device and texture, compiled shader code, and local out-pointers.
        unsafe {
            gpu.device
                .CreatePixelShader(code, None, Some(&mut shader))?;
            gpu.device
                .CreateRenderTargetView(&drawn, None, Some(&mut target))?;
        }
        Ok(Self {
            shader: made(shader)?,
            drawn,
            target: made(target)?,
            staging: texture(gpu, size, format, None)?,
            width: size.0,
            height: size.1,
        })
    }

    /// Copies the finished plane into `out`, whose rows are `row` bytes long.
    fn read(&self, context: &ID3D11DeviceContext, out: &mut [u8], row: usize) -> Result<()> {
        let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
        // SAFETY: the mapped texture holds `height` rows of `row` bytes (one byte a pixel over the
        // full width, or two over half of it), `RowPitch` apart, and `out` has no more rows.
        unsafe {
            context.Map(&self.staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))?;
            for (i, to) in out.chunks_exact_mut(row).enumerate() {
                let from = (mapped.pData as *const u8).add(i * mapped.RowPitch as usize);
                std::ptr::copy_nonoverlapping(from, to.as_mut_ptr(), row);
            }
            context.Unmap(&self.staging, 0);
        }
        Ok(())
    }
}

/// What a call that reported success left in its out-pointer.
fn made<T>(it: Option<T>) -> Result<T> {
    it.ok_or_else(|| windows::Win32::Foundation::E_POINTER.into())
}

/// A texture for the card (`bind`), or one to read from (`None`).
fn texture(
    gpu: &Gpu,
    (width, height): (u32, u32),
    format: DXGI_FORMAT,
    bind: Option<D3D11_BIND_FLAG>,
) -> Result<ID3D11Texture2D> {
    let (usage, access) = match bind {
        Some(_) => (D3D11_USAGE_DEFAULT, 0),
        None => (D3D11_USAGE_STAGING, D3D11_CPU_ACCESS_READ.0 as u32),
    };
    let desc = D3D11_TEXTURE2D_DESC {
        Width: width,
        Height: height,
        MipLevels: 1,
        ArraySize: 1,
        Format: format,
        SampleDesc: DXGI_SAMPLE_DESC {
            Count: 1,
            Quality: 0,
        },
        Usage: usage,
        BindFlags: bind.map_or(0, |b| b.0 as u32),
        CPUAccessFlags: access,
        MiscFlags: 0,
    };
    let mut tex = None;
    // SAFETY: a local descriptor and out-pointer on a live device.
    unsafe { gpu.device.CreateTexture2D(&desc, None, Some(&mut tex)) }?;
    made(tex)
}

#[cfg(test)]
#[path = "nv12_gpu_tests.rs"]
mod tests;
