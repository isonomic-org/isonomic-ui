# Split view

Two panes side by side with a line between them. Drag the line to resize,
nudge it with the arrow keys, double-click it to go back to the starting
split, or fold the first pane away and open it again. Each pane keeps a
smallest width, and the split is a share of the width, so it holds as the
window grows and shrinks.

## When to use

- A list or a sidebar beside a work area that people want to widen or
  narrow: a run list and what it printed, a file tree and an editor,
  invoices and the open one.
- A first pane that should fold out of the way and come back, such as a
  navigation list on a small screen.
- A layout whose split people expect to find again next time: the view
  reports the share when a drag ends.

## When not to use

- Two views that people switch between rather than see together: use tabs
  or a segmented control.
- Something that appears over the page briefly: use a dialog, a sheet or
  a popover.
- A fixed box whose content just needs scrolling: a scroll area does that;
  place one in each pane holding long content.

## Installation

Add the kit and its extra components to your application. The split view
lives in the `isonomic-ui-extra` crate.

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

Each pane is a view of its own. Create a [`SplitView`] entity with the two
views and the first pane's share of the width, from 0.0 to 1.0, then render
it inside a parent with a height.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::split_view::SplitView;

struct RunList;

impl Render for RunList {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().p_3().child("Nightly build").child("Lint")
    }
}

struct RunOutput;

impl Render for RunOutput {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().p_3().child("All 412 tests passed.")
    }
}

struct Workspace {
    split: Entity<SplitView>,
}

impl Workspace {
    fn new(cx: &mut Context<Self>) -> Self {
        let runs = cx.new(|_| RunList);
        let output = cx.new(|_| RunOutput);
        let split = cx.new(|cx| {
            SplitView::new(runs, output, 0.3, cx)
                .min_widths(200.0, 320.0)
                .label("Resize the run list")
        });
        Self { split }
    }
}

impl Render for Workspace {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().h(px(480.)).child(self.split.clone())
    }
}
```

## Examples

### Bringing back a saved split

The view emits `SplitEvent::Resized` with the new share when a drag or a
key press settles. Store it, and pass it to `SplitView::new` next time.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::split_view::{SplitEvent, SplitView};

struct Remembered {
    split: Entity<SplitView>,
    saved_share: f32,
    _events: Subscription,
}

impl Remembered {
    fn new(start: AnyView, end: AnyView, saved_share: f32, cx: &mut Context<Self>) -> Self {
        let split = cx.new(|cx| SplitView::new(start, end, saved_share, cx));
        let events = cx.subscribe(&split, |this, _split, event: &SplitEvent, cx| {
            if let SplitEvent::Resized(share) = event {
                this.saved_share = *share;
                cx.notify();
            }
        });
        Self {
            split,
            saved_share,
            _events: events,
        }
    }
}
```

### Folding the first pane

`set_folded` hides the first pane and gives the whole width to the second;
Enter on the handle does the same. `SplitEvent::Folded` reports each
change, so a toolbar button can show the right state.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::split_view::SplitView;

fn toggle_sidebar(split: &Entity<SplitView>, folded: bool, cx: &mut App) {
    split.update(cx, |split, cx| split.set_folded(folded, cx));
}

fn sidebar_share(split: &Entity<SplitView>, cx: &App) -> f32 {
    split.read(cx).share()
}
```

## API reference

### SplitView

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `SplitView::new` | `(impl Into<AnyView>, impl Into<AnyView>, f32, &mut Context<SplitView>)` | required | The first and second panes and the first pane's share of the width, kept between 0.05 and 0.95. |
| `min_widths` | `(f32, f32)` | `160.0`, `200.0` | The smallest width of each pane, in pixels. When both cannot fit, the split follows their smallest widths. |
| `label` | `impl Into<SharedString>` | `"Resize panes"` | What the handle resizes, read out by screen readers. |
| `share` | `-> f32` | | The first pane's share now. |
| `set_folded` | `(bool, &mut Context<SplitView>)` | open | Folds the first pane shut or opens it. |
| `SplitEvent::Resized` | `f32` | | The split settled at this share. |
| `SplitEvent::Folded` | `bool` | | The first pane was folded or opened. |
| `clamp_split` | `fn(share, total, min_start, min_end) -> f32` | | The share the view will actually use for a given width. |

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Tab` | Focuses the handle. |
| `Left` or `Right` | Moves the handle a little; with `Shift`, five times as far. |
| `Home` or `End` | Makes the first pane as narrow or as wide as its limits allow. |
| `Enter` or `Space` | Folds the first pane, or opens it again. |

A double click on the handle opens a folded pane and puts the split back
where it started.

## Accessibility

- The handle has the splitter role, with its value as the first pane's
  share in percent, from 0 to 100.
- Its name joins the label you give with the current state, such as
  "Resize the run list, first pane 30%" or "first pane folded".
- The line thickens and takes the focus ring colour while the handle has
  focus or is being dragged.

## Motion

- A drag follows the pointer exactly. Keys, double clicks and folding move
  the panes to their new size at once.

## Responsive behavior

- Because the split is a share, proportions survive any window width;
  content that is too wide is clipped rather than widening its pane.
- The handle is a 9 px strip around a 1 px line, and shows the resize
  cursor.
- Colours come from the active theme, so light and dark themes need no
  extra setup.

## Related

- [Scroll area](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/scroll/scrollable.rs):
  a box that scrolls with a slim scrollbar of its own.
- [Separator](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/separator.rs):
  a thin line between groups.
- [Resizable panels](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/resizable.rs):
  any number of panes in a row or a column, each with its own limits.
- [Dialog](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/dialog/dialog.rs):
  a window over a dimmed page.
- [Source of the split view](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/split_view.rs).

[`SplitView`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/split_view.rs
