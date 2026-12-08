// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Finds the stories in `src/stories/extra/`, one file per component of
//! `isonomic-ui-extra`, and in `src/stories/screens/`, one file per screen
//! composed from existing components, and writes the code that registers
//! them: the module for each file, the gallery panels, and the match that
//! rebuilds a panel from its story's name. Adding a story file there is all a
//! new story needs, so pull requests that each add one never touch the same
//! lines.
//!
//! The file `src/stories/<dir>/<name>.rs` holds `<Name>Story`, `<Name>` being
//! `<name>` in UpperCamelCase.

use std::{
    env,
    fmt::Write as _,
    fs,
    path::{Path, PathBuf},
};

#[path = "src/doc_index.rs"]
mod doc_index;

fn main() {
    register("extra", "extra_stories.rs");
    register("screens", "screen_stories.rs");
    component_docs("component_docs.rs");
    story_sources("story_sources.rs");
}

/// Writes `OUT_DIR/<target>`: the source of every story under `src/stories/`,
/// built into the gallery for its Code tab. Each story struct named in a file
/// (`pub struct <Name>Story`) gets the file it is declared in; the files of
/// `src/stories/extra/` demonstrate components of `isonomic-ui-extra`.
fn story_sources(target: &str) {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("set by Cargo"));
    let stories = manifest.join("src").join("stories");
    println!("cargo:rerun-if-changed={}", stories.display());

    let mut out = String::from(
        "/// The source of each story, as (story struct, file under `src/stories/`,\n\
         /// whether it shows a component of `isonomic-ui-extra`, source).\n\
         pub(crate) const STORY_SOURCES: &[(&str, &str, bool, &str)] = &[\n",
    );
    for file in story_files(&stories) {
        let Ok(source) = fs::read_to_string(stories.join(&file)) else {
            continue;
        };
        let file = file.replace('\\', "/");
        let extra = file.starts_with("extra/");
        for line in source.lines() {
            let Some(rest) = line.trim_start().strip_prefix("pub struct ") else {
                continue;
            };
            let name: String = rest
                .chars()
                .take_while(|ch| ch.is_ascii_alphanumeric() || *ch == '_')
                .collect();
            if !name.ends_with("Story") {
                continue;
            }
            let path = format!("/src/stories/{file}");
            writeln!(
                out,
                "    ({name:?}, {file:?}, {extra}, include_str!(concat!(env!(\"CARGO_MANIFEST_DIR\"), {path:?}))),"
            )
            .unwrap();
        }
    }
    out.push_str("];\n");

    let target = PathBuf::from(env::var("OUT_DIR").expect("set by Cargo")).join(target);
    fs::write(target, out).expect("OUT_DIR is writable");
}

/// Writes `OUT_DIR/<target>`: the Markdown files of `docs/components/` at
/// the root of the repository, built into the gallery. `<panel>.md` documents
/// the panel `<panel>`; a dash in the file name stands for an underscore, so
/// `otp-input.md` and `otp_input.md` both document `otp_input`. Each file
/// must name a panel that has a story, and only one file may name a panel
/// (see `src/doc_index.rs`).
fn component_docs(target: &str) {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("set by Cargo"));
    let docs = manifest.join("../../docs/components");
    println!("cargo:rerun-if-changed={}", docs.display());

    let files = fs::read_dir(&docs)
        .map(|entries| {
            entries
                .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
                .collect()
        })
        .unwrap_or_else(|_| Vec::new());

    let stories = manifest.join("src").join("stories");
    let story = |panel: &str| {
        [
            format!("{panel}_story.rs"),
            format!("extra/{panel}.rs"),
            format!("screens/{panel}.rs"),
        ]
        .into_iter()
        .find_map(|file| {
            let source = fs::read_to_string(stories.join(&file)).ok()?;
            Some((format!("crates/gallery/src/stories/{file}"), source))
        })
        // A story kept elsewhere, such as `ThemeColorsStory` in
        // `theme_story/color_theme_story.rs`, is found by its struct.
        .or_else(|| {
            let declaration = format!("pub struct {}Story ", camel_case(panel));
            story_files(&stories).into_iter().find_map(|file| {
                let source = fs::read_to_string(stories.join(&file)).ok()?;
                source
                    .contains(&declaration)
                    .then(|| (format!("crates/gallery/src/stories/{file}"), source))
            })
        })
    };
    let entries = doc_index::index(files, story).unwrap_or_else(|error| panic!("{error}"));

    let mut out = String::from(
        "/// The built-in documents, as (panel, whether it needs `isonomic-ui-extra`,\n\
         /// story file, Markdown), by panel.\n\
         pub(crate) const COMPONENT_DOCS: &[(&str, bool, &str, &str)] = &[\n",
    );
    for doc_index::Entry {
        panel,
        extra,
        story,
        file,
    } in &entries
    {
        // By the manifest's directory, so no path of the machine that built
        // the gallery is written into it.
        let path = format!("/../../docs/components/{file}");
        writeln!(
            out,
            "    ({panel:?}, {extra}, {story:?}, include_str!(concat!(env!(\"CARGO_MANIFEST_DIR\"), {path:?}))),"
        )
        .unwrap();
    }
    out.push_str("];\n");

    let target = PathBuf::from(env::var("OUT_DIR").expect("set by Cargo")).join(target);
    fs::write(target, out).expect("OUT_DIR is writable");
}

