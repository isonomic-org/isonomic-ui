# VirtualList

`VirtualList` draws only the items that are in view, so a list of a
hundred thousand entries costs about as much as one of twenty. Each item
can have its own size, which suits rows of different heights, wide table
rows or content whose length varies.

## Import

```rust
use isonomic_ui::component::scroll::{ScrollableElement, ScrollbarAxis};
use isonomic_ui::component::{VirtualListScrollHandle, h_virtual_list, v_virtual_list};
use isonomic_ui::{Pixels, ScrollStrategy, Size, px, size};
use std::rc::Rc;
```

## Usage

### A vertical list

Give `v_virtual_list` the view that owns the data, an id, the size of every
item and a closure. The closure receives the range of indices in view and
returns one element per index.

```rust
use std::rc::Rc;

use isonomic_ui::component::{ActiveTheme as _, VirtualListScrollHandle, v_virtual_list};
use isonomic_ui::*;

struct Ledger {
    entries: Vec<SharedString>,
    sizes: Rc<Vec<Size<Pixels>>>,
    scroll: VirtualListScrollHandle,
}

impl Ledger {
    fn new() -> Self {
        let entries: Vec<SharedString> = (1..=8000).map(|n| format!("Entry #{n}").into()).collect();
        let sizes = Rc::new(vec![size(px(240.), px(28.)); entries.len()]);
        Self {
            entries,
            sizes,
            scroll: VirtualListScrollHandle::new(),
        }
    }
}

impl Render for Ledger {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_virtual_list(
            cx.entity(),
            "ledger",
            self.sizes.clone(),
            |ledger, shown, _, cx| {
                let stripe = cx.theme().muted;
                shown
                    .map(|ix| {
                        let row = div().h(px(28.)).px_2().child(ledger.entries[ix].clone());
                        if ix % 2 == 0 { row.bg(stripe) } else { row }
                    })
                    .collect()
            },
        )
        .track_scroll(&self.scroll)
    }
}
```

### A horizontal list

`h_virtual_list` lays items out side by side and uses each size's width.

```rust
use std::rc::Rc;

use isonomic_ui::component::{ActiveTheme as _, h_virtual_list};
use isonomic_ui::*;

struct Shelf {
    covers: Rc<Vec<Size<Pixels>>>,
}

impl Render for Shelf {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        h_virtual_list(
            cx.entity(),
            "shelf",
            self.covers.clone(),
            |_, shown, _, cx| {
                let card = cx.theme().secondary;
                shown
                    .map(|ix| {
                        div()
                            .w(px(96.))
                            .h_full()
                            .bg(card)
                            .child(format!("Book {ix}"))
                    })
                    .collect()
            },
        )
    }
}
```

### Items of different sizes

Each entry of the sizes vector belongs to the item at the same index, so
rows can differ freely. Draw each row at the height you declared.

```rust
use std::rc::Rc;

use isonomic_ui::component::{ActiveTheme as _, v_virtual_list};
use isonomic_ui::*;

fn agenda_sizes(days: usize) -> Rc<Vec<Size<Pixels>>> {
    let rows = days * 4;
    let height = |ix: usize| if ix % 4 == 0 { px(48.) } else { px(32.) };
    Rc::new((0..rows).map(|ix| size(px(320.), height(ix))).collect())
}

struct Agenda {
    sizes: Rc<Vec<Size<Pixels>>>,
}

impl Render for Agenda {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_virtual_list(
            cx.entity(),
            "agenda",
            self.sizes.clone(),
            |agenda, shown, _, cx| {
                let heading = cx.theme().accent;
                shown
                    .map(|ix| {
                        let row = div()
                            .w_full()
                            .h(agenda.sizes[ix].height)
                            .px_3()
                            .flex()
                            .items_center();
                        if ix % 4 == 0 {
                            row.bg(heading).child(format!("Day {}", ix / 4 + 1))
                        } else {
                            row.child(format!("Slot {}", ix % 4))
                        }
                    })
                    .collect()
            },
        )
    }
}
```

