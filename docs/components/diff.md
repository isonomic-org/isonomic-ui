# Diff

`Diff` shows a unified or Git patch your application already has, in a
read-only, scrolling surface, to review changes or preview an edit; for
editing code, use the code editor input instead.

Your application produces the patch: from Git, from a model's answer or from
any other tool. `DiffFile::parse` turns it into one `DiffFile` per changed
file; it never compares two versions itself. A single `DiffState` then lays
every file out in one virtualized list, each under its own header. It can
also show a whole file untouched, or a working copy with conflict markers.

## Import

```rust
use isonomic_ui::component::diff::{
    Diff, DiffAnnotation, DiffChangeIndicator, DiffConflictResolution, DiffDecoration, DiffEvent,
    DiffFile, DiffFileStatus, DiffGutterMarker, DiffHoverHighlight, DiffHunkSeparator,
    DiffInlineUnit, DiffLinePosition, DiffLineRange, DiffMode, DiffParseOptions, DiffSide,
    DiffState,
};
use isonomic_ui::*;
```

## Basic usage

Parse the patch and create the state once, when the view is built, and
keep the `Entity<DiffState>` on it. Each render wraps it in a `Diff` element
of bounded height.

```rust
use isonomic_ui::component::diff::{Diff, DiffFile, DiffState};
use isonomic_ui::*;

const PATCH: &str = "--- a/notes/todo.txt\n+++ b/notes/todo.txt\n@@ -1,2 +1,2 @@\n-buy milk\n+buy oat milk\n call the plumber\n";

struct PatchPreview {
    diff: Entity<DiffState>,
}

impl PatchPreview {
    fn new(cx: &mut Context<Self>) -> Self {
        let files = match DiffFile::parse(PATCH) {
            Ok(files) => files,
            Err(error) => {
                eprintln!("line {}: {}", error.line(), error.message());
                Vec::new()
            }
        };
        let diff = cx.new(|cx| DiffState::new(files, cx));
        Self { diff }
    }
}

impl Render for PatchPreview {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        Diff::new(&self.diff).w_full().h(rems(20.))
    }
}
```

The state accepts any subset of the parsed files. Never parse or rebuild it
inside `render`; for a very large patch, parse on a background task and
install the result with `set_files`.

## Review example

A review screen can list the changed files beside the surface and scroll to
the one that was picked.

```rust
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::component::diff::{Diff, DiffState};
use isonomic_ui::component::{h_flex, v_flex};
use isonomic_ui::*;

struct ReviewScreen {
    diff: Entity<DiffState>,
}

impl Render for ReviewScreen {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paths: Vec<SharedString> = self
            .diff
            .read(cx)
            .files()
            .iter()
            .map(|file| file.path().clone())
            .collect();
        let list = v_flex()
            .w(px(220.))
            .gap_1()
            .children(paths.into_iter().enumerate().map(|(ix, path)| {
                let diff = self.diff.clone();
                Button::new(("changed-file", ix))
                    .ghost()
                    .label(path.clone())
                    .on_click(move |_, _, cx| {
                        diff.update(cx, |state, cx| state.scroll_to_file(&path, cx));
                    })
            }));
        h_flex()
            .size_full()
            .gap_3()
            .child(list)
            .child(Diff::new(&self.diff).flex_1().h_full())
    }
}
```

## Files

The parser reads unified diffs (`---`, `+++`, `@@`) and Git's diff output,
including mailed patches and patches written without the `a/` and `b/`
prefixes. Every changed file becomes one `DiffFile`:

- `path()` names the file in its header and is its key everywhere else;
  `original_path()` and `modified_path()` are `None` for the side that does
  not exist in an added or deleted file
- `status()` returns a `DiffFileStatus`: `Added`, `Deleted`, `Modified`,
  `Renamed` or `Copied`, plus `Unchanged` and `Conflicted` for the two
  constructors described below
