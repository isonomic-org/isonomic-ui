# List

A scrolling list that only lays out the rows in view, so thousands of
entries stay fast. It offers sections with headers and footers, a search
box, a selected row, loading and empty views, and asks for more rows near
the end. A delegate of yours says how many rows there are and how each
looks.

## Import

```rust
use isonomic_ui::component::IndexPath;
use isonomic_ui::component::list::{
    List, ListDelegate, ListEvent, ListItem, ListSeparatorItem, ListState,
};
```

## Usage

### A simple list

Implement `ListDelegate` on the type that owns your rows. Three methods are
required: the row count, how a row renders, and where to store the
selection. Wrap the delegate in a `ListState` entity, then render it with
`List`.

```rust
use isonomic_ui::component::IndexPath;
use isonomic_ui::component::label::Label;
use isonomic_ui::component::list::{List, ListDelegate, ListItem, ListState};
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

struct Fruits {
    names: Vec<SharedString>,
    chosen: Option<IndexPath>,
}

impl ListDelegate for Fruits {
    type Item = ListItem;

    fn set_selected_index(
        &mut self,
        chosen: Option<IndexPath>,
        _: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) {
        self.chosen = chosen;
        cx.notify();
    }

    fn items_count(&self, _: usize, _: &App) -> usize {
        self.names.len()
    }

    fn render_item(
        &mut self,
        path: IndexPath,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) -> Option<ListItem> {
        let name = self.names.get(path.row)?.clone();
        Some(
            ListItem::new(path)
                .selected(self.chosen == Some(path))
                .child(Label::new(name)),
        )
    }
}

fn fruit_list(fruits: Fruits, window: &mut Window, cx: &mut App) -> Entity<ListState<Fruits>> {
    cx.new(|cx| ListState::new(fruits, window, cx))
}

fn fruit_panel(list: &Entity<ListState<Fruits>>) -> impl IntoElement {
    v_flex().h(px(240.)).child(List::new(list).flex_1())
}
```

A list takes its height from its parent: set one (`size_full()` or
`h(px(...))`); without one the list is zero pixels tall.

### Sections

Return more than one from `sections_count` and give sections a header and,
optionally, a footer. An `IndexPath` holds a row's section and row. Empty
sections are skipped, header and footer included.

```rust
use isonomic_ui::component::list::{ListDelegate, ListItem, ListState};
use isonomic_ui::component::{ActiveTheme as _, Icon, IconName, IndexPath, h_flex};
use isonomic_ui::*;

struct Inbox {
    groups: Vec<Vec<SharedString>>,
}

impl ListDelegate for Inbox {
    type Item = ListItem;

    fn sections_count(&self, _: &App) -> usize {
        self.groups.len()
    }

    fn items_count(&self, section: usize, _: &App) -> usize {
        self.groups[section].len()
    }

    fn render_section_header(
        &mut self,
        section: usize,
        _: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> Option<impl IntoElement> {
        let (icon, title) = match section {
            0 => (IconName::Bell, "Unread"),
            _ => (IconName::Inbox, "Earlier"),
        };
        let header = h_flex().gap_1p5().px_2().py_1().text_xs();
        Some(
            header
                .text_color(cx.theme().muted_foreground)
                .child(Icon::new(icon))
                .child(title),
        )
    }

    fn render_section_footer(
        &mut self,
        section: usize,
        _: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> Option<impl IntoElement> {
        let count = self.groups[section].len();
        let footer = div().px_2().pb_2().text_xs();
        Some(
            footer
                .text_color(cx.theme().muted_foreground)
                .child(format!("{count} messages")),
        )
    }

    fn render_item(
        &mut self,
        at: IndexPath,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) -> Option<ListItem> {
        let subject = self.groups[at.section].get(at.row)?.clone();
        Some(ListItem::new(at).child(subject))
    }

    fn set_selected_index(
        &mut self,
        _: Option<IndexPath>,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) {
    }
}
```

### Rows with an icon and a trailing action

A row holds any element. `suffix` puts one at the far end, such as a menu
button, and `on_click` reacts to presses. Call this from `render_item` with
its `cx`, so `cx.listener` reaches the list state.

```rust
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::component::list::{ListDelegate, ListItem, ListState};
use isonomic_ui::component::{Icon, IconName, IndexPath, Sizable as _, h_flex};
use isonomic_ui::*;

fn report_row<D: ListDelegate>(
    at: IndexPath,
    title: SharedString,
    selected: bool,
    cx: &mut Context<ListState<D>>,
) -> ListItem {
    let label = h_flex()
        .gap_2()
        .child(Icon::new(IconName::FileText))
        .child(title);
    ListItem::new(at)
        .selected(selected)
        .child(label)
        .suffix(move |_, _| {
            Button::new(("report-more", at.row))
                .ghost()
                .xsmall()
                .icon(IconName::Ellipsis)
        })
        .on_click(cx.listener(move |list, _, window, cx| {
            list.set_selected_index(Some(at), window, cx);
        }))
}
```

