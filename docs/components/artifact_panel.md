# Artifact panel

A canvas that sits beside the conversation and holds what the agent
produced: a rendered preview and its source on two tabs, a stepper through
every saved version, and copy, download, open and close in the toolbar.

## Installation

The panel is part of `isonomic-ui-extra`; add it next to the kit.

Cargo.toml

```toml
[dependencies]
isonomic-ui = { git = "https://github.com/isonomic-org/isonomic-ui-kit" }
isonomic-ui-extra = { git = "https://github.com/isonomic-org/isonomic-ui-kit" }
```

cargo add

```sh
cargo add isonomic-ui isonomic-ui-extra --git https://github.com/isonomic-org/isonomic-ui-kit
```

## Usage

Build the panel from your own versions and connect its callbacks to the
code that runs your agent. Show it whenever the agent writes a document,
a page or a snippet; `version_list` adds the history beside the canvas.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::artifact_panel::{ArtifactPanel, ArtifactVersion};

struct Draft {
    label: SharedString,
    summary: SharedString,
    made: SharedString,
    text: SharedString,
}

fn canvas(title: SharedString, drafts: &[Draft]) -> impl IntoElement {
    drafts
        .iter()
        .fold(
            ArtifactPanel::new("canvas", title, "report.md")
                .kind("Markdown")
                .version_list(),
            |panel, draft| {
                panel.version(
                    ArtifactVersion::new(draft.label.clone(), draft.text.clone())
                        .note(draft.summary.clone())
                        .time(draft.made.clone()),
                )
            },
        )
        .on_restore(|index, _window, _cx| println!("bring back version {}", index + 1))
        .on_open(|index, _window, _cx| println!("open version {} on its own", index + 1))
        .w(px(640.))
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `ArtifactPanel::new` | `(id, title, file_name)` | none | The panel, the artifact's name and the file name it saves under. |
| `kind` | `impl Into<SharedString>` | none | What sort of artifact it is, shown beside the title: "Document", "Page", "Query". |
| `version` | `ArtifactVersion` | none | Adds a version. Add them oldest first; the last one is the latest. |
| `version_list` | none | off | Lists every version beside the content, newest first, with its note and time. |
| `selected_version` / `on_version_change` | `usize` / `Fn(usize, &mut Window, &mut App)` | latest | The version on screen, counted from the oldest. The header stepper, the arrow keys on it, and `[` and `]` anywhere inside step through them. |
| `tab` / `on_tab_change` | `ArtifactTab` / `Fn(ArtifactTab, &mut Window, &mut App)` | `Preview` | Shows the drawn result, or the text with a numbered gutter. |
| `on_restore` | `Fn(usize, &mut Window, &mut App)` | none | Offers Restore while an older version is on screen. |
| `on_copy` | `Fn(usize, SharedString, &mut Window, &mut App)` | none | Runs after the shown source has been copied to the clipboard. |
| `on_download` | `Fn(&ArtifactDownload, &mut Window, &mut App)` | none | Shows Download. The request carries the version, the text and a file name marked with the version when it is not the latest ("report-v2.md"). |
| `on_open` | `Fn(usize, &mut Window, &mut App)` | none | Shows Open, for viewing the version somewhere else. |
| `on_close` | `Fn(&mut Window, &mut App)` | none | Shows a Close button. |
| `min_height` | `impl Into<Pixels>` | `256px` | The smallest height of the content area. |
| `Styled` methods | `w`, `h`, `max_w`, ... | none | Size and place the panel like any element. |

Each version is an `ArtifactVersion`: a label and its source text, with an
optional note, time and a preview closure that draws the Preview tab.
A version without a preview says so on the Preview tab and points to
Source.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::artifact_panel::ArtifactVersion;

fn second_draft() -> ArtifactVersion {
    ArtifactVersion::new("v2", "## Totals\n\nRevenue rose by a tenth.\n")
        .note("Added the totals")
        .time("3 min ago")
        .preview(|_window, _cx| {
            div()
                .p_4()
                .flex()
                .flex_col()
                .gap_2()
                .child("Totals")
                .child("Revenue rose by a tenth.")
                .into_any_element()
        })
}
```
