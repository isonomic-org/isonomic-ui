# Pagination

`Pagination` moves through content split over many pages. It shows Previous
and Next buttons with page numbers between them, folding long runs of
pages into an ellipsis menu, and reports the page that was asked for.

## Import

```rust
use isonomic_ui::component::pagination::Pagination;
```

## Usage

### Basic Pagination

Give it an id, the current page and the number of pages. Pages count from
1. `on_click` receives the page to go to.

```rust
use isonomic_ui::component::pagination::Pagination;
use isonomic_ui::*;

fn results_pager() -> impl IntoElement {
    Pagination::new("results-pager")
        .current_page(3)
        .total_pages(12)
        .on_click(|page, _, _| println!("open page {page}"))
}
```

### With Visible Pages

Up to five page buttons show by default. `visible_pages` raises or lowers
that number; the pages left out collapse into ellipsis menus.

```rust
use isonomic_ui::component::pagination::Pagination;
use isonomic_ui::*;

fn wide_pager() -> impl IntoElement {
    Pagination::new("archive-pager")
        .current_page(18)
        .total_pages(64)
        .visible_pages(9)
        .on_click(|page, _, _| println!("archive page {page}"))
}
```

### Compact Style

`compact` keeps only Previous and Next, drawn as icon buttons, with no page
numbers.

```rust
use isonomic_ui::component::pagination::Pagination;
use isonomic_ui::*;

fn arrows_only() -> impl IntoElement {
    Pagination::new("photo-pager")
        .compact()
        .current_page(2)
        .total_pages(7)
        .on_click(|page, _, _| println!("photo {page}"))
}
```

### Different Sizes

The pager takes the kit's shared sizes through the `Sizable` trait.

```rust
use isonomic_ui::component::pagination::Pagination;
use isonomic_ui::component::{Sizable as _, v_flex};
use isonomic_ui::*;

fn pager_sizes() -> impl IntoElement {
    v_flex()
        .gap_2()
        .child(
            Pagination::new("xs")
                .xsmall()
                .current_page(1)
                .total_pages(8),
        )
        .child(Pagination::new("sm").small().current_page(1).total_pages(8))
        .child(Pagination::new("md").current_page(1).total_pages(8))
        .child(Pagination::new("lg").large().current_page(1).total_pages(8))
}
```

### Disabled State

A disabled pager keeps its place but none of its buttons can be pressed,
which suits the moment a page is loading.

```rust
use isonomic_ui::component::Disableable as _;
use isonomic_ui::component::pagination::Pagination;
use isonomic_ui::*;

fn loading_pager() -> impl IntoElement {
    Pagination::new("loading-pager")
        .current_page(6)
        .total_pages(20)
        .disabled(true)
        .on_click(|_, _, _| {})
}
```

### Handle Page Change Events

`on_click` runs for page numbers, the ellipsis menus and both arrows, always
with the page to show next. The pager holds no state, so store that page
and render with it.

```rust
use isonomic_ui::component::pagination::Pagination;
use isonomic_ui::*;

struct Orders {
    page: usize,
    pages: usize,
}

impl Render for Orders {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        Pagination::new("orders-pager")
            .current_page(self.page)
            .total_pages(self.pages)
            .on_click(move |page, _, cx| {
                let page = *page;
                view.update(cx, |this, cx| {
                    this.page = page;
                    cx.notify();
                })
            })
    }
}
```

## API Reference

- [`Pagination`]: the pager, with its buttons and ellipsis menus.

### Sizing

It implements `Sizable`:

- `xsmall()`: the smallest size
- `small()`: a compact size
- `medium()`: the default
- `large()`: a roomier size
- `with_size(size)`: any `Size`

### Methods

- `current_page(page: usize)`: the page on view, counting from 1; values
  outside the range are pulled back to the nearest end.
- `total_pages(pages: usize)`: how many pages there are.
- `visible_pages(max: usize)`: the most page buttons shown at once, 5 by
  default.
- `compact()`: only the Previous and Next buttons, as icons.
- `disabled(bool)`: whether the buttons can be pressed.
- `on_click(handler)`: receives the page to go to; the handler is a
  `Fn(&usize, &mut Window, &mut App)`.

