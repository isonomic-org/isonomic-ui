# Labelled icon button

`LabelledIconButton` is a square button showing only an icon, which cannot
be created without a name. That name is used three times: as what screen
readers announce, as the tooltip on hover, and together with a shortcut in
that tooltip. The button can also stay pressed as a toggle and carry a
count on its corner.

## When to use

- Toolbar tools whose icon is self-explanatory: search, copy, refresh,
  more
- Low-key controls beneath a reply or beside a list row, such as copy or like
- A tool that stays switched on, like a pinned view or an open side panel:
  pass `pressed` to make it a toggle

## When not to use

- When the glyph by itself is ambiguous, or for the primary call to action:
  use a `Button` with a text label
- Choosing between a few views, such as grid and list: use the segmented
  switcher
- Settings that are saved as on or off: use the `Switch`

## Installation

Add both crates to your application. The button lives in
`isonomic-ui-extra`, on top of the kit in `isonomic-ui`.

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

Pass an id, an `IconName` and the name. Keep a toggle's state in your view
and flip it from `on_click`.

```rust
use isonomic_ui::component::{IconName, h_flex};
use isonomic_ui::*;
use isonomic_ui_extra::labelled_icon_button::LabelledIconButton;

struct ReportToolbar {
    starred: bool,
}

impl Render for ReportToolbar {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let toolbar = cx.entity();
        h_flex()
            .gap_1()
            .child(LabelledIconButton::new(
                "find",
                IconName::Search,
                "Find in report",
            ))
            .child(
                LabelledIconButton::new("star", IconName::Star, "Starred reports only")
                    .pressed(self.starred)
                    .on_click(move |_window, cx| {
                        toolbar.update(cx, |this, cx| {
                            this.starred = !this.starred;
                            cx.notify();
                        })
                    }),
            )
            .child(
                LabelledIconButton::new("add", IconName::Plus, "New report")
                    .on_click(|_window, _cx| println!("new report")),
            )
    }
}
```

## Examples

### With a shortcut and a count

`shortcut` adds the keys to the tooltip after the name. `count` puts a
small number on the corner, shown as 99+ past ninety-nine.

```rust
use isonomic_ui::component::IconName;
use isonomic_ui::*;
use isonomic_ui_extra::labelled_icon_button::LabelledIconButton;

fn inbox_button(unread: u32) -> impl IntoElement {
    LabelledIconButton::new("inbox", IconName::Inbox, "Open inbox")
        .shortcut("cmd-shift-i")
        .count(unread)
}
```

## More examples

### Sizes

The button is 30 pixels square unless you pass another size.

```rust
use isonomic_ui::component::{IconName, h_flex};
use isonomic_ui::*;
use isonomic_ui_extra::labelled_icon_button::LabelledIconButton;

fn close_buttons() -> impl IntoElement {
    h_flex()
        .gap_2()
        .child(LabelledIconButton::new("close-small", IconName::Close, "Close").size(24.))
        .child(LabelledIconButton::new("close-large", IconName::Close, "Close").size(36.))
}
```

## API Reference

### LabelledIconButton

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `LabelledIconButton::new` | `(impl Into<ElementId>, IconName, impl Into<SharedString>)` | none | The id, the icon and the name, which is required. The icon takes the button's ink color. |
| `on_click` | `Fn(&mut Window, &mut App)` | none | Runs when the button is pressed. |
| `pressed` | `bool` | none | Makes it a toggle that keeps a gray fill while on. Leave it out for a plain button. |
| `shortcut` | `&'static str` | none | A shortcut such as `"cmd-k"`, shown in the tooltip. |
| `count` | `u32` | none | A count on the corner, capped at 99. |
| `size` | `f32` | `30.` | The side of the square, in pixels. |
| `Styled` methods | `StyleRefinement` | none | Margins and placement. |

## More props

`spoken_name` returns the words a screen reader hears, which is handy in
tests:

```rust
use isonomic_ui_extra::labelled_icon_button::spoken_name;

fn announced_for_pinned_view() -> String {
    // "Pin this view, 3, on"
    spoken_name("Pin this view", Some(true), Some(3))
}
```

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `spoken_name` | `(&str, Option<bool>, Option<u32>) -> String` | none | The name, then the count when above zero, then "on" or "off" for a toggle. |

[`LabelledIconButton`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/labelled_icon_button.rs

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Enter` / `Space` | Presses the button, or flips it when it is a toggle |
| `Tab` | Moves on to the next control |

## Accessibility

- The name is the button's accessible label, so it is never announced as
  just "button"
- A toggle is announced as on or off, and a count is read after the name
- The name also appears as the tooltip, so sighted users learn what the
  icon means

## Motion

- The hover wash and the icon's color fade in rather than switching at
  once

## Responsive behavior

- The button keeps its size at every width; pass a larger `size` where
  people tap rather than click
- Colors come from the active theme, so light and dark themes work without
  extra setup

## Related

- [Button](https://github.com/isonomic-org/isonomic-ui-kit/tree/main/crates/component/src/button):
  buttons with text, icons, variants and a loading state
- [Segmented switcher](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/segmented_switcher.rs):
  pick one of a few options
- [Message action bar](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/message_action_bar.rs):
  the quiet actions under an assistant's message
- [Reaction bar](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/reaction_bar.rs):
  a single pill holding like, comment, share and repost counts
