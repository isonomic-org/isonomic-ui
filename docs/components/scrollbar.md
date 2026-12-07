# Scrollbar

Scroll areas with the kit's own slim scrollbars. Any element with an id can
become a scroll area that keeps normal wheel and trackpad scrolling and
gains a drawn bar with a draggable thumb, in one direction or both. The same
bar also fits custom viewports and virtual lists.

## Import

```rust
use isonomic_ui::component::StyledExt as _;
use isonomic_ui::component::scroll::{ScrollableElement, ScrollbarAxis, ScrollbarMode};
```

## Usage

### Basic scroll area

`overflow_scrollbar()` from the `ScrollableElement` trait works like
`overflow_scroll()` and adds the bars as well. The element itself stays the
scroll area; nothing is wrapped around it.

- `overflow_scrollbar()`: bars on both axes, as the content needs them
- `overflow_x_scrollbar()`: a horizontal bar only
- `overflow_y_scrollbar()`: a vertical bar only

```rust
use isonomic_ui::component::scroll::ScrollableElement;
use isonomic_ui::*;

fn notes_box() -> impl IntoElement {
    div()
        .id("notes")
        .size_full()
        .child("Long notes go here")
        .overflow_scrollbar()
}
```

### Vertical

```rust
use isonomic_ui::component::scroll::ScrollableElement;
use isonomic_ui::component::{ActiveTheme as _, v_flex};
use isonomic_ui::*;

fn order_history(cx: &App) -> impl IntoElement {
    let rows = (1..=80).map(|n| {
        div()
            .h(px(36.))
            .px_2()
            .bg(cx.theme().muted)
            .child(format!("Order #{n:04}"))
    });
    v_flex()
        .id("orders")
        .h(px(320.))
        .gap_1()
        .children(rows)
        .overflow_y_scrollbar()
}
```

### Horizontal

```rust
use isonomic_ui::component::scroll::ScrollableElement;
use isonomic_ui::component::{ActiveTheme as _, h_flex};
use isonomic_ui::*;

fn photo_strip(cx: &App) -> impl IntoElement {
    let tiles = (1..=30).map(|n| {
        div()
            .flex_none()
            .w(px(140.))
            .h(px(96.))
            .rounded_md()
            .bg(cx.theme().secondary)
            .child(format!("Photo {n}"))
    });
    h_flex()
        .id("photos")
        .w_full()
        .gap_2()
        .children(tiles)
        .overflow_x_scrollbar()
}
```

### Both directions

```rust
use isonomic_ui::component::scroll::ScrollableElement;
use isonomic_ui::*;

fn floor_plan() -> impl IntoElement {
    div()
        .id("plan")
        .size_full()
        .child(
            div()
                .w(px(2400.))
                .h(px(1800.))
                .child("A very large drawing"),
        )
        .overflow_scrollbar()
}
```

## Custom Scrollbars

### Adding the bar yourself

Keep a `ScrollHandle` in your view, give it to the content with
`track_scroll`, and put the bar in a relative parent with
`vertical_scrollbar`, `horizontal_scrollbar` or `scrollbar(handle, axis)`.

```rust
use isonomic_ui::component::scroll::ScrollableElement;
use isonomic_ui::*;

struct Transcript {
    scroll: ScrollHandle,
}

impl Render for Transcript {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .relative()
            .size_full()
            .child(
                div()
                    .id("transcript-body")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .child("Every line of the call"),
            )
            .vertical_scrollbar(&self.scroll)
    }
}
```

## Virtualization

### Virtual lists for long data

`v_virtual_list` only draws the rows in view. It takes the view, an id, the
size of every row and a closure that builds the visible range.

