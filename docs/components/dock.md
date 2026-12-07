# Dock

A workspace built from tab groups that can be dragged, split and nested,
with collapsible docks on the left, right and bottom edges. Dropping a tab
near the edge of a group splits it; dropping it on a tab bar merges it
into that group. The whole arrangement can be saved and restored between
launches.

The layout tree, the size calculations, dragging and persistence live in
the kit's foundation layer. The `dock` module adds the kit's look on top:
tab bars, titles, toolbars and the collapse controls. Use
`isonomic_ui::component::dock` to get a dock that is ready for an
application window.

## Create a dock area

Build the area with `DockSkin::dock_area`. It returns the area entity and
the skin; hold on to the skin if you want to change its settings later.

```rust
use std::rc::Rc;

use isonomic_ui::component::dock::{DockArea, DockSkin};
use isonomic_ui::*;

struct Shell {
    area: Entity<DockArea>,
    skin: Rc<DockSkin>,
}

impl Shell {
    fn new(window: &mut Window, cx: &mut App) -> Self {
        let (area, skin) = DockSkin::dock_area("shell", Some(2), window, cx);
        Self { area, skin }
    }
}
```

The version number belongs to your saved layouts. Raise it when a layout
written by an older build of your application should no longer be
restored.

## Define a panel

A panel implements two traits: `BasePanel` gives it a stable name for
persistence and decides whether it can be closed or zoomed, and `Panel`
supplies what the skin draws, such as its title, tab name and toolbar
buttons. It also needs a focus handle and to emit `PanelEvent`.

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::dock::{BasePanel, Panel, PanelEvent};
use isonomic_ui::*;

struct OutlinePanel {
    focus: FocusHandle,
}

impl EventEmitter<PanelEvent> for OutlinePanel {}

impl Focusable for OutlinePanel {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl BasePanel for OutlinePanel {
    fn panel_name(&self) -> &'static str {
        "OutlinePanel"
    }

    fn closable(&self, _: &App) -> bool {
        false
    }
}

impl Panel for OutlinePanel {
    fn title(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        "Outline"
    }
}

impl Render for OutlinePanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .p_4()
            .text_color(cx.theme().muted_foreground)
            .child("Headings of the open document")
    }
}
```

Hand a panel to the dock through `panel_handle`. The handle keeps the
skin's half of the panel, its title and toolbar, attached while the
foundation layer stores it.

## Describe the initial layout

`DockLayout` is a plain value: build it before anything is on screen, keep
it, compare it or derive it from your own settings. Splits and tab groups
nest as deeply as you like.

```rust
use isonomic_ui::component::dock::{
    BasePanel, DockArea, DockLayout, DockPlacement, Panel, PanelEvent, panel_handle,
};
use isonomic_ui::*;

struct Pane {
    name: &'static str,
    focus: FocusHandle,
}

impl EventEmitter<PanelEvent> for Pane {}

impl Focusable for Pane {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl BasePanel for Pane {
    fn panel_name(&self) -> &'static str {
        self.name
    }
}

impl Panel for Pane {
    fn title(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.name
    }
}

impl Render for Pane {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().p_2().child(self.name)
    }
}

fn pane(name: &'static str, cx: &mut App) -> Entity<Pane> {
    cx.new(|cx| Pane {
        name,
        focus: cx.focus_handle(),
    })
}