### Searching

Build the state with `searchable(true)` to put a search box above the rows.
Each change to the query calls `perform_search`; narrow your rows there and
return a task, which can be `Task::ready(())` when the work is synchronous.
`search_placeholder` on `List` sets the hint in the empty box.

```rust
use isonomic_ui::component::IndexPath;
use isonomic_ui::component::list::{ListDelegate, ListItem, ListState};
use isonomic_ui::*;

struct Cities {
    every: Vec<SharedString>,
    shown: Vec<SharedString>,
}

impl ListDelegate for Cities {
    type Item = ListItem;

    fn perform_search(
        &mut self,
        query: &str,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) -> Task<()> {
        let needle = query.to_lowercase();
        self.shown = self
            .every
            .iter()
            .filter(|city| city.to_lowercase().contains(&needle))
            .cloned()
            .collect();
        Task::ready(())
    }

    fn items_count(&self, _: usize, _: &App) -> usize {
        self.shown.len()
    }

    fn render_item(
        &mut self,
        at: IndexPath,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) -> Option<ListItem> {
        self.shown
            .get(at.row)
            .map(|city| ListItem::new(at).child(city.clone()))
    }

    fn set_selected_index(
        &mut self,
        _: Option<IndexPath>,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) {
    }
}

fn city_list(cities: Cities, window: &mut Window, cx: &mut App) -> Entity<ListState<Cities>> {
    cx.new(|cx| ListState::new(cities, window, cx).searchable(true))
}
```

### Loading

While `loading` returns `true` the list shows a loading view instead of its
rows: a few skeleton bars unless you override `render_loading`.

```rust
use isonomic_ui::component::IndexPath;
use isonomic_ui::component::list::{ListDelegate, ListItem, ListState};
use isonomic_ui::component::skeleton::Skeleton;
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

struct Orders {
    rows: Vec<SharedString>,
    fetching: bool,
}

impl ListDelegate for Orders {
    type Item = ListItem;

    fn loading(&self, _: &App) -> bool {
        self.fetching
    }

    fn render_loading(
        &mut self,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) -> impl IntoElement {
        v_flex()
            .gap_2()
            .p_3()
            .child(Skeleton::new().h_5().w_full())
            .child(Skeleton::new().h_5().w_1_2())
    }

    fn items_count(&self, _: usize, _: &App) -> usize {
        self.rows.len()
    }

    fn render_item(
        &mut self,
        at: IndexPath,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) -> Option<ListItem> {
        self.rows
            .get(at.row)
            .map(|order| ListItem::new(at).child(order.clone()))
    }

    fn set_selected_index(
        &mut self,
        _: Option<IndexPath>,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) {
    }
}
```

### Loading more as the reader scrolls

Return `true` from `has_more` while further rows exist. When fewer than
`load_more_threshold` entries remain below the view, the list calls
`load_more`. It may be called again before your fetch returns, so keep a
flag that ignores repeat calls.

```rust
use std::time::Duration;

use isonomic_ui::component::IndexPath;
use isonomic_ui::component::list::{ListDelegate, ListItem, ListState};
use isonomic_ui::*;

struct Feed {
    posts: Vec<SharedString>,
    fetching: bool,
    finished: bool,
}

impl ListDelegate for Feed {
    type Item = ListItem;

    fn has_more(&self, _: &App) -> bool {
        !self.finished
    }

    fn load_more_threshold(&self) -> usize {
        12
    }

    fn load_more(&mut self, window: &mut Window, cx: &mut Context<ListState<Self>>) {
        if self.fetching {
            return;
        }
        self.fetching = true;
        cx.spawn_in(window, async move |list, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(600))
                .await;
            list.update_in(cx, |list, _, cx| {
                let feed = list.delegate_mut();
                let next = feed.posts.len();
                feed.posts
                    .extend((next..next + 50).map(|n| format!("Post {n}").into()));
                feed.finished = feed.posts.len() >= 500;
                feed.fetching = false;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn items_count(&self, _: usize, _: &App) -> usize {
        self.posts.len()
    }

    fn render_item(
        &mut self,
        at: IndexPath,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) -> Option<ListItem> {
        self.posts
            .get(at.row)
            .map(|post| ListItem::new(at).child(post.clone()))
    }

    fn set_selected_index(
        &mut self,
        _: Option<IndexPath>,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) {
    }
}
```

