# Drawer

A panel that slides in from an edge of the window over the page, for a form
or details that do not need a window of their own.

## Usage

Open it from the window; the closure builds its content and may run again
while it is open.

```rust
use isonomic_ui::component::{Placement, WindowExt as _};

window.open_drawer_at(Placement::Left, cx, |drawer, _window, _cx| {
    drawer
        .title("Filters")
        .size(px(400.))
        .child("Pick what the list shows.")
});
```

`open_drawer` opens it on the right. `close_drawer` closes it, and so does
Escape.

## Options

| Method | What it does |
|---|---|
| `title` | The heading at the top. |
| `footer` | A row along the bottom, for its buttons. |
| `size` | Its width, or its height when it opens from the top or the bottom. |
| `resizable` | Whether the reader can drag its inner edge; on by default. |
| `overlay` | Dims the page behind it. |
| `overlay_closable` | Closes it when the dimmed page is clicked. |
| `on_close` | Runs when it closes. |
