//! Pure data model, scanner, filtering, sorting, and formatting for the Offline Library Hub.

use std::cmp::Ordering;
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MediaKind {
    Image,
    Gif,
    Video,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FilterKind {
    #[default]
    All,
    Screenshots,
    Recordings,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DateRange {
    #[default]
    All,
    Last7Days,
    Last30Days,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SortBy {
    #[default]
    Newest,
    Oldest,
    Name,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibraryItem {
    pub path: std::path::PathBuf,
    pub name: String,
    pub ext: &'static str,
    pub kind: MediaKind,
    pub size_bytes: u64,
    pub modified: SystemTime,
}

pub fn classify_ext(ext: &str) -> Option<(MediaKind, &'static str)> {
    match ext.to_ascii_lowercase().as_str() {
        "png" => Some((MediaKind::Image, "PNG")),
        "jpg" | "jpeg" => Some((MediaKind::Image, "JPG")),
        "webp" => Some((MediaKind::Image, "WEBP")),
        "bmp" => Some((MediaKind::Image, "BMP")),
        "gif" => Some((MediaKind::Gif, "GIF")),
        "mp4" => Some((MediaKind::Video, "MP4")),
        _ => None,
    }
}

/// Lists the screenshots folder and, when it is another folder, the clips folder.
pub fn scan_both(shots: &Path, clips: &Path) -> Vec<LibraryItem> {
    let mut items = scan_folder(shots);
    if clips != shots {
        items.extend(scan_folder(clips));
    }
    items
}

/// Non-recursively lists supported screenshots and recordings inside `dir`.
pub fn scan_folder(dir: &Path) -> Vec<LibraryItem> {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut items = Vec::new();
    for entry in rd.flatten() {
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        if !ft.is_file() {
            continue;
        }
        let path = entry.path();
        let Some(ext_raw) = path.extension().and_then(|e| e.to_str()) else {
            continue;
        };
        let Some((kind, ext)) = classify_ext(ext_raw) else {
            continue;
        };
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        let Some(name) = path.file_name().map(|n| n.to_string_lossy().into_owned()) else {
            continue;
        };
        items.push(LibraryItem {
            path,
            name,
            ext,
            kind,
            size_bytes: meta.len(),
            modified: meta.modified().unwrap_or(UNIX_EPOCH),
        });
    }
    items
}

pub fn counts(items: &[LibraryItem]) -> (usize, usize, usize) {
    let shots = items.iter().filter(|i| i.kind == MediaKind::Image).count();
    let recs = items.len().saturating_sub(shots);
    (items.len(), shots, recs)
}

pub fn filter_and_sort(
    items: &[LibraryItem],
    query: &str,
    kind: FilterKind,
    range: DateRange,
    sort: SortBy,
    now: SystemTime,
) -> Vec<usize> {
    let needle = query.trim().to_ascii_lowercase();
    let max_age = match range {
        DateRange::All => None,
        DateRange::Last7Days => Some(Duration::from_secs(7 * 86_400)),
        DateRange::Last30Days => Some(Duration::from_secs(30 * 86_400)),
    };
    let mut indices: Vec<usize> = items
        .iter()
        .enumerate()
        .filter(|(_, it)| {
            let kind_ok = match kind {
                FilterKind::All => true,
                FilterKind::Screenshots => it.kind == MediaKind::Image,
                FilterKind::Recordings => matches!(it.kind, MediaKind::Gif | MediaKind::Video),
            };
            let query_ok = needle.is_empty() || it.name.to_ascii_lowercase().contains(&needle);
            let date_ok = max_age.is_none_or(|lim| {
                now.duration_since(it.modified)
                    .map_or(true, |age| age <= lim)
            });
            kind_ok && query_ok && date_ok
        })
        .map(|(i, _)| i)
        .collect();

    indices.sort_by(|&a, &b| {
        let (ia, ib) = (&items[a], &items[b]);
        let primary = match sort {
            SortBy::Newest => ib.modified.cmp(&ia.modified),
            SortBy::Oldest => ia.modified.cmp(&ib.modified),
            SortBy::Name => Ordering::Equal,
        };
        primary.then_with(|| {
            ia.name
                .to_ascii_lowercase()
                .cmp(&ib.name.to_ascii_lowercase())
        })
    });
    indices
}

pub fn format_size(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let b = bytes as f64;
    if bytes < 1024 {
        format!("{bytes} B")
    } else if b < MB {
        format!("{:.0} KB", b / KB)
    } else if b < GB {
        format!("{:.1} MB", b / MB)
    } else {
        format!("{:.2} GB", b / GB)
    }
}

pub fn format_relative_age(modified: SystemTime, now: SystemTime, thai: bool) -> String {
    let days = now.duration_since(modified).unwrap_or_default().as_secs() / 86_400;
    match (days, thai) {
        (0, true) => "วันนี้".into(),
        (0, false) => "Today".into(),
        (1, true) => "เมื่อวาน".into(),
        (1, false) => "Yesterday".into(),
        (2..=6, true) => format!("{days} วันที่แล้ว"),
        (2..=6, false) => format!("{days}d ago"),
        (7..=29, true) => format!("{} สัปดาห์ที่แล้ว", days / 7),
        (7..=29, false) => format!("{}w ago", days / 7),
        (30..=364, true) => format!("{} เดือนที่แล้ว", days / 30),
        (30..=364, false) => format!("{}mo ago", days / 30),
        (_, true) => format!("{} ปีที่แล้ว", days / 365),
        (_, false) => format!("{}y ago", days / 365),
    }
}

/// Centered aspect-preserving cover UV rectangle so thumbnails never stretch inside cards.
pub fn cover_uv(tex_w: f32, tex_h: f32, box_w: f32, box_h: f32) -> egui::Rect {
    if tex_w <= 0.0 || tex_h <= 0.0 || box_w <= 0.0 || box_h <= 0.0 {
        return egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
    }
    let tex_aspect = tex_w / tex_h;
    let box_aspect = box_w / box_h;
    if tex_aspect > box_aspect {
        let keep = (box_aspect / tex_aspect).clamp(0.01, 1.0);
        let pad = (1.0 - keep) * 0.5;
        egui::Rect::from_min_max(egui::pos2(pad, 0.0), egui::pos2(1.0 - pad, 1.0))
    } else {
        let keep = (tex_aspect / box_aspect).clamp(0.01, 1.0);
        let pad = (1.0 - keep) * 0.5;
        egui::Rect::from_min_max(egui::pos2(0.0, pad), egui::pos2(1.0, 1.0 - pad))
    }
}

#[cfg(test)]
#[path = "library_data_tests.rs"]
mod tests;
