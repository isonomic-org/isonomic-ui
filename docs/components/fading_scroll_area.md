# Fading scroll area

A box that scrolls its content up and down and fades whichever edge has
more hidden behind it. The top edge fades once anything has scrolled away
above, the bottom edge fades while more waits below, so people can tell the
box scrolls before they try. After a long scroll, past two box heights, a
"Back to top" button appears at the bottom.

## When to use

- A list, log or panel with a capped height inside a card: sources, steps,
  messages, the output of a run.
- A short box of transactions, comments or results where the fade should
  hint that the list goes on.
- A long feed in a small box, where a way back to the top saves a long
  scroll.

## When not to use

- The window itself: the main view already scrolls.
- Big sortable, selectable grids of rows: the kit's table handles its own
  scrolling.
- Source listings: the code block handles long lines by itself.
- Panes people should size: use the resizable panels and put a scroll area
  in each one.

## Installation

The scroll area lives in the `isonomic-ui-extra` crate, next to the kit
itself.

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

Give the box an id and the most it may grow to; past that height it
scrolls. It takes children like any element, and `label` names it for
screen readers.

```rust
use isonomic_ui::component::v_flex;
use isonomic_ui::*;
use isonomic_ui_extra::fading_scroll_area::FadingScrollArea;

fn cited_pages(titles: Vec<SharedString>) -> impl IntoElement {
    FadingScrollArea::new("cited-pages", px(220.))
        .label("Cited pages")
        .children(
            titles
                .into_iter()
                .map(|title| v_flex().px_3().py_2().child(title)),
        )
}
```

## Examples

### A deeper fade

`fade` sets how far the fade reaches in from each edge; the default is 28
pixels. A deeper fade suits tall rows, a shallower one a dense list.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::fading_scroll_area::FadingScrollArea;

fn activity(lines: Vec<SharedString>) -> impl IntoElement {
    FadingScrollArea::new("activity", px(360.))
        .fade(px(56.))
        .label("Recent activity")
        .children(lines.into_iter().map(|line| div().p_3().child(line)))
}
```

### Filling a pane

Pass the pane's height as the most the box may grow to. Style methods on
the scroll area apply to the scrolling box itself, so padding and gaps
sit inside the scrolled content.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::fading_scroll_area::FadingScrollArea;

fn build_log(lines: Vec<SharedString>, pane_height: Pixels) -> impl IntoElement {
    div().h(pane_height).child(
        FadingScrollArea::new("build-log", pane_height)
            .label("Build log")
            .p_2()
            .children(lines.into_iter().map(|line| div().text_sm().child(line))),
    )
}
```

## API reference

### FadingScrollArea

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `FadingScrollArea::new` | `(impl Into<ElementId>, Pixels)` | none | Creates the box from its id and the tallest it grows before it scrolls. The id also keys its scroll position. |
| `fade` | `Pixels` | `px(28.)` | How far each fade reaches in from its edge. |
| `label` | `impl Into<SharedString>` | none | Names the scrolling region for screen readers. |
| `child` / `children` | `impl IntoElement` | none | The content to scroll, from `ParentElement`. |

The scroll area implements `Styled`; styles apply to the box that scrolls.
The module also exports `hidden_edges`, which says which edges hide content
for a scroll offset, and `offer_back_to_top`, which says when the button
shows.

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Tab` | Reaches the "Back to top" button while it shows, and the controls inside the content. |
| `Enter` or `Space` | On "Back to top": jumps to the start. |

## Accessibility

- The box has the scroll view role, and `label` gives it a name.
- Scrolling stays the platform's own: wheel and trackpad scroll as people
  expect, nothing is taken over.
- The fades are only drawn over the content; they hide nothing from screen
  readers.
- "Back to top" is a labelled button with an arrow icon.

## Motion

- The fades come and go as the scroll position reaches or leaves an end.
- "Back to top" jumps to the start at once.

## Responsive behavior

- The box fills the width of its container and follows its content as rows
  are added or removed.
- The fades are drawn in the theme's background colour, so place the box
  on that colour; light and dark modes follow the rest of the app.

## Related

- [Resizable](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/resizable.rs):
  panes with a handle between them to drag.
- [Table](https://github.com/isonomic-org/isonomic-ui-kit/tree/main/crates/component/src/table):
  rows and columns that scroll on their own.
- [Code block](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/code_block.rs):
  source to read and copy, with long lines handled inside.
- [Source of the scroll area](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/fading_scroll_area.rs).
