use super::*;
use std::path::PathBuf;

fn mk(name: &str, kind: MediaKind, secs: u64) -> LibraryItem {
    LibraryItem {
        path: PathBuf::from(name),
        name: name.into(),
        ext: match kind {
            MediaKind::Image => "PNG",
            MediaKind::Gif => "GIF",
            MediaKind::Video => "MP4",
        },
        kind,
        size_bytes: 2048,
        modified: UNIX_EPOCH + Duration::from_secs(secs),
    }
}

#[test]
fn classifies_supported_extensions_case_insensitively() {
    assert_eq!(classify_ext("PNG"), Some((MediaKind::Image, "PNG")));
    assert_eq!(classify_ext("Jpeg"), Some((MediaKind::Image, "JPG")));
    assert_eq!(classify_ext("webp"), Some((MediaKind::Image, "WEBP")));
    assert_eq!(classify_ext("bmp"), Some((MediaKind::Image, "BMP")));
    assert_eq!(classify_ext("gif"), Some((MediaKind::Gif, "GIF")));
    assert_eq!(classify_ext("MP4"), Some((MediaKind::Video, "MP4")));
    assert_eq!(classify_ext("txt"), None);
}

#[test]
fn scans_only_top_level_supported_files_and_handles_missing_dir() {
    let base = std::env::temp_dir().join("snaprkaps-lib-scan-test");
    let _ = std::fs::remove_dir_all(&base);
    assert!(scan_folder(&base).is_empty());
    let sub = base.join("nested");
    std::fs::create_dir_all(&sub).expect("create temp sub");
    std::fs::write(base.join("shot.png"), b"a").expect("write png");
    std::fs::write(base.join("clip.MP4"), b"b").expect("write mp4");
    std::fs::write(base.join("notes.txt"), b"c").expect("write txt");
    std::fs::write(sub.join("deep.png"), b"d").expect("write nested png");
    let found = scan_folder(&base);
    let _ = std::fs::remove_dir_all(&base);
    assert_eq!(found.len(), 2);
    assert_eq!(counts(&found), (2, 1, 1));
}

#[test]
fn filters_by_query_kind_and_date_range() {
    let now = UNIX_EPOCH + Duration::from_secs(40 * 86_400);
    let items = vec![
        mk("beta.png", MediaKind::Image, 39 * 86_400),
        mk("alpha.mp4", MediaKind::Video, 30 * 86_400),
        mk("old.gif", MediaKind::Gif, 5 * 86_400),
    ];
    assert_eq!(
        filter_and_sort(
            &items,
            "",
            FilterKind::All,
            DateRange::Last7Days,
            SortBy::Newest,
            now
        ),
        vec![0]
    );
    assert_eq!(
        filter_and_sort(
            &items,
            "",
            FilterKind::Recordings,
            DateRange::Last30Days,
            SortBy::Newest,
            now
        ),
        vec![1]
    );
    assert_eq!(
        filter_and_sort(
            &items,
            "ALPHA",
            FilterKind::All,
            DateRange::All,
            SortBy::Name,
            now
        ),
        vec![1]
    );
}

#[test]
fn sorts_newest_oldest_and_by_name() {
    let now = UNIX_EPOCH + Duration::from_secs(40 * 86_400);
    let items = vec![
        mk("beta.png", MediaKind::Image, 39 * 86_400),
        mk("alpha.mp4", MediaKind::Video, 30 * 86_400),
        mk("old.gif", MediaKind::Gif, 5 * 86_400),
    ];
    assert_eq!(
        filter_and_sort(
            &items,
            "",
            FilterKind::All,
            DateRange::All,
            SortBy::Newest,
            now
        ),
        vec![0, 1, 2]
    );
    assert_eq!(
        filter_and_sort(
            &items,
            "",
            FilterKind::All,
            DateRange::All,
            SortBy::Oldest,
            now
        ),
        vec![2, 1, 0]
    );
    assert_eq!(
        filter_and_sort(
            &items,
            "",
            FilterKind::All,
            DateRange::All,
            SortBy::Name,
            now
        ),
        vec![1, 0, 2]
    );
}

#[test]
fn formats_byte_sizes_across_units() {
    assert_eq!(format_size(500), "500 B");
    assert_eq!(format_size(4096), "4 KB");
    assert_eq!(format_size(3 * 1024 * 1024), "3.0 MB");
    assert_eq!(format_size(2 * 1024 * 1024 * 1024), "2.00 GB");
}

#[test]
fn formats_relative_ages_in_thai_and_english() {
    let now = UNIX_EPOCH + Duration::from_secs(400 * 86_400);
    assert_eq!(format_relative_age(now, now, false), "Today");
    assert_eq!(format_relative_age(now, now, true), "วันนี้");
    assert_eq!(
        format_relative_age(now - Duration::from_secs(86_400), now, true),
        "เมื่อวาน"
    );
    assert_eq!(
        format_relative_age(now - Duration::from_secs(14 * 86_400), now, false),
        "2w ago"
    );
    assert_eq!(
        format_relative_age(now - Duration::from_secs(60 * 86_400), now, false),
        "2mo ago"
    );
}

#[test]
fn computes_centered_cover_uv_without_stretching() {
    let wide = cover_uv(1920.0, 1080.0, 160.0, 160.0);
    assert!(wide.min.x > 0.2 && wide.max.x < 0.8 && wide.min.y == 0.0 && wide.max.y == 1.0);
    let tall = cover_uv(1080.0, 1920.0, 160.0, 160.0);
    assert!(tall.min.x == 0.0 && tall.max.x == 1.0 && tall.min.y > 0.2 && tall.max.y < 0.8);
}

#[test]
fn clips_folder_items_join_the_library_once() {
    let base = std::env::temp_dir().join("snaprkaps-lib-clips-test");
    let (shots, clips) = (base.join("shots"), base.join("clips"));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&shots).unwrap();
    std::fs::create_dir_all(&clips).unwrap();
    std::fs::write(shots.join("a.png"), b"x").unwrap();
    std::fs::write(clips.join("b.mp4"), b"x").unwrap();
    let both = scan_both(&shots, &clips);
    assert_eq!(both.len(), 2);
    assert!(both.iter().any(|i| i.kind == MediaKind::Video));
    assert_eq!(
        scan_both(&shots, &shots).len(),
        1,
        "same folder is not listed twice"
    );
    let _ = std::fs::remove_dir_all(&base);
}
