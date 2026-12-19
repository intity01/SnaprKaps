//! The version in `Cargo.toml` and the newest release in `CHANGELOG.md` are one and the same, so
//! neither can move alone. `python tools/version.py bump` changes both.

use std::fs;
use std::path::Path;

#[test]
fn version_is_the_newest_release_in_the_changelog() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../CHANGELOG.md");
    let text = fs::read_to_string(path).expect("CHANGELOG.md");
    let newest = text
        .lines()
        .filter_map(|l| l.strip_prefix("## [")?.split_once("] - "))
        .next();
    let (version, date) = newest.expect("a `## [x.y.z] - date` heading");
    assert_eq!(version, env!("CARGO_PKG_VERSION"));
    assert_eq!(date.len(), 10, "a date like 2026-12-18, not {date:?}");
}
