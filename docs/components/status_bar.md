# Status bar

A thin horizontal strip with three regions, a start, a middle and an end.
It usually runs along the bottom of a window or a pane and holds short
pieces of context, such as the current branch or the cursor position, along
with a few quick actions.

## Overview

`StatusBar` works like the status strip of a desktop application. Items
pinned with `left` sit at the start and items pinned with `right` sit at
the end; in right-to-left layouts the two ends swap. Children added with
`child` or `children` fill the middle. The bar draws a top border, small
muted text and its own background from the theme.

## Import

```rust
use isonomic_ui::component::status_bar::StatusBar;
```

## Regions

Every region takes any `impl IntoElement`, so text, an icon, a button or a
layout of your own all work. Call `left` or `right` again to add another
item to that end. Where the middle goes depends on which ends are used: it
is centered when both are, pushed to the end when only `left` is, and
starts at the start in every other case, so a bar with only children acts
like an ordinary row.

- A read-only label is a plain string, drawn in the bar's small muted text
  with no hover effect.
- A clickable item is a ghost button at the extra-small size,
  `Button::new(id).ghost().xsmall()`, so every action in the bar has the
  same height. Add a `label`, `icon`, `tooltip` and `on_click` to it.
- A divider between items is `Separator::vertical()`.
- Anything else goes in as it is.

## Usage

### Labels

```rust
use isonomic_ui::component::status_bar::StatusBar;
use isonomic_ui::*;

fn document_bar() -> impl IntoElement {
    StatusBar::new()
        .left("Saved")
        .child("invoice-2026-11.csv")
        .right("1,204 rows")
}
```

### Buttons

```rust
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::component::status_bar::StatusBar;
use isonomic_ui::component::{IconName, Sizable as _};
use isonomic_ui::*;

fn sync_bar() -> impl IntoElement {
    StatusBar::new()
        .left(
            Button::new("sync-now")
                .ghost()
                .xsmall()
                .icon(IconName::RefreshCw)
                .label("Synced 2 min ago")
                .tooltip("Sync again")
                .on_click(|_, _window, _cx| println!("sync requested")),
        )
        .right(
            Button::new("zoom-level")
                .ghost()
                .xsmall()
                .label("100%")
                .tooltip("Reset the zoom")
                .on_click(|_, _window, _cx| println!("zoom reset")),
        )
}
```

In a view, pass `cx.listener(...)` to `on_click` to change the view's own
state.

### Separators and custom elements

```rust
use isonomic_ui::component::progress::Progress;
use isonomic_ui::component::separator::Separator;
use isonomic_ui::component::status_bar::StatusBar;
use isonomic_ui::component::{ActiveTheme as _, Icon, IconName, Sizable as _, h_flex};
use isonomic_ui::*;

fn build_bar(cx: &App) -> impl IntoElement {
    StatusBar::new()
        .left("release/4.2")
        .left(Separator::vertical().h_3())
        .left(
            h_flex()
                .items_center()
                .gap_1()
                .child(
                    Icon::new(IconName::TriangleAlert)
                        .xsmall()
                        .text_color(cx.theme().warning),
                )
                .child("3 warnings"),
        )
        .child(Progress::new("compile").value(35.).w_20())
}
```

### Custom styling

Style methods work on the bar too, and each one you call wins over the
bar's own default.

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::status_bar::StatusBar;
use isonomic_ui::*;

fn tinted_bar(cx: &App) -> impl IntoElement {
    StatusBar::new()
        .bg(cx.theme().secondary)
        .border_color(cx.theme().border)
        .py_0p5()
        .left("Offline: changes are kept on this device")
}
```

## API Reference

### StatusBar

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `StatusBar::new` | | | An empty bar. |
| `left` | `impl IntoElement` | none | Adds an item to the start region; call again for more. |
| `right` | `impl IntoElement` | none | Adds an item to the end region. |
| `child` / `children` | `impl IntoElement` / `impl IntoIterator` | none | Adds items to the middle region. |
| `Styled` methods | | | `bg`, `border_color`, `py` and the rest override the defaults. |

[`StatusBar`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/status_bar.rs)
is a plain element: it keeps no state of its own and is rebuilt on every
render.

## Notes

- The middle is centered when both ends hold items, sits at the end when
  only the start does, and sits at the start otherwise.
- Keep read-only items as plain text so they do not light up on hover, and
  save ghost extra-small buttons for items that do something.
- The background comes from the theme's `status_bar` color and the top
  border from `status_bar_border`; themes that leave them out use the
  ordinary background and border colors.
