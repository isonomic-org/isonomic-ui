// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! This repository is public, so it holds the library, its tests and the
//! documents a user of the library needs, and nothing else.
//!
//! The check reads the files git tracks. `docs/` may hold only the documents
//! listed in [`DOCS`]: a new public document is added there on purpose. The
//! folders in [`ELSEWHERE`] may hold no tracked file at all, and the files in
//! [`ELSEWHERE_FILES`] are not tracked: the QA tools read them from outside
//! this repository (see `qa/README.md`).
//!
//! The documents at the root may only point at documents that are listed, so
//! a rule or a readme never sends a reader to a file the check forbids.

use std::{fs, path::Path, process::Command};

/// The public documents.
const DOCS: &[&str] = &["docs/brand.md", "docs/design-language.md"];

/// Folders, at any depth, whose content is kept outside this repository.
const ELSEWHERE: &[&str] = &["review", "parity/specs"];

/// Single files kept outside this repository.
const ELSEWHERE_FILES: &[&str] = &["qa/parity/references.yaml"];

fn is_kept_elsewhere(path: &str) -> bool {
    let in_folder = ELSEWHERE.iter().any(|folder| {
        path.starts_with(&format!("{folder}/")) || path.contains(&format!("/{folder}/"))
    });
    let stray_doc = path.starts_with("docs/") && !DOCS.contains(&path);
    in_folder || stray_doc || ELSEWHERE_FILES.contains(&path)
}

/// Every `docs/...` path a text names, in order.
fn docs_named(text: &str) -> Vec<&str> {
    let is_path = |ch: char| ch.is_ascii_alphanumeric() || "/._-".contains(ch);
    text.match_indices("docs/")
        .filter(|(at, _)| !text[..*at].ends_with(is_path))
        .map(|(at, _)| {
            let rest = &text[at..];
            let end = rest.find(|ch| !is_path(ch)).unwrap_or(rest.len());
            rest[..end].trim_end_matches('.')
        })
        .filter(|path| *path != "docs/")
        .collect()
}

#[test]
fn only_public_files_are_tracked() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let listed = Command::new("git")
        .arg("-C")
        .arg(&root)
        .args(["ls-files", "--", ".", ":!vendor"])
        .output();
    // Outside a git checkout (a source archive) there is nothing to read.
    let Ok(listed) = listed else { return };
    if !listed.status.success() {
        return;
    }
    let files = String::from_utf8_lossy(&listed.stdout);
    let found: Vec<&str> = files
        .lines()
        .filter(|path| is_kept_elsewhere(path))
        .collect();
    assert!(
        found.is_empty(),
        "these files belong outside this public repository:\n{}",
        found.join("\n")
    );
}

#[test]
fn every_listed_document_exists() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for doc in DOCS {
        assert!(root.join(doc).is_file(), "{doc} is listed but missing");
    }
}

#[test]
fn the_root_documents_name_only_listed_documents() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut read = 0;
    for entry in fs::read_dir(&root).expect("the repository root") {
        let path = entry.expect("a root entry").path();
        if path.extension().is_none_or(|ext| ext != "md") {
            continue;
        }
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let text = fs::read_to_string(&path).expect("a readable document");
        read += 1;
        for doc in docs_named(&text) {
            assert!(
                DOCS.contains(&doc),
                "{name} names {doc}, which docs/ may not hold: list it in DOCS or drop the mention"
            );
        }
    }
    assert!(read > 0, "the root has its readme");
}

#[test]
fn documents_are_found_in_a_text() {
    assert_eq!(
        docs_named("See [the design](docs/design-language.md) and `docs/guide.md`."),
        ["docs/design-language.md", "docs/guide.md"]
    );
    assert_eq!(
        docs_named("read docs/sample.md, or docs/review/notes.md."),
        ["docs/sample.md", "docs/review/notes.md"]
    );
    // Part of a longer path, or the folder alone, is not a document here.
    assert!(docs_named("crates/gallery/docs/x.md and vendor-docs/y.md").is_empty());
    assert!(docs_named("everything under docs/ is listed").is_empty());
}

#[test]
fn the_rule_tells_what_is_kept_elsewhere() {
    for path in [
        "docs/review/notes.md",
        "docs/catalog.md",
        "docs/guide.md",
        "docs/sample.md",
        "qa/review/notes.yaml",
        "qa/review/issues.json",
        "qa/parity/specs/card.yaml",
        "qa/parity/references.yaml",
    ] {
        assert!(is_kept_elsewhere(path), "{path} should not be tracked");
    }
    for path in [
        "docs/brand.md",
        "docs/design-language.md",
        "crates/component/src/diff/review_tests.rs",
        "crates/gallery/src/stories/duplicates/sets.rs",
        "qa/parity/parity.py",
        "qa/report/review.py",
        "README.md",
    ] {
        assert!(!is_kept_elsewhere(path), "{path} should be tracked");
    }
}
