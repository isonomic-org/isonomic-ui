# Separator

A thin rule that splits content into groups. It runs across a column or
stands upright between items in a row, can be solid or dashed, and can
carry a short word in its middle such as "or" or "Earlier".

## Overview

`Separator` is built with `horizontal()` or `vertical()`, or with their
dashed forms `horizontal_dashed()` and `vertical_dashed()`. The line is a
one-pixel hairline in the theme's hairline color unless you give it a color
of your own. A label is drawn over the line's middle in small, subtle text
on the background color.

## When to use

- Between groups inside a card, a panel or a settings page, for example
  above a footer.
- Upright between groups of buttons in a toolbar, or between figures in a
  header line: 48 tests, 2 skipped.
- A labelled break in a feed, such as Today and Earlier, or "or" between
  two ways to sign in.

## When not to use

- Between every row of a list: a border on the rows, or just spacing, is
  quieter.
- Around a few items that already sit on a card of their own.
- As a heading that people navigate by: use a real heading.
- Between the items of a dropdown menu: the menu has its own separator
  item.

## Installation

Add the kit to your application. `Separator` lives in the `isonomic-ui`
crate.

Cargo.toml

```toml
[dependencies]
isonomic-ui = { git = "https://github.com/isonomic-org/isonomic-ui-kit" }
```

cargo add

```sh
cargo add isonomic-ui --git https://github.com/isonomic-org/isonomic-ui-kit
```

## Usage

An upright separator fills the height of its row. Give it a height of its
own when the row is taller than the line should be.

```rust
use isonomic_ui::component::h_flex;
use isonomic_ui::component::separator::Separator;
use isonomic_ui::*;

fn test_summary() -> impl IntoElement {
    h_flex()
        .items_center()
        .gap_2()
        .child("48 tests")
        .child(Separator::vertical().h_4())
        .child("2 skipped")
}
```

## Examples

### Across

```rust
use isonomic_ui::component::separator::Separator;
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

fn split_sections() -> impl IntoElement {
    v_flex()
        .gap_3()
        .child("Billing address")
        .child(Separator::horizontal())
        .child("Delivery address")
}
```

### With a label

```rust
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::component::separator::Separator;
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

fn sign_in_choices() -> impl IntoElement {
    v_flex()
        .w_64()
        .gap_2()
        .child(Button::new("passkey").primary().label("Use a passkey"))
        .child(Separator::horizontal().label("or"))
        .child(Button::new("magic-link").outline().label("Email me a link"))
}
```

### A labelled break between sections

A label is plain text, so screen readers read the word itself, such as
"Earlier", while the line around it is only drawn.

```rust
use isonomic_ui::component::separator::Separator;
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

fn activity_feed() -> impl IntoElement {
    v_flex()
        .gap_2()
        .child("Ines approved the budget")
        .child(Separator::horizontal().label("Earlier"))
        .child("Tomasz opened the quarterly plan")
}
```

### Taller upright line

```rust
use isonomic_ui::component::h_flex;
use isonomic_ui::component::separator::Separator;
use isonomic_ui::*;

fn tall_divider() -> impl IntoElement {
    h_flex()
        .gap_4()
        .child("Left column")
        .child(Separator::vertical().h(px(32.)))
        .child("Right column")
}
```

## API reference

### Separator

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `Separator::horizontal` | | | A line across its container. |
| `Separator::vertical` | | | An upright line as tall as its row. |
| `label` | `impl Into<SharedString>` | none | A short word drawn over the middle of the line. |
| `color` | `impl Into<Hsla>` | theme hairline | The color of the line. |
| `dashed` | | solid | Draws the line in short dashes. |
| `Styled` methods | | | Height, width, margins and the rest go to the outer element. |

## More API reference

### Dashed lines

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `Separator::horizontal_dashed` | | | The same as `horizontal().dashed()`. |
| `Separator::vertical_dashed` | | | The same as `vertical().dashed()`. |
| `SeparatorStyle` | `Solid` / `Dashed` | `Solid` | The two line styles. |

```rust
use isonomic_ui::component::separator::Separator;
use isonomic_ui::component::{ActiveTheme as _, v_flex};
use isonomic_ui::*;

fn dashed_rules(cx: &App) -> impl IntoElement {
    v_flex()
        .gap_4()
        .child(Separator::horizontal_dashed())
        .child(
            Separator::horizontal_dashed()
                .label("Draft below")
                .color(cx.theme().warning),
        )
}
```

## Accessibility

- The line is only drawn: it is not announced, and the groups around it
  should make sense without it.
- A label stays readable, because it is ordinary text.
- A separator is never focusable. A divider people can drag to resize panes
  is a different control: use the kit's resizable panels.

## Motion

- None.

## Responsive behavior

- The line is one pixel wide or high, so it stays sharp on every screen.
- A horizontal separator stretches to the width of its container, and a
  vertical one to the height of its row.
- Colors come from the active theme, light or dark.

## Notes

- Try spacing first and add a line only where spacing alone does not show
  the break.
- Keep a label to one or two words; anything longer wants to be a heading.

## Related

- [Separator source](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/separator.rs)
- [Card](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/card.rs):
  a framed group with its own header and footer.
- [Status bar](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/status_bar.rs):
  upright separators between items along the bottom of a window.