- `additions()` and `deletions()` count the changed lines in the patch
- `extended_headers()` keeps Git's extra header lines and `is_binary()`
  flags binary changes

A patch carries only the changed lines and some context: `Diff` never loads
the rest of the file, computes changes or applies them. A file without lines,
such as a binary file or a plain rename, gets a short summary instead.

When a patch was cut off at a size limit, its last hunk usually stops early.
`DiffFile::parse_with` accepts such hunks when `DiffParseOptions` allows them,
while `DiffFile::parse` stays strict:

```rust
use isonomic_ui::component::diff::{DiffFile, DiffParseError, DiffParseOptions};

fn parse_clipped(patch: &str) -> Result<(Vec<DiffFile>, bool), DiffParseError> {
    let files = DiffFile::parse_with(patch, DiffParseOptions::new().truncated_hunks(true))?;
    let clipped = files.iter().any(|file| file.is_truncated());
    Ok((files, clipped))
}
```

Two constructors build files that do not come from a patch. Both show a
single column in every mode:

```rust
use isonomic_ui::component::diff::{DiffFile, DiffParseError};

fn reference(text: &str) -> DiffFile {
    // The whole file, unchanged, with nothing folded.
    DiffFile::unchanged("config/limits.toml", text)
}

fn working_copy(text: &str) -> Result<DiffFile, DiffParseError> {
    // A file holding conflict markers, including three-way bases.
    DiffFile::parse_conflicts("config/limits.toml", text)
}
```

`with_language` sets the highlighting language when the path does not
reveal it.

## Merge conflicts

Line numbers in a conflicted file match your working copy. Every conflict is
split into labelled parts (ours, the common base when there is one, theirs),
and its first label carries three buttons: **Accept Current**, **Accept
Incoming** and **Accept Both**. Once resolved, only the kept lines remain,
next to an **Undo** button.
`Diff` only records the choice; writing the file is up to you:

```rust
use isonomic_ui::component::diff::DiffState;
use isonomic_ui::*;

fn merged_text(diff: &Entity<DiffState>, cx: &App) -> Option<String> {
    // `None` while any conflict in the file is still open.
    diff.read(cx).resolved_text("config/limits.toml")
}
```

Read one choice with `conflict_resolution(path, ix)`; change it, or pass
`None` to reopen the conflict, with `resolve_conflict(path, ix, resolution,
cx)`, which stays silent. Only a click in the surface emits
`DiffEvent::ConflictResolved(path, ix)`.

`DiffFile::conflicts()` lists the conflicts in file order; the slice index is
the `ix` these methods take, and each entry reports its line ranges
(one-based, end-exclusive) and branch labels.

A command that keeps every current change in one file:

```rust
use isonomic_ui::component::diff::{DiffConflictResolution, DiffState};
use isonomic_ui::*;

fn keep_ours(diff: &Entity<DiffState>, path: &str, cx: &mut App) {
    diff.update(cx, |state, cx| {
        let total = state
            .files()
            .iter()
            .find(|file| file.path().as_ref() == path)
            .map_or(0, |file| file.conflicts().len());
        for ix in 0..total {
            state.resolve_conflict(path, ix, Some(DiffConflictResolution::Current), cx);
        }
    });
}
```

## Display mode and context

Files start in `DiffMode::Unified` with three unchanged lines around each
change. Choose other values when you create the state, and switch them later
from your own commands:

```rust
use isonomic_ui::component::diff::{DiffFile, DiffMode, DiffState};
use isonomic_ui::*;

fn side_by_side(files: Vec<DiffFile>, cx: &mut App) -> Entity<DiffState> {
    cx.new(|cx| {
        DiffState::new(files, cx)
            .with_mode(DiffMode::Split)
            .with_context_lines(Some(6))
            .with_expansion_lines(40)
    })
}

fn back_to_one_column(diff: &Entity<DiffState>, cx: &mut App) {
    diff.update(cx, |state, cx| state.set_mode(DiffMode::Unified, cx));
}
```

