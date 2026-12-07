# Loading overlay

A busy layer over content that is loading or saving. The content keeps its
place, is dimmed, and cannot be pressed until the work is done.

## Usage

```rust
use isonomic_ui::component::loading_overlay::LoadingOverlay;
use isonomic_ui::*;

fn saving_invoice() -> impl IntoElement {
    LoadingOverlay::new("saving-overlay")
        .loading(true)
        .label("Saving")
        .child(div().child("Invoice INV-2041"))
}
```

For data that stays readable while it reloads, such as a table refreshed in
place, turn the dimming off:

```rust
use isonomic_ui::component::loading_overlay::LoadingOverlay;
use isonomic_ui::*;

fn refreshing_rows() -> impl IntoElement {
    LoadingOverlay::new("refresh-overlay")
        .loading(true)
        .dim_content(false)
        .child(div().child("Rows"))
}
```

## Options

| Method | What it does |
|---|---|
| `loading` | Shows or hides the overlay. |
| `label` | Text under the spinner, such as "Saving". |
| `dim_content` | Whether the content fades while loading; on by default. |
| `child` | The content the overlay covers. |
| `is_loading` | Whether the overlay is showing. |

## Accessibility

Screen readers are told the label while the overlay shows. Without a label
they hear "Loading".
