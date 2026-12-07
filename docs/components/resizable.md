# Resizable

Panels laid out side by side or stacked, with a divider between each pair
that can be dragged. Groups run horizontally or vertically, nest inside each
other, and respect each panel's smallest and largest size. They suit split
views, paned editors and dashboards people arrange to taste.

## Import

```rust
use isonomic_ui::component::resizable::{
    HandleEdge, ResizablePanel, ResizablePanelEvent, ResizablePanelGroup, ResizableState,
    h_resizable, resizable_panel, resize_handle, resize_handle_appearance, v_resizable,
};
```

## Usage

`h_resizable` builds a group whose panels sit side by side; `v_resizable`
stacks them. The argument is the group's id, which must be unique among its
siblings, since the group keeps its sizes under it.

```rust
use isonomic_ui::component::resizable::{h_resizable, resizable_panel};
use isonomic_ui::*;

fn split() -> impl IntoElement {
    div().size_full().child(
        h_resizable("mail-split")
            .on_resize(|state, _window, cx| {
                let widths = state.read(cx).sizes().clone();
                println!("widths now {widths:?}");
            })
            .child(resizable_panel().size(px(260.)).child("Folders"))
            .child(div().p_4().child("Message").into_any_element()),
    )
}
```

A panel built with `resizable_panel` takes a starting size; any element
passed straight to `child` becomes a panel that shares the remaining space.

```rust
use isonomic_ui::component::resizable::{resizable_panel, v_resizable};
use isonomic_ui::*;

fn stacked() -> impl IntoElement {
    div().size_full().child(
        v_resizable("query-and-results")
            .child(resizable_panel().size(px(140.)).child("Query"))
            .child(div().child("Results").into_any_element()),
    )
}
```

### Resize handle appearance

At rest a divider is a hairline. When the pointer reaches it a small
indicator grows on the line, then grows longer and firmer when pressed and
again while dragging, so the drag stays visible after the pointer drifts off
the narrow band.

`h_resizable`, `v_resizable` and the dock already use this look.
`resize_handle_appearance` returns it for a group built from the lower
level, or for a handle you assemble yourself:

```rust
use isonomic_ui::component::resizable::{ResizablePanelGroup, resize_handle_appearance};
use isonomic_ui::*;

fn plain_group() -> ResizablePanelGroup {
    ResizablePanelGroup::new("custom-group").with_handle_appearance(resize_handle_appearance())
}
```

How quickly the indicator moves comes from the theme's motion settings, and
with reduced motion it jumps straight to its new length.

### A handle on its own

For an edge that no group owns, such as an application's own sidebar, use
`resize_handle` by itself. The handle provides the band, the cursor and the
indicator; you decide what a drag changes. Start the drag with `on_drag`,
follow it on the container with `on_drag_move`, and add other listeners to
the handle as usual:

```rust
use isonomic_ui::component::InteractiveElementExt as _;
use isonomic_ui::component::resizable::{HandleEdge, resize_handle};
use isonomic_ui::*;

const NAV_WIDTH: Pixels = px(240.);

#[derive(Clone)]
struct DragNavEdge;

impl Render for DragNavEdge {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

struct Shell {
    nav_width: Pixels,
}

impl Render for Shell {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .relative()
            .h_full()
            .w(self.nav_width)
            .on_drag_move(cx.listener(|this, event: &DragMoveEvent<DragNavEdge>, _, cx| {
                this.nav_width = (event.event.position.x - event.bounds.left()).max(px(160.));
                cx.notify();
            }))
            .child("Navigation")
            .child(
                resize_handle("nav-edge", Axis::Horizontal)
                    .inside(HandleEdge::Trailing)
                    .on_drag(DragNavEdge, |drag, _, _, cx| cx.new(|_| drag.clone()))
                    .on_double_click(cx.listener(|this, _, _, cx| {
                        this.nav_width = NAV_WIDTH;
                        cx.notify();
                    })),
            )
    }
}
```

With `inside` the band stays wholly within its container, against the edge
you name; leave it out and the band sits across the border, split evenly
over both sides.
The band covers what is behind it, so while the pointer is on the band its
own container does not count as hovered; a container that must know listens
on the handle as well.

### Panel size constraints