Split puts the original and the modified file next to each other, leaving a
blank cell where a line has no partner. Unified lists removed lines before
added ones and keeps the original line numbers.

Unchanged lines beyond the context fold into a bar with buttons that reveal
more; `with_expansion_lines` sets the step and `with_min_collapsed_lines`
leaves short runs open. `expand_unchanged`, `collapse_unchanged` and
`set_context_lines(None, cx)` control folding from code.

## Source coordinates and navigation

`DiffSide::Original` and `DiffSide::Modified` name the two versions.
`DiffLinePosition` and `DiffLineRange` point at a file through its path,
which stays valid when a newer patch lists the files in another order, and
use one-based source line numbers rather than row indices. Switching modes or
folding never renumbers anything.

```rust
use isonomic_ui::component::diff::{DiffLinePosition, DiffSide, DiffState};
use isonomic_ui::*;

fn jump_to_failure(diff: &Entity<DiffState>, cx: &mut App) {
    diff.update(cx, |state, cx| {
        let at = DiffLinePosition::new("server/handler.rs", DiffSide::Modified, 48);
        state.scroll_to_line(at, cx);
    });
}

fn step_through(diff: &Entity<DiffState>, forward: bool, cx: &mut App) {
    diff.update(cx, |state, cx| {
        if forward {
            state.next_change(cx);
        } else {
            state.previous_change(cx);
        }
    });
}
```

`scroll_to_line` opens a fold or a collapsed file when it has to;
`scroll_to_file` brings a header into view. Change navigation walks every
changed block of every file, and after the last one starts over at the top.

Each header has a collapse control, driven from code with
`set_file_collapsed`, `set_files_collapsed` and `set_all_files_collapsed`,
and read with `is_file_collapsed`.

## Selection and copying

To select lines from code, name the file and the side and give the first
and last line (both included); the text comes back without decoration:

```rust
use isonomic_ui::component::diff::{DiffLineRange, DiffSide, DiffState};
use isonomic_ui::*;

fn copy_block(diff: &Entity<DiffState>, cx: &mut App) -> String {
    let block = DiffLineRange::new("server/handler.rs", DiffSide::Original, 20, 26);
    diff.update(cx, |state, cx| state.set_selected_lines(Some(block), cx));
    diff.read(cx).selected_text(cx)
}
```

`with_end_side` lets a range end on the other side, covering the patch
between both lines in Unified order.

`selected_text` returns the source without line numbers, signs or notes.

## Replacing the files

```rust
use isonomic_ui::component::diff::{DiffFile, DiffState};
use isonomic_ui::*;

fn show_revision(diff: &Entity<DiffState>, files: Vec<DiffFile>, cx: &mut App) {
    diff.update(cx, |state, cx| state.set_files(files, cx));
}
```

New files reset folding, selection, conflict choices and scrolling. Every
state change notifies observers itself; no `cx.notify()` is needed.

## Appearance

Line numbers, syntax colours and file headers are on by default:

```rust
use isonomic_ui::component::diff::{
    Diff, DiffChangeIndicator, DiffHoverHighlight, DiffHunkSeparator, DiffState,
};
use isonomic_ui::*;

fn quiet_review(diff: &Entity<DiffState>) -> impl IntoElement {
    Diff::new(diff)
        .line_number(true)
        .syntax_highlight(true)
        .header_visible(true)
        .hunk_separator(DiffHunkSeparator::Simple)
        .change_indicator(DiffChangeIndicator::Bars)
        .change_background(false)
        .hover_highlight(DiffHoverHighlight::Line)
        .soft_wrap(true)
        .split_ratio(0.4)
        .h(rems(28.))
}
```

- `hunk_separator` starts each hunk with its `@@` line (`Metadata`), with the
  number of lines the patch leaves out (`LineInfo`) or with a thin rule
  (`Simple`)
