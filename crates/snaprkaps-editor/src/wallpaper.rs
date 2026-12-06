//! Desktop wallpaper discovery and tiny cached thumbnail for the Frame background picker.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use egui::{TextureHandle, TextureOptions};
use snaprkaps_annotate::frame::load_thumbnail;
use windows::Win32::UI::WindowsAndMessaging::{
    SystemParametersInfoW, SPI_GETDESKWALLPAPER, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
};

use crate::frame_preview::shrunk;

const THUMB_MAX_DIM: u32 = 96;

/// Returns the user's current Windows desktop wallpaper file, falling back to Windows'
/// `TranscodedWallpaper` cache when the registry path is absent or moved.
pub fn desktop_wallpaper_path() -> Option<PathBuf> {
    if let Some(path) = query_spi_wallpaper() {
        if path.is_file() {
            return Some(path);
        }
    }
    let appdata = std::env::var_os("APPDATA")?;
    let transcoded = PathBuf::from(appdata).join(r"Microsoft\Windows\Themes\TranscodedWallpaper");
    transcoded.is_file().then_some(transcoded)
}

fn query_spi_wallpaper() -> Option<PathBuf> {
    let mut buf = [0u16; 520];
    // SAFETY: `buf` is a live writable UTF-16 buffer of `buf.len()` characters.
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETDESKWALLPAPER,
            buf.len() as u32,
            Some(buf.as_mut_ptr().cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    }
    .is_ok();
    if !ok {
        return None;
    }
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    let text = String::from_utf16_lossy(&buf[..end]);
    let trimmed = text.trim();
    (!trimmed.is_empty()).then(|| PathBuf::from(trimmed))
}

#[derive(Default)]
struct ThumbCache {
    key: Option<(PathBuf, Option<SystemTime>, u64)>,
    texture: Option<TextureHandle>,
}

/// Lazily loads and caches a small thumbnail of the current Windows desktop wallpaper.
pub fn wallpaper_thumbnail(ctx: &egui::Context) -> Option<TextureHandle> {
    let path = desktop_wallpaper_path()?;
    let meta = std::fs::metadata(&path).ok()?;
    let stamp = (path.clone(), meta.modified().ok(), meta.len());
    let id = egui::Id::new("snaprkaps-desktop-wallpaper-thumb");
    let cache: Arc<Mutex<ThumbCache>> = ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<Arc<Mutex<ThumbCache>>>(id)
            .clone()
    });
    let mut guard = cache.lock().ok()?;
    if guard.key.as_ref() != Some(&stamp) {
        let tex = load_thumbnail(&path, THUMB_MAX_DIM).map(|img| {
            let color = shrunk(&img, THUMB_MAX_DIM);
            ctx.load_texture("desktop-wallpaper-thumb", color, TextureOptions::LINEAR)
        });
        guard.key = Some(stamp);
        guard.texture = tex;
    }
    guard.texture.clone()
}
