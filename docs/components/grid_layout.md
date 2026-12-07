# Grid layout

Places items on a grid of equal columns and fixed-height rows, and lets the
user rearrange them by dragging, resizing or using the keyboard. Moving an
item pushes its neighbours aside, items rise to fill gaps that open above
them, and locked items stay put while the rest flow around. It suits
dashboards, widget boards and any surface whose arrangement belongs to the
user.

## Import

```rust
use isonomic_ui::component::grid_layout::{
    GridArea, GridItem, GridLayoutEvent, GridLayoutState, grid_drag_handle, grid_layout,
};
```

## Usage

Keep one `GridLayoutState` in your view with the grid's rules and the
starting areas. When rendering, give every `GridItem` the id of its area.

```rust
use isonomic_ui::component::grid_layout::{GridArea, GridItem, GridLayoutState, grid_layout};
use isonomic_ui::*;

struct OpsBoard {
    grid: Entity<GridLayoutState>,
}

impl OpsBoard {
    fn new(cx: &mut Context<Self>) -> Self {
        let grid = cx.new(|cx| {
            GridLayoutState::new(cx).default_areas([
                GridArea::new("uptime").col_span(4).row_span(3),
                GridArea::new("latency").col(4).col_span(8).row_span(3),
                GridArea::new("alerts").row(3).col_span(12).row_span(2),
            ])
        });
        Self { grid }
    }
}

impl Render for OpsBoard {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        grid_layout("ops", &self.grid, cx)
            .item(GridItem::new("uptime").child("99.98% this month"))
            .item(GridItem::new("latency").child("p95 at 180 ms"))
            .item(GridItem::new("alerts").child("No open alerts"))
    }
}
```

An area counts cells from zero. `col` and `row` give its top-left cell;
`col_span` sets its width in columns and `row_span` its height in rows.
Items with no matching area are not drawn.

The grid takes the full width of its parent and grows as tall as its rows
need. Put it in a scrolling container when the rows may not fit the window.

## Grid rules

Rules come first in the builder chain: `default_areas` settles the areas
against whatever rules were set before it.

```rust
use isonomic_ui::component::grid_layout::{GridArea, GridLayoutState};
use isonomic_ui::*;

fn six_columns(areas: Vec<GridArea>, cx: &mut App) -> Entity<GridLayoutState> {
    cx.new(|cx| {
        GridLayoutState::new(cx)
            .cols(6)
            .prevent_collision(true)
            .compaction(None)
            .default_areas(areas)
    })
}
```

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `cols` | `usize` | `12` | How many equal columns share the width. |
| `compaction` | `Option<Axis>` | `Some(Axis::Vertical)` | Which way items drift to fill gaps; `None` leaves them where they are dropped. |
| `prevent_collision` | `bool` | `false` | Refuses a move or resize that would overlap, instead of pushing others. |
| `draggable` | `bool` | `true` | Whether items can be moved. |
| `resizable` | `bool` | `true` | Whether items can be resized. |

Every rule has a `set_*` twin for changing it later. `set_draggable` and
`set_resizable` are the usual way to put a board into, or out of, edit
mode.

Spacing and row height are set on the element, not the state:

```rust
use isonomic_ui::component::grid_layout::{GridItem, GridLayoutState, grid_layout};
use isonomic_ui::*;

fn tall_rows(state: &Entity<GridLayoutState>, cx: &App) -> impl IntoElement {
    grid_layout("roomy", state, cx)
        .row_height(rems(4.))
        .gap_x_6()
        .gap_y_3()
        .item(GridItem::new("summary").child("Summary"))
}
```

With no gap given, the spacing comes from the theme's medium size. Rows are
`2.5rem` high unless set, so they scale with the application's zoom.

## Item limits

`min_span` and `max_span` bound how far an item can be resized. A
`locked` item cannot be moved, resized or pushed; the others route around
it.

```rust
use isonomic_ui::component::grid_layout::GridArea;

fn limited_areas() -> Vec<GridArea> {
    vec![
        GridArea::new("chart")
            .col_span(8)
            .row_span(5)
            .min_span(4, 3)
            .max_span(12, 8),
        GridArea::new("pinned")
            .col(8)
            .col_span(4)
            .row_span(2)
            .locked(true),
    ]
}
```

## Saving the layout

`GridArea` implements serde's `Serialize` and `Deserialize`, so the
arrangement can be stored as it is. Listen for `GridLayoutEvent::Change` to
save after each edit, and restore with `default_areas` or `set_areas`.

```rust
use isonomic_ui::component::grid_layout::{GridArea, GridLayoutEvent, GridLayoutState};
use isonomic_ui::*;

struct SavedBoard {
    grid: Entity<GridLayoutState>,
    stored: Vec<GridArea>,
    _persist: Subscription,
}

impl SavedBoard {
    fn persist(grid: &Entity<GridLayoutState>, cx: &mut Context<Self>) -> Subscription {
        cx.subscribe(grid, |this, _grid, event: &GridLayoutEvent, _cx| {
            if let GridLayoutEvent::Change(areas) = event {
                this.stored = areas.clone();
            }
        })
    }

    fn restore(&mut self, cx: &mut Context<Self>) {
        let stored = self.stored.clone();
        self.grid.update(cx, |grid, cx| grid.set_areas(stored, cx));
    }
}
```

