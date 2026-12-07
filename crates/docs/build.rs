// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Gathers every `rust` code block of `docs/components/*.md` into one module
//! per page and one module per block, so `cargo build` compiles them all.

use std::{env, fmt::Write as _, fs, path::Path};

/// The `rust` blocks of a Markdown page, each with the line it opens on.
fn rust_blocks(source: &str) -> Vec<(usize, String)> {
    let mut blocks = Vec::new();
    let mut open: Option<(usize, String, bool)> = None;
    for (ix, line) in source.lines().enumerate() {
        let trimmed = line.trim_start();
        match open.take() {
            Some((start, mut code, rust)) => {
                if trimmed.starts_with("```") && trimmed.trim_end() == "```" {
                    if rust {
                        blocks.push((start, code));
                    }
                } else {
                    code.push_str(line);
                    code.push('\n');
                    open = Some((start, code, rust));
                }
            }
            None => {
                if let Some(info) = trimmed.strip_prefix("```") {
                    let lang = info.split([',', ' ']).next().unwrap_or("");
                    open = Some((ix + 1, String::new(), lang == "rust"));
                }
            }
        }
    }
    blocks
}

fn main() {
    let manifest = env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR");
    let docs = Path::new(&manifest).join("../../docs/components");
    println!("cargo:rerun-if-changed={}", docs.display());
    // While pages are written, `ISONOMIC_DOCS_ONLY=accordion,button` builds
    // only the examples of the pages named.
    println!("cargo:rerun-if-env-changed=ISONOMIC_DOCS_ONLY");
    let only: Option<Vec<String>> = env::var("ISONOMIC_DOCS_ONLY")
        .ok()
        .filter(|only| !only.is_empty())
        .map(|only| only.split(',').map(|name| name.trim().to_owned()).collect());

    let mut pages: Vec<_> = fs::read_dir(&docs)
        .map(|dir| {
            dir.filter_map(Result::ok)
                .map(|entry| entry.path())
                .filter(|path| path.extension().is_some_and(|ext| ext == "md"))
                .collect()
        })
        .unwrap_or_default();
    pages.sort();

    let out_dir = Path::new(&env::var("OUT_DIR").expect("OUT_DIR")).join("pages");
    let _ = fs::remove_dir_all(&out_dir);
    let mut out = String::new();
    for page in &pages {
        println!("cargo:rerun-if-changed={}", page.display());
        let name = page.file_stem().unwrap().to_string_lossy().into_owned();
        if only.as_ref().is_some_and(|only| !only.contains(&name)) {
            continue;
        }
        let source = fs::read_to_string(page).expect("read a page");
        // A dash in a file name stands for an underscore, as in the gallery.
        writeln!(out, "pub mod {} {{", name.replace('-', "_")).unwrap();
        // Each block goes to a file named after its page and line, so a
        // compile error names the block it is in.
        let dir = out_dir.join(&name);
        fs::create_dir_all(&dir).expect("create a page directory");
        for (line, code) in rust_blocks(&source) {
            let file = dir.join(format!("{name}.md.line_{line}.rs"));
            fs::write(&file, code).expect("write an example");
            writeln!(out, "    pub mod line_{line} {{ include!({:?}); }}", file).unwrap();
        }
        writeln!(out, "}}").unwrap();
    }
    let dest = out_dir.join("examples.rs");
    fs::write(dest, out).expect("write the examples");
}
