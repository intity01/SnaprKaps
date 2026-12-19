//! The shared Direct3D 11 device.

use windows::Graphics::DirectX::Direct3D11::IDirect3DDevice;
use windows::Win32::Foundation::HMODULE;
use windows::Win32::Graphics::Direct3D::{
    D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_UNKNOWN, D3D_DRIVER_TYPE_WARP, D3D_FEATURE_LEVEL_11_0,
};
use windows::Win32::Graphics::Direct3D11::{
    D3D11CreateDevice, ID3D11Device, ID3D11DeviceContext, ID3D11Multithread,
    D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_SDK_VERSION,
};
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, IDXGIAdapter, IDXGIAdapter1, IDXGIDevice, IDXGIFactory1,
};
use windows::Win32::Graphics::Gdi::{
    EnumDisplayDevicesW, DISPLAY_DEVICEW, DISPLAY_DEVICE_PRIMARY_DEVICE,
};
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
    /// Creates the device on the adapter that drives the primary screen, else on the default
    /// one, falling back to WARP (software) if there is no usable hardware device, so SnaprKaps
    /// still works in a VM or over Remote Desktop.
    ///
    /// On a laptop with two GPUs the default can be the other one; an overlay drawn there and
    /// shown on the screen's GPU made the whole screen flash each time it opened.
    pub fn new() -> Result<Self> {
        if let Some(adapter) = display_adapter() {
            if let Ok(gpu) = Self::create(Some(&adapter), D3D_DRIVER_TYPE_UNKNOWN) {
                return Ok(gpu);
            }
        }
        Self::create(None, D3D_DRIVER_TYPE_HARDWARE)
            .or_else(|_| Self::create(None, D3D_DRIVER_TYPE_WARP))
    }

    fn create(
        adapter: Option<&IDXGIAdapter1>,
        driver: windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE,
    ) -> Result<Self> {
        let mut device = None;
        let mut context = None;
        // SAFETY: every out-pointer refers to a live local `Option`, and the feature-level slice
        // outlives the call.
        unsafe {
            D3D11CreateDevice(
                adapter
                    .map(|a| a.cast::<IDXGIAdapter>())
                    .transpose()?
                    .as_ref(),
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

/// The adapter that drives the primary display: the one whose name Windows gives that display.
/// Matching a monitor to an adapter through DXGI outputs does not work on a laptop with two
/// GPUs: the discrete one lists the screen too, though it hangs off the integrated one
/// (2026-12-02, checked with `nvidia-smi`). `None` leaves the choice to Windows.
fn display_adapter() -> Option<IDXGIAdapter1> {
    let wanted = primary_display_chip()?;
    // SAFETY: plain DXGI queries; every adapter is used only inside this call.
    unsafe {
        let factory: IDXGIFactory1 = CreateDXGIFactory1().ok()?;
        let mut index = 0;
        while let Ok(adapter) = factory.EnumAdapters1(index) {
            let name = adapter.GetDesc1().ok()?.Description;
            let len = name.iter().position(|&c| c == 0).unwrap_or(name.len());
            if String::from_utf16_lossy(&name[..len]) == wanted {
                return Some(adapter);
            }
            index += 1;
        }
    }
    None
}

/// The graphics chip Windows lists for the primary display, such as "AMD Radeon(TM) Graphics".
fn primary_display_chip() -> Option<String> {
    let mut device = DISPLAY_DEVICEW {
        cb: size_of::<DISPLAY_DEVICEW>() as u32,
        ..Default::default()
    };
    let mut index = 0;
    // SAFETY: `device` is a live local with its size set; the call only fills it in.
    while unsafe { EnumDisplayDevicesW(None, index, &mut device, 0) }.as_bool() {
        if (device.StateFlags & DISPLAY_DEVICE_PRIMARY_DEVICE).0 != 0 {
            let name = device.DeviceString;
            let len = name.iter().position(|&c| c == 0).unwrap_or(name.len());
            return Some(String::from_utf16_lossy(&name[..len]));
        }
        index += 1;
    }
    None
}
