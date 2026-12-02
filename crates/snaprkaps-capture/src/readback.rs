//! Copying just the selected region from the canvas to CPU memory.

use snaprkaps_core::image::BgraView;
use snaprkaps_core::Rect;
use windows::Win32::Graphics::Direct3D11::{
    ID3D11Texture2D, D3D11_BOX, D3D11_CPU_ACCESS_READ, D3D11_MAPPED_SUBRESOURCE, D3D11_MAP_READ,
    D3D11_TEXTURE2D_DESC, D3D11_USAGE_STAGING,
};
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC};
use windows_core::Result;

use crate::gpu::Gpu;
use crate::job::Canvas;

/// A region mapped for reading. Unmaps when dropped.
pub struct Mapped {
    gpu: Gpu,
    staging: ID3D11Texture2D,
    data: *const u8,
    pub width: u32,
    pub height: u32,
    pub stride: usize,
}

impl Mapped {
    /// The pixels, top row first. Coordinates start at (0,0) for the region's corner.
    pub fn view(&self) -> BgraView<'_> {
        // The last row need not be padded to the full stride, so do not count its padding.
        let len = self.stride * (self.height as usize).saturating_sub(1) + self.width as usize * 4;
        // SAFETY: `data` points at the mapped staging texture, which stays mapped and holds at
        // least `len` bytes until `self` is dropped; the borrow ties the slice to `self`.
        let data = unsafe { std::slice::from_raw_parts(self.data, len) };
        BgraView {
            data,
            width: self.width,
            height: self.height,
            stride: self.stride,
        }
    }
}

impl Drop for Mapped {
    fn drop(&mut self) {
        // SAFETY: the texture was mapped by `read_region` and is unmapped exactly once here.
        unsafe { self.gpu.context.Unmap(&self.staging, 0) };
    }
}

/// Copies `region` (canvas coordinates, inside the canvas) to a CPU-readable texture and maps
/// it. Only the selected pixels cross the bus, not the whole desktop.
pub fn read_region(gpu: &Gpu, canvas: &Canvas, region: Rect) -> Result<Mapped> {
    let (w, h) = (region.width() as u32, region.height() as u32);
    let desc = D3D11_TEXTURE2D_DESC {
        Width: w.max(1),
        Height: h.max(1),
        MipLevels: 1,
        ArraySize: 1,
        Format: DXGI_FORMAT_B8G8R8A8_UNORM,
        SampleDesc: DXGI_SAMPLE_DESC {
            Count: 1,
            Quality: 0,
        },
        Usage: D3D11_USAGE_STAGING,
        BindFlags: 0,
        CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
        MiscFlags: 0,
    };
    let mut staging = None;
    // SAFETY: `desc` is initialised and the out-pointer is a live local.
    unsafe {
        gpu.device
            .CreateTexture2D(&desc, None, Some(&mut staging))?
    };
    let staging: ID3D11Texture2D = staging.ok_or_else(windows_core::Error::empty)?;
    let bx = D3D11_BOX {
        left: region.left as u32,
        top: region.top as u32,
        front: 0,
        right: region.right as u32,
        bottom: region.bottom as u32,
        back: 1,
    };
    let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
    // SAFETY: both textures belong to `gpu.device`; the caller guarantees the box lies inside
    // the canvas; Map blocks until the copy is done and fills `mapped`.
    unsafe {
        gpu.context
            .CopySubresourceRegion(&staging, 0, 0, 0, 0, &canvas.texture, 0, Some(&bx));
        gpu.context
            .Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))?;
    }
    Ok(Mapped {
        gpu: gpu.clone(),
        staging,
        data: mapped.pData as *const u8,
        width: w,
        height: h,
        stride: mapped.RowPitch as usize,
    })
}
