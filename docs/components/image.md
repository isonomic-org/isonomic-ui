# Image

Pictures from your bundled assets, from files on disk or from the network.
`img()` paints an image with its own colours, and `svg()` paints a
one-colour vector shape that you tint. Both come with the kit through
`isonomic_ui::*`, and both are ordinary elements you size and place with the
usual `Styled` methods.

## Start with a working image

The kit's `Assets` bundle already carries its icon files, so this view needs
nothing else on disk. It draws the same book icon twice: once with `img()`,
which keeps the file's colours, and once with `svg()`, which fills the shape
with the theme's foreground colour.

```rust
use isonomic_ui::assets::Assets;
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::*;

struct BookCover;

impl Render for BookCover {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .gap_6()
            .child(
                img("icons/book-open.svg")
                    .id("cover-picture")
                    .size(px(72.))
                    .object_fit(ObjectFit::Contain)
                    .with_loading(|| div().child("Fetching...").into_any_element())
                    .with_fallback(|| div().child("No picture").into_any_element()),
            )
            .child(
                svg()
                    .path("icons/book-open.svg")
                    .size(px(72.))
                    .text_color(cx.theme().foreground),
            )
    }
}

fn launch() {
    isonomic_ui::application().with_assets(Assets).run(|cx| {
        isonomic_ui::init(cx);
        isonomic_ui::open_window(WindowOptions::default(), cx, |_, cx| cx.new(|_| BookCover))
            .expect("the window opens");
    });
}
```

Register an `AssetSource` of your own (or compose one with `Assets`) to ship
your pictures inside the binary. A plain string such as `"photos/team.png"`
is looked up as an asset key, a `std::path::Path` is read from disk, and an
`http` or `https` address is downloaded through the application's HTTP
client.

## Common patterns

A thumbnail that fills a fixed frame and trims whatever spills over:

```rust
use isonomic_ui::*;

fn thumbnail() -> impl IntoElement {
    img("photos/harbour.jpg")
        .w(px(280.))
        .h(px(160.))
        .object_fit(ObjectFit::Cover)
}
```

A header picture that stretches with its parent and keeps its height
reserved while the file is still loading:

```rust
use isonomic_ui::*;

fn header_picture() -> impl IntoElement {
    img("photos/mountains.webp")
        .w_full()
        .aspect_ratio(21. / 9.)
        .object_fit(ObjectFit::Cover)
}
```

A downloaded portrait with placeholders for the wait and for a failure. The
loading placeholder only shows on an image that has an `id`:

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::*;

fn portrait(url: SharedString, cx: &App) -> impl IntoElement {
    let muted = cx.theme().muted;
    img(url)
        .id("member-portrait")
        .size(px(56.))
        .rounded_full()
        .with_loading(move || div().size_full().bg(muted).into_any_element())
        .with_fallback(|| div().child("?").into_any_element())
}
```

`ObjectFit::Contain` is the default and suits logos and charts that must
stay whole. Draw a colourful SVG with `img()` to keep its colours; for a
glyph that follows the theme, use the kit's `Icon` with an `IconName`.

## Gallery with selection

A row of thumbnails that swaps the large picture is a set of controls, so
each thumbnail is a `Button`: it then takes focus, answers the keyboard and
carries a name for screen readers. The view keeps the chosen index and
redraws when it changes.

```rust
use isonomic_ui::assets::Assets;
use isonomic_ui::component::Selectable as _;
use isonomic_ui::component::button::Button;
use isonomic_ui::*;

const SHOTS: [(&str, &str); 3] = [
    ("icons/calendar.svg", "Calendar"),
    ("icons/bell.svg", "Bell"),
    ("icons/bot.svg", "Robot"),
];

struct Showcase {
    chosen: usize,
}

impl Render for Showcase {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (path, label) = SHOTS[self.chosen];
        let thumbnails = SHOTS.iter().enumerate().map(|(ix, (path, label))| {
            Button::new(("showcase-thumb", ix))
                .accessibility_label(format!("View {label}"))
                .selected(ix == self.chosen)
                .child(img(*path).size(px(36.)))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.chosen = ix;
                    cx.notify();
                }))
        });

        div()
            .flex()
            .flex_col()
            .gap_4()
            .p_6()
            .child(format!("Now showing: {label}"))
            .child(
                img(path)
                    .id("showcase-large")
                    .w(px(320.))
                    .h(px(200.))
                    .with_fallback(|| div().child("Missing picture").into_any_element()),
            )
            .child(div().flex().gap_3().children(thumbnails))
    }
}

fn launch() {
    isonomic_ui::application().with_assets(Assets).run(|cx| {
        isonomic_ui::init(cx);
        isonomic_ui::open_window(WindowOptions::default(), cx, |_, cx| {
            cx.new(|_| Showcase { chosen: 0 })
        })
        .expect("the window opens");
    });
}
```

The chosen thumbnail is marked selected, and the caption above the picture
says which one is on screen. Give thumbnails labels a person understands,
like `View back of the box`, not a file name. Show an empty state before
indexing a list that may have no pictures, and when pictures can be removed
or reordered, keep a stable id rather than a position and look it up while
rendering.

## Accessibility

- Put an informative picture next to text, or describe it in the
  surrounding interface; a file name tells nobody anything. Purely
  decorative pictures need no description.
- When pressing a picture does something, make it a real control; a
  `Button` gives it a name, takes focus and works from the keyboard.
- Draw the loading and failure placeholders inside the same frame as the
  picture, so the content around it stays put.

## Learn more

- [`img` and `svg` in the kit](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/ui/src/lib.rs):
  both are re-exported from the GPUI layer through `isonomic_ui::*`.
- [Bundled assets](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/assets/src/lib.rs):
  `Assets`, `AllAssets` and the `icon_assets!` macro for shipping your own
  icon set.
- [`Icon`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/icon.rs):
  theme-coloured glyphs by `IconName`.
