//! House rule: every Rust file in the workspace stays at or under 300 lines. When a file gets
//! close, split it into a folder module by responsibility.

use std::fs;
use std::path::{Path, PathBuf};

const MAX_LINES: usize = 300;

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries {
        let path = entry.expect("directory entry").path();
        if path.is_dir() {
            if path.file_name().is_some_and(|n| n == "target") {
                continue;
            }
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn every_rust_file_is_at_most_300_lines() {
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    for dir in ["crates", "tools"] {
        rust_files(&workspace.join(dir), &mut files);
    }
    assert!(
        files.len() > 5,
        "found too few Rust files; is the path right?"
    );

    let too_long: Vec<String> = files
        .iter()
        .filter_map(|f| {
            let n = fs::read_to_string(f).expect("utf-8 source").lines().count();
            (n > MAX_LINES).then(|| format!("{} ({n} lines)", f.display()))
        })
        .collect();
    assert!(
        too_long.is_empty(),
        "files over {MAX_LINES} lines; split them into submodules:\n{}",
        too_long.join("\n")
    );
}
