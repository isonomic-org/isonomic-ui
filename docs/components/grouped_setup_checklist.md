# Grouped setup checklist

A setup panel that splits onboarding into areas. A bar and a count at the
top show how far along the reader is, each area folds open to its own short
list of tasks, and a finished task is struck through. Inside an area each
task unlocks once the ones before it are done.

## When to use

- Getting started spans several areas, and each area is a handful of steps
  that depend on the step before
- A guide that stays docked in a corner of a dashboard, which people fold
  down and pick up again later

## When not to use

- One short list of steps with no grouping: a plain list with a progress bar
  is lighter
- Steps that can be taken in any order, since this panel only unlocks a task
  after the one above it

## Installation

Add the kit and its extra components to your application. The checklist
lives in the `isonomic-ui-extra` crate.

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

Build the panel from groups, and each group from tasks in the order they
must be done. The panel keeps its own state (which tasks are ticked and
which groups are open) under its id, and `on_change` hands you the ids of
every finished task so you can save them.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::grouped_setup_checklist::{GroupedSetupChecklist, SetupGroup, SetupTask};

fn store_setup() -> impl IntoElement {
    GroupedSetupChecklist::new("store-setup")
        .title("Launch your store")
        .group(
            SetupGroup::new("catalog", "Catalog")
                .task(SetupTask::new("first-product", "Add a first product"))
                .task(SetupTask::new("photos", "Upload product photos"))
                .task(SetupTask::new("prices", "Set prices and stock")),
        )
        .group(
            SetupGroup::new("payments", "Payments")
                .task(SetupTask::new("payout", "Choose a payout account").done(true))
                .task(SetupTask::new("tax", "Fill in tax settings")),
        )
        .on_change(|finished, _window, _cx| {
            println!("{} tasks done: {finished:?}", finished.len());
        })
        .on_edit(|_window, _cx| println!("edit the checklist"))
        .on_close(|_window, _cx| println!("hide the guide"))
}
```

## API reference

### GroupedSetupChecklist

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `GroupedSetupChecklist::new` | `impl Into<ElementId>` | none | Creates an empty panel; its state is kept under this id. |
| `group` | `SetupGroup` | none | Adds the next group, built from `SetupGroup::new(id, title)` and its `task` calls. |
| `SetupTask::new` | `(id, label)` | none | A task with a stable id and the label shown. |
| `SetupTask::done` | `bool` | `false` | Whether the task starts finished. |
| `title` | `impl Into<SharedString>` | `"Setup"` | The heading above the bar. |
| `on_edit` | `Fn(&mut Window, &mut App)` | none | Shows an Edit button in the header. |
| `on_close` | `Fn(&mut Window, &mut App)` | none | Shows a close button in the header. |
| `on_change` | `Fn(&[SharedString], &mut Window, &mut App)` | none | Called after a task is ticked or unticked, with the ids of all finished tasks. |
| `Styled` methods | `StyleRefinement` | none | Width, position and other layout for the panel. |

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Tab` | Moves through the group headers, the tasks and the header buttons |
| `Enter` or `Space` | Opens or closes a group, or ticks and unticks a task |

## Accessibility

- Each group header is a button that reports whether it is expanded
- A task that is still locked is disabled; a task reads out by its label
- The bar is a progress bar whose value is the share of tasks finished

## Motion

- Finishing the last task of a group strikes the group through, folds it
  away and opens the next group that still has work left

## Responsive behavior

- Colours come from the active theme, so the panel follows light and dark
  themes without extra work

## Related

- [`GroupedSetupChecklist`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/grouped_setup_checklist.rs):
  the source of this panel
- [`Progress`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/progress/progress.rs):
  the bar it uses, for a single list of steps
