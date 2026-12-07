# File change review

A review of the files a change touches: the files on one side, grouped by
folder in a tree, and the hunks of the open file on the other. Every hunk
starts kept and can be switched to Revert; a reverted hunk dims and drops
out of the count in the footer, and one Apply button reports what is still
kept, file by file. A stacked layout trades the tree for tabs, one per file.

## Installation

The review lives in the `isonomic-ui-extra` crate, next to the kit itself.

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

Build a `FileChange` per file with its hunks, and hand the list to the
review. `on_apply` receives the kept hunks of every file; switch
`applying` on while your app writes them, so the Apply button spins and
Discard all turns off.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::file_change_review::{
    ChangeKind, FileChange, FileChangeReview, Hunk, HunkLine,
};

struct ReviewEdits {
    files: Vec<FileChange>,
    applying: bool,
}

fn config_change() -> Vec<FileChange> {
    vec![
        FileChange::new("cfg", "server/limits.toml", ChangeKind::Modified).hunk(
            Hunk::new("timeouts", 8, 8).lines([
                HunkLine::context("[http]"),
                HunkLine::removed("timeout_secs = 30"),
                HunkLine::added("timeout_secs = 45"),
            ]),
        ),
        FileChange::new("notes", "CHANGES.md", ChangeKind::Added).hunk(
            Hunk::new("entry", 0, 1).lines([HunkLine::added("- Longer request timeout.")]),
        ),
    ]
}

impl Render for ReviewEdits {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (apply, discard) = (cx.entity(), cx.entity());
        FileChangeReview::new("edits", self.files.clone())
            .applying(self.applying)
            .on_apply(move |kept, _, cx| {
                for file in kept {
                    println!("{}: keep {:?}", file.file, file.hunks);
                }
                apply.update(cx, |this, cx| {
                    this.applying = true;
                    cx.notify();
                })
            })
            .on_discard(move |_, cx| {
                discard.update(cx, |this, cx| {
                    this.files.clear();
                    cx.notify();
                })
            })
    }
}
```

### Tabs for a narrow column

`stacked` puts the files in a row of tabs above the hunks, which suits a
side panel. `default_selected` opens a file other than the first, and
`reverted` starts a hunk switched to Revert.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::file_change_review::{FileChange, FileChangeReview};

fn side_panel_review(files: Vec<FileChange>) -> impl IntoElement {
    FileChangeReview::new("side-review", files)
        .stacked()
        .default_selected("notes")
        .reverted("cfg", "timeouts")
        .on_apply(|kept, _, _| println!("{} files to write", kept.len()))
}
```

### Following each choice

`on_hunk_change` runs every time a hunk is kept or reverted, and
`on_select` with the id of each file opened. To hold the open file
yourself, pass it to `selected` and update it from `on_select`.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::file_change_review::{FileChange, FileChangeReview};

struct TrackedReview {
    files: Vec<FileChange>,
    open: SharedString,
}

impl Render for TrackedReview {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        FileChangeReview::new("tracked", self.files.clone())
            .selected(self.open.clone())
            .on_select(move |file, _, cx| {
                view.update(cx, |this, cx| {
                    this.open = file.clone();
                    cx.notify();
                })
            })
            .on_hunk_change(|choice, _, _| {
                let verb = if choice.keep { "kept" } else { "reverted" };
                println!("{} in {} {verb}", choice.hunk, choice.file);
            })
            .on_apply(|_, _, _| {})
    }
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `FileChangeReview::new` | `(impl Into<ElementId>, Vec<FileChange>)` | none | Creates the review of these files, with the folder tree beside the hunks. Every hunk needs an id. |
| `stacked` | none | tree | Puts the files in a row of tabs above the hunks, for narrow columns. |
| `on_apply` | `Fn(&[KeptHunks], &mut Window, &mut App)` | none | Runs with the kept hunk ids of every file when Apply is pressed; hunks left out were reverted. |
| `on_hunk_change` | `Fn(&HunkChoice, &mut Window, &mut App)` | none | Runs each time a hunk flips from Keep to Revert or back. |
| `on_discard` | `Fn(&mut Window, &mut App)` | no button | Shows Discard all, and runs when it is pressed. |
| `applying` | `bool` | `false` | Shows Apply as busy and turns Discard all off. |
| `selected` / `on_select` | `impl Into<SharedString>` / `Fn(&SharedString, &mut Window, &mut App)` | the review tracks it | Holds the open file from outside, and hears each file opened. |
| `default_selected` | `impl Into<SharedString>` | the first file | The file open at first when the review tracks it. |
| `reverted` | `(file id, hunk id)` | all kept | A hunk that starts switched to Revert; call once per hunk. |

The review implements `Styled`. The data it takes:

```rust
use isonomic_ui_extra::file_change_review::{
    ChangeKind, FileChange, Hunk, HunkChoice, HunkLine, KeptHunks,
};

// A renamed file names where it used to be, and every hunk starts at a
// line number of the old file and of the new one.
fn renamed_readme() -> FileChange {
    FileChange::new("readme", "docs/README.md", ChangeKind::Renamed)
        .from("README.md")
        .hunk(Hunk::new("title", 1, 1).lines([
            HunkLine::removed("# Tools"),
            HunkLine::added("# Developer tools"),
            HunkLine::context(""),
        ]))
}

// What Apply reports for one file.
fn nothing_kept(file: &str) -> KeptHunks {
    KeptHunks {
        file: file.to_owned().into(),
        hunks: Vec::new(),
    }
}

// What `on_hunk_change` receives.
fn describe(choice: &HunkChoice) -> String {
    format!("{} / {}: keep = {}", choice.file, choice.hunk, choice.keep)
}
```

`ChangeKind` is `Added`, `Modified`, `Deleted` or `Renamed`, shown as a
lettered badge before the file name and read out as the full word. In the
tree, `Up` and `Down` move through the rows, `Left` and `Right` close and
open a folder, and `Enter` opens a file.

[Source of the review](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/file_change_review.rs).
