//! The graphics device handed to the MP4 writer. Without one, Media Foundation makes its own each
//! time a hardware encoder opens, which took about 1.4 s; with one it takes about 0.2 s.

use windows::Win32::Foundation::HMODULE;
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_UNKNOWN;
use windows::Win32::Graphics::Direct3D11::{
    D3D11CreateDevice, ID3D11Device, ID3D11Multithread, D3D11_CREATE_DEVICE_BGRA_SUPPORT,
    D3D11_CREATE_DEVICE_VIDEO_SUPPORT, D3D11_SDK_VERSION,
};
use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, IDXGIAdapter, IDXGIFactory1};
use windows::Win32::Media::MediaFoundation::{IMFDXGIDeviceManager, MFCreateDXGIDeviceManager};
use windows_core::Interface;

use crate::mp4_hw::encoder_vendors;

/// A device manager on the first graphics card that has an H.264 encoder. That is the card Media
/// Foundation picks by itself; the order it lists encoders in is not (on a laptop with NVIDIA and
/// AMD it lists AMD first, whose files came out 7 times larger). Call after `MFStartup`. `None`
/// when there is no such card or it has no video support.
pub(crate) fn device_manager() -> Option<IMFDXGIDeviceManager> {
    let adapter = first_adapter_of(&encoder_vendors())?;
    let mut device: Option<ID3D11Device> = None;
    // SAFETY: the adapter is live for the call and the out-pointer is a local `Option`.
    unsafe {
        D3D11CreateDevice(
            &adapter,
            D3D_DRIVER_TYPE_UNKNOWN,
            HMODULE::default(),
            D3D11_CREATE_DEVICE_BGRA_SUPPORT | D3D11_CREATE_DEVICE_VIDEO_SUPPORT,
            None,
            D3D11_SDK_VERSION,
            Some(&mut device),
            None,
            None,
        )
    }
    .ok()?;
    let device = device?;
    let mt: ID3D11Multithread = device.cast().ok()?;
    let (mut token, mut manager) = (0u32, None);
    // SAFETY: live device and out-parameters. The encoder uses the device from its own threads,
    // so access to it must be serialised before it is handed over.
    unsafe {
        let _ = mt.SetMultithreadProtected(true);
        MFCreateDXGIDeviceManager(&mut token, &mut manager).ok()?;
        let manager = manager?;
        manager.ResetDevice(&device, token).ok()?;
        Some(manager)
    }
}

fn first_adapter_of(vendors: &[u32]) -> Option<IDXGIAdapter> {
    // SAFETY: plain DXGI queries on objects that live for the call.
    unsafe {
        let factory: IDXGIFactory1 = CreateDXGIFactory1().ok()?;
        let mut index = 0;
        while let Ok(adapter) = factory.EnumAdapters1(index) {
            if vendors.contains(&adapter.GetDesc1().ok()?.VendorId) {
                return adapter.cast().ok();
            }
            index += 1;
        }
    }
    None
}
