# Skeleton

A gray block that stands in for content which has not arrived yet. It
pulses gently while the data loads, and because each block takes the size
of what it replaces, the layout keeps its shape and nothing jumps when the
real content lands.

## Import

```rust
use isonomic_ui::component::skeleton::Skeleton;
```

## Usage

### Basic skeleton

With no styling, a skeleton is a text bar: as wide as its parent, 10 px tall
with rounded ends, sized to sit inside a 20 px line of text.

```rust
use isonomic_ui::component::skeleton::Skeleton;
use isonomic_ui::*;

fn bar() -> impl IntoElement {
    Skeleton::new()
}
```

### Lines of text

Give each bar a width close to the text it replaces. Uneven widths read as
a paragraph; equal widths read as a grid.

```rust
use isonomic_ui::component::skeleton::Skeleton;
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

fn one_line() -> impl IntoElement {
    Skeleton::new().w(px(240.))
}

fn paragraph() -> impl IntoElement {
    v_flex()
        .gap_2p5()
        .child(Skeleton::new().w(px(310.)))
        .child(Skeleton::new().w(px(285.)))
        .child(Skeleton::new().w(px(150.)))
}
```

### Circles

`circle` makes a round placeholder of the given diameter for an avatar or an
icon. It keeps its size inside a row instead of shrinking.

```rust
use isonomic_ui::component::skeleton::Skeleton;
use isonomic_ui::*;

fn avatar_spot() -> impl IntoElement {
    Skeleton::new().circle(px(40.))
}

fn large_portrait() -> impl IntoElement {
    Skeleton::new().circle(px(72.))
}
```

### Rectangles

Set a height and a radius for images, buttons and other boxes.

```rust
use isonomic_ui::component::skeleton::Skeleton;
use isonomic_ui::*;

fn cover_image() -> impl IntoElement {
    Skeleton::new().w(px(280.)).h(px(140.)).rounded_lg()
}

fn button_spot() -> impl IntoElement {
    Skeleton::new().w(px(96.)).h(px(32.)).rounded_md()
}
```

### Other shapes

Any `Styled` method shapes the block, so it can match whatever it stands in
for.

```rust
use isonomic_ui::component::skeleton::Skeleton;
use isonomic_ui::*;

fn caption() -> impl IntoElement {
    Skeleton::new().w(px(180.)).h_3().rounded_sm()
}

fn thumbnail() -> impl IntoElement {
    Skeleton::new().size_16().rounded_md()
}

fn hero_banner() -> impl IntoElement {
    Skeleton::new().w_full().h(px(180.)).rounded_lg()
}

fn icon_spot() -> impl IntoElement {
    Skeleton::new().size_5().rounded_sm()
}
```

### Secondary

`secondary` draws the block at half strength, for placeholders that should
recede, such as metadata under a title.

```rust
use isonomic_ui::component::skeleton::Skeleton;
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

fn title_and_meta() -> impl IntoElement {
    v_flex()
        .gap_2()
        .child(Skeleton::new().w(px(220.)))
        .child(Skeleton::new().secondary().w(px(120.)))
}
```

## Animation

Every skeleton pulses on its own:

- One cycle lasts two seconds and repeats until the block is replaced.
- The opacity eases down to half and back up, with a bounce ease.
- Under the reduced motion setting the block holds still at full opacity;
  the shape stays so the layout still reads as loading.

## Sizes

There are no preset sizes. Use the GPUI sizing methods:

```rust
use isonomic_ui::component::skeleton::Skeleton;
use isonomic_ui::*;

fn heights() -> [Skeleton; 4] {
    [
        Skeleton::new().h_2(),
        Skeleton::new().h_3(),
        Skeleton::new().h_4(),
        Skeleton::new().h_6(),
    ]
}

fn widths() -> [Skeleton; 4] {
    [
        Skeleton::new().w(px(80.)),
        Skeleton::new().w(px(160.)),
        Skeleton::new().w_1_3(),
        Skeleton::new().w_full(),
    ]
}

fn squares() -> [Skeleton; 3] {
    [
        Skeleton::new().size_6(),
        Skeleton::new().size_10(),
        Skeleton::new().size_16(),
    ]
}
```