- `change_indicator` picks the mark beside changed lines: `Signs` for `+`
  and `-`, `Bars` for a coloured strip, `None` for no mark at all; with
  `change_background(false)` rows lose their tint while changed words stay
  emphasized
- `hover_highlight` chooses what reacts to the pointer: `Line`,
  `LineNumber`, `Both` or `None`
- with `soft_wrap(true)` long lines continue on the next row, so nothing
  scrolls sideways
- `split_ratio` gives the original column its share of the width in Split
  mode, between 0.1 and 0.9 (0.5 by default); without wrapping both columns
  scroll sideways together while the numbers stay put

The language comes from each path; enabling the matching grammar feature of
the kit gives it colour. `with_syntax_highlighter` plugs in your own
highlighter instead: given the language and one side of one hunk, it returns
byte ranges with a `HighlightStyle` each.

When a removed line pairs up with an added one, the changed words inside
them stand out. Set `with_inline_unit` to `Some(DiffInlineUnit::Character)`
for finer emphasis, or to `None` for none at all; pairs that share too little get
none, since marking almost everything says nothing. Lines over 1,000 bytes skip colour and
emphasis; both limits have their own builder and setter on the state.

The surface owns its scrolling: do not nest it in another scroll area.

## File headers

Out of the box a header holds a fold toggle, the file name (both names, with
an arrow, for a rename), counts of added and removed lines, and the status.
Four builders let you add to it or swap it out:

| Where your content goes | Builder |
| --- | --- |
| In front of the file name | `render_header_prefix` |
| Just behind the file name | `render_header_title_suffix` |
| At the far end, past the status | `render_header_suffix` |
| Instead of everything but the fold toggle | `render_header` |

```rust
use isonomic_ui::component::diff::{Diff, DiffFileStatus, DiffState};
use isonomic_ui::*;

fn with_badges(diff: &Entity<DiffState>) -> impl IntoElement {
    Diff::new(diff)
        .render_header_suffix(|file, _window, _cx| {
            let label = if file.status() == DiffFileStatus::Added {
                "new"
            } else {
                ""
            };
            div().text_xs().child(label)
        })
        .h(rems(24.))
}
```

Each callback gets `&DiffFile`, `&mut Window` and `&mut App`; never read or
update the same `DiffState` from inside one. `header_visible(false)` hides
headers.

## Annotations

An annotation has a stable id of your choosing and points either at a source
line or at a whole file. The content stays in your application; `Diff` draws
it under the line or under the file header:

```rust
use isonomic_ui::component::diff::{
    Diff, DiffAnnotation, DiffLinePosition, DiffLineRange, DiffSide, DiffState,
};
use isonomic_ui::*;

struct Review {
    diff: Entity<DiffState>,
    drafts: Vec<DiffLineRange>,
}

impl Render for Review {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let notes = [
            DiffAnnotation::line(
                "note-timeout",
                DiffLinePosition::new("server/handler.rs", DiffSide::Modified, 31),
            ),
            DiffAnnotation::file("note-overview", "server/handler.rs"),
        ];
        Diff::new(&self.diff)
            .annotations(notes)
            .render_annotation(|note, _window, _cx| div().p_2().child(format!("{:?}", note.id())))
            .on_add_annotation(cx.listener(|this, range: &DiffLineRange, _window, cx| {
                this.drafts.push(range.clone());
                cx.notify();
            }))
            .h(rems(30.))
    }
}
```

Pass both `annotations` and `render_annotation`; look your content up
through `id()`, `path()` and `position()` (`None` for a file note). Notes may
change height freely and are never copied with the source.

Set `on_add_annotation` and a small plus button follows the pointer from
line to line, and also sits after a selection; the handler receives the selected range, or the
single line.

## Decorations and gutter markers

Diagnostics and references can mark lines in place, without adding rows or
touching the selection:

