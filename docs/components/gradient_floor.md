# Gradient floor

A soft band of colour that glows up from the bottom edge of a block. Its
crest rises and falls in slow waves, and a lighter wave moves against it, so
the backdrop feels alive without drawing the eye away from what sits on top.
The colour runs from the crest down through three stops, the theme's yellow,
red and blue unless you choose your own.

## When to use

- A hero block, a feature announcement or a call to action that wants a
  warm, moving backdrop
- Behind a prompt or chat input, to mark it as the place where something
  begins

## When not to use

- Under long passages of body text: small type struggles against the
  bright colour
- Several floors on one screen: each one draws its own animation every frame

## Installation

The gradient floor lives in the `isonomic-ui-extra` crate, next to the kit
it is built on.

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

Give the floor an id, which keeps its waves steady from frame to frame, and
a height. Its children are laid out above the colour.

```rust
use isonomic_ui::component::{ActiveTheme as _, v_flex};
use isonomic_ui::*;
use isonomic_ui_extra::gradient_floor::GradientFloor;

fn welcome(cx: &App) -> impl IntoElement {
    GradientFloor::new("welcome-floor")
        .w_full()
        .h(px(320.))
        .radius(px(20.))
        .child(
            v_flex()
                .pt(px(72.))
                .items_center()
                .gap_1()
                .child(
                    div()
                        .text_2xl()
                        .text_color(cx.theme().foreground)
                        .child("Good morning"),
                )
                .child(
                    div()
                        .text_color(cx.theme().muted_foreground)
                        .child("Three reports finished overnight."),
                ),
        )
}
```

## Examples

### Own colours, slower

`colors` takes the crest, middle and bottom colours; `speed` is the number
of seconds per wave loop. A larger number moves more slowly, and `0` keeps
the shape still.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::gradient_floor::GradientFloor;

fn ocean_floor() -> impl IntoElement {
    GradientFloor::new("ocean-floor")
        .colors(
            hsla(0.48, 0.7, 0.62, 1.),
            hsla(0.58, 0.75, 0.55, 1.),
            hsla(0.68, 0.6, 0.4, 1.),
        )
        .speed(8.)
        .w(px(480.))
        .h(px(240.))
        .radius(px(14.))
}
```

### A still floor behind a prompt

With the motion off the floor becomes a static backdrop, here under an
input box on a bordered card.

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::*;
use isonomic_ui_extra::gradient_floor::GradientFloor;

fn prompt_backdrop(prompt: impl IntoElement, cx: &App) -> impl IntoElement {
    GradientFloor::new("prompt-floor")
        .speed(0.)
        .h(px(220.))
        .radius(px(12.))
        .border_1()
        .border_color(cx.theme().border)
        .flex()
        .items_end()
        .p_4()
        .child(prompt)
}
```

## API reference

### GradientFloor

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `new` | `impl Into<ElementId>` | none | Creates the floor; the id keeps its animation clock. |
| `child` / `children` | `impl IntoElement` | none | Content laid out above the floor. |
| `colors` | `(impl Into<Hsla>, impl Into<Hsla>, impl Into<Hsla>)` | theme yellow, red, blue | The gradient from the crest down: crest, middle, bottom. |
| `speed` | `f32` | `3.` | Seconds per wave loop; `0.` keeps the shape still. |
| `radius` | `impl Into<Pixels>` | `px(0.)` | Corner radius; the colour follows the bottom corners. |
| `Styled` methods | GPUI styles | none | Size, border, padding and layout of the root, for example its height. |

Two helpers behind the drawing are public: `crest(u, t, offset)` gives the
wave height from -1 to 1 at a point across and a moment in the loop, and
`shade(&colors, share)` the colour that far from the crest to the bottom.

## Accessibility

- The floor is drawn on a canvas and has nothing for a screen reader to
  announce; only your children are read
- Check that text over the brightest colour stays easy to read, or move it
  higher up where the plain background shows through

## Motion

- Two waves of different length travel in opposite directions, so the peaks
  and valleys keep changing shape
- The colour and the light sheen drift sideways on the same beat, the sheen
  a little less
- With reduced motion turned on in the system settings, the floor stays
  still

## Responsive behavior

- The floor fills the root's width and stays anchored to its bottom edge, so
  give the root a height
- The background above the floor is the theme's background colour; pass
  `bg` to use another. In a dark theme the sheen uses the foreground colour
  at a lower strength

## Performance

- While it moves, the floor asks for a new frame on every frame it is drawn.
  Set `speed(0.)` where the motion is not needed

## Related

- [Source](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/gradient_floor.rs)
  of the gradient floor
- [Gallery story](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/gallery/src/stories/extra/gradient_floor.rs)
  with a hero block and a still floor
