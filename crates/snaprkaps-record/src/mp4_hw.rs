//! Whether the PC has a hardware H.264 encoder, and whether a sink writer really uses one.

use windows::Win32::Media::MediaFoundation::{
    IMFActivate, IMFSinkWriter, IMFSinkWriterEx, IMFTransform, MFMediaType_Video, MFTEnumEx,
    MFT_ENUM_HARDWARE_URL_Attribute, MFVideoFormat_H264, MFT_CATEGORY_VIDEO_ENCODER,
    MFT_ENUM_FLAG_HARDWARE, MFT_ENUM_FLAG_SORTANDFILTER, MFT_REGISTER_TYPE_INFO,
};
use windows::Win32::System::Com::CoTaskMemFree;
use windows_core::{Interface, GUID};

/// True when Windows lists a hardware H.264 encoder (GPU). Call with COM initialised.
pub fn hardware_h264_available() -> bool {
    let out = MFT_REGISTER_TYPE_INFO {
        guidMajorType: MFMediaType_Video,
        guidSubtype: MFVideoFormat_H264,
    };
    let mut list: *mut Option<IMFActivate> = std::ptr::null_mut();
    let mut count = 0u32;
    // SAFETY: valid output type and out-parameters; the returned array is released below.
    let ok = unsafe {
        MFTEnumEx(
            MFT_CATEGORY_VIDEO_ENCODER,
            MFT_ENUM_FLAG_HARDWARE | MFT_ENUM_FLAG_SORTANDFILTER,
            None,
            Some(&out),
            &mut list,
            &mut count,
        )
        .is_ok()
    };
    if !list.is_null() {
        for i in 0..count as usize {
            // SAFETY: `list` holds `count` activation objects owned by us; take each to release it.
            drop(unsafe { std::ptr::read(list.add(i)) });
        }
        // SAFETY: the array was allocated by MFTEnumEx with CoTaskMemAlloc.
        unsafe { CoTaskMemFree(Some(list as *const _)) };
    }
    ok && count > 0
}

/// True when the video encoder `writer` built for `stream` is a hardware one.
pub(crate) fn writer_uses_hardware(writer: &IMFSinkWriter, stream: u32) -> bool {
    let Ok(ex) = writer.cast::<IMFSinkWriterEx>() else {
        return false;
    };
    for idx in 0..8 {
        let mut category = GUID::zeroed();
        let mut transform: Option<IMFTransform> = None;
        // SAFETY: live writer; out-parameters are valid for the call.
        let got =
            unsafe { ex.GetTransformForStream(stream, idx, Some(&mut category), &mut transform) };
        if got.is_err() {
            break;
        }
        if category != MFT_CATEGORY_VIDEO_ENCODER {
            continue;
        }
        let Some(t) = transform else { continue };
        // SAFETY: attributes of a live transform; hardware encoders carry this string attribute.
        let hw = unsafe {
            t.GetAttributes()
                .and_then(|a| a.GetStringLength(&MFT_ENUM_HARDWARE_URL_Attribute))
        };
        return hw.is_ok();
    }
    false
}