```rust
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::component::diff::{
    Diff, DiffDecoration, DiffGutterMarker, DiffLinePosition, DiffLineRange, DiffSide, DiffState,
};
use isonomic_ui::component::{ActiveTheme as _, IconName, Sizable as _};
use isonomic_ui::*;

fn with_lint(diff: &Entity<DiffState>, cx: &App) -> impl IntoElement {
    let file = "server/handler.rs";
    let warning = DiffLineRange::new(file, DiffSide::Modified, 52, 54);
    let marker = DiffGutterMarker::new(
        "unused-result",
        DiffLinePosition::new(file, DiffSide::Modified, 52),
    )
    .with_label("Result is ignored");
    Diff::new(diff)
        .decorations(
            [DiffDecoration::new(warning).with_background(cx.theme().danger.opacity(0.15))],
        )
        .gutter_markers([marker])
        .render_gutter_marker(|marker, _window, _cx| {
            Button::new(marker.id().clone())
                .ghost()
                .xsmall()
                .icon(IconName::TriangleAlert)
                .tooltip(marker.label().clone())
        })
        .h(rems(24.))
}
```

`decorations` paints a background behind each range, under word emphasis
and text; without `with_background` it is a light warning colour.
`gutter_markers` with `render_gutter_marker` adds a narrow lane between the
numbers and the code, one marker per line. Return a focusable control so the
marker works from the keyboard too.

## Pointer and keyboard interaction

The wheel scrolls rows and long lines, each on its own axis; soft wrapping
removes the sideways scroll.

Dragging over code selects text; clicking, dragging or Shift-clicking line
numbers selects whole lines. The surface takes focus with Tab.

Use `on_line_click` to act on a plain click in the code (drags that select
text do not count); it gets the `DiffLinePosition` and the `ClickEvent`.
`on_line_hover` follows the pointer from line to line and passes `None`
once it leaves the code.

While the code has focus:

| Keys | What they do |
| --- | --- |
| Arrow keys | Move the view a little in that direction |
| PageUp, PageDown | Move the view by a screenful |
| Home, End | Go to the first or last row |
| Shift+Up, Shift+Down | Add the line above or below to the selected lines |
| Cmd+C (macOS), Ctrl+C (Linux, Windows) | Put the selected code on the clipboard |
| Cmd+A (macOS), Ctrl+A (Linux, Windows) | Select every line of the current side |

Change navigation has no default shortcut; bind `next_change` and
`previous_change` if you want one.

## Events

Subscribe to the state entity to follow what the reviewer does:

| Event | Sent when |
| --- | --- |
| `SelectionStarted(range)` | Someone presses on a line number |
| `SelectionChanged(range)` | The picked lines grow, shrink or move; `None` when nothing is picked any more |
| `SelectionEnded(range)` | The mouse button comes up, a Shift+arrow step lands, or every line is picked |
| `FileCollapsed(path)`, `FileExpanded(path)` | A header's fold toggle is clicked |
| `ConflictResolved(path, ix)` | An accept button or **Undo** is clicked |

```rust
use isonomic_ui::component::diff::{DiffEvent, DiffState};
use isonomic_ui::*;

struct ReviewLog {
    diff: Entity<DiffState>,
    _events: Subscription,
}

impl ReviewLog {
    fn new(diff: Entity<DiffState>, cx: &mut Context<Self>) -> Self {
        let events = cx.subscribe(&diff, |_this, _diff, event: &DiffEvent, _cx| match event {
            DiffEvent::SelectionEnded(range) => {
                println!("picked {}:{}", range.path(), range.start())
            }
            DiffEvent::ConflictResolved(path, ix) => println!("conflict {ix} in {path}"),
            _ => {}
        });
        Self {
            diff,
            _events: events,
        }
    }
}
```

Calls made from code send no events; keep a wildcard arm.

Source: [`Diff`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/diff/mod.rs)
