//! Asks Windows 11 to let SnaprKaps capture app windows without the yellow capture border.

use windows::Graphics::Capture::{GraphicsCaptureAccess, GraphicsCaptureAccessKind};
use windows::Security::Authorization::AppCapabilityAccess::AppCapabilityAccessStatus;

use crate::host::pick;

pub fn request_borderless_access() -> Result<(), String> {
    let failed = |e: windows::core::Error| {
        let what = pick("ขอสิทธิ์จาก Windows ไม่ได้", "Windows capture access failed");
        format!("{what}: {}", e.message())
    };
    let status = GraphicsCaptureAccess::RequestAccessAsync(GraphicsCaptureAccessKind::Borderless)
        .map_err(failed)?
        .join()
        .map_err(failed)?;
    if status == AppCapabilityAccessStatus::Allowed {
        Ok(())
    } else {
        Err(pick(
            "Windows ไม่ให้สิทธิ์ ยังจับแอปได้ แต่อาจมีกรอบสีเหลือง",
            "Windows did not allow it. App capture still works; a yellow border may show.",
        )
        .into())
    }
}