`Change` fires when a drag or resize is released, when a keyboard command
alters the layout, and after either `move_item` or `resize_item` is
called. Each drag is reported once, on release, not on every pointer step. `set_areas` stays silent,
since your code already knows the layout it passed in. The event enum is
`#[non_exhaustive]`: match it with `if let` or a catch-all arm.

## Following the selection

`GridLayoutEvent::Select` carries the id of the item the user selects,
whether by pressing it or with Tab and Shift-Tab, and fires only when the
selection changes. An inspector panel can follow it directly:

```rust
use isonomic_ui::component::grid_layout::{GridLayoutEvent, GridLayoutState};
use isonomic_ui::*;

struct Inspector {
    focused_tile: Option<SharedString>,
}

impl Inspector {
    fn follow(grid: &Entity<GridLayoutState>, cx: &mut Context<Self>) -> Subscription {
        cx.subscribe(grid, |this, _grid, event: &GridLayoutEvent, cx| {
            if let GridLayoutEvent::Select(id) = event {
                this.focused_tile = id.clone();
                cx.notify();
            }
        })
    }
}
```

To change the selection from code without the event, call
`set_selected_item`.

## Narrow windows

`reflow(cols)` draws the items over fewer columns while the stored layout
stays untouched, for example a single column on small screens:

```rust
use isonomic_ui::component::grid_layout::{GridItem, GridLayoutState, grid_layout};
use isonomic_ui::prelude::FluentBuilder as _;
use isonomic_ui::*;

fn adaptive(state: &Entity<GridLayoutState>, window: &Window, cx: &App) -> impl IntoElement {
    let narrow = window.viewport_size().width < px(640.);
    grid_layout("adaptive", state, cx)
        .when(narrow, |grid| grid.reflow(1))
        .item(GridItem::new("feed").child("Activity"))
}
```

A reflowed grid cannot be edited, so nothing is saved at the narrow width,
but items can still be selected.

## Drag handle

Normally the whole item is the grip. When its content needs the pointer
itself, such as a chart or a table, set `drag_handle_only` and wrap the part
that should move it, usually the header, in `grid_drag_handle`:

```rust
use isonomic_ui::component::grid_layout::{GridItem, GridLayoutState, grid_drag_handle};
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

fn table_tile(state: &Entity<GridLayoutState>) -> GridItem {
    let header = grid_drag_handle(state, "invoices")
        .px_3()
        .py_2()
        .child("Invoices");
    GridItem::new("invoices")
        .drag_handle_only(true)
        .child(v_flex().size_full().child(header).child("Rows of invoices"))
}
```

## Programmatic changes

```rust
use isonomic_ui::component::grid_layout::GridLayoutState;
use isonomic_ui::*;

fn promote_chart(state: &Entity<GridLayoutState>, cx: &mut App) -> bool {
    state.update(cx, |grid, cx| {
        let moved = grid.move_item("chart", 0, 0, cx);
        let grown = grid.resize_item("chart", 12, 4, cx);
        moved || grown
    })
}
```

Both go through the same pushing and compaction as a drag, and return
whether anything changed.

## Appearance

`grid_layout` draws a dashed outline at the spot a dragged item would
drop into, a corner grip on every resizable item, a lifted look on the
item being dragged, and the theme's move animation, which respects the
reduced-motion setting. In edit mode, a ring in the primary colour marks
the selected item, so an editor can show which tile its settings
refer to; when the keyboard is driving, the focus ring replaces it. A
read-only grid shows no selection. Each look can be replaced: see
`placeholder`, `resize_handle`, `transition`, `dragging_item`,
`focused_item` and `selected_item` on the builder.

Each `GridItem` has no surface of its own; its child provides one, typically
a card or a group box. Match the item's corner radius to the child's, so
the lifted shadow and the rings share its corners.

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::grid_layout::GridItem;
use isonomic_ui::*;

fn rounded_tile(cx: &App) -> GridItem {
    let theme = cx.theme();
    let card = div()
        .size_full()
        .p_3()
        .bg(theme.background)
        .rounded(theme.radius_lg);
    GridItem::new("weather")
        .rounded(theme.radius_lg)
        .child(card.child("Sunny, 21 C"))
}
```

## Keyboard

Pressing an item selects it and gives the grid focus. While the grid has
focus:

| Key | Action |
| --- | --- |
| `Tab` / `Shift-Tab` | Selects the following or preceding item, left to right and top to bottom; beyond the last or first, focus leaves the grid. |
| Arrow keys | Moves the selected item by one cell. |
| `Shift` + arrow keys | Grows or shrinks the selected item by one cell. |
| `Escape` | Cancels the drag under way. |

When a key has nothing to do, such as moving past the first column, it is
passed on to the surrounding view.

## Accessibility

The grid is a labelled group, announced as "Grid layout" unless you call
`accessibility_label` on it to say what it holds. Every item is its own
group and says when it is selected; name it with
`GridItem::accessibility_label`, normally its visible heading.

```rust
use isonomic_ui::component::grid_layout::{GridItem, GridLayoutState, grid_layout};
use isonomic_ui::*;

fn named(state: &Entity<GridLayoutState>, cx: &App) -> impl IntoElement {
    grid_layout("sales", state, cx)
        .accessibility_label("Sales overview")
        .item(
            GridItem::new("pipeline")
                .accessibility_label("Pipeline")
                .child("Pipeline"),
        )
}
```