/// `name`, in snake case, in UpperCamelCase.
fn camel_case(name: &str) -> String {
    name.split('_')
        .map(|word| {
            let mut letters = word.chars();
            letters
                .next()
                .map(|first| first.to_uppercase().chain(letters).collect::<String>())
                .unwrap_or_default()
        })
        .collect()
}

/// The Rust files under `dir` and its folders, relative to `dir`, sorted.
fn story_files(dir: &Path) -> Vec<String> {
    let mut files = Vec::new();
    let mut folders = vec![PathBuf::new()];
    while let Some(folder) = folders.pop() {
        let Ok(entries) = fs::read_dir(dir.join(&folder)) else {
            continue;
        };
        for entry in entries.filter_map(Result::ok) {
            let path = folder.join(entry.file_name());
            if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                folders.push(path);
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                files.extend(path.to_str().map(str::to_owned));
            }
        }
    }
    files.sort();
    files
}

/// Writes `OUT_DIR/<target>` for the stories in `src/stories/<group>/`.
fn register(group: &str, target: &str) {
    let dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("set by Cargo"))
        .join("src")
        .join("stories")
        .join(group);
    println!("cargo:rerun-if-changed={}", dir.display());

    let mut names: Vec<String> = fs::read_dir(&dir)
        .unwrap_or_else(|_| panic!("src/stories/{group} must exist"))
        .filter_map(|entry| {
            let path = entry.ok()?.path();
            if path.extension()? != "rs" {
                return None;
            }
            let name = path.file_stem()?.to_str()?.to_owned();
            (name != "mod").then_some(name)
        })
        .collect();
    names.sort();

    let story = |name: &str| format!("{}Story", camel_case(name));

    let mut out = String::new();
    for name in &names {
        let path = dir.join(format!("{name}.rs"));
        let path = path.to_str().expect("story paths are UTF-8");
        writeln!(
            out,
            "#[path = {path:?}]\nmod {name};\npub use {name}::{};",
            story(name)
        )
        .unwrap();
    }

    out.push_str(
        "\n/// A gallery panel for every story of this group, in name order.\n\
         pub(crate) fn panels(\n    window: &mut isonomic_ui::Window,\n    cx: &mut isonomic_ui::App,\n\
         ) -> Vec<isonomic_ui::Entity<crate::StoryContainer>> {\n",
    );
    if names.is_empty() {
        out.push_str("    let _ = (window, cx);\n    Vec::new()\n}\n");
    } else {
        out.push_str("    vec![\n");
        for name in &names {
            writeln!(
                out,
                "        crate::StoryContainer::panel::<{}>(window, cx),",
                story(name)
            )
            .unwrap();
        }
        out.push_str("    ]\n}\n");
    }

    out.push_str(
        "\n/// What `StoryState::to_story` needs for the story of this group named `klass`.\n\
         pub(crate) fn story_for(\n    klass: &str,\n    window: &mut isonomic_ui::Window,\n    cx: &mut isonomic_ui::App,\n\
         ) -> Option<(\n    &'static str,\n    &'static str,\n    bool,\n\
         \x20   Option<isonomic_ui::component::dock::PanelControl>,\n    isonomic_ui::AnyView,\n\
         \x20   fn(isonomic_ui::AnyView, bool, &mut isonomic_ui::Window, &mut isonomic_ui::App),\n)> {\n",
    );
    if names.is_empty() {
        out.push_str("    let _ = (klass, window, cx);\n    None\n}\n");
    } else {
        out.push_str("    use crate::Story as _;\n    match klass {\n");
        for name in &names {
            let ty = story(name);
            writeln!(
                out,
                "        {ty:?} => Some((\n            {ty}::title(),\n            {ty}::description(),\n\
                 \x20           {ty}::closable(),\n            {ty}::zoomable(),\n\
                 \x20           {ty}::view(window, cx).into(),\n            {ty}::on_active_any,\n        )),"
            )
            .unwrap();
        }
        out.push_str("        _ => None,\n    }\n}\n");
    }

    let target = PathBuf::from(env::var("OUT_DIR").expect("set by Cargo")).join(target);
    fs::write(target, out).expect("OUT_DIR is writable");
}
