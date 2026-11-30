//! Loading the user's background image, once per file, with one warning when it cannot be used.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use super::{FrameBg, FrameSettings};
use crate::image::Image;

/// Larger background files are refused: decoding them would hold up the capture.
const MAX_BYTES: u64 = 32 * 1024 * 1024;

/// Frames pictures, keeping the decoded background image between captures.
#[derive(Default)]
pub struct Framer {
    wallpaper: Option<(PathBuf, Image)>,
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

    /// The framed picture, and a message to show when the background image could not be used
    /// (the first time for each file; the default gradient stands in for it).
    pub fn apply(&mut self, picture: &Image, style: &FrameSettings) -> (Image, Option<String>) {
        let mut warning = None;
        let wanted = match &style.background {
            FrameBg::Image(path) => Some(path.as_path()),
            _ => None,
        };
        if let Some(path) = wanted {
            let cached = self.wallpaper.as_ref().is_some_and(|(p, _)| p == path);
            if !cached {
                match load(path, self.thai) {
                    Ok(image) => {
                        self.warned.remove(path);
                        self.wallpaper = Some((path.to_path_buf(), image));
                    }
                    Err(why) => {
                        self.wallpaper = None;
                        if self.warned.insert(path.to_path_buf()) {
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
            .filter(|(p, _)| Some(p.as_path()) == wanted)
            .map(|(_, image)| image);
        (super::render(picture, style, wallpaper), warning)
    }
}

fn load(path: &Path, thai: bool) -> Result<Image, String> {
    let pick = |th: &str, en: &str| if thai { th } else { en }.to_string();
    let size = std::fs::metadata(path).map_err(|e| e.to_string())?.len();
    if size > MAX_BYTES {
        return Err(pick("ไฟล์ใหญ่เกิน 32 MB", "the file is larger than 32 MB"));
    }
    let decoded = image::open(path).map_err(|e| e.to_string())?.to_rgba8();
    let (w, h) = decoded.dimensions();
    Image::from_rgba(w, h, decoded.into_raw())
        .ok_or_else(|| pick("ภาพว่างเปล่า", "the image is empty"))
}
