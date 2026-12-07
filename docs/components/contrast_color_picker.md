# Contrast colour picker

A palette of named swatches where every colour is checked as text on a
background before anyone picks it. Each swatch carries a tick or a warning,
and the picked colour opens a panel with sample text on that background,
its contrast ratio and whether it passes for normal and for large text.
Recently used colours sit in a short row of their own.

## Overview

The picker is meant for colours that will be read: label text, amounts,
status words. It works from a fixed palette rather than a free colour
field, so every choice on offer has already been measured against the
background it will sit on.

## When to use

- Letting people choose a text or label colour from a brand palette while
  keeping it legible
- Theme settings where a colour must stay readable on a known surface
- Reviewing a palette to see which entries hold up as text

## When not to use

- Any colour at all, picked from a hue and saturation field: use the kit's
  `ColorPicker`
- A colour that really stands for a state or a category: a `Select` with
  named options says what it means
- A small fixed set where readability is not in question: a row of toggle
  buttons is quicker

## Installation

The picker lives in the `isonomic-ui-extra` crate, next to the kit itself.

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

The picker does not hold the choice itself. Keep the picked index and the
recent list in your view, pass them in with `picked` and `recent`, and
update them from `on_pick`.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::contrast_color_picker::ContrastColorPicker;

struct LabelColour {
    picked: Option<usize>,
    recent: Vec<usize>,
}

fn swatches() -> Vec<(SharedString, Hsla)> {
    vec![
        ("Night".into(), hsla(230. / 360., 0.2, 0.12, 1.)),
        ("Pine".into(), hsla(160. / 360., 0.5, 0.28, 1.)),
        ("Plum".into(), hsla(290. / 360., 0.45, 0.4, 1.)),
        ("Lemon".into(), hsla(55. / 360., 0.95, 0.6, 1.)),
    ]
}

impl Render for LabelColour {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let handle = cx.entity();
        ContrastColorPicker::new("label-colour", swatches())
            .picked(self.picked)
            .recent(self.recent.clone())
            .on_pick(move |ix, _window, cx| {
                handle.update(cx, |this, cx| {
                    if let Some(previous) = this.picked.replace(ix) {
                        this.recent.retain(|r| *r != previous && *r != ix);
                        this.recent.insert(0, previous);
                    }
                    cx.notify();
                })
            })
    }
}
```

## Examples

### Checking against a dark surface

Swatches are measured against the theme's background unless you name
another one with `background`, for example the dark card the text will
sit on.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::contrast_color_picker::ContrastColorPicker;

fn on_dark_card(picked: Option<usize>) -> impl IntoElement {
    let palette = vec![
        ("Snow".into(), hsla(0., 0., 0.97, 1.)),
        ("Sand".into(), hsla(40. / 360., 0.4, 0.75, 1.)),
        ("Navy".into(), hsla(225. / 360., 0.6, 0.25, 1.)),
    ];
    ContrastColorPicker::new("banner-text", palette)
        .background(hsla(222. / 360., 0.3, 0.14, 1.))
        .picked(picked)
}
```

### Measuring a pair yourself

The same arithmetic the swatches use is public, so a form can check a
colour pair before saving it.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::contrast_color_picker::{contrast_ratio, passes};

fn readable_as_body_text(text: Hsla, surface: Hsla) -> bool {
    let (normal, _large) = passes(contrast_ratio(text, surface));
    normal
}
```

## API Reference

### ContrastColorPicker

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `ContrastColorPicker::new` | `(impl Into<ElementId>, Vec<(SharedString, Hsla)>)` | none | The id and the palette, each colour with the name read out for it. |
| `picked` | `Option<usize>` | `None` | The chosen colour, by its place in the palette. |
| `recent` | `Vec<usize>` | empty | Colours used before, newest first; up to six are shown. |
| `background` | `Hsla` | theme background | The surface every swatch is checked against. |
| `on_pick` | `Fn(usize, &mut Window, &mut App)` | none | A swatch was clicked or reached with the arrow keys. |
| `Styled` methods | `StyleRefinement` | none | Size and spacing of the card. |

### Helpers

| Function | Type | Description |
| --- | --- | --- |
| `luminance` | `fn(Hsla) -> f32` | Relative luminance, 0 for black to 1 for white. |
| `contrast_ratio` | `fn(Hsla, Hsla) -> f32` | The ratio between two colours, from 1 to 21. |
| `passes` | `fn(f32) -> (bool, bool)` | Whether a ratio passes for normal text (4.5) and for large text (3). |
| `step_swatch` | `fn(Option<usize>, usize, &str) -> Option<usize>` | The swatch an arrow, Home or End key moves to, wrapping at the ends. |

See the [`ContrastColorPicker`] source.

[`ContrastColorPicker`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/contrast_color_picker.rs

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Right` or `Down` | Picks the next swatch, wrapping to the first |
| `Left` or `Up` | Picks the previous swatch, wrapping to the last |
| `Home` or `End` | Picks the first or the last swatch |
| `Tab` | Moves focus into the palette and on past it; the palette is one stop |

## Accessibility

- The palette is a radio group named "Text colour"; each swatch is a radio
  button that says its name, its ratio and whether it is readable
- The swatches in the recent row are buttons announced as "Use again"
- The verdict panel is a status that reads the ratio and the result for
  normal and large text, so the outcome never rests on colour alone
- The focus ring shows on the picked swatch only while the palette has
  keyboard focus

## Motion

- Pressing a swatch tints it briefly, in its own colour
- The verdict panel changes at once when the pick changes; nothing slides

## Responsive behavior

- The card fills its container up to a moderate width
- Swatches wrap onto new rows when the space is narrow
- Colours of the frame come from the theme, so light and dark follow the
  app; the swatches and the checked background stay as given

## Related

- `ColorPicker`: free colour choice with hue, saturation and a hex field
- `Popover`: a floating card, for showing the picker from a button
- `Select`: one named option from a list