### Events

`ListState` emits a `ListEvent`: `Select` as the highlight moves, `Confirm`
on a click or `Enter`, and `Cancel` on `Escape`. Subscribe from the view
that owns the state and keep the subscription alive.

```rust
use isonomic_ui::component::list::{ListDelegate, ListEvent, ListState};
use isonomic_ui::*;

struct Picker<D: ListDelegate> {
    list: Entity<ListState<D>>,
    last: SharedString,
    _events: Subscription,
}

impl<D: ListDelegate> Picker<D> {
    fn new(list: Entity<ListState<D>>, cx: &mut Context<Self>) -> Self {
        let events = cx.subscribe(&list, |picker, _, event: &ListEvent, cx| {
            picker.last = match event {
                ListEvent::Select(at) => format!("moved to row {}", at.row),
                ListEvent::Confirm(at) => format!("opened row {}", at.row),
                ListEvent::Cancel => "closed without a choice".to_string(),
            }
            .into();
            cx.notify();
        });
        Self {
            list,
            last: "nothing yet".into(),
            _events: events,
        }
    }
}
```

### Row styles

`ListItem` covers the common looks: a plain row that highlights on hover, a
selected row, a row with a check mark once confirmed, and a disabled row.
`ListSeparatorItem` draws a divider between rows.

```rust
use isonomic_ui::component::list::{ListItem, ListSeparatorItem};
use isonomic_ui::component::{IconName, IndexPath};
use isonomic_ui::*;

fn plain(at: IndexPath, selected: bool) -> ListItem {
    ListItem::new(at).selected(selected).child("Draft")
}

fn checked(at: IndexPath, confirmed: bool) -> ListItem {
    ListItem::new(at)
        .check_icon(IconName::Check)
        .confirmed(confirmed)
        .child("Published")
}

fn unavailable(at: IndexPath) -> ListItem {
    ListItem::new(at).disabled(true).child("Archived")
}

fn divider() -> ListSeparatorItem {
    ListSeparatorItem::new()
}
```

### Reordering by drag and drop

`ListItem` is an interactive element, so GPUI's `on_drag`, `drag_over` and
`on_drop` work on it directly. The dragged value renders the preview that
follows the pointer; `on_drop` hands it to the row it lands on.

```rust
use isonomic_ui::component::list::{ListDelegate, ListItem, ListState};
use isonomic_ui::component::{ActiveTheme as _, IndexPath};
use isonomic_ui::*;

#[derive(Clone)]
struct DraggedTrack {
    from: usize,
    title: SharedString,
}

impl Render for DraggedTrack {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let chip = div().px_3().py_1().rounded(theme.radius);
        chip.bg(theme.secondary).child(self.title.clone())
    }
}

fn track_row<D: ListDelegate>(
    at: IndexPath,
    title: SharedString,
    cx: &mut Context<ListState<D>>,
    reorder: impl Fn(&mut D, usize, usize) + 'static,
) -> ListItem {
    let dragged = DraggedTrack {
        from: at.row,
        title: title.clone(),
    };
    ListItem::new(at)
        .child(title)
        .on_drag(dragged, |track, _, _, cx| cx.new(|_| track.clone()))
        .drag_over::<DraggedTrack>(|style, _, _, cx| style.bg(cx.theme().drop_target))
        .on_drop(cx.listener(move |list, track: &DraggedTrack, _, cx| {
            reorder(list.delegate_mut(), track.from, at.row);
            cx.notify();
        }))
}
```

### A custom empty view

`render_empty` replaces the default inbox icon shown when there are no
rows, for example after a search that matched nothing.

```rust
use isonomic_ui::component::list::{ListDelegate, ListItem, ListState};
use isonomic_ui::component::{ActiveTheme as _, Icon, IconName, IndexPath, v_flex};
use isonomic_ui::*;

struct Matches {
    rows: Vec<SharedString>,
}

impl ListDelegate for Matches {
    type Item = ListItem;

    fn render_empty(
        &mut self,
        _: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> impl IntoElement {
        let quiet = cx.theme().muted_foreground;
        v_flex()
            .size_full()
            .items_center()
            .justify_center()
            .gap_1()
            .text_color(quiet)
            .child(Icon::new(IconName::Search).size_10())
            .child("No matches, check the spelling")
    }

    fn items_count(&self, _: usize, _: &App) -> usize {
        self.rows.len()
    }

    fn render_item(
        &mut self,
        at: IndexPath,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) -> Option<ListItem> {
        self.rows
            .get(at.row)
            .map(|row| ListItem::new(at).child(row.clone()))
    }

    fn set_selected_index(
        &mut self,
        _: Option<IndexPath>,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) {
    }
}
```