```rust
use std::rc::Rc;

use isonomic_ui::component::scroll::ScrollableElement;
use isonomic_ui::component::{VirtualListScrollHandle, v_virtual_list};
use isonomic_ui::*;

struct Contacts {
    names: Vec<SharedString>,
    sizes: Rc<Vec<Size<Pixels>>>,
    scroll: VirtualListScrollHandle,
}

impl Render for Contacts {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .relative()
            .size_full()
            .child(
                v_virtual_list(
                    cx.entity(),
                    "contacts",
                    self.sizes.clone(),
                    |view, range, _, _| {
                        range
                            .map(|ix| div().h(px(32.)).child(view.names[ix].clone()))
                            .collect()
                    },
                )
                .track_scroll(&self.scroll),
            )
            .vertical_scrollbar(&self.scroll)
    }
}
```

### Scrolling to a row

```rust
use isonomic_ui::component::VirtualListScrollHandle;
use isonomic_ui::*;

fn reveal(scroll: &VirtualListScrollHandle, row: usize, centred: bool) {
    let strategy = match centred {
        true => ScrollStrategy::Center,
        false => ScrollStrategy::Top,
    };
    scroll.scroll_to_item(row, strategy);
}
```

### Rows of different heights

Only the height of each size is used in a vertical list, so a list can mix
short and tall rows.

```rust
use std::rc::Rc;

use isonomic_ui::*;

fn row_sizes(messages: &[String]) -> Rc<Vec<Size<Pixels>>> {
    let sizes = messages.iter().map(|text| {
        let tall = text.len() > 80;
        size(px(0.), if tall { px(72.) } else { px(36.) })
    });
    Rc::new(sizes.collect())
}
```

## Theme Customization

### Colours

The track and thumb colours come from the theme: `scrollbar`,
`scrollbar_thumb` and `scrollbar_thumb_hover`, written in a theme file as
`scrollbar.background`, `scrollbar.thumb.background` and
`scrollbar.thumb.hover.background`. Change them in code with
`Theme::update`, which also refreshes every bar.

```rust
use isonomic_ui::component::Theme;
use isonomic_ui::*;

fn calm_scrollbars(cx: &mut App) {
    Theme::update(cx, |theme| {
        theme.scrollbar = hsla(0., 0., 0., 0.04);
        theme.scrollbar_thumb = hsla(0., 0., 0.45, 0.7);
        theme.scrollbar_thumb_hover = hsla(0., 0., 0.3, 0.9);
    });
}
```

### When the bars show

```rust
use isonomic_ui::component::Theme;
use isonomic_ui::component::scroll::ScrollbarMode;
use isonomic_ui::*;

fn pick_mode(cx: &mut App, mode: ScrollbarMode) {
    // Scrolling: only while scrolling. Hover: when the pointer is on the track.
    // Always: whenever there is more to scroll.
    Theme::set_scrollbar_mode(mode, cx);
}
```

### Following the system

`sync_scrollbar_appearance` reads whether the system hides its scrollbars
and picks the matching mode.

```rust
use isonomic_ui::component::Theme;
use isonomic_ui::*;

fn follow_system(cx: &mut App) {
    Theme::sync_scrollbar_appearance(cx);
}
```

## Examples

### A file list

```rust
use isonomic_ui::component::scroll::ScrollableElement;
use isonomic_ui::component::{ActiveTheme as _, v_flex};
use isonomic_ui::*;

fn file_list(files: &[SharedString], cx: &App) -> impl IntoElement {
    let hover = cx.theme().secondary_hover;
    v_flex()
        .id("files")
        .size_full()
        .p_1()
        .border_1()
        .border_color(cx.theme().border)
        .children(files.iter().enumerate().map(|(ix, name)| {
            div()
                .id(("file", ix))
                .h(px(30.))
                .px_2()
                .hover(move |style| style.bg(hover))
                .child(name.clone())
        }))
        .overflow_y_scrollbar()
}
```

### Keeping a chat at its newest message

```rust
use isonomic_ui::*;

struct Conversation {
    lines: Vec<SharedString>,
    scroll: ScrollHandle,
    follow: bool,
}

impl Conversation {
    fn receive(&mut self, line: SharedString, cx: &mut Context<Self>) {
        self.lines.push(line);
        if self.follow {
            self.scroll.scroll_to_bottom();
        }
        cx.notify();
    }
}
```

