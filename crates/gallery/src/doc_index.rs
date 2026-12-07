// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Pairs the Markdown files of `docs/components/` with the gallery panels
//! they document. The build script uses it to build the documents into the
//! gallery; the gallery's tests use it to check what the build refuses.

/// A document of a panel.
#[derive(Debug, PartialEq)]
pub(crate) struct Entry {
    /// The panel it documents.
    pub panel: String,
    /// Whether the panel's demo needs `isonomic-ui-extra` as well.
    pub extra: bool,
    /// The demo's file, from the root of the repository.
    pub story: String,
    /// The document's file name in `docs/components/`.
    pub file: String,
}

/// The panel a file of `docs/components/` documents: `<panel>.md`, with a
/// dash standing for an underscore. Files that are not Markdown give `None`.
pub(crate) fn panel_of(file: &str) -> Option<String> {
    let stem = file.strip_suffix(".md")?;
    Some(stem.replace('-', "_").to_ascii_lowercase())
}

/// Pairs each Markdown file of `files` with its panel's story. `story` gives
/// a panel's demo file, from the root of the repository, and its source, or
/// `None` when the panel has no story. Entries come in panel order. A file
/// that names no story, or two files for one panel, are refused.
pub(crate) fn index(
    files: impl IntoIterator<Item = String>,
    story: impl Fn(&str) -> Option<(String, String)>,
) -> Result<Vec<Entry>, String> {
    let mut found: Vec<(String, String)> = files
        .into_iter()
        .filter_map(|file| Some((panel_of(&file)?, file)))
        .collect();
    found.sort();

    let mut entries = Vec::with_capacity(found.len());
    for (ix, (panel, file)) in found.iter().enumerate() {
        if ix > 0 && found[ix - 1].0 == *panel {
            return Err(format!(
                "docs/components holds two files for the panel {panel}: {} and {file}",
                found[ix - 1].1
            ));
        }
        let Some((path, source)) = story(panel) else {
            return Err(format!(
                "docs/components/{file} documents {panel}, which has no story"
            ));
        };
        entries.push(Entry {
            panel: panel.clone(),
            extra: path.contains("/stories/extra/") || source.contains("isonomic_ui_extra"),
            story: path,
            file: file.clone(),
        });
    }
    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Stories of each kind: a component, an extra component, a screen built
    /// from the extra components and one built from the kit alone.
    fn story(panel: &str) -> Option<(String, String)> {
        let (path, source) = match panel {
            "copy_button" => (
                "crates/gallery/src/stories/copy_button_story.rs",
                "use isonomic_ui::component::copy_button::CopyButton;",
            ),
            "usage_meter" => ("crates/gallery/src/stories/extra/usage_meter.rs", ""),
            "chat_screen" => (
                "crates/gallery/src/stories/screens/chat_screen.rs",
                "use isonomic_ui_extra::chat_thread::ChatThread;",
            ),
            "data_answer_screen" => (
                "crates/gallery/src/stories/screens/data_answer_screen.rs",
                "use isonomic_ui::component::table::Table;",
            ),
            _ => return None,
        };
        Some((path.into(), source.into()))
    }

    fn files(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| name.to_string()).collect()
    }

    #[test]
    fn files_pair_with_their_panels_and_say_which_crates_they_need() {
        let entries = index(
            files(&[
                "usage-meter.md",
                "copy_button.md",
                "chat-screen.md",
                "data_answer_screen.md",
                "notes.txt",
            ]),
            story,
        )
        .expect("every file names a story");
        let found: Vec<(&str, bool, &str)> = entries
            .iter()
            .map(|entry| (entry.panel.as_str(), entry.extra, entry.file.as_str()))
            .collect();
        assert_eq!(
            found,
            [
                ("chat_screen", true, "chat-screen.md"),
                ("copy_button", false, "copy_button.md"),
                ("data_answer_screen", false, "data_answer_screen.md"),
                ("usage_meter", true, "usage-meter.md"),
            ]
        );
        assert_eq!(
            entries[1].story,
            "crates/gallery/src/stories/copy_button_story.rs"
        );
    }

    #[test]
    fn a_file_that_names_no_story_is_refused() {
        let error = index(files(&["copy-button.md", "no-such-panel.md"]), story)
            .expect_err("no story documents no_such_panel");
        assert!(error.contains("no-such-panel.md"), "{error}");
        assert!(error.contains("no story"), "{error}");
    }

    #[test]
    fn two_files_for_one_panel_are_refused() {
        let error = index(files(&["copy-button.md", "copy_button.md"]), story)
            .expect_err("one panel, two files");
        assert!(
            error.contains("two files for the panel copy_button"),
            "{error}"
        );
        assert!(error.contains("copy-button.md"), "{error}");
        assert!(error.contains("copy_button.md"), "{error}");
    }
}