```rust
use isonomic_ui::component::resizable::{ResizablePanel, resizable_panel};
use isonomic_ui::*;

fn bounded() -> ResizablePanel {
    resizable_panel()
        .size(px(220.))
        .size_range(px(180.)..px(420.))
        .child("Between 180 and 420 px")
}
```

### Fixed panels

Mark a panel `fixed` and it holds its size while the window or container
grows and shrinks; the remaining panels absorb the change, each by its
share. Dragging its own divider still changes it. This suits a side list or
an inspector whose chosen width should survive window resizes. It must have
a `size`.

```rust
use isonomic_ui::component::resizable::{ResizablePanel, resizable_panel};
use isonomic_ui::*;

fn inspector() -> ResizablePanel {
    resizable_panel()
        .size(px(300.))
        .size_range(px(220.)..px(520.))
        .fixed()
        .child("Inspector")
}
```

### Multiple panels

```rust
use isonomic_ui::component::resizable::{h_resizable, resizable_panel};
use isonomic_ui::*;

fn three_columns() -> impl IntoElement {
    h_resizable("triage")
        .child(
            resizable_panel()
                .size(px(180.))
                .size_range(px(140.)..px(260.))
                .child("Queues"),
        )
        .child(resizable_panel().child("Tickets"))
        .child(resizable_panel().size(px(280.)).child("Ticket detail"))
}
```

### Nested layouts

A group can be a panel of another group: pass it to `child`, or wrap it in
a sized panel.

```rust
use isonomic_ui::component::resizable::{h_resizable, resizable_panel, v_resizable};
use isonomic_ui::*;

fn nested() -> impl IntoElement {
    v_resizable("studio")
        .child(
            resizable_panel().size(px(320.)).child(
                h_resizable("studio-top")
                    .child(resizable_panel().size(px(240.)).child("Assets"))
                    .child(resizable_panel().child("Canvas")),
            ),
        )
        .child(resizable_panel().child("Timeline"))
}

fn nested_group() -> impl IntoElement {
    h_resizable("reader")
        .child(resizable_panel().size(px(220.)).child("Library"))
        .child(
            v_resizable("reader-right")
                .child(resizable_panel().size(px(200.)).child("Page"))
                .child(resizable_panel().child("Notes")),
        )
}
```

### Showing and hiding a panel

```rust
use isonomic_ui::component::resizable::{ResizablePanel, resizable_panel};
use isonomic_ui::*;

fn outline(show: bool) -> ResizablePanel {
    resizable_panel().visible(show).size(px(240.)).child("Outline")
}
```

### Panels with size limits

```rust
use isonomic_ui::component::resizable::{ResizablePanel, resizable_panel};
use isonomic_ui::*;

/// Never narrower than 120 px, otherwise free.
fn at_least() -> ResizablePanel {
    resizable_panel()
        .size_range(px(120.)..Pixels::MAX)
        .child("Grows freely")
}

/// Kept between two widths.
fn between() -> ResizablePanel {
    resizable_panel()
        .size_range(px(160.)..px(480.))
        .child("Kept in range")
}

/// The same minimum and maximum pin the panel to one size.
fn pinned() -> ResizablePanel {
    resizable_panel()
        .size(px(260.))
        .size_range(px(260.)..px(260.))
        .child("Always 260 px")
}
```

## Examples

### File browser

```rust
use isonomic_ui::component::resizable::{h_resizable, resizable_panel};
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

struct FileBrowser {
    show_places: bool,
}

impl Render for FileBrowser {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        h_resizable("file-browser")
            .child(
                resizable_panel()
                    .visible(self.show_places)
                    .size(px(220.))
                    .size_range(px(180.)..px(360.))
                    .child(
                        v_flex()
                            .p_3()
                            .gap_1()
                            .child("Places")
                            .child("Home")
                            .child("Projects")
                            .child("Shared with me"),
                    ),
            )
            .child(
                v_flex()
                    .p_3()
                    .gap_1()
                    .child("budget-2027.ods")
                    .child("site-plan.pdf")
                    .child("team-photo.jpg")
                    .into_any_element(),
            )
    }
}
```

### Editor layout

Give each group a `ResizableState` of its own when you want to read or set
its sizes from your view.

