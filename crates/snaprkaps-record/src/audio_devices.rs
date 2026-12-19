//! Active WASAPI audio endpoint enumeration and device-name helpers.

use windows::core::PWSTR;
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Media::Audio::{
    eCapture, eRender, IMMDevice, IMMDeviceEnumerator, MMDeviceEnumerator, DEVICE_STATE_ACTIVE,
};
use windows::Win32::System::Com::StructuredStorage::{PropVariantClear, PROPVARIANT};
use windows::Win32::System::Com::{CoCreateInstance, CoTaskMemFree, CLSCTX_ALL, STGM_READ};
use windows::Win32::System::Variant::VT_LPWSTR;

use crate::mp4_types::ComGuard;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AudioDevice {
    pub id: String,
    pub name: String,
}

struct PwstrGuard(PWSTR);

impl Drop for PwstrGuard {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: pointer allocated by `IMMDevice::GetId` via COM task allocator.
            unsafe { CoTaskMemFree(Some(self.0 .0.cast())) };
        }
    }
}

struct PropVarGuard(PROPVARIANT);

impl Drop for PropVarGuard {
    fn drop(&mut self) {
        // SAFETY: clears owned `PROPVARIANT` returned by `IPropertyStore::GetValue`.
        let _ = unsafe { PropVariantClear(&mut self.0) };
    }
}

/// Lists active WASAPI audio endpoints (`eRender` when `loopback`, else `eCapture`).
pub fn list_audio_devices(loopback: bool) -> Vec<AudioDevice> {
    let Ok(_com) = ComGuard::init() else {
        return Vec::new();
    };
    let flow = if loopback { eRender } else { eCapture };
    // SAFETY: COM is initialized on this thread; enumerating active MMDevice endpoints.
    unsafe {
        let Ok(enumerator): windows_core::Result<IMMDeviceEnumerator> =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
        else {
            return Vec::new();
        };
        let Ok(collection) = enumerator.EnumAudioEndpoints(flow, DEVICE_STATE_ACTIVE) else {
            return Vec::new();
        };
        let Ok(count) = collection.GetCount() else {
            return Vec::new();
        };
        let mut out = Vec::with_capacity(count as usize);
        for i in 0..count {
            if let Ok(dev) = collection.Item(i) {
                if let Some(info) = read_device(&dev) {
                    out.push(info);
                }
            }
        }
        out
    }
}

unsafe fn read_device(dev: &IMMDevice) -> Option<AudioDevice> {
    // SAFETY: caller ensures active COM apartment and valid `IMMDevice`.
    unsafe {
        let id_raw = dev.GetId().ok()?;
        let _id_guard = PwstrGuard(id_raw);
        let id = id_raw.to_string().ok()?;
        if id.is_empty() {
            return None;
        }
        let name = read_friendly_name(dev).unwrap_or_else(|| "Audio Device".into());
        Some(AudioDevice { id, name })
    }
}

unsafe fn read_friendly_name(dev: &IMMDevice) -> Option<String> {
    // SAFETY: caller ensures active COM apartment and valid `IMMDevice`.
    unsafe {
        let store = dev.OpenPropertyStore(STGM_READ).ok()?;
        let pv = PropVarGuard(store.GetValue(&PKEY_Device_FriendlyName).ok()?);
        let inner = &*pv.0.Anonymous.Anonymous;
        if inner.vt == VT_LPWSTR && !inner.Anonymous.pwszVal.is_null() {
            let s = inner.Anonymous.pwszVal.to_string().ok()?;
            let trimmed = s.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
        None
    }
}

/// Cycles `current` through `devices`: `None -> devices[0] -> ... -> None`.
pub fn next_device_id(devices: &[AudioDevice], current: Option<&str>) -> Option<String> {
    if devices.is_empty() {
        return None;
    }
    match current.and_then(|id| devices.iter().position(|d| d.id == id)) {
        None => Some(devices[0].id.clone()),
        Some(idx) if idx + 1 < devices.len() => Some(devices[idx + 1].id.clone()),
        Some(_) => None,
    }
}

/// Extracts a concise display tag from a Windows endpoint name within `max_chars`.
pub fn short_device_name(name: &str, max_chars: usize) -> String {
    let trimmed = name.trim();
    if trimmed.is_empty() || max_chars == 0 {
        return String::new();
    }
    let candidate = if trimmed.ends_with(')') {
        trimmed
            .find(" (")
            .map(|i| trimmed[i + 2..trimmed.len() - 1].trim())
            .filter(|s| !s.is_empty())
            .unwrap_or(trimmed)
    } else {
        trimmed
    };
    if candidate.chars().count() <= max_chars {
        return candidate.to_string();
    }
    if max_chars == 1 {
        return candidate.chars().take(1).collect();
    }
    let prefix: String = candidate.chars().take(max_chars - 1).collect();
    format!("{}…", prefix.trim_end())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dev(id: &str, name: &str) -> AudioDevice {
        AudioDevice {
            id: id.into(),
            name: name.into(),
        }
    }

    #[test]
    fn next_device_id_cycles_default_to_devices_and_wraps() {
        assert_eq!(next_device_id(&[], None), None);
        assert_eq!(next_device_id(&[], Some("a")), None);

        let devs = [dev("a", "Mic A"), dev("b", "Mic B")];
        assert_eq!(next_device_id(&devs, None), Some("a".into()));
        assert_eq!(next_device_id(&devs, Some("a")), Some("b".into()));
        assert_eq!(next_device_id(&devs, Some("b")), None);
        assert_eq!(next_device_id(&devs, Some("missing")), Some("a".into()));
    }

    #[test]
    fn short_device_name_extracts_adapter_and_respects_max_chars() {
        assert_eq!(short_device_name("Microphone (USB)", 8), "USB");
        assert_eq!(
            short_device_name("Speakers (Realtek(R) Audio)", 10),
            "Realtek(R…"
        );
        assert_eq!(short_device_name("Blue Yeti Stereo", 10), "Blue Yeti…");
        assert_eq!(short_device_name("  ", 8), "");
        assert_eq!(short_device_name("USB Mic", 0), "");
    }

    #[test]
    fn list_audio_devices_runs_without_leaks_or_panics() {
        let render = list_audio_devices(true);
        let capture = list_audio_devices(false);
        for d in render.iter().chain(capture.iter()) {
            assert!(!d.id.is_empty());
            assert!(!d.name.is_empty());
        }
    }
}
