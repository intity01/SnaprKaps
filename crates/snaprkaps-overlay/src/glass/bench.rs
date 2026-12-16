//! Draws offscreen on the software device, so the look is tested on any Windows without a GPU.

use windows::Win32::Foundation::HMODULE;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::Direct3D::{D3D_DRIVER_TYPE_WARP, D3D_FEATURE_LEVEL_11_0};
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::IDXGIDevice;
use windows_core::Interface;

use super::Kit;
use crate::render_init::bitmap_props;

pub struct Bench {
    pub dc: ID2D1DeviceContext,
    pub target: ID2D1Bitmap1,
    pub kit: Kit,
    pub w: u32,
    pub h: u32,
}

impl Bench {
    pub fn new(w: u32, h: u32) -> Self {
        let mut device = None;
        // SAFETY: live out value; standard Direct2D setup on our own software device.
        unsafe {
            D3D11CreateDevice(
                None,
                D3D_DRIVER_TYPE_WARP,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                Some(&[D3D_FEATURE_LEVEL_11_0]),
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                None,
            )
            .expect("software device");
            let dxgi: IDXGIDevice = device.expect("device").cast().expect("DXGI device");
            let factory: ID2D1Factory1 =
                D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None).expect("Direct2D");
            let dc = factory
                .CreateDevice(&dxgi)
                .and_then(|d| d.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE))
                .expect("context");
            dc.SetDpi(96.0, 96.0);
            let target = bitmap(&dc, w, h, D2D1_BITMAP_OPTIONS_TARGET, None);
            dc.SetTarget(&target);
            let kit = Kit::new(&dc).expect("kit");
            Self {
                dc,
                target,
                kit,
                w,
                h,
            }
        }
    }

    /// A picture of the bench's own size.
    pub fn picture(&self, bgra: &[u8]) -> ID2D1Bitmap1 {
        assert_eq!(bgra.len(), (self.w * self.h * 4) as usize);
        let none = D2D1_BITMAP_OPTIONS_NONE;
        bitmap(&self.dc, self.w, self.h, none, Some(bgra))
    }

    pub fn draw(&self, body: impl FnOnce(&ID2D1DeviceContext)) {
        // SAFETY: one paired drawing block on our own target.
        unsafe {
            self.dc.BeginDraw();
            self.dc.Clear(None);
            body(&self.dc);
            self.dc.EndDraw(None, None).expect("drawn");
        }
    }

    /// The target as BGRA bytes.
    pub fn pixels(&self) -> Vec<u8> {
        let options = D2D1_BITMAP_OPTIONS_CPU_READ | D2D1_BITMAP_OPTIONS_CANNOT_DRAW;
        let read = bitmap(&self.dc, self.w, self.h, options, None);
        let mut out = Vec::new();
        // SAFETY: the mapped rows are read only between Map and Unmap.
        unsafe {
            read.CopyFromBitmap(None, &self.target, None).expect("copy");
            let map = read.Map(D2D1_MAP_OPTIONS_READ).expect("map");
            for y in 0..self.h {
                let row = map.bits.add((y * map.pitch) as usize);
                out.extend_from_slice(std::slice::from_raw_parts(row, (self.w * 4) as usize));
            }
            read.Unmap().expect("unmap");
        }
        out
    }
}

fn bitmap(
    dc: &ID2D1DeviceContext,
    width: u32,
    height: u32,
    options: D2D1_BITMAP_OPTIONS,
    bgra: Option<&[u8]>,
) -> ID2D1Bitmap1 {
    let props = bitmap_props(D2D1_ALPHA_MODE_PREMULTIPLIED, options);
    let size = D2D_SIZE_U { width, height };
    let data = bgra.map(|b| b.as_ptr().cast());
    // SAFETY: the pixels, when given, fill the whole bitmap.
    unsafe { dc.CreateBitmap(size, data, width * 4, &props) }.expect("bitmap")
}
