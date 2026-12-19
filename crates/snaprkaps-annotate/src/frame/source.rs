//! Loading the user's background image, once per file, with one warning when it cannot be used.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use super::background::cap_size;
use super::{FrameBg, FrameSettings};
use crate::image::Image;

/// Larger background files are refused: decoding them would hold up the capture.
const MAX_BYTES: u64 = 32 * 1024 * 1024;
const MAX_WALLPAPER_DIM: u32 = 2560;

/// Frames pictures, keeping the decoded background image between captures.
#[derive(Default)]
pub struct Framer {
    wallpaper: Option<(PathBuf, Option<SystemTime>, u64, Image)>,
    warned: BTreeSet<PathBuf>,
    thai: bool,
}

impl Framer {
    /// A framer whose warnings are in Thai or in English.
    pub fn in_language(thai: bool) -> Self {
        Self {
            thai,
            ..Self::default()
        }
    }

    /// The framed picture using `FrameSettings` alone (no system wallpaper lookup).
    pub fn apply(&mut self, picture: &Image, style: &FrameSettings) -> (Image, Option<String>) {
        self.apply_with_wallpaper(picture, style, None)
    }

    /// The framed picture, supplying an optional system desktop wallpaper path for
    /// [`FrameBg::Wallpaper`], and a warning when a custom image file could not be loaded.
    pub fn apply_with_wallpaper(
        &mut self,
        picture: &Image,
        style: &FrameSettings,
        system_wallpaper: Option<&Path>,
    ) -> (Image, Option<String>) {
        let mut warning = None;
        let (wanted, warn_on_err) = match &style.background {
            FrameBg::Image(path) => (Some(path.as_path()), true),
            FrameBg::Wallpaper => (system_wallpaper, false),
            _ => (None, false),
        };
        if let Some(path) = wanted {
            let meta = std::fs::metadata(path).ok();
            let stamp = meta.as_ref().map(|m| (m.modified().ok(), m.len()));
            let cached = self.wallpaper.as_ref().is_some_and(|(p, mt, len, _)| {
                p == path && stamp.is_some_and(|(cm, cl)| *mt == cm && *len == cl)
            });
            if !cached {
                match load(path, MAX_WALLPAPER_DIM, self.thai) {
                    Ok((modified, len, image)) => {
                        self.warned.remove(path);
                        self.wallpaper = Some((path.to_path_buf(), modified, len, image));
                    }
                    Err(why) => {
                        self.wallpaper = None;
                        if warn_on_err && self.warned.insert(path.to_path_buf()) {
                            let file = path.display();
                            warning = Some(if self.thai {
                                format!(
                                    "ใช้ภาพพื้นหลังของกรอบ {file} ไม่ได้ ({why}) \
                                     จึงใช้สีไล่ระดับค่าเริ่มต้นแทน"
                                )
                            } else {
                                format!(
                                    "Frame background {file} could not be used ({why}). \
                                     The default gradient is used instead."
                                )
                            });
                        }
                    }
                }
            }
        }
        let wallpaper = self
            .wallpaper
            .as_ref()
            .filter(|(p, ..)| Some(p.as_path()) == wanted)
            .map(|(_, _, _, image)| image);
        (super::render(picture, style, wallpaper), warning)
    }
}

fn load(path: &Path, max_dim: u32, thai: bool) -> Result<(Option<SystemTime>, u64, Image), String> {
    let pick = |th: &str, en: &str| if thai { th } else { en }.to_string();
    let meta = std::fs::metadata(path).map_err(|e| e.to_string())?;
    let size = meta.len();
    if size > MAX_BYTES {
        return Err(pick("ไฟล์ใหญ่เกิน 32 MB", "the file is larger than 32 MB"));
    }
    let decoded = image::ImageReader::open(path)
        .map_err(|e| e.to_string())?
        .with_guessed_format()
        .map_err(|e| e.to_string())?
        .decode()
        .map_err(|e| e.to_string())?
        .to_rgba8();
    let (w, h) = decoded.dimensions();
    let img = Image::from_rgba(w, h, decoded.into_raw())
        .ok_or_else(|| pick("ภาพว่างเปล่า", "the image is empty"))?;
    Ok((meta.modified().ok(), size, cap_size(img, max_dim)))
}

/// Decodes `path` (even without an extension) at full resolution (up to `MAX_BYTES`).
pub fn load_image(path: &Path) -> Option<Image> {
    load(path, 0, false).ok().map(|(_, _, img)| img)
}

/// Decodes `path` (even without an extension) and downscales it to at most `max_dim` pixels for UI thumbnails.
pub fn load_thumbnail(path: &Path, max_dim: u32) -> Option<Image> {
    load(path, max_dim, false).ok().map(|(_, _, img)| img)
}
