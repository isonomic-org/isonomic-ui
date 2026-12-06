// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! This repository is public, so it holds the library, its tests and the
//! documents a user of the library needs, and nothing else. Working notes,
//! research, review findings, design-tool material and the parity specs with
//! their reference names are kept in a private place.
//!
//! The check reads the files git tracks. `docs/` may hold only the documents
//! listed in [`DOCS`]: a new public document is added there on purpose. The
//! folders in [`PRIVATE`] may hold no tracked file at all.

use std::{path::Path, process::Command};

/// The public documents.
const DOCS: &[&str] = &["docs/brand.md", "docs/design-language.md"];

/// Folders, at any depth, whose content is kept outside this repository.
const PRIVATE: &[&str] = &["research", "review", "parity/specs"];

/// Single files kept outside this repository.
const PRIVATE_FILES: &[&str] = &["qa/parity/references.yaml"];

fn is_private(path: &str) -> bool {
    let in_private_folder = PRIVATE.iter().any(|folder| {
        path.starts_with(&format!("{folder}/")) || path.contains(&format!("/{folder}/"))
    });
    let stray_doc = path.starts_with("docs/") && !DOCS.contains(&path);
    in_private_folder || stray_doc || PRIVATE_FILES.contains(&path)
}

#[test]
fn nothing_private_is_tracked() {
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
    let found: Vec<&str> = files.lines().filter(|path| is_private(path)).collect();
    assert!(
        found.is_empty(),
        "these files belong outside this public repository:\n{}",
        found.join("\n")
    );
}

#[test]
fn the_rule_tells_private_from_public() {
    for path in [
        "docs/review/notes.md",
        "docs/catalog.md",
        "research/ui/README.md",
        "qa/research/README.md",
        "qa/review/notes.yaml",
        "qa/parity/specs/card.yaml",
        "qa/parity/references.yaml",
    ] {
        assert!(is_private(path), "{path} should be private");
    }
    for path in [
        "docs/brand.md",
        "crates/component/src/diff/review_tests.rs",
        "crates/extra/src/deep_research_progress.rs",
        "qa/parity/parity.py",
        "README.md",
    ] {
        assert!(!is_private(path), "{path} should be public");
    }
}