[`Pagination`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/pagination.rs

## Examples

### With State Management

Keep the page in a view and hand a clone of its entity to the handler.

```rust
use isonomic_ui::component::pagination::Pagination;
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

struct Gallery {
    page: usize,
}

impl Render for Gallery {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let gallery = cx.entity();
        v_flex()
            .gap_2()
            .child(format!("Showing photos on page {}", self.page))
            .child(
                Pagination::new("gallery-pager")
                    .current_page(self.page)
                    .total_pages(30)
                    .on_click(move |page, _, cx| {
                        let page = *page;
                        gallery.update(cx, |this, cx| {
                            this.page = page;
                            cx.notify();
                        })
                    }),
            )
    }
}
```

### Large Dataset Pagination

With thousands of pages, more visible buttons help people jump around. An
ellipsis menu lists at most a hundred of the pages nearest the current
one, so it stays quick however large the set is.

```rust
use isonomic_ui::component::pagination::Pagination;
use isonomic_ui::*;

fn log_pager(page: usize) -> impl IntoElement {
    Pagination::new("log-pager")
        .current_page(page)
        .total_pages(4_200)
        .visible_pages(11)
        .on_click(|page, _, _| println!("fetch log page {page}"))
}
```

## Overview

Under a long list the pager shows where you are and lets you step to the
first, the last or a nearby page, while the list itself shows one page of
rows at a time.

## When to use

- Under a table or list that loads a page at a time: runs, logs, test
  cases, invoices
- When people need a sense of how much there is and a way to jump to the
  first, the last or a nearby page

## When not to use

- A feed read from top to bottom: load more as people scroll
- Showing the trail of parent pages above this one: use a
  [`Breadcrumb`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/breadcrumb.rs)
- Flipping between two or three views of one subject: use a
  [`SegmentedSwitcher`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/segmented_switcher.rs)
- So few rows that they all fit: list them in full

## Installation

Add the kit to your application. Everything on this page lives in the
`isonomic-ui` crate.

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

Work the pages out from your row count and page size, and write the range
beside the pager yourself.

```rust
use isonomic_ui::component::pagination::Pagination;
use isonomic_ui::component::{ActiveTheme as _, h_flex};
use isonomic_ui::*;

struct RunsFooter {
    total: usize,
    per_page: usize,
    page: usize,
}

impl Render for RunsFooter {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pages = self.total.div_ceil(self.per_page).max(1);
        let first = ((self.page - 1) * self.per_page + 1).min(self.total);
        let last = (self.page * self.per_page).min(self.total);
        let view = cx.entity();
        h_flex()
            .justify_between()
            .child(
                div()
                    .text_sm()
                    .text_color(cx.theme().muted_foreground)
                    .child(format!("{first}–{last} of {}", self.total)),
            )
            .child(
                Pagination::new("runs-pager")
                    .current_page(self.page)
                    .total_pages(pages)
                    .on_click(move |page, _, cx| {
                        let page = *page;
                        view.update(cx, |this, cx| {
                            this.page = page;
                            cx.notify();
                        })
                    }),
            )
    }
}
```

## More examples

### Only the range and the arrows

```rust
use isonomic_ui::component::h_flex;
use isonomic_ui::component::pagination::Pagination;
use isonomic_ui::*;

fn short_footer(page: usize, pages: usize) -> impl IntoElement {
    h_flex()
        .gap_2()
        .child(format!("Page {page} of {pages}"))
        .child(
            Pagination::new("short-footer")
                .compact()
                .current_page(page)
                .total_pages(pages),
        )
}
```

### Without a total

When only the number of pages is known, pass it to `total_pages` and write
the page count in place of a row range.

```rust
use isonomic_ui::component::h_flex;
use isonomic_ui::component::pagination::Pagination;
use isonomic_ui::*;

fn chapters(page: usize) -> impl IntoElement {
    h_flex()
        .gap_3()
        .child(format!("Chapter {page} of 12"))
        .child(
            Pagination::new("chapters")
                .current_page(page)
                .total_pages(12),
        )
}
```

## More API reference

### Pagination

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `Pagination::new` | `impl Into<ElementId>` | none | The pager. |
| `current_page` | `usize` | `1` | The page on view, counting from 1; out-of-range values are pulled back. |
| `on_click` | `Fn(&usize, &mut Window, &mut App)` | none | Called with the page from an arrow, a number or an ellipsis menu. |
| `total_pages` | `usize` | none | How many pages there are. |
| `visible_pages` | `usize` | `5` | The most page buttons shown at once. |
| `compact` | none | off | Only the arrows, as icons. |
| `disabled` | `bool` | `false` | Keeps everything in place with nothing pressable. |
| `Styled` methods | GPUI styles | `px_2`, `py_2`, `gap_1` | Padding, gaps and layout of the row. |

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Tab` | Moves through the arrows, the page numbers and the ellipsis buttons |
| `Enter` or `Space` | Goes to that page, or opens the ellipsis menu |

## Accessibility

- The pager is a navigation landmark around ordinary buttons
- The arrows are named Previous and Next, with tooltips of the same words,
  and cannot be pressed on the first or the last page
- The current page is drawn as the raised button among ghost buttons

## Motion

- Only soft colour changes on hover; the numbers never move

## Responsive behavior

- The row is as wide as its buttons and does not wrap
- In a right-to-left layout the row and its arrows turn round
- Colours come from the active theme, so light and dark follow the app

## Performance

- At most `visible_pages` numbers are drawn however many pages there are,
  and each ellipsis menu lists at most a hundred pages

## Related

- [`SortableTable`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/sortable_table.rs):
  a table that sorts and selects, with its own page size
- [`Breadcrumb`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/breadcrumb.rs):
  the trail of parent pages, each one a link
- [`Select`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/select.rs):
  pick one option, such as rows per page
- [`SegmentedSwitcher`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/segmented_switcher.rs):
  switch between a few views
