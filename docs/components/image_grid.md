# Image grid

Images in equal tiles on a fixed number of columns, such as a gallery or the
attachments of a message. Every tile has the same shape and crops its image to
fill it.

## Usage

```rust
use isonomic_ui::component::image_grid::{ImageGrid, ImageGridItem};
use isonomic_ui::*;

fn attachments() -> impl IntoElement {
    ImageGrid::new("attachments")
        .accessibility_label("Attachments")
        .columns(2)
        .ratio(4. / 3.)
        .max_visible(4)
        .items([
            ImageGridItem::image("images/one.png", "A bar chart"),
            ImageGridItem::image("images/two.png", "A receipt"),
            ImageGridItem::image("images/three.png", "A contract"),
            ImageGridItem::image("images/four.png", "A site plan"),
            ImageGridItem::image("images/five.png", "A signature"),
        ])
        .on_click(|ix, _window, _cx| {
            println!("opened tile {ix}");
        })
}
```

With `max_visible` set, the last tile shown carries a count of the images that
do not fit, such as "+2". A tile does not have to be a picture: build it with
`ImageGridItem::element` to show a video poster or a file icon.

## Options

| Method | What it does |
|---|---|
| `ImageGridItem::image` | A tile showing an image, with a description of it. |
| `ImageGridItem::element` | A tile showing any element, with a description of it. |
| `columns` | The number of columns, at least one; three by default. |
| `ratio` | The width-to-height ratio of every tile; square by default. |
| `max_visible` | The most tiles to show; the last one counts the rest. |
| `item` | Adds one tile. |
| `items` | Adds several tiles. |
| `on_click` | Runs with a tile's index when it is pressed. |
| `accessibility_label` | The name a screen reader reads out for the grid. |

## Accessibility

Each tile's description is what a screen reader reads out for it. Tiles take
focus and respond to Enter only when an `on_click` handler is set.
