//! The shared Direct3D 11 device.

use windows::Graphics::DirectX::Direct3D11::IDirect3DDevice;
use windows::Win32::Foundation::HMODULE;
use windows::Win32::Graphics::Direct3D::{
    D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP, D3D_FEATURE_LEVEL_11_0,
};
use windows::Win32::Graphics::Direct3D11::{
    D3D11CreateDevice, ID3D11Device, ID3D11DeviceContext, ID3D11Multithread,
    D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_SDK_VERSION,
};
use windows::Win32::Graphics::Dxgi::IDXGIDevice;
use windows::Win32::System::WinRT::Direct3D11::CreateDirect3D11DeviceFromDXGIDevice;
use windows_core::{Interface, Result};

/// One Direct3D 11 device with BGRA support (needed by Direct2D), plus its WinRT wrapper
/// (needed by Windows.Graphics.Capture).
#[derive(Clone)]
pub struct Gpu {
    pub device: ID3D11Device,
    pub context: ID3D11DeviceContext,
    pub dxgi: IDXGIDevice,
    pub winrt: IDirect3DDevice,
}

impl Gpu {
    /// Creates the device on the default adapter, falling back to WARP (software) if there is
    /// no usable hardware device, so snapr still works in a VM or over Remote Desktop.
    pub fn new() -> Result<Self> {
        Self::create(D3D_DRIVER_TYPE_HARDWARE).or_else(|_| Self::create(D3D_DRIVER_TYPE_WARP))
    }

    fn create(driver: windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE) -> Result<Self> {
        let mut device = None;
        let mut context = None;
        // SAFETY: every out-pointer refers to a live local `Option`, and the feature-level slice
        // outlives the call.
        unsafe {
            D3D11CreateDevice(
                None,
                driver,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                Some(&[D3D_FEATURE_LEVEL_11_0]),
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                Some(&mut context),
            )?;
        }
        let device: ID3D11Device = device.ok_or_else(windows_core::Error::empty)?;
        let context = context.ok_or_else(windows_core::Error::empty)?;
        // Windows.Graphics.Capture uses this device from its own threads while the UI thread
        // uses the immediate context, so serialise access to it.
        if let Ok(mt) = context.cast::<ID3D11Multithread>() {
            // SAFETY: plain COM call on a live context.
            let _ = unsafe { mt.SetMultithreadProtected(true) };
        }
        let dxgi: IDXGIDevice = device.cast()?;
        // SAFETY: `dxgi` is a valid DXGI device obtained from the D3D11 device above.
        let winrt: IDirect3DDevice =
            unsafe { CreateDirect3D11DeviceFromDXGIDevice(&dxgi)? }.cast()?;
        Ok(Self {
            device,
            context,
            dxgi,
            winrt,
        })
    }

    /// True when the driver reset or removed the device; the caller should build a new [`Gpu`].
    pub fn is_lost(&self) -> bool {
        // SAFETY: plain COM call on a live device.
        unsafe { self.device.GetDeviceRemovedReason() }.is_err()
    }
}