## Configuration Options

### List configuration

`List` is `Styled` and `Sizable`. A maximum height caps its growth, its
padding sits inside the scroll area, and `scrollbar_visible(false)` hides
the scrollbar.

```rust
use isonomic_ui::component::Sizable as _;
use isonomic_ui::component::list::{List, ListDelegate, ListState};
use isonomic_ui::*;

fn compact_list<D: ListDelegate>(state: &Entity<ListState<D>>) -> impl IntoElement {
    List::new(state)
        .small()
        .max_h(px(320.))
        .p_1()
        .scrollbar_visible(false)
}
```

### Scrolling control

`scroll_to_item` brings a row into view with a `ScrollStrategy`. The
state's `set_selected_index` selects without scrolling, and
`scroll_to_selected_item` then scrolls to the selection.

```rust
use isonomic_ui::component::IndexPath;
use isonomic_ui::component::list::{ListDelegate, ListState};
use isonomic_ui::*;

fn reveal<D: ListDelegate>(
    state: &Entity<ListState<D>>,
    section: usize,
    window: &mut Window,
    cx: &mut App,
) {
    state.update(cx, |list, cx| {
        let first = IndexPath::new(0).section(section);
        list.scroll_to_item(first, ScrollStrategy::Center, window, cx);
        list.set_selected_index(Some(first), window, cx);
    });
}
```

## Examples

### Files and folders

A row can lay out several parts: here a folder or file icon with the name,
and the size in muted text at the right end.

```rust
use isonomic_ui::component::list::ListItem;
use isonomic_ui::component::{Icon, IconName, IndexPath, h_flex};
use isonomic_ui::prelude::FluentBuilder as _;
use isonomic_ui::*;

struct Entry {
    name: SharedString,
    folder: bool,
    bytes: Option<u64>,
}

fn entry_row(at: IndexPath, entry: &Entry, selected: bool, quiet: Hsla) -> ListItem {
    let icon = if entry.folder {
        IconName::Folder
    } else {
        IconName::File
    };
    let name = h_flex()
        .gap_2()
        .child(Icon::new(icon))
        .child(entry.name.clone());
    let line =
        h_flex()
            .w_full()
            .justify_between()
            .child(name)
            .when_some(entry.bytes, |line, bytes| {
                let size = format!("{} KB", bytes / 1024);
                line.child(div().text_xs().text_color(quiet).child(size))
            });
    ListItem::new(at).selected(selected).child(line)
}
```

Call it from `render_item` with `cx.theme().muted_foreground` as the muted
colour.

### People grouped by initial

One section per first letter, under a bold header; a `BTreeMap` keyed by
initial yields the groups in order.

```rust
use isonomic_ui::component::list::{ListDelegate, ListItem, ListState};
use isonomic_ui::component::{ActiveTheme as _, IndexPath};
use isonomic_ui::*;

struct People {
    groups: Vec<(char, Vec<SharedString>)>,
}

impl ListDelegate for People {
    type Item = ListItem;

    fn sections_count(&self, _: &App) -> usize {
        self.groups.len()
    }

    fn items_count(&self, section: usize, _: &App) -> usize {
        self.groups[section].1.len()
    }

    fn render_section_header(
        &mut self,
        section: usize,
        _: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> Option<impl IntoElement> {
        let initial = self.groups.get(section)?.0;
        let header = div()
            .px_3()
            .py_1p5()
            .border_b_1()
            .font_weight(FontWeight::BOLD);
        Some(
            header
                .border_color(cx.theme().border)
                .child(initial.to_string()),
        )
    }

    fn render_item(
        &mut self,
        at: IndexPath,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) -> Option<ListItem> {
        let name = self.groups[at.section].1.get(at.row)?.clone();
        Some(ListItem::new(at).child(name))
    }

    fn set_selected_index(
        &mut self,
        _: Option<IndexPath>,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) {
    }
}
```

## Scroll bounce

```rust
use isonomic_ui::component::list::{List, ListDelegate, ListState};
use isonomic_ui::*;

fn springy<D: ListDelegate>(state: &Entity<ListState<D>>) -> impl IntoElement {
    List::new(state).scroll_bounce(true)
}
```

With `scroll_bounce(true)` a list taller than its view stretches past its
ends and springs back under pixel-precise scrolling such as a trackpad; a
notched mouse wheel scrolls by lines and never bounces. A fresh precise
gesture takes over the spring, a wheel turn cancels it. The scroll position
and the scrollbar stay within range, and a list that fits has nothing to
bounce. It is enabled by default on macOS, iOS and Android and disabled
elsewhere; the kit's reduced-motion setting removes the stretch.