### Rows with columns

A row can be any layout, such as a run of cells that reads like a table.

```rust
use std::rc::Rc;

use isonomic_ui::component::{ActiveTheme as _, h_flex, v_virtual_list};
use isonomic_ui::*;

struct Readings {
    sizes: Rc<Vec<Size<Pixels>>>,
}

impl Render for Readings {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_virtual_list(
            cx.entity(),
            "readings",
            self.sizes.clone(),
            |_, shown, _, cx| {
                let line = cx.theme().border;
                shown
                    .map(|row| {
                        let cells = ["Sensor", "Min", "Max", "Mean"]
                            .map(|column| div().flex_1().px_2().child(format!("{column} {row}")));
                        h_flex()
                            .h(px(36.))
                            .border_b_1()
                            .border_color(line)
                            .children(cells)
                    })
                    .collect()
            },
        )
    }
}
```

## Scroll Handling

### Adding scrollbars

The list scrolls by itself; scrollbars come from the `ScrollableElement`
trait on a stateful container around it, driven by the same
`VirtualListScrollHandle` the list tracks.

```rust
use std::rc::Rc;

use isonomic_ui::component::scroll::{ScrollableElement as _, ScrollbarAxis};
use isonomic_ui::component::{ActiveTheme as _, VirtualListScrollHandle, v_flex, v_virtual_list};
use isonomic_ui::*;

struct Inventory {
    sizes: Rc<Vec<Size<Pixels>>>,
    scroll: VirtualListScrollHandle,
}

impl Render for Inventory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let list = v_virtual_list(
            cx.entity(),
            "stock",
            self.sizes.clone(),
            |_, shown, _, _| {
                shown
                    .map(|ix| div().h(px(30.)).child(format!("Part {ix}")))
                    .collect()
            },
        )
        .track_scroll(&self.scroll)
        .p_3()
        .border_1()
        .border_color(cx.theme().border);
        v_flex()
            .id("stock-frame")
            .relative()
            .size_full()
            .child(list)
            .scrollbar(&self.scroll, ScrollbarAxis::Vertical)
    }
}
```

### Scrolling from code

The handle scrolls to an index with a `ScrollStrategy`, jumps to the end,
and, through the GPUI `ScrollHandle` it wraps, reads or sets the offset.

```rust
use isonomic_ui::component::VirtualListScrollHandle;
use isonomic_ui::*;

fn show_top(handle: &VirtualListScrollHandle, ix: usize) {
    handle.scroll_to_item(ix, ScrollStrategy::Top);
}

fn show_centered(handle: &VirtualListScrollHandle, ix: usize) {
    handle.scroll_to_item(ix, ScrollStrategy::Center);
}

fn show_last(handle: &VirtualListScrollHandle) {
    handle.scroll_to_bottom();
}

fn nudge_down(handle: &VirtualListScrollHandle, by: Pixels) {
    let at = handle.offset();
    handle.set_offset(point(at.x, at.y - by));
}
```

### Scrolling in both directions

When rows are wider than the view, scroll sideways too and show both
scrollbars.

```rust
use std::rc::Rc;

use isonomic_ui::component::scroll::{ScrollableElement as _, ScrollbarAxis};
use isonomic_ui::component::{ActiveTheme as _, VirtualListScrollHandle, h_flex, v_virtual_list};
use isonomic_ui::*;

struct Timeline {
    sizes: Rc<Vec<Size<Pixels>>>,
    scroll: VirtualListScrollHandle,
}

impl Render for Timeline {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let list = v_virtual_list(
            cx.entity(),
            "hours",
            self.sizes.clone(),
            |_, shown, _, cx| {
                let slot = cx.theme().secondary;
                shown
                    .map(|row| {
                        h_flex().gap_1().children((0..24).map(|hour| {
                            div()
                                .min_w(px(80.))
                                .h(px(28.))
                                .bg(slot)
                                .child(format!("{row}:{hour:02}"))
                        }))
                    })
                    .collect()
            },
        )
        .track_scroll(&self.scroll);
        div()
            .id("hours-frame")
            .size_full()
            .child(list)
            .scrollbar(&self.scroll, ScrollbarAxis::Both)
    }
}
```