### A virtual table

```rust
use std::rc::Rc;

use isonomic_ui::component::{ActiveTheme as _, VirtualListScrollHandle, h_flex, v_virtual_list};
use isonomic_ui::*;

struct Ledger {
    rows: Vec<[SharedString; 3]>,
    sizes: Rc<Vec<Size<Pixels>>>,
    scroll: VirtualListScrollHandle,
}

impl Render for Ledger {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_virtual_list(
            cx.entity(),
            "ledger",
            self.sizes.clone(),
            |view, range, _, cx| {
                range
                    .map(|ix| {
                        let cells = view.rows[ix].iter();
                        h_flex()
                            .h(px(30.))
                            .border_b_1()
                            .border_color(cx.theme().border)
                            .children(cells.map(|cell| div().flex_1().child(cell.clone())))
                    })
                    .collect()
            },
        )
        .track_scroll(&self.scroll)
    }
}
```

## Scroll bounce

```rust
use isonomic_ui::component::scroll::ScrollableElement;
use isonomic_ui::*;

fn springy(content: impl IntoElement) -> impl IntoElement {
    div()
        .id("springy")
        .child(content)
        .overflow_y_scrollbar()
        .scroll_bounce(true)
}
```

With `scroll_bounce(true)`, overflowing content stretches past its ends
under precise scrolling, such as a trackpad, and springs back; an ordinary
wheel never bounces. The position stays clamped and the bars stay put. It is
the default on iOS, Android and macOS, and reduced motion turns it off.
Of nested areas, only the one under the pointer moves for a gesture.

For a custom viewport, wrap it in
`isonomic_ui::base::ScrollBounce::new(id, &handle, child)`. `.enabled(false)`
keeps scrolling without the stretch, and `.scroll_wheel(false)` leaves the
scrolling to the child and only bounces what it does not use. Keep fixed
headers outside the wrapper. Horizontal-only areas do not bounce.

## Overview

`Scrollbar` is the drawn bar behind every scroll area above. It hooks onto a
scroll handle and covers one or two axes, track clicks, thumb dragging,
three visibility modes, paint styles, reduced motion and smooth fades.

## Run the example

The gallery shows the bar over lists of up to 500,000 rows:

```sh
cargo run -p isonomic-ui-gallery
```

## Imports

```rust
use isonomic_ui::component::scroll::{
    Scrollbar, ScrollbarAxis, ScrollbarEntrance, ScrollbarHandle, ScrollbarMode, ScrollbarMotion,
    ScrollbarStyles,
};
use isonomic_ui::*;
```

## Basic usage

Keep the handle on your view, track it on the scrolling content, and place a
`Scrollbar` in the same relative container. `new` covers both axes;
`vertical` and `horizontal` cover one, and `axis` changes it later.

```rust
use isonomic_ui::component::scroll::Scrollbar;
use isonomic_ui::*;

struct Inbox {
    scroll: ScrollHandle,
}

impl Render for Inbox {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("inbox")
            .relative()
            .size_full()
            .overflow_scroll()
            .track_scroll(&self.scroll)
            .child(div().children((1..=60).map(|n| div().h_8().child(format!("Mail {n}")))))
            .child(Scrollbar::vertical(&self.scroll))
    }
}
```

The bar is an overlay on the right and bottom edges whose hit areas stay
fixed while it animates, so the content never moves.

## Visibility modes

`mode` sets one bar; without it the bar uses the theme's mode.

| Mode | Behaviour |
| --- | --- |
| `Scrolling` | Shows after a scroll or a drag and fades after an idle pause; hovering keeps a visible bar up but cannot bring back a hidden one. |
| `Hover` | Shows when the pointer enters the track. |
| `Always` | Stays up and skips the fades. |

The thumb rests at 6px and widens to 8px while hovered or dragged. Clicks on
a hidden bar are ignored.

## Configure the global theme

