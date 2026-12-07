# Aspect ratio

A box whose height follows its width at a fixed ratio, so a video or a
thumbnail keeps its shape at any size. Its content is centred and clipped to
the box.

## Usage

```rust
use isonomic_ui::component::aspect_ratio::AspectRatio;
use isonomic_ui::*;

fn video_frame() -> impl IntoElement {
    AspectRatio::widescreen().child(
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child("16:9"),
    )
}
```

The box fills the width it is given, so put it in a container that sets the
width. For another shape, pass the width divided by the height:

```rust
use isonomic_ui::component::aspect_ratio::AspectRatio;
use isonomic_ui::*;

fn photo_frame() -> impl IntoElement {
    AspectRatio::new(3. / 2.).rounded(false)
}
```

A ratio that is not a positive, finite number is treated as square.

## Options

| Method | What it does |
|---|---|
| `AspectRatio::new` | A box with the given width-to-height ratio. |
| `AspectRatio::square` | A 1:1 box. |
| `AspectRatio::widescreen` | A 16:9 box. |
| `AspectRatio::photo` | A 4:3 box. |
| `rounded` | Whether the corners use the theme's large radius; on by default. |
| `ratio` | The ratio the box keeps. |
