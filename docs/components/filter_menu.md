# Filter menu

A card of filter groups for narrowing a list, table or board. What is
picked sits on top as chips you can remove one by one or all at once, each
group folds open to its options as checkboxes, and the whole list works
from the keyboard.

## When to use

- Narrowing a list, table or board by a handful of groups of options, such
  as status, owner or region
- A side panel or popover where several filters get combined and every
  active one should stay in view

## When not to use

- One choice out of a short list: use a select or a
  [`SegmentedSwitcher`]
- Free text or number ranges: this menu only offers options you list in
  advance

[`SegmentedSwitcher`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/segmented_switcher.rs

## Installation

The menu is part of `isonomic-ui-extra`; add it beside the kit.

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

Describe the groups and their options, then keep the selection in your
view: `value` shows it and `on_change` hands you the new one.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::filter_menu::{FilterGroup, FilterMenu, FilterSelection};

struct TicketFilters {
    picked: FilterSelection,
}

impl Render for TicketFilters {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        FilterMenu::new("ticket-filters")
            .group(
                FilterGroup::new("priority", "Priority")
                    .option("urgent", "Urgent")
                    .option("normal", "Normal")
                    .option("low", "Low"),
            )
            .group(
                FilterGroup::new("age", "Age")
                    .chip_prefix("Age: ")
                    .option("day", "Today")
                    .option("week", "This week")
                    .option("older", "Older"),
            )
            .value(self.picked.clone())
            .on_change(move |picked, _window, cx| {
                let picked = picked.clone();
                view.update(cx, |this, cx| {
                    this.picked = picked;
                    cx.notify();
                })
            })
    }
}
```

## API reference

### FilterMenu

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `FilterMenu::new` | `impl Into<ElementId>` | none | A menu with no groups. |
| `group` | `FilterGroup` | none | Adds the next group. |
| `value` | `FilterSelection` | none | The picked options when you hold them yourself; pair it with `on_change`. |
| `default_value` | `FilterSelection` | empty | The starting selection when the menu holds it. |
| `on_change` | `Fn(&FilterSelection, &mut Window, &mut App)` | none | Runs after every change with the new selection. |
| `default_open` | `IntoIterator<Item = impl Into<SharedString>>` | the first group | The ids of the groups that start open. |
| `title` | `impl Into<SharedString>` | `"Filters"` | The heading. |
| `hints` | `bool` | `true` | Shows the keyboard hints as the card's last row. |
| `Styled` methods | `w`, `mt_2`, ... | none | Size and place the card. |

### FilterGroup and FilterSelection

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `FilterGroup::new` | `(id, label)` | none | A group with no options yet. |
| `FilterGroup::option` | `(id, label)` | none | Adds the next option. |
| `FilterGroup::chip_prefix` | `impl Into<SharedString>` | none | Put in front of the option on its chip, for options that need context: "Age: " makes "Age: Today". |
| `FilterSelection::with` | `(group id, option id)` | none | Adds a picked option. |
| `contains` / `in_group` | by ids | none | Whether an option is picked, and the picked options of one group. |
| `iter` / `len` / `is_empty` | none | none | Walk the picked `(group, option)` pairs, or count them. |

## Keyboard interactions

| Key | Action |
| --- | --- |
| Up or Down | Steps through every group header, and through the options of each group that is open |
| `Enter` or `Space` | Ticks or unticks the option in focus; on a header, folds the group in or out |
| Right or Left | Right unfolds a group; Left folds it, or returns from an option to its header |
| `Home` or `End` | Goes to the top row or the bottom row |

## Accessibility

- The rows form a list box; a group header reads its name, how many
  options it has and how many are picked, and says whether it is open
- The list is a single Tab stop, so Tab skips past it in one press
- Every chip has a remove button named after its filter, "Remove filter
  Urgent", and a Clear all button removes every chip

## Motion

- A group's options appear at once when it opens, while its chevron
  turns a quarter turn over a short ease

## Responsive behavior

- Fills its container up to about 430 px wide
- Chips wrap onto new lines as more filters are picked
- Light and dark follow the active theme
