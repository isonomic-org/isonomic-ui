# Row actions menu

A row of a list with one menu of actions, which opens either from a
right-click on the row or from the "more" button at its end. Because the
same actions always sit behind a visible button, keyboard and touch users
reach them as easily as people with a mouse. Actions come in labelled
sections, an action that cannot run says why, and destructive sections
go last.

## When to use

- Actions on one thing in a list, such as an invoice, a file or a
  message, where people expect to right-click
- A list where every row offers the same kinds of actions, worked out from
  that row's own state
- Lists that must work without a mouse: the "more" button is always there

## When not to use

- A menu opened from a toolbar or a single button: use a dropdown button
- Looking through many commands at once: use the command palette
- Previewing the target of a link: use a hover card

## Installation

The row lives in the `isonomic-ui-extra` crate, next to the kit.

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

Build the actions from each record, so they reflect its state, and handle
the id of the one picked in `on_run`.

```rust
use isonomic_ui::component::v_flex;
use isonomic_ui::*;
use isonomic_ui_extra::row_actions_menu::{RowAction, RowActionsMenu};

struct Document {
    id: u32,
    name: &'static str,
    edited: &'static str,
    shared: bool,
}

fn actions_for(doc: &Document) -> Vec<RowAction> {
    let mut share = RowAction::new("unshare", "Share", "Stop sharing");
    if !doc.shared {
        share = share.unavailable("Not shared");
    }
    vec![
        RowAction::new("open", "Open", "Open"),
        RowAction::new("rename", "Open", "Rename"),
        RowAction::new("link", "Share", "Copy link"),
        share,
        RowAction::new("trash", "Remove", "Move to trash").destructive(),
    ]
}

fn documents(docs: &[Document]) -> impl IntoElement {
    v_flex().gap_1().children(docs.iter().map(|doc| {
        let id = doc.id;
        RowActionsMenu::new(
            ("document", doc.id as usize),
            doc.name,
            doc.edited,
            actions_for(doc),
        )
        .on_run(move |action, _window, _cx| println!("{action} on document {id}"))
    }))
}
```

## API reference

### RowActionsMenu

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `RowActionsMenu::new` | `(impl Into<ElementId>, title, detail, Vec<RowAction>)` | none | The row with its title, a quieter detail line under it, and its actions. Right-click on the row and the "more" button open the same menu. |
| `on_run` | `Fn(&SharedString, &mut Window, &mut App)` | none | Runs with the id of the action picked. Unavailable actions cannot be picked. |
| `Styled` methods | `StyleRefinement` | | Size and spacing of the row. |

### RowAction

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `RowAction::new` | `(id, section, label)` | none | An action in the named section. Sections appear in the order they are first used. |
| `unavailable` | `impl Into<SharedString>` | none | Greys the action out and adds the reason to its label, as in "Stop sharing (Not shared)". |
| `destructive` | | `false` | Marks the action with a delete icon; a section of only destructive actions moves to the end. |
| `menu_label` | `fn(&self) -> String` | | The label as the menu shows it. |

`menu_order(&actions)` returns the sections in the order the menu shows
them, which helps in tests.

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Tab` | Moves to the row's "more" button |
| `Enter` or `Space` | On the "more" button, opens the menu |
| `Down` or `Up` | Next or previous item |
| `Right` or `Left` | Into a submenu and back out |
| `Enter` | Runs the highlighted action |
| `Escape` | Closes the menu |

## Accessibility

- The row is a group named after its title and detail, with a hint that
  actions are on right-click or under More
- The "more" button is named "More actions for" and the row's title, so
  every row's button is told apart
- Unavailable actions stay in the menu, disabled, with the reason in their
  label instead of disappearing
- A right-click is easy to miss, which is why the same menu is always one
  visible button away

## Motion

- The row takes a light wash on hover, fading in and out
- The menu opens and closes the way every kit menu does

## Responsive behavior

- The row fills its container; the title and the detail line end in an
  ellipsis when space runs out, and the "more" button never moves
- The menu opens at the pointer for a right-click and under the button
  for "more", and stays inside the window
- Colours come from the active theme, so light and dark follow the
  application

## Related

- [Menu](https://github.com/isonomic-org/isonomic-ui-kit/tree/main/crates/component/src/menu):
  the kit's dropdown and context menus, with icons, checks and submenus
- [Command palette](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/command_palette.rs):
  search and run any command from one field
- [Popover](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/popover.rs):
  a floating card that opens from a button
- [Hover card](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/hover_card.rs):
  a preview of what a name or link points to