## Examples

### Profile card

```rust
use isonomic_ui::component::skeleton::Skeleton;
use isonomic_ui::component::{ActiveTheme as _, h_flex, v_flex};
use isonomic_ui::*;

struct ProfileLoading;

impl Render for ProfileLoading {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        v_flex()
            .w(px(320.))
            .gap_3()
            .p_4()
            .border_1()
            .border_color(theme.border)
            .rounded(theme.radius_lg)
            .child(
                h_flex()
                    .gap_3()
                    .child(Skeleton::new().circle(px(44.)))
                    .child(
                        v_flex()
                            .flex_1()
                            .gap_2()
                            .child(Skeleton::new().w(px(140.)))
                            .child(Skeleton::new().secondary().w(px(90.))),
                    ),
            )
            .child(Skeleton::new())
            .child(Skeleton::new().w_2_3())
    }
}
```

### Article list

```rust
use isonomic_ui::component::skeleton::Skeleton;
use isonomic_ui::component::{h_flex, v_flex};
use isonomic_ui::*;

fn articles_loading(rows: usize) -> impl IntoElement {
    v_flex().gap_5().children((0..rows).map(|_| {
        h_flex()
            .gap_4()
            .child(
                Skeleton::new()
                    .w(px(96.))
                    .h(px(64.))
                    .rounded_md()
                    .flex_none(),
            )
            .child(
                v_flex()
                    .flex_1()
                    .gap_2()
                    .child(Skeleton::new().h_4())
                    .child(Skeleton::new().w_4_5())
                    .child(Skeleton::new().secondary().w(px(70.))),
            )
    }))
}
```

### Table rows

```rust
use isonomic_ui::component::skeleton::Skeleton;
use isonomic_ui::component::{ActiveTheme as _, h_flex, v_flex};
use isonomic_ui::*;

struct RowsLoading;

impl Render for RowsLoading {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let border = cx.theme().border;
        let widths = [130., 190., 70.];
        v_flex().children((0..4).map(move |_| {
            h_flex()
                .gap_4()
                .py_3()
                .border_b_1()
                .border_color(border)
                .child(Skeleton::new().circle(px(24.)))
                .children(widths.map(|width| Skeleton::new().w(px(width))))
        }))
    }
}
```

### Button row

```rust
use isonomic_ui::component::h_flex;
use isonomic_ui::component::skeleton::Skeleton;
use isonomic_ui::*;

fn toolbar_loading() -> impl IntoElement {
    h_flex()
        .gap_2()
        .child(Skeleton::new().w(px(88.)).h_8().rounded_md())
        .child(Skeleton::new().w(px(64.)).h_8().rounded_md())
        .child(Skeleton::new().size_8().rounded_md())
}
```

### Form fields

```rust
use isonomic_ui::component::skeleton::Skeleton;
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

fn field(label_width: f32, height: Pixels) -> impl IntoElement {
    v_flex()
        .gap_1p5()
        .child(Skeleton::new().secondary().w(px(label_width)))
        .child(Skeleton::new().h(height).rounded_md())
}

fn form_loading() -> impl IntoElement {
    v_flex()
        .gap_4()
        .child(field(48., px(32.)))
        .child(field(72., px(32.)))
        .child(field(64., px(96.)))
}
```

### Switching to the content

Render the skeleton while the data is missing and the content once it is
there. Both branches become `AnyElement`, so they fit in one return type.

```rust
use isonomic_ui::component::skeleton::Skeleton;
use isonomic_ui::*;

fn display_name(name: Option<SharedString>) -> AnyElement {
    match name {
        Some(name) => div().child(name).into_any_element(),
        None => Skeleton::new().w(px(160.)).into_any_element(),
    }
}
```

## Theming

The block's color is the theme's `skeleton` color. In a theme file it is the
`skeleton.background` key, and it falls back to the theme's `secondary`
color when the key is missing. `secondary()` draws that color at half
opacity. To change it at runtime, set it on the global theme:

