// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Checks on the component pages in `docs/components`.
//!
//! - Every page is named after a gallery panel, `<panel>.md` with a dash
//!   standing for an underscore, and opens with a title.
//! - Code blocks are Rust, TOML, shell or plain text; shell blocks use cargo.

use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};

/// The languages a code block may be written in.
const LANGUAGES: &[&str] = &["rust", "toml", "sh", "text"];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Every page as (file name without `.md`, text).
fn pages() -> Vec<(String, String)> {
    let dir = root().join("docs/components");
    let mut pages: Vec<_> = fs::read_dir(&dir)
        .expect("docs/components")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "md"))
        .map(|path| {
            let name = path.file_stem().unwrap().to_string_lossy().into_owned();
            let text = fs::read_to_string(&path).expect("read a page");
            (name, text)
        })
        .collect();
    pages.sort();
    pages
}

/// The panel keys of the gallery, read from its category table.
fn panels() -> HashSet<String> {
    let source = fs::read_to_string(root().join("crates/gallery/src/categories.rs"))
        .expect("the gallery's categories");
    let start = source
        .find("pub(crate) const PANEL_CATEGORIES")
        .expect("the panel table");
    let table = &source[start..];
    let table = &table[..table.find("\n];").expect("the end of the panel table")];
    table
        .split('"')
        .skip(1)
        .step_by(2)
        .map(str::to_owned)
        .collect()
}

/// The code blocks of a page as (line, language, code).
fn code_blocks(text: &str) -> Vec<(usize, String, String)> {
    let mut blocks = Vec::new();
    let mut open: Option<(usize, String, String)> = None;
    for (ix, line) in text.lines().enumerate() {
        let trimmed = line.trim_start();
        match open.take() {
            Some((start, lang, mut code)) => {
                if trimmed.trim_end() == "```" {
                    blocks.push((start, lang, code));
                } else {
                    code.push_str(line);
                    code.push('\n');
                    open = Some((start, lang, code));
                }
            }
            None => {
                if let Some(info) = trimmed.strip_prefix("```") {
                    let lang = info.split([',', ' ']).next().unwrap_or("").to_owned();
                    open = Some((ix + 1, lang, String::new()));
                }
            }
        }
    }
    assert!(open.is_none(), "a code block is never closed");
    blocks
}

#[test]
fn every_page_is_a_gallery_panel_with_a_title() {
    let panels = panels();
    let mut problems = Vec::new();
    for (name, text) in pages() {
        if !panels.contains(&name.replace('-', "_")) {
            problems.push(format!("{name}.md: no gallery panel is called `{name}`"));
        }
        if !text.starts_with("# ") {
            problems.push(format!(
                "{name}.md: the page does not open with a `# ` title"
            ));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn code_blocks_are_rust_toml_or_cargo() {
    let mut problems = Vec::new();
    for (name, text) in pages() {
        for (line, lang, code) in code_blocks(&text) {
            if !LANGUAGES.contains(&lang.as_str()) {
                problems.push(format!(
                    "{name}.md:{line}: a `{lang}` block; use one of {LANGUAGES:?}"
                ));
            }
            if lang == "sh" {
                let foreign = code
                    .lines()
                    .map(str::trim)
                    .filter(|command| !command.is_empty() && !command.starts_with('#'))
                    .any(|command| !command.starts_with("cargo "));
                if foreign {
                    problems.push(format!(
                        "{name}.md:{line}: a shell block runs more than cargo"
                    ));
                }
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}