Every bar takes its mode, colours and timing from the kit's `Theme`. Change
them as shown under Theme Customization; each update reaches every bar.

## Motion behavior

The kit holds a visible bar for 2 s after the last scroll, fades it in over
300 ms and out over 500 ms, and widens the thumb over 300 ms. Bars fade in
place; in `Hover` mode a thumb hover slides in from its edge while fading.
An interrupted transition turns around from where it is. Under reduced
motion every fade and widening is immediate.

## Per-instance styles

`styles` overrides the theme for one bar.

```rust
use isonomic_ui::component::scroll::Scrollbar;
use isonomic_ui::*;

fn bold_bar(scroll: &ScrollHandle) -> Scrollbar {
    Scrollbar::vertical(scroll).styles(|styles| {
        styles
            .track(|track| track.width(px(14.)).bg(hsla(0., 0., 0.96, 1.)))
            .thumb(|thumb| {
                thumb
                    .width(px(6.))
                    .inset(px(4.))
                    .radius(px(3.))
                    .min_length(px(40.))
            })
            .thumb_hover(|thumb| thumb.width(px(8.)))
            .thumb_active(|thumb| thumb.width(px(8.)).bg(hsla(0., 0., 0.25, 1.)))
    })
}
```

Track styles accept `bg`, `border_color` and `width`. Thumb styles accept
those minus the border, plus `inset`, `radius` and a `min_length`.

## Custom viewport geometry

`viewport_bounds` sets the area when the painted viewport differs from the
handle's bounds; `viewport_from_layout` uses the bar's own container, such
as a table body under a fixed header. `scroll_size` gives the content size
when the handle cannot report it.

```rust
use isonomic_ui::component::scroll::Scrollbar;
use isonomic_ui::*;

fn body_bar(scroll: &ScrollHandle, area: Bounds<Pixels>) -> Scrollbar {
    Scrollbar::vertical(scroll)
        .viewport_bounds(area)
        .scroll_size(size(px(900.), px(6_000.)))
}
```

## Custom scroll handles

`ScrollHandle`, `UniformListScrollHandle`, `ListState` and
`VirtualListScrollHandle` all implement `ScrollbarHandle`. Your own scroll
state can too; `start_drag` and `end_drag` are optional.

```rust
use std::cell::Cell;

use isonomic_ui::component::scroll::ScrollbarHandle;
use isonomic_ui::*;

struct Canvas {
    area: Bounds<Pixels>,
    content: Size<Pixels>,
    offset: Cell<Point<Pixels>>,
}

impl ScrollbarHandle for Canvas {
    fn viewport_bounds(&self) -> Bounds<Pixels> {
        self.area
    }

    fn offset(&self) -> Point<Pixels> {
        self.offset.get()
    }

    fn set_offset(&self, offset: Point<Pixels>) {
        self.offset.set(offset);
    }

    fn content_size(&self) -> Size<Pixels> {
        self.content
    }
}
```

## Stable identity

The constructors take an id from their call site. When one call site makes
several bars, give each an id of its own so it keeps its own fade state.

```rust
use isonomic_ui::component::scroll::Scrollbar;
use isonomic_ui::*;

fn pane_bar(scroll: &ScrollHandle, pane: usize) -> Scrollbar {
    Scrollbar::vertical(scroll).id(("pane-bar", pane))
}
```

## Complete example

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::scroll::{Scrollbar, ScrollbarMode};
use isonomic_ui::*;

struct Tasks {
    scroll: ScrollHandle,
}