```rust
use isonomic_ui::component::resizable::{
    ResizableState, h_resizable, resizable_panel, v_resizable,
};
use isonomic_ui::*;

struct Workbench {
    columns: Entity<ResizableState>,
    left: Entity<ResizableState>,
    centre: Entity<ResizableState>,
}

impl Workbench {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            columns: cx.new(|_| ResizableState::default()),
            left: cx.new(|_| ResizableState::default()),
            centre: cx.new(|_| ResizableState::default()),
        }
    }
}

impl Render for Workbench {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        h_resizable("bench-columns")
            .with_state(&self.columns)
            .child(
                resizable_panel()
                    .size(px(280.))
                    .size_range(px(200.)..px(460.))
                    .child(
                        v_resizable("bench-left")
                            .with_state(&self.left)
                            .child(resizable_panel().size(px(240.)).child("Project"))
                            .child(resizable_panel().child("Symbols")),
                    ),
            )
            .child(
                resizable_panel().child(
                    v_resizable("bench-centre")
                        .with_state(&self.centre)
                        .child(resizable_panel().child("Editor"))
                        .child(
                            resizable_panel()
                                .size(px(160.))
                                .size_range(px(90.)..px(320.))
                                .child("Terminal"),
                        ),
                ),
            )
    }
}
```

### Dashboard

```rust
use isonomic_ui::component::resizable::{h_resizable, resizable_panel, v_resizable};
use isonomic_ui::*;

fn dashboard() -> impl IntoElement {
    v_resizable("ops-dashboard")
        .child(resizable_panel().size(px(96.)).child("Filters and date range"))
        .child(
            resizable_panel().child(
                h_resizable("ops-widgets")
                    .child(resizable_panel().size(px(320.)).child("Traffic chart"))
                    .child(resizable_panel().child("Incidents"))
                    .child(resizable_panel().size(px(240.)).child("On call")),
            ),
        )
        .child(resizable_panel().size(px(48.)).child("Status line"))
}
```

### Saving the layout

`ResizableState` emits `ResizablePanelEvent::Resized` when a drag ends.
Subscribe to it to store the sizes.

```rust
use isonomic_ui::component::resizable::{
    ResizablePanelEvent, ResizableState, h_resizable, resizable_panel,
};
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

struct Preferences {
    layout: Entity<ResizableState>,
    _resized: Subscription,
}

impl Preferences {
    fn new(cx: &mut Context<Self>) -> Self {
        let layout = cx.new(|_| ResizableState::default());
        let _resized = cx.subscribe(&layout, |this: &mut Self, _, event, cx| match event {
            ResizablePanelEvent::Resized => this.store(cx),
        });
        Self { layout, _resized }
    }

    fn store(&self, cx: &App) {
        let widths = self.layout.read(cx).sizes().clone();
        println!("remember {widths:?}");
    }
}

impl Render for Preferences {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        h_resizable("preferences")
            .with_state(&self.layout)
            .child(
                resizable_panel()
                    .size(px(200.))
                    .size_range(px(160.)..px(280.))
                    .child(
                        v_flex()
                            .p_3()
                            .gap_1()
                            .child("Account")
                            .child("Notifications")
                            .child("Privacy"),
                    ),
            )
            .child(resizable_panel().child(div().p_5().child("Chosen section")))
    }
}
```

## Best Practices

1. **One state per layout**: give independent groups their own
   `ResizableState`
2. **Set limits**: a sensible smallest and largest size keeps panels usable
3. **Remember the layout**: listen for `ResizablePanelEvent::Resized` and
   store the sizes
4. **Nest by passing groups**: a group passed to `child` becomes a panel
5. **Keep nesting shallow**: deep trees of groups cost layout time
6. **Leave room around handles**: a crowded divider is hard to grab

## Overview

Panels beside or above each other with a draggable divider between them,
with size limits and panels that can be hidden.

## When to use

- A list or navigation column beside the main work, whose width people want
  to adjust: runs beside output, files beside an editor, a conversation
  beside its details
- An editor above its output or log: nest a vertical group inside a panel
- A panel that should be put away and brought back: `visible(false)` hides
  it and the others take its space

## When not to use

- Two views people switch between rather than see together: use tabs or the
  `SegmentedSwitcher`
- Something that appears over the page briefly: a `Sheet`, a dialog or a
  `Popover` does that
- A box of fixed size whose content just needs to scroll: make it
  scrollable, and do the same in each panel whose content is long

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