## Performance Optimization

### Rendering only what is in view

The closure runs for the visible range alone, usually a few dozen
indices, however long the data is. Costly work for one row therefore only
happens for rows on screen.

```rust
use std::rc::Rc;

use isonomic_ui::component::v_virtual_list;
use isonomic_ui::*;

struct Archive {
    total: usize,
    sizes: Rc<Vec<Size<Pixels>>>,
    last_range: std::ops::Range<usize>,
}

impl Render for Archive {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_virtual_list(
            cx.entity(),
            "archive",
            self.sizes.clone(),
            |archive, shown, _, _| {
                archive.last_range = shown.clone();
                let total = archive.total;
                shown
                    .map(|ix| div().h(px(24.)).child(format!("{ix} of {total}")))
                    .collect()
            },
        )
    }
}
```

### Memory

The list keeps memory flat as data grows:

- only items in view become elements
- the visible range is worked out from the declared sizes, not measured
- what scrolls out of view is dropped again

Keep the data itself compact, since a million entries still live in your
view even when only twenty are drawn.

### Caching computed heights

When height depends on content, work it out once per item and keep it,
then rebuild the sizes vector only when content changes.

```rust
use std::rc::Rc;

use isonomic_ui::*;

struct Note {
    body: SharedString,
    height: Option<Pixels>,
}

fn note_height(note: &mut Note) -> Pixels {
    *note
        .height
        .get_or_insert_with(|| px(24. + note.body.lines().count() as f32 * 18.))
}

fn note_sizes(notes: &mut [Note]) -> Rc<Vec<Size<Pixels>>> {
    Rc::new(
        notes
            .iter_mut()
            .map(|note| size(px(360.), note_height(note)))
            .collect(),
    )
}
```

## Examples

### File explorer

Sizes follow the kind of entry, and a click selects the row.

```rust
use std::rc::Rc;

use isonomic_ui::component::{ActiveTheme as _, Icon, IconName, h_flex, v_virtual_list};
use isonomic_ui::prelude::FluentBuilder as _;
use isonomic_ui::*;

struct Entry {
    name: SharedString,
    folder: bool,
}

struct Explorer {
    entries: Vec<Entry>,
    sizes: Rc<Vec<Size<Pixels>>>,
    selected: Option<usize>,
}

impl Explorer {
    fn measure(&mut self) {
        let height = |entry: &Entry| if entry.folder { px(36.) } else { px(28.) };
        self.sizes = Rc::new(
            self.entries
                .iter()
                .map(|e| size(px(400.), height(e)))
                .collect(),
        );
    }
}

impl Render for Explorer {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_virtual_list(
            cx.entity(),
            "files",
            self.sizes.clone(),
            |explorer, shown, _, cx| {
                let (picked, hover) = (cx.theme().accent, cx.theme().secondary_hover);
                shown
                    .map(|ix| {
                        let entry = &explorer.entries[ix];
                        let icon = if entry.folder {
                            IconName::Folder
                        } else {
                            IconName::File
                        };
                        h_flex()
                            .id(ix)
                            .h(explorer.sizes[ix].height)
                            .px_3()
                            .gap_2()
                            .when(explorer.selected == Some(ix), |row| row.bg(picked))
                            .hover(move |style| style.bg(hover))
                            .child(Icon::new(icon))
                            .child(entry.name.clone())
                            .on_click(cx.listener(move |explorer, _, _, cx| {
                                explorer.selected = Some(ix);
                                cx.notify();
                            }))
                    })
                    .collect()
            },
        )
    }
}
```

