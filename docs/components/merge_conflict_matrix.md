# Merge conflict matrix

Several branches worked on at once, and the places where they collide.
Files run down the side and branches across the top; a filled cell shows a
branch changed that file and by how many lines. A file changed on more than
one branch is a conflict, and the end of its row asks how to resolve it.

## When to use

- Several agents or people change the same repository on branches of
  their own, and someone has to see where the work overlaps before merging.
- Two branches solved the same problem in different ways and a person has
  to choose which version stays, or whether to combine them.

## When not to use

- When the branches are rival attempts at one job and only the top scorer
  is kept: use the attempt comparison list.
- When the order of events matters more than the overlap: use the agent
  timeline lanes.
- For the changes of a single branch: use the change ledger or a diff.

## Installation

Add the kit and its extra components to your application. The matrix lives
in the `isonomic-ui-extra` crate.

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

The matrix holds no state of its own. Keep the files in your view, give
each branch as an id and a display name, and store the resolution that
`on_resolve` reports on the matching file so the next render shows it.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::merge_conflict_matrix::{MatrixFile, MergeConflictMatrix, Resolution};

struct MergeView {
    files: Vec<MatrixFile>,
}

impl MergeView {
    fn new() -> Self {
        Self {
            files: vec![
                MatrixFile::new("src/parser.rs", vec![Some((42, 8)), Some((15, 3)), None]),
                MatrixFile::new("src/lexer.rs", vec![None, Some((6, 1)), None]),
                MatrixFile::new("Cargo.toml", vec![Some((1, 1)), None, Some((2, 0))])
                    .resolved(Resolution::Combine),
            ],
        }
    }
}

impl Render for MergeView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let merge_view = cx.entity();
        let branches: Vec<(SharedString, SharedString)> = vec![
            ("speed".into(), "faster-parse".into()),
            ("errors".into(), "better-errors".into()),
            ("deps".into(), "bump-deps".into()),
        ];
        MergeConflictMatrix::new("merge", branches, self.files.clone()).on_resolve(
            move |path, resolution, _, cx| {
                merge_view.update(cx, |this, cx| {
                    if let Some(file) = this.files.iter_mut().find(|file| &file.path == path) {
                        file.resolution = Some(resolution);
                    }
                    cx.notify();
                })
            },
        )
    }
}
```

## API reference

### MergeConflictMatrix

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `MergeConflictMatrix::new` | `(id, Vec<(SharedString, SharedString)>, Vec<MatrixFile>)` | required | The branches as id and name, one column each, and the files, one row each. |
| `on_resolve` | `Fn(&SharedString, Resolution, &mut Window, &mut App)` | none | Runs with a file's path and the resolution picked for it. |
| `MatrixFile::new` | `(path, Vec<Option<(u32, u32)>>)` | required | A file and, per branch in branch order, the lines added and removed, or `None` when that branch left it alone. |
| `MatrixFile::resolved` | `Resolution` | unresolved | How the file's conflict is to be resolved. |
| `Resolution::Keep` | `SharedString` | | Keep one branch's version, by branch id. |
| `Resolution::Combine` | | | Combine the changes. |
| `Resolution::Manual` | | | Leave the file for a person to sort out. |

The matrix also takes `Styled` methods for its outer box. `conflict_counts`
returns the number of conflicts and how many are resolved, which is handy
for enabling your own merge button once everything is settled:

```rust
use isonomic_ui::component::Disableable as _;
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::*;
use isonomic_ui_extra::merge_conflict_matrix::{MatrixFile, conflict_counts};

fn merge_button(files: &[MatrixFile], branches_done: bool) -> impl IntoElement {
    let (conflicts, resolved) = conflict_counts(files);
    Button::new("merge-all")
        .primary()
        .label("Merge")
        .disabled(!branches_done || resolved < conflicts)
        .on_click(|_, _, _| println!("merge every branch"))
}
```

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Tab` | Moves between the resolution menus of the conflicting files. |
| `Enter` or `Space` | Opens the focused resolution menu. |
| `Up` / `Down` | Move through the choices in an open menu. |
| `Enter` | Picks the highlighted choice. |
| `Escape` | Closes the menu without a change. |

## Accessibility

- Every row is announced with the file's path, how many branches changed
  it, and whether it is a conflict.
- Conflicts and resolved files carry an icon and words, not colour alone:
  a warning triangle until a choice is made, then a check.
- Each resolution menu is named after its file, as in "Resolve
  src/parser.rs".
- The summary in the header says in words how many conflicts are resolved.

## Motion

- The matrix does not animate. Rows and the summary update as soon as
  your view hands over new files.
- Open resolution menus use the kit's standard popover motion, which
  follows the reduced motion setting.

## Responsive behavior

- The matrix grows to at most 900 px wide. When the branches need more
  room than that, the grid scrolls sideways under a fixed header.
- Long paths and branch names are cut short with an ellipsis.

## Colours and themes

- Every colour comes from the active theme, so light and dark themes work
  without extra setup. Conflict rows take a faint warning tint until they
  are resolved.

## Related

- [Attempt comparison list](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/attempt_comparison_list.rs):
  several attempts at one task, scored side by side so the best is kept.
- [Agent timeline lanes](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/agent_timeline_lanes.rs):
  a lane per agent, with when each piece of work ran.
- [Change ledger](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/change_ledger.rs):
  everything one agent changed, each with a way to undo it.
- [Source of the matrix](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/merge_conflict_matrix.rs).

## Guides

- Several agents at once: show who is busy with the fleet or the lanes,
  and bring in this matrix when their branches are ready to come together.
- Merging safely: resolve every conflict here first, then let your own
  merge button run, enabled from `conflict_counts`.