```rust
use isonomic_ui::component::theme::Theme;
use isonomic_ui::*;

fn softer_skeletons(cx: &mut App) {
    let theme = Theme::global_mut(cx);
    theme.skeleton = theme.border;
    cx.refresh_windows();
}
```

## Overview

Placeholder blocks shaped and sized like the content that will replace
them, with a soft pulse and an optional announcement, so a list, card or panel keeps its
shape while it loads.

## When to use

- A list, a table, a card or a panel waiting for its data: the page holds
  its layout and does not shift when the rows arrive.
- Pieces with a predictable footprint, such as a name, a picture or a
  button: match each block to that footprint.
- One area loading as a whole: put a loading label on one of its blocks so
  screen readers hear one status.

## When not to use

- One action running, such as a save: put a `Spinner` in the button or row.
- A reply being written: use a thinking indicator or `ShimmerText`.
- A request that came back with nothing: an empty state that suggests a
  next step beats placeholders that stay forever.

## Installation

Add the kit to your application. `Skeleton` lives in the `isonomic-ui`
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

## Usage with your data

Build the placeholder rows with the same layout as the loaded rows, so the
switch from one to the other changes nothing but the content.

```rust
use isonomic_ui::component::skeleton::Skeleton;
use isonomic_ui::component::{Icon, IconName, h_flex, v_flex};
use isonomic_ui::*;

struct Build {
    id: u64,
    title: SharedString,
}

fn build_row() -> Div {
    h_flex().gap_3().h(px(32.))
}

fn builds(list: Option<&[Build]>) -> impl IntoElement {
    let Some(list) = list else {
        let widths = [190., 150., 170.];
        return v_flex()
            .children(widths.iter().enumerate().map(|(ix, width)| {
                let mark = Skeleton::new().size_4().rounded_sm().flex_none();
                // One block announces the area; the others stay silent.
                let mark = if ix == 0 {
                    mark.loading_label("builds-loading", "Loading builds")
                } else {
                    mark
                };
                // A 20 px box keeps the bar centered in the height of a text line.
                let line = div()
                    .h(px(20.))
                    .flex()
                    .items_center()
                    .child(Skeleton::new().w(px(*width)));
                build_row().child(mark).child(line)
            }))
            .into_any_element();
    };
    v_flex()
        .children(list.iter().map(|build| {
            build_row()
                .id(("build", build.id as usize))
                .child(Icon::new(IconName::SquareTerminal))
                .child(build.title.clone())
        }))
        .into_any_element()
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `Skeleton::new` | none | full width, 10 px tall | A text bar with 6 px rounded ends. |
| `Skeleton::circle` | `impl Into<Pixels>` | none | A round block of that diameter that does not shrink. |
| `Skeleton::secondary` | none | off | Draws the block at half strength. |
| `Skeleton::loading_label` | `impl Into<ElementId>`, `impl Into<SharedString>` | none | Announces what is loading as a progress indicator. |
| `Styled` methods | `w`, `h`, `size_*`, `rounded_*`, ... | see above | Shape the block to match its content. |

## Accessibility

- A plain skeleton is silent: a screen reader skips the gray shapes.
- `loading_label` turns one block into a progress indicator with a name,
  such as "Loading builds". Set it on one block per area, not on each.
- Replace the skeletons with the content when the data lands; the
  announcement goes with them.

## Motion

- Each block pulses its opacity on a two second loop.
- With reduced motion on, the pulse stops and the shapes stay.

## Responsive behavior

- The default width is the full width of the parent, so bars follow the
  layout they are placed in.
- Fixed widths do not shrink below their size; use fractions such as
  `w_2_3()` in narrow containers.
- The color comes from the active theme, light or dark.

## Related

- [Spinner](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/spinner.rs):
  a turning indicator for one action in progress.
- [Shimmer](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/shimmer.rs):
  loading text with a moving highlight.
- [Table](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/table/loading.rs):
  draws skeleton rows of its own while it loads.
- [List](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/list/loading.rs):
  the same for lists.
