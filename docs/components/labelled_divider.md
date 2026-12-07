# Labelled divider

A thin rule that breaks a list, a feed or a card into parts. Across the
width it can carry a short name for the part that follows, such as
"Today" or "or", and a small text action at its end; upright, it splits
items that sit in a row, like the tools of a toolbar.

## When to use

- Splitting a card, a list or a panel into groups, for example above a
  footer or between two blocks of settings
- An upright line between clusters of toolbar buttons, or between figures
  in a header such as 31 builds | 2 broken
- A named break in a feed (Today, Yesterday, a date), or "or" between two
  ways to sign in

## When not to use

- After every row of a list: a border on the rows, or plain spacing, reads
  more quietly
- Around a few things that already have a card of their own: use the card
- As the title of a section people jump between: use a real heading
- Inside a dropdown menu: the menu has separators of its own

## Installation

The divider lives in the `isonomic-ui-extra` crate, next to the kit.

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

An upright divider between two figures in a header row. Give the row a
height, because the upright line fills the height of its parent.

```rust
use isonomic_ui::component::h_flex;
use isonomic_ui::*;
use isonomic_ui_extra::labelled_divider::LabelledDivider;

fn build_figures() -> impl IntoElement {
    h_flex()
        .h(px(20.))
        .gap_2()
        .text_sm()
        .child("31 builds")
        .child(LabelledDivider::new("build-split").vertical())
        .child("2 broken")
}
```

## Examples

### Across

With nothing but an id, the divider is a plain horizontal rule as wide as
its container.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::labelled_divider::LabelledDivider;

fn plain_rule() -> impl IntoElement {
    LabelledDivider::new("above-footer")
}
```

### With a label

`label` puts a word on the rule. It sits at the start unless you ask for
`LabelPlacement::Center`, which draws a rule on both sides of it.

```rust
use isonomic_ui::component::button::Button;
use isonomic_ui::component::v_flex;
use isonomic_ui::*;
use isonomic_ui_extra::labelled_divider::{LabelPlacement, LabelledDivider};

fn sign_in_choices() -> impl IntoElement {
    v_flex()
        .w(px(300.))
        .gap_3()
        .child(Button::new("passkey").label("Sign in with a passkey"))
        .child(
            LabelledDivider::new("either")
                .label("or")
                .placement(LabelPlacement::Center),
        )
        .child(Button::new("magic-link").label("Email me a link"))
}
```

### A real separator between sections

A labelled divider names the part after it and is announced as a heading
with that name, so a feed split by day can be read part by part.
`day_heading` turns a day offset into "Today", "Yesterday" or "Tomorrow",
and falls back to the date text you give it. `action` adds a small button
at the end of the rule.

```rust
use isonomic_ui::component::v_flex;
use isonomic_ui::*;
use isonomic_ui_extra::labelled_divider::{LabelledDivider, day_heading};

fn activity(days: &[(i64, &str, Vec<&'static str>)]) -> impl IntoElement {
    v_flex()
        .w(px(420.))
        .gap_1()
        .children(
            days.iter()
                .enumerate()
                .map(|(ix, (offset, date, entries))| {
                    let mut heading = LabelledDivider::new(("feed-day", ix))
                        .label(day_heading(*offset, date))
                        .mt_3();
                    if ix == 0 {
                        heading = heading.action("Mark all read", |_event, _window, _cx| {
                            println!("everything read");
                        });
                    }
                    v_flex().child(heading).children(
                        entries
                            .iter()
                            .map(|entry| div().py_1().text_sm().child(*entry)),
                    )
                }),
        )
}
```

### Taller upright line

An upright divider stretches to the height of its row, and is never
shorter than 16 pixels. To make it a set height, give it one with the
`Styled` methods.

```rust
use isonomic_ui::component::button::Button;
use isonomic_ui::component::h_flex;
use isonomic_ui::*;
use isonomic_ui_extra::labelled_divider::LabelledDivider;

fn toolbar() -> impl IntoElement {
    h_flex()
        .gap_2()
        .items_center()
        .child(Button::new("cut").label("Cut"))
        .child(Button::new("paste").label("Paste"))
        .child(LabelledDivider::new("tool-split").vertical().h(px(28.)))
        .child(Button::new("find").label("Find"))
}
```

## API reference

### LabelledDivider

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `LabelledDivider::new` | `impl Into<ElementId>` | none | A horizontal rule with no label. |
| `label` | `impl Into<SharedString>` | none | A short name on the rule for the part that follows. |
| `placement` | `LabelPlacement` | `Start` | `Start` puts the label first with the rule after it; `Center` puts rules on both sides. |
| `vertical` | | horizontal | An upright rule for items in a row, at least 16 pixels high; labels and actions are not drawn. |
| `action` | `(impl Into<SharedString>, Fn(&ClickEvent, &mut Window, &mut App))` | none | A small ghost button at the end of the rule, such as "Mark all read". |
| `Styled` methods | `StyleRefinement` | | Margins, width and height of the divider, for example `mt_2()` or `h(px(24.))`. |
| `day_heading` | `fn(i64, &str) -> String` | | "Today", "Yesterday" or "Tomorrow" for offsets 0, -1 and 1, otherwise the fallback text. |

## Accessibility

- A divider with a label is announced as a heading named after the label,
  so the parts of a feed can be found by heading
- A divider without a label carries no text and is not announced
- The action is an ordinary button and is reached with Tab
- The rule itself never takes focus; a line you drag to resize panes is a
  different control

## Motion

- None

## Responsive behavior

- The rule is one pixel thick and takes the theme's border colour
- A horizontal divider fills the width it is given; the label keeps its
  size and the rule takes the rest
- An upright divider follows the height of its row
- Colours come from the active theme, so light and dark follow the
  application

## Implementation notes

- Try spacing first and add a line only where spacing does not make the
  break clear
- Labels are one or two words; anything longer should be a heading

## Related

- [Card](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/card.rs):
  the box most screens are built from, with a header, content and footer
- [Separator](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/separator.rs):
  the kit's own plain dividing line
- [Menu](https://github.com/isonomic-org/isonomic-ui-kit/tree/main/crates/component/src/menu):
  dropdown and context menus, with separators between their items
- [Kbd](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/kbd.rs):
  a key or key combination shown as a chip
- [Badge](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/badge.rs):
  a small label for a status or a count
