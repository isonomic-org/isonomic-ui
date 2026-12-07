# Described dropdown

A button that opens a menu where every choice has a title and a short line
explaining it. The current choice is ticked and named on the button, and
choices that destroy something sit apart below a line, written in the
danger colour.

## When to use

- A setting with a few options whose meaning is not obvious from one word,
  such as "Weekly" that should say "Every Monday at 9 am".
- A choice that applies at once and should show what is picked on the
  button itself, such as a report schedule or who a document is shared
  with.
- A short list that ends in a destructive option, like "Stop sending",
  which deserves to be set apart from the rest.

## When not to use

- A value inside a form with many fields: use a select.
- Searching through many commands or pages: use the command palette.
- Plain actions with icons and shortcuts and no second line: use a
  dropdown menu on a button.
- Filtering by several groups at once: use a filter menu.

## Installation

Add the kit and its extra components to your application. The dropdown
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

Build the choices as [`DescribedChoice`]s with an id, a title and a
description, and give them to a [`DescribedDropdown`] with an id and the
button's label. Keep the picked id in your view, hand it back through
`current`, and update it in `on_pick`.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::described_dropdown::{DescribedChoice, DescribedDropdown};

struct BackupSettings {
    frequency: Option<SharedString>,
}

impl Render for BackupSettings {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let choices = vec![
            DescribedChoice::new("hourly", "Hourly", "On the hour, kept for a day"),
            DescribedChoice::new("nightly", "Nightly", "At 2 am, kept for a month"),
            DescribedChoice::new("manual", "By hand", "Only when you press Back up"),
            DescribedChoice::new("delete", "Delete all backups", "This cannot be undone")
                .destructive(),
        ];
        DescribedDropdown::new("backups", "Back up", choices)
            .current(self.frequency.clone())
            .on_pick(move |id, _window, cx| {
                view.update(cx, |this, cx| {
                    this.frequency = Some(id.clone());
                    cx.notify();
                })
            })
    }
}
```

With "nightly" picked the button reads "Back up: Nightly". With no current
choice it shows the label alone.

## API reference

### DescribedDropdown

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `DescribedDropdown::new` | `(impl Into<ElementId>, impl Into<SharedString>, Vec<DescribedChoice>)` | required | The id, the button's label and the choices in order. |
| `current` | `Option<SharedString>` | `None` | The id of the current choice: it is ticked in the menu and its title follows the label on the button. |
| `on_pick` | `Fn(&SharedString, &mut Window, &mut App)` | none | Runs with the id of the choice picked; the menu then closes. |

The button is a small outlined button with a caret.

## More API reference

### DescribedChoice

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `DescribedChoice::new` | `(id, title, description)` | required | One choice: what identifies it, its title and a few words on what it means. |
| `destructive` | none | off | Moves the choice below a line at the end of the menu and writes its title in the danger colour. |
| `split_choices` | `fn(&[DescribedChoice]) -> (Vec<&DescribedChoice>, Vec<&DescribedChoice>)` | | The choices split into ordinary and destructive ones, each kept in order, the way the menu lays them out. |

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Enter` or `Space` | Opens the menu when the button has focus. |
| `Down` or `Up` | Moves to the next or the previous choice. |
| `Enter` | Picks the highlighted choice. |
| `Escape` | Closes the menu and puts the focus back on the button. |

## Accessibility

- The button's accessible name is what it shows, label and current choice
  together, such as "Share with: The team".
- The menu uses the kit's popup menu, so each choice is a menu item with
  focus moving through them.
- The tick is not the only sign of the current choice: its title is also
  written on the button.
- Destructive choices are told apart by their place below a separator as
  well as by colour.

## Motion

- The menu opens and closes the way every kit popup menu does; the
  choices themselves do not animate.

## Responsive behavior

- The menu is at least 220 px wide and grows to fit the longest title or
  description.
- It is drawn above other content, so a card's clipping never cuts it.
- Colours come from the active theme, so light and dark themes need no
  extra setup.

## Related

- [Popover](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/popover.rs):
  a small floating card attached to a trigger.
- [Select](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/select.rs):
  pick one value for a form field.
- [Command palette](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/command_palette.rs):
  search and run anything from one field.
- [Dropdown menu](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/menu/dropdown_menu.rs):
  a plain menu of actions behind any button.
- [Source of the dropdown](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/described_dropdown.rs).

[`DescribedDropdown`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/described_dropdown.rs
[`DescribedChoice`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/described_dropdown.rs
