// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Isonomic UI Playground reads nothing from the disk of the machine it runs
//! on except its own settings file, unless the user picks a file. Every panel
//! is built when the app starts, and an app opened from the Finder runs in
//! `/`, so a demo that lists or opens a path would walk the user's folders,
//! cloud drives and network volumes, and macOS would ask for access to each.
//!
//! This test reads the Playground's source and fails on any call that touches
//! the file system, outside the few places listed in [`ALLOWED`]. Code built
//! only for tests is left out, item by item.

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

/// The braces of `line` that open and close a block, leaving out those in
/// strings, character literals and comments.
fn braces(line: &str) -> (usize, usize) {
    let chars: Vec<char> = line.chars().collect();
    let (mut open, mut close, mut i) = (0, 0, 0);
    let mut in_string = false;
    while i < chars.len() {
        let c = chars[i];
        if in_string {
            match c {
                '\\' => i += 1,
                '"' => in_string = false,
                _ => {}
            }
        } else if c == '/' && chars.get(i + 1) == Some(&'/') {
            break;
        } else if c == '"' {
            in_string = true;
        } else if c == '\'' && chars.get(i + 2) == Some(&'\'') {
            i += 2;
        } else if c == '{' {
            open += 1;
        } else if c == '}' {
            close += 1;
        }
        i += 1;
    }
    (open, close)
}

/// The shipped code of a source file, and the modules it declares for tests
/// only (`#[cfg(test)] mod name;`), whose files ship nothing.
struct Shipped {
    lines: Vec<(usize, String)>,
    test_modules: Vec<String>,
}

/// Splits a source file into the code that ships in the app and the code that
/// does not: each item under `#[cfg(test)]`, wherever it sits in the file,
/// is left out up to the end of its block, and so are comments. Test files
/// (`tests.rs`, `*_tests.rs`) ship nothing.
fn shipped_code(relative: &str, text: &str) -> Option<Shipped> {
    let name = relative.rsplit('/').next().unwrap_or(relative);
    if name == "tests.rs" || name.ends_with("_tests.rs") {
        return None;
    }
    let mut shipped = Shipped {
        lines: Vec::new(),
        test_modules: Vec::new(),
    };
    // While inside a test-only item: whether its block has opened, and how
    // deep the braces are.
    let mut test_item: Option<(bool, usize)> = None;
    for (number, line) in text.lines().enumerate() {
        let mut code = line.trim_start();
        if test_item.is_none() {
            if let Some(rest) = code.strip_prefix("#[cfg(test)]") {
                test_item = Some((false, 0));
                code = rest.trim_start();
            } else {
                if !code.starts_with("//") {
                    shipped.lines.push((number + 1, line.to_string()));
                }
                continue;
            }
        }
        let Some((opened, depth)) = test_item.as_mut() else {
            continue;
        };
        let (open, close) = braces(code);
        if !*opened {
            if open > 0 {
                *opened = true;
            } else if code.ends_with(';') && !code.starts_with("#[") {
                // An item with no block, such as `mod name;`.
                let item = code
                    .trim_start_matches("pub(crate) ")
                    .trim_start_matches("pub ");
                if let Some(module) = item.strip_prefix("mod ").and_then(|m| m.strip_suffix(';')) {
                    shipped.test_modules.push(module.trim().to_string());
                }
                test_item = None;
                continue;
            } else {
                continue;
            }
        }
        *depth = (*depth + open).saturating_sub(close);
        if *depth == 0 {
            test_item = None;
        }
    }
    Some(shipped)
}

/// The source path, relative to the crate, of a module named `module` that
/// the file at `relative` declares, without the `.rs`: `src/lib.rs` and
/// `src/a/mod.rs` keep their modules beside them, `src/a.rs` in `src/a/`.
fn module_path(relative: &str, module: &str) -> String {
    let (dir, file) = relative.rsplit_once('/').unwrap_or(("", relative));
    match file {
        "lib.rs" | "main.rs" | "mod.rs" => format!("{dir}/{module}"),
        _ => format!("{dir}/{}/{module}", file.trim_end_matches(".rs")),
    }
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

    let mut shipped = Vec::new();
    let mut test_modules = Vec::new();
    for path in &files {
        let relative = path
            .strip_prefix(root)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        let text = std::fs::read_to_string(path).expect("read a source file");
        if let Some(code) = shipped_code(&relative, &text) {
            for module in &code.test_modules {
                test_modules.push(module_path(&relative, module));
            }
            shipped.push((relative, code.lines));
        }
    }
    // The files of modules built only for tests ship nothing.
    shipped.retain(|(relative, _)| {
        !test_modules.iter().any(|module| {
            *relative == format!("{module}.rs") || relative.starts_with(&format!("{module}/"))
        })
    });

    let mut found = Vec::new();
    for (relative, lines) in &shipped {
        for (number, line) in lines {
            if !FORBIDDEN.iter().any(|call| calls(line, call)) {
                continue;
            }
            let allowed = ALLOWED
                .iter()
                .any(|(file, code)| file == relative && line.contains(code));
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

#[test]
fn a_test_item_hides_only_its_own_block() {
    let text = "\
fn shipped_before() {}
#[cfg(test)]
mod tests {
    fn inner() { let s = \"}\"; let c = '}'; }
}
fn shipped_after() { std::fs::read(\"x\"); }
#[cfg(test)]
fn one_test_helper() -> u8 { 1 }
#[cfg(test)]
mod doc_index;
#[cfg(test)] mod inline_tests { }
fn shipped_last() {}
";
    let code = shipped_code("src/a.rs", text).unwrap();
    let kept: Vec<usize> = code.lines.iter().map(|(number, _)| *number).collect();
    assert_eq!(kept, vec![1, 6, 12]);
    assert_eq!(code.test_modules, vec!["doc_index".to_string()]);
}

#[test]
fn test_module_files_sit_where_rust_looks_for_them() {
    assert_eq!(module_path("src/lib.rs", "doc_index"), "src/doc_index");
    assert_eq!(module_path("src/stories/mod.rs", "t"), "src/stories/t");
    assert_eq!(
        module_path("src/stories/list.rs", "t"),
        "src/stories/list/t"
    );
}
