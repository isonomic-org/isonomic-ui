# Gradient text

Letters filled with a slow, flowing gradient. The colour drifts through the
word in a gentle loop, and the first time the text is shown it sweeps in
from the left.

## When to use

- A single word or short phrase in a large headline that should carry the
  brand
- One highlight inside a heading, such as a product name or the point of the
  sentence

## When not to use

- Running text or long paragraphs: moving colour makes them tiring to read
- Several highlights on the same screen: the effect only works when it is
  rare

## Installation

Add the kit and its extra components to your application. The text lives in
the `isonomic-ui-extra` crate.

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

Give the text an id, which keeps its sweep and flow steady across renders,
and place it inside a headline. It takes its typeface, size and weight from
the element around it.

```rust
use isonomic_ui::component::h_flex;
use isonomic_ui::*;
use isonomic_ui_extra::gradient_text::GradientText;

fn headline() -> impl IntoElement {
    h_flex()
        .flex_wrap()
        .gap_x(px(10.))
        .text_size(px(44.))
        .font_weight(FontWeight::BOLD)
        .child("Reports that feel")
        .child(GradientText::new("headline-accent", "instant."))
}
```

Pick your own colours and pace, or turn the opening sweep off for text that
should appear already coloured:

```rust
use isonomic_ui::*;
use isonomic_ui_extra::gradient_text::GradientText;

fn sunset() -> impl IntoElement {
    GradientText::new("sunset-word", "Golden hour")
        .colors([
            hsla(0.03, 0.85, 0.55, 1.),
            hsla(0.11, 0.9, 0.58, 1.),
            hsla(0.88, 0.6, 0.6, 1.),
        ])
        .speed(12.)
        .sweep(false)
        .text_size(px(36.))
}
```

## API reference

### GradientText

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `GradientText::new` | `(impl Into<ElementId>, impl Into<SharedString>)` | none | The text and the id that keeps its animation steady. |
| `colors` | `impl IntoIterator<Item = impl Into<Hsla>>` | theme colours | The start and end of the gradient, then up to two colours that drift across it. Fewer than two keeps the theme's colours. |
| `speed` | `f32` | `8.0` | Seconds per flow cycle, at least 0.5. |
| `sweep` | `bool` | `true` | Sweeps the colour in from the left the first time the text is shown. |
| Styled methods | `Styled` | inherited | Font size, weight, margins and the rest of GPUI's styling. |

`gradient_at(colors, u, t)` returns the colour the text uses at a point
across its width and a phase of the loop, if something next to the text
should match it.

## Accessibility

- The element is a label whose accessible name is the text itself, so
  screen readers read the word as usual
- Choose colours with enough contrast against the background behind them;
  the theme's defaults are picked for the kit's light and dark surfaces

## Motion

- Soft patches of colour drift back and forth over the gradient between
  the first two colours, one cycle every few seconds
- The sweep brings the colour in once, with a soft leading edge, the first
  time the text appears
- With reduced motion turned on in the system settings, the finished
  gradient is shown standing still

## Responsive behavior

- The text is laid out like any other text, so it wraps and scales with the
  headline it sits in
- Without `colors`, the gradient follows the active theme and changes with
  it between light and dark

## Related

- [`TextReveal`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/text_reveal.rs):
  text that arrives word by word, each piece rising out of a soft blur