fn arrange(area: &Entity<DockArea>, window: &mut Window, cx: &mut App) {
    let (library, canvas, layers) = (pane("Library", cx), pane("Canvas", cx), pane("Layers", cx));
    let (console, history) = (pane("Console", cx), pane("History", cx));
    area.update(cx, |area, cx| {
        let center = DockLayout::h_split()
            .child(
                DockLayout::tabs().panel_view(panel_handle(library), cx),
                Some(px(220.)),
            )
            .child(
                DockLayout::v_split().child(
                    DockLayout::tabs().panel_view(panel_handle(canvas), cx),
                    None,
                ),
                None,
            )
            .child(
                DockLayout::tabs().panel_view(panel_handle(layers), cx),
                Some(px(200.)),
            );
        area.set_center(center, window, cx);
        let bottom = DockLayout::tabs()
            .panel_view(panel_handle(console), cx)
            .panel_view(panel_handle(history), cx);
        area.set_dock(DockPlacement::Bottom, bottom, window, cx);
        area.set_dock_size(DockPlacement::Bottom, px(180.), window, cx);
        area.set_dock_collapsible(DockPlacement::Bottom, true, window, cx);
    });
}
```

`h_split()` lays children out in a row and `v_split()` in a column; a
`tabs()` group holds panels as tabs. A child sized `None` takes whatever
room is left.

Besides the centre, the area has `Left`, `Right` and `Bottom` regions,
named by `DockPlacement`. At run time panels can be added with
`add_panel_view`, removed with `remove_panel`, and a dock opened or closed
with `toggle_dock`. Changes the user makes are reported as `DockEvent`s;
`DockEvent::LayoutChanged` is the one to listen to for saving. The skin
also emits `DockToggleEvent` when the user opens or closes a dock with its
own controls.

## Restore and persist layouts

`dump` captures the whole workspace as a `DockAreaState`, and `load`
rebuilds it. The state can be serialized and deserialized,
so it can be written in whatever format your settings use.

```rust
use isonomic_ui::component::dock::{DockArea, DockAreaState, DockEvent};
use isonomic_ui::*;

struct Saved {
    area: Entity<DockArea>,
    last: Option<DockAreaState>,
    _changes: Subscription,
}

impl Saved {
    fn new(area: Entity<DockArea>, cx: &mut Context<Self>) -> Self {
        let changes = cx.subscribe(&area, |this, area, event: &DockEvent, cx| {
            if let DockEvent::LayoutChanged = event {
                this.last = Some(area.read(cx).dump(cx));
            }
        });
        Self {
            area,
            last: None,
            _changes: changes,
        }
    }

    fn restore(&self, window: &mut Window, cx: &mut App) -> bool {
        let Some(state) = self.last.clone() else {
            return false;
        };
        self.area
            .update(cx, |area, cx| area.load(state, window, cx))
            .is_ok()
    }
}
```

Register every panel that can come back from a saved layout while the
application starts. The factory receives the saved state and returns the
panel wrapped by `panel_handle`.

```rust
use isonomic_ui::component::dock::{
    BasePanel, Panel, PanelEvent, panel_handle, register_panel,
};
use isonomic_ui::*;

struct Notes {
    focus: FocusHandle,
}

impl EventEmitter<PanelEvent> for Notes {}

impl Focusable for Notes {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl BasePanel for Notes {
    fn panel_name(&self) -> &'static str {
        "Notes"
    }
}

impl Panel for Notes {}

impl Render for Notes {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child("Scratch notes")
    }
}

fn register(cx: &mut App) {
    register_panel(cx, "Notes", |_saved, _window, cx| {
        let notes = cx.new(|cx| Notes {
            focus: cx.focus_handle(),
        });
        panel_handle(notes)
    });
}
```

A panel name the build does not know becomes a placeholder that keeps its
saved state, so the next save does not lose it. Keep a default layout to
fall back on when `load` fails or when you have retired a panel on purpose.

## Style the workspace

`DockSkin` holds the drawing choices, away from the layout engine. Change
them at any time without touching the layout:

```rust
use std::rc::Rc;

use isonomic_ui::component::dock::{DockSkin, PanelStyle};
use isonomic_ui::*;

fn tidy(skin: &Rc<DockSkin>, cx: &mut App) {
    skin.set_panel_style(PanelStyle::TabBar, cx);
    skin.set_toggle_button_visible(true, cx);
    skin.set_close_button_visible(true, cx);
    skin.set_collapsed_tab_bar_visible(false, cx);
}
```

`PanelStyle::Auto`, the default, draws a plain title over a group with a
single panel and a tab bar once there are several; `TabBar` always draws
the bar. For a different look altogether, implement the foundation
layer's `DockAreaRenderer` and `TabGroupRenderer` traits and install your
renderer with `DockArea::with_renderer`; the same layouts and operations
drive it.

## Runnable example

The gallery has a dock with a split centre, a collapsible bottom dock and
options for close buttons and the collapsed tab bar:

```sh
cargo run -p isonomic-ui-gallery
```

The source is in
[`crates/gallery/src/stories/dock_story.rs`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/gallery/src/stories/dock_story.rs),
and the skin in
[`crates/component/src/dock`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/dock/mod.rs).