### Chat that follows new messages

After adding a message, rebuild the sizes and scroll to the bottom if the
reader was following along.

```rust
use std::rc::Rc;

use isonomic_ui::component::{ActiveTheme as _, VirtualListScrollHandle, v_flex, v_virtual_list};
use isonomic_ui::*;

struct Message {
    author: SharedString,
    text: SharedString,
}

struct Chat {
    messages: Vec<Message>,
    sizes: Rc<Vec<Size<Pixels>>>,
    scroll: VirtualListScrollHandle,
    follow: bool,
}

impl Chat {
    fn push(&mut self, message: Message, cx: &mut Context<Self>) {
        self.messages.push(message);
        let height = |m: &Message| px(44. + m.text.lines().count().saturating_sub(1) as f32 * 18.);
        self.sizes = Rc::new(
            self.messages
                .iter()
                .map(|m| size(px(360.), height(m)))
                .collect(),
        );
        if self.follow {
            self.scroll.scroll_to_bottom();
        }
        cx.notify();
    }
}

impl Render for Chat {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let quiet = cx.theme().muted_foreground;
        let list = v_virtual_list(
            cx.entity(),
            "chat",
            self.sizes.clone(),
            move |chat, shown, _, _| {
                shown
                    .map(|ix| {
                        let message = &chat.messages[ix];
                        let author = div()
                            .text_xs()
                            .text_color(quiet)
                            .child(message.author.clone());
                        v_flex()
                            .px_4()
                            .py_1()
                            .child(author)
                            .child(message.text.clone())
                    })
                    .collect()
            },
        )
        .track_scroll(&self.scroll)
        .flex_1();
        v_flex()
            .size_full()
            .child(list)
            .child(div().h(px(56.)).border_t_1().child("Reply…"))
    }
}
```

### Grid with a fixed header

The header row sits outside the list, so it stays put while rows scroll
beneath it; both share the column widths.

```rust
use std::rc::Rc;

use isonomic_ui::component::{ActiveTheme as _, h_flex, v_flex, v_virtual_list};
use isonomic_ui::*;

struct Grid {
    columns: Vec<(SharedString, Pixels)>,
    rows: Vec<Vec<SharedString>>,
}

impl Render for Grid {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let header = h_flex()
            .h(px(36.))
            .bg(theme.secondary)
            .border_b_1()
            .border_color(theme.border);
        let header = header.children(self.columns.iter().map(|(title, width)| {
            div()
                .w(*width)
                .px_2()
                .font_weight(FontWeight::SEMIBOLD)
                .child(title.clone())
        }));
        let sizes = Rc::new(vec![size(px(720.), px(30.)); self.rows.len()]);
        let body = v_virtual_list(cx.entity(), "grid-rows", sizes, |grid, shown, _, _| {
            shown
                .map(|ix| {
                    let cells = grid.rows[ix].iter().zip(&grid.columns);
                    h_flex().h(px(30.)).children(
                        cells
                            .map(|(value, (_, width))| div().w(*width).px_2().child(value.clone())),
                    )
                })
                .collect()
        })
        .flex_1();
        v_flex().size_full().child(header).child(body)
    }
}
```

## Best Practices

1. **Sizes up front**: work out item sizes before rendering whenever you
   can.
2. **When to reach for it**: any list longer than a screen or two.
3. **Light closures**: keep heavy work out of the item closure.
4. **State apart**: keep per-item state in your view, not in elements.
5. **Edge cases**: handle an empty list and a list that fits on screen.
6. **Testing**: try small and very large datasets and scroll to both ends.

## Performance Tips

1. **Measure once**: compute sizes when data changes, not on every frame.
2. **Stable ids**: keep the list id and the closure stable between renders.
3. **Batch changes**: apply several data changes, then notify once.
4. **Cheap rows**: keep each row's element tree small.
5. **Watch memory**: keep an eye on the data itself for very large sets.
