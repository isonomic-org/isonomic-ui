# Breadcrumb

A single row that tells people where they are and lets them climb back up.
Each earlier level is a muted label that brightens under the pointer, small
chevrons sit between the levels, and the place you are on comes last in full
ink.

## When to use

- Showing the position of a screen inside a hierarchy, such as workspace,
  project, report and the report itself
- Jumping back several levels with one press, for example from a nested
  folder to the drive it lives on
- Headers of detail views, where the path doubles as the page title

## When not to use

- Paging through one long list: reach for the `Pagination` component
- Changing between sibling views on one level: tabs fit better
- Walking through an ordered flow, one step after another: use the `Stepper`
- Choosing another project straight from the path: attach a menu to that
  level yourself next to the breadcrumb

## Installation

Add the kit to your application. The breadcrumb lives in the `isonomic-ui`
crate.

Cargo.toml

```toml
[dependencies]
isonomic-ui = { git = "https://github.com/isonomic-org/isonomic-ui-kit" }
```

cargo add

```sh
cargo add isonomic-ui --git https://github.com/isonomic-org/isonomic-ui-kit
```

## Usage

Add the levels from the top down. Plain strings become items without a
listener; the last item is always shown as the current place.

```rust
use isonomic_ui::component::breadcrumb::Breadcrumb;
use isonomic_ui::*;

fn report_header(team: SharedString, report: SharedString) -> impl IntoElement {
    Breadcrumb::new()
        .child("Teams")
        .child(team)
        .child("Reports")
        .child(report)
}
```

## Examples

### Navigating from a level

Give an earlier level an `on_click` closure and it becomes a link: the
pointer turns into a hand and the label brightens on hover. Here the view
holds the path and drops the levels below the one that was pressed.

```rust
use isonomic_ui::component::breadcrumb::{Breadcrumb, BreadcrumbItem};
use isonomic_ui::*;

struct FolderPath {
    folders: Vec<SharedString>,
}

impl Render for FolderPath {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let last = self.folders.len().saturating_sub(1);
        let items = self.folders.iter().enumerate().map(|(depth, name)| {
            let item = BreadcrumbItem::new(name.clone());
            if depth == last {
                return item;
            }
            item.on_click(cx.listener(move |this, _event, _window, cx| {
                this.folders.truncate(depth + 1);
                cx.notify();
            }))
        });
        Breadcrumb::new().children(items)
    }
}
```

### A level that cannot be opened

`disabled(true)` keeps a level in the path but shows it in faint ink and
ignores presses, which suits a parent the reader has no access to.

```rust
use isonomic_ui::component::breadcrumb::{Breadcrumb, BreadcrumbItem};
use isonomic_ui::*;

fn restricted_path() -> impl IntoElement {
    Breadcrumb::new()
        .child(BreadcrumbItem::new("Company").disabled(true))
        .child(BreadcrumbItem::new("Finance").on_click(|_, _, _| {}))
        .child("Quarterly close")
}
```

### Styling the row

Both the breadcrumb and its items implement `Styled`, so the row can be
sized or recoloured with the usual GPUI methods.

```rust
use isonomic_ui::component::breadcrumb::{Breadcrumb, BreadcrumbItem};
use isonomic_ui::*;

fn compact_path() -> impl IntoElement {
    Breadcrumb::new()
        .text_sm()
        .gap_1()
        .child(BreadcrumbItem::new("Library").font_weight(FontWeight::MEDIUM))
        .child("Shelf four")
}
```

## More examples

### Following a route

When your application has its own router, keep the route segments in the
view and let each earlier level hand its own path to the router. The
breadcrumb only reports the press; moving to the new screen is up to you.

```rust
use isonomic_ui::component::breadcrumb::{Breadcrumb, BreadcrumbItem};
use isonomic_ui::*;

struct Route {
    segments: Vec<(SharedString, SharedString)>,
}

impl Route {
    fn go_to(&mut self, path: SharedString, cx: &mut Context<Self>) {
        println!("routing to {path}");
        cx.notify();
    }
}

impl Render for Route {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let count = self.segments.len();
        let mut row = Breadcrumb::new();
        for (ix, (title, path)) in self.segments.iter().cloned().enumerate() {
            let mut level = BreadcrumbItem::new(title);
            if ix + 1 < count {
                level = level.on_click(cx.listener(move |this, _event, _window, cx| {
                    this.go_to(path.clone(), cx);
                }));
            }
            row = row.child(level);
        }
        row
    }
}
```

## API reference

### Breadcrumb

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `Breadcrumb::new` | `fn() -> Breadcrumb` | none | An empty row. |
| `Breadcrumb::child` | `impl Into<BreadcrumbItem>` | none | Adds the next level; strings convert on their own. |
| `Breadcrumb::children` | `impl IntoIterator<Item = impl Into<BreadcrumbItem>>` | none | Adds several levels in order. |
| `Styled` | GPUI style methods | none | Text, colour and spacing styles for the whole row. |

Source: [`Breadcrumb`] and [`BreadcrumbItem`].

[`Breadcrumb`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/breadcrumb.rs
[`BreadcrumbItem`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/breadcrumb.rs

## More API reference

### BreadcrumbItem

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `BreadcrumbItem::new` | `impl Into<SharedString>` | none | A level with its label. |
| `BreadcrumbItem::on_click` | `Fn(&ClickEvent, &mut Window, &mut App)` | none | Makes an earlier level a link that runs the closure. |
| `BreadcrumbItem::disabled` | `bool` | `false` | Faint ink, no presses. |
| `Styled` | GPUI style methods | none | Styles one level, such as a heavier weight for the first. |
| `From<&'static str>`, `From<String>`, `From<SharedString>` | conversion | none | Lets plain text stand in for an item without a listener. |

## Keyboard interactions

The levels respond to the pointer. They do not take keyboard focus yet, so
offer another route, such as a back command, for keyboard users.

## Accessibility

- A level with a listener is announced as a link; the others are list items
- The last level is announced with its label followed by "current page"
- Separators are icons only and carry no text of their own

## Motion

- Earlier levels fade from muted to full ink under the pointer instead of
  switching at once
- The last level does not react to the pointer

## Responsive behavior

- The row stays on one line and keeps the order you gave it
- In a right-to-left layout the row runs from the right and the chevrons
  point left
- Colours come from the theme, so light and dark modes follow it

## Related

- `Pagination`: moving through the pages of a long list
- `Tabs`: changing between views on the same level
- `Stepper`: progress through an ordered sequence of steps
- `Menu`: a list of actions behind a trigger