impl Render for Tasks {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let line = cx.theme().border;
        div()
            .id("tasks")
            .relative()
            .w(px(300.))
            .h(px(200.))
            .border_1()
            .border_color(line)
            .overflow_scroll()
            .track_scroll(&self.scroll)
            .child(div().children((1..=25).map(|n| {
                let state = if n % 4 == 0 { "Blocked" } else { "Open" };
                div()
                    .flex()
                    .justify_between()
                    .h_7()
                    .px_2()
                    .border_b_1()
                    .border_color(line)
                    .child(format!("Task {n}"))
                    .child(state)
            })))
            .child(Scrollbar::new(&self.scroll).mode(ScrollbarMode::Always))
    }
}
```

## Accessibility and interaction checklist

- Keep wheel, trackpad and keyboard scrolling on the viewport underneath
- Leave the full-width track as the hit area even when the thumb is thin
- Check the thumb's contrast at rest, hovered and dragged
- Never move layout or hit areas to animate a bar
- Try each mode with reduced motion on, and each axis on its own

## When to use

- A list, log or panel of fixed height inside a card
- A row wider than its card, such as attachments or chips, scrolled sideways
- Anywhere a heavy system bar would jar, while scrolling should
  feel the same

## When not to use

- A long table with sorting and selection: the data table brings its own
  scrolling
- Source code: a code block already scrolls long lines
- Panes people resize: use a resizable group and a scroll area in each pane

## Installation

Everything on this page lives in the `isonomic-ui` crate.

Cargo.toml

```toml
[dependencies]
isonomic-ui = { git = "https://github.com/isonomic-org/isonomic-ui-kit" }
```

cargo add

```sh
cargo add isonomic-ui --git https://github.com/isonomic-org/isonomic-ui-kit
```

## Usage with your data

Give the area a height cap so it grows with its content, then scrolls.

```rust
use isonomic_ui::component::scroll::ScrollableElement;
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

struct Source {
    title: SharedString,
    site: SharedString,
}

fn sources(list: &[Source]) -> impl IntoElement {
    v_flex()
        .id("sources")
        .max_h(px(240.))
        .gap_1()
        .children(
            list.iter()
                .map(|source| format!("{} \u{b7} {}", source.title, source.site)),
        )
        .overflow_y_scrollbar()
}
```

## More examples

### Filling a pane

Give the area the pane's height instead of a cap, and keep a handle to read
or move the position.

```rust
use isonomic_ui::component::scroll::ScrollableElement;
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

fn log_pane(lines: &[SharedString], scroll: &ScrollHandle) -> impl IntoElement {
    v_flex()
        .id("log")
        .size_full()
        .children(lines.iter().cloned())
        .overflow_y_scrollbar()
        .track_scroll(scroll)
}
```

## API reference

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `overflow_scrollbar` / `_x_` / `_y_` | `ScrollableElement` | none | Turns the element into a scroll area with bars on both axes, or one. |
| `Scrollable::track_scroll` | `&ScrollHandle` | its own handle | Uses your handle so you can read and set the position. |
| `Scrollable::id` | `impl Into<ElementId>` | call site | Needed when one call site builds several areas. |
| `Scrollable::scroll_bounce` | `bool` | per platform | Stretch and spring back at the vertical ends. |
| `Scrollbar::mode` | `ScrollbarMode` | theme mode | When this bar shows. |
| `Scrollbar::axis` | `impl Into<ScrollbarAxis>` | `Both` | `Vertical`, `Horizontal` or `Both`. |
| `Scrollbar::styles` | `FnOnce(ScrollbarStyles) -> ScrollbarStyles` | theme | Paint styles for this bar. |

## Keyboard interactions

The bars are drawn for the pointer and are not focusable. Scrolling by key
is left to the content: a focused text input, list or table scrolls itself.

## Accessibility

- Scrolling stays the system's own: wheel, trackpad and touch work as
  everywhere else
- The drawn bar is decoration that only shows where you are

## Motion

- The bar fades in while scrolling or on hover and fades out after a pause;
  the thumb widens under the pointer
- A click on the track jumps the thumb to that spot
- With reduced motion on, the bar appears and disappears instantly

## Responsive behavior

- Keeps up when the box or its content resizes
- On phones and tablets the thumb is thinner and fully rounded

## Related

- Resizable: panes with a draggable divider and a scroll area in each
- Virtual list: only the rows in view are drawn
- Message scroller: a chat log that stays at its newest message
