// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Isonomic UI Playground reads nothing from the disk of the machine it runs
//! on except its own settings file, unless the user picks a file. Every panel
//! is built when the app starts, and an app opened from the Finder runs in
//! `/`, so a demo that lists or opens a path would walk the user's folders,
//! cloud drives and network volumes, and macOS would ask for access to each.
//!
//! This test reads the Playground's source and fails on any call that touches
//! the file system, outside the few places listed in [`ALLOWED`].

use std::path::{Path, PathBuf};

/// Calls that read, list, watch or name files on disk.
const FORBIDDEN: &[&str] = &[
    "std::fs",
    "fs::",
    "File::open",
    "File::create",
    "read_dir",
    "read_to_string",
    "watch_dir",
    "current_dir",
    "home_dir",
    "dirs::",
    "PathBuf::from(",
    "Path::new(",
    "canonicalize",
    "from_path(",
];

/// Where a call from [`FORBIDDEN`] is allowed, and why.
const ALLOWED: &[(&str, &str)] = &[
    // The Playground's own settings, in its own data folder.
    ("src/themes.rs", "std::fs::read_to_string(path)"),
    ("src/themes.rs", "std::fs::create_dir_all(dir)"),
    ("src/themes.rs", "std::fs::write(path, json)"),
    ("src/themes.rs", "dirs::data_dir()"),
    // Export to CSV: the save panel opens on the Downloads folder, and the
    // file is written only where the user chose to save it.
    ("src/stories/data_table_story.rs", "dirs::download_dir()"),
    (
        "src/stories/data_table_story.rs",
        "csv::Writer::from_path(path)",
    ),
];

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("read the source folder") {
        let path = entry.expect("a folder entry").path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}

/// The code of a source file that ships in the app: test files and the
/// `#[cfg(test)]` module at the end of a file are left out, and so are
/// comments.
fn shipped_code(relative: &str, text: &str) -> Option<Vec<(usize, String)>> {
    let name = relative.rsplit('/').next().unwrap_or(relative);
    if name == "tests.rs" || name.ends_with("_tests.rs") {
        return None;
    }
    let mut lines = Vec::new();
    for (number, line) in text.lines().enumerate() {
        let code = line.trim_start();
        if code.starts_with("#[cfg(test)]") {
            break;
        }
        if code.starts_with("//") {
            continue;
        }
        lines.push((number + 1, line.to_string()));
    }
    Some(lines)
}

/// Whether `line` holds `call` as a name of its own, not the end of another
/// one (`IndexPath::new(` is not `Path::new(`).
fn calls(line: &str, call: &str) -> bool {
    line.match_indices(call).any(|(at, _)| {
        !line[..at]
            .chars()
            .next_back()
            .is_some_and(|c| c.is_alphanumeric() || c == '_')
    })
}

#[test]
fn the_playground_reads_no_files_it_was_not_given() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    sources(&root.join("src"), &mut files);
    files.sort();
    assert!(files.len() > 50, "found the Playground's sources");

    let mut found = Vec::new();
    for path in &files {
        let relative = path
            .strip_prefix(root)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        let text = std::fs::read_to_string(path).expect("read a source file");
        let Some(lines) = shipped_code(&relative, &text) else {
            continue;
        };
        for (number, line) in lines {
            if !FORBIDDEN.iter().any(|call| calls(&line, call)) {
                continue;
            }
            let allowed = ALLOWED
                .iter()
                .any(|(file, code)| *file == relative && line.contains(code));
            if !allowed {
                found.push(format!("{relative}:{number}: {}", line.trim()));
            }
        }
    }
    assert!(
        found.is_empty(),
        "the Playground touches the file system here; demos must use data built \
         into the app:\n{}",
        found.join("\n")
    );
}
