# Data tree viewer

Shows a structured value, such as a tool's result, as a tree you can open
branch by branch. Each row is coloured by the type of its value, objects
and lists say how many entries they hold, a search box finds keys and
values, and a click copies either a path or a value.

## Installation

The viewer lives in the `isonomic-ui-extra` crate, next to the kit itself.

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

Build the value with `DataValue`, create the viewer as an entity, and
subscribe to its `DataTreeEvent` to learn what the reader copied. The third
argument of `DataTreeViewer::new` is how many levels start open.

```rust
use isonomic_ui::component::v_flex;
use isonomic_ui::*;
use isonomic_ui_extra::data_tree_viewer::{DataTreeEvent, DataTreeViewer, DataValue};

fn forecast() -> DataValue {
    DataValue::map([
        ("station", DataValue::text("Harbour North")),
        ("online", DataValue::Bool(true)),
        ("last_error", DataValue::Null),
        (
            "readings",
            DataValue::list([
                DataValue::map([
                    ("hour", DataValue::Number(9.)),
                    ("wind_kmh", DataValue::Number(22.5)),
                ]),
                DataValue::map([
                    ("hour", DataValue::Number(10.)),
                    ("wind_kmh", DataValue::Number(27.)),
                ]),
            ]),
        ),
    ])
}

struct WeatherResult {
    viewer: Entity<DataTreeViewer>,
    status: SharedString,
    _copies: Subscription,
}

impl WeatherResult {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let viewer = cx.new(|cx| DataTreeViewer::new("get_forecast", forecast(), 1, window, cx));
        let copies = cx.subscribe(&viewer, |this: &mut Self, _, event, cx| {
            this.status = match event {
                DataTreeEvent::CopiedPath(path) => format!("Path {path} copied").into(),
                DataTreeEvent::CopiedValue(_) => "Value copied".into(),
            };
            cx.notify();
        });
        Self {
            viewer,
            status: SharedString::default(),
            _copies: copies,
        }
    }
}

impl Render for WeatherResult {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .child(self.viewer.clone())
            .child(div().mt_2().child(self.status.clone()))
    }
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `DataTreeViewer::new` `root` | `DataValue` | required | The value to show: null, bool, number, text, list or map. |
| `DataTreeViewer::new` `title` | `impl Into<SharedString>` | required | The header title, also the region's accessible name. |
| `DataTreeViewer::new` `depth` | `usize` | required | Levels open at first. A search also opens every branch above a match. |
| `DataTreeViewer::expand_all` | `&mut Context<DataTreeViewer>` | none | Opens every branch, as the header's expand button does. |
| `DataTreeViewer::collapse_all` | `&mut Context<DataTreeViewer>` | none | Closes everything below the root. |
| `DataTreeEvent::CopiedPath` | `String` | none | Emitted when a key is clicked: its path, such as `$.readings[1].hour`. |
| `DataTreeEvent::CopiedValue` | `String` | none | Emitted when a row's value, or the whole document, is copied. |

The value type and the keyboard work like this:

```rust
use isonomic_ui_extra::data_tree_viewer::DataValue;

// Maps keep their entries in the order given; lists keep theirs too.
// Keys: Up and Down move, Right opens or steps in, Left closes or steps
// out, Enter opens a branch or copies a value.
fn empty_list() -> DataValue {
    DataValue::list([])
}
```

The source is in [`data_tree_viewer.rs`].

[`data_tree_viewer.rs`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/data_tree_viewer.rs