Lay out a run list beside its output, with the output stacked over a log,
and put saved sizes back with `resize_panel` once the layout has been
measured.

```rust
use isonomic_ui::component::resizable::{
    ResizableState, h_resizable, resizable_panel, v_resizable,
};
use isonomic_ui::*;

struct RunsWorkspace {
    columns: Entity<ResizableState>,
}

impl RunsWorkspace {
    fn restore(&self, saved: &[Pixels], window: &mut Window, cx: &mut App) {
        self.columns.update(cx, |state, cx| {
            for (ix, size) in saved.iter().enumerate() {
                state.resize_panel(ix, *size, window, cx);
            }
        });
    }
}

impl Render for RunsWorkspace {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().h(px(480.)).child(
            h_resizable("runs-workspace")
                .with_state(&self.columns)
                .child(
                    resizable_panel()
                        .size(px(280.))
                        .size_range(px(200.)..px(480.))
                        .child("Runs"),
                )
                .child(
                    v_resizable("run-detail")
                        .child(resizable_panel().child("Output"))
                        .child(
                            resizable_panel()
                                .size(px(160.))
                                .size_range(px(80.)..px(360.))
                                .child("Log"),
                        ),
                ),
        )
    }
}
```

## More API reference

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `h_resizable` / `v_resizable` | `impl Into<ElementId>` | none | A group side by side or stacked; it takes all the room its parent has, so size the parent. |
| `ResizablePanelGroup::child` / `children` | `impl Into<ResizablePanel>` | none | Adds panels; any element or another group becomes a panel. |
| `ResizablePanelGroup::with_state` | `&Entity<ResizableState>` | own state | Shares sizes with your view; without it the group keeps them under its id. |
| `ResizablePanelGroup::on_resize` | `Fn(&Entity<ResizableState>, &mut Window, &mut App)` | none | Called as panels are resized. |
| `ResizablePanelGroup::size` | `Pixels` | fills | The group's size across its axis. |
| `ResizablePanel::size` | `impl Into<Pixels>` | shares the rest | The starting size. |
| `ResizablePanel::size_range` | `impl Into<Range<Pixels>>` | `0..MAX` | The smallest and largest size. |
| `ResizablePanel::fixed` | none | off | Keeps its size when the container changes. |
| `ResizablePanel::visible` | `bool` | `true` | Hides the panel; its neighbours take the room. |
| `ResizableState::sizes` | `&Vec<Pixels>` | none | Every panel's size, in order. |
| `ResizableState::resize_panel` | `(usize, Pixels, &mut Window, &mut Context<_>)` | none | Sets one panel's size as a drag would, within its limits. |
| `ResizableState::reset_panel` | `(usize, &mut Context<_>)` | none | Puts a panel back to its starting size. |
| `resize_handle` | `(impl Into<ElementId>, Axis)` | none | A handle for an edge no group owns. |
| `ResizeHandle::inside` | `HandleEdge` | straddles | Keeps the band inside its container at the `Leading` or `Trailing` edge. |
| `ResizeHandle::on_drag` | `(T, Fn(&T, &Point<Pixels>, &mut Window, &mut App) -> Entity<E>)` | none | Starts the drag that you follow with `on_drag_move`. |

## Keyboard interactions

Dividers are moved with the pointer. Their sizes can be set from code with
`ResizableState::resize_panel`, for example from a menu command or a
shortcut of your own.

## Accessibility

- Give each panel a heading or a named region, so people know what a
  divider sits between
- Offer another way to change a layout that matters, such as a command that
  calls `resize_panel` or `reset_panel`
- A hidden panel leaves the layout entirely, so its controls drop out of
  the tab order

## Motion

- A drag follows the pointer exactly
- The indicator on the divider grows as the pointer arrives, is pressed and
  drags, timed by the theme's motion settings
- With reduced motion the indicator changes at once

## Responsive behavior

- Sizes are in pixels; when the container changes, the panels that are not
  fixed take up the change, each by its share
- The divider's band is wider than the line it draws, so it is easier to
  grab
- Light and dark follow the active theme

## Related

- `ScrollableElement`: scrolling for a panel whose content runs long
- `Separator`: a thin line between groups, with an optional label
- `DataTable`: rows and columns with sortable headers
- `Dialog`: a window over a dimmed backdrop
