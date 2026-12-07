# Color picker

A small swatch button; pressing it shows a popover for choosing a color. The popover has
a palette tab with featured colors and the theme's color families, a sliders
tab for hue, saturation, lightness and opacity, and a hex field for typing a
value directly. `ColorSelect` puts the same popover behind a framed form
field.

## Import

```rust
use isonomic_ui::component::color_picker::{
    ColorPicker, ColorPickerEvent, ColorPickerState, ColorSelect,
};
```

## Usage

### Basic color picker

The picker keeps its value in a `ColorPickerState` entity. Create it once,
in your view's constructor, and render a `ColorPicker` for it.

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::color_picker::{ColorPicker, ColorPickerState};
use isonomic_ui::*;

struct LabelColor {
    color: Entity<ColorPickerState>,
}

impl LabelColor {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let start = cx.theme().green;
        let color = cx.new(|cx| ColorPickerState::new(window, cx).default_value(start));
        Self { color }
    }
}

impl Render for LabelColor {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        ColorPicker::new(&self.color)
    }
}
```

### Listening for changes

The state emits `ColorPickerEvent::Change` with the new color, or `None`
when the value is cleared. Keep the subscription in your view.

```rust
use isonomic_ui::component::Colorize as _;
use isonomic_ui::component::color_picker::{ColorPicker, ColorPickerEvent, ColorPickerState};
use isonomic_ui::*;

struct HighlightSetting {
    color: Entity<ColorPickerState>,
    chosen: Option<Hsla>,
    _watch: Subscription,
}

impl HighlightSetting {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let color = cx.new(|cx| ColorPickerState::new(window, cx));
        let watch = cx.subscribe(&color, |this, _, event: &ColorPickerEvent, cx| {
            let ColorPickerEvent::Change(picked) = event;
            this.chosen = *picked;
            cx.notify();
        });
        Self {
            color,
            chosen: None,
            _watch: watch,
        }
    }
}

impl Render for HighlightSetting {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let caption = self
            .chosen
            .map(|c| c.to_hex())
            .unwrap_or_else(|| "None yet".into());
        div()
            .flex()
            .gap_2()
            .child(ColorPicker::new(&self.color))
            .child(caption)
    }
}
```

### Setting the starting color

`default_value` sets the color the state starts with. Later, `set_value`
changes it from code.

```rust
use isonomic_ui::component::color_picker::ColorPickerState;
use isonomic_ui::*;

fn reset_to_brand(state: &Entity<ColorPickerState>, window: &mut Window, cx: &mut App) {
    let brand = hsla(0.58, 0.72, 0.48, 1.0);
    state.update(cx, |state, cx| state.set_value(brand, window, cx));
}
```

### Sizes

The button takes the kit's shared sizes through the `Sizable` trait.

```rust
use isonomic_ui::component::Sizable as _;
use isonomic_ui::component::color_picker::{ColorPicker, ColorPickerState};
use isonomic_ui::component::h_flex;
use isonomic_ui::*;

fn every_size(state: &Entity<ColorPickerState>) -> impl IntoElement {
    h_flex()
        .gap_3()
        .child(ColorPicker::new(state).xsmall())
        .child(ColorPicker::new(state).small())
        .child(ColorPicker::new(state))
        .child(ColorPicker::new(state).large())
}
```

### Featured colors

The top row of the palette tab shows the theme's main colors unless you
pass your own, such as recently used or brand colors.

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::color_picker::{ColorPicker, ColorPickerState};
use isonomic_ui::*;

fn with_favourites(state: &Entity<ColorPickerState>, cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    ColorPicker::new(state).featured_colors(vec![theme.primary, theme.cyan, theme.magenta])
}
```

### An icon instead of the swatch

With `icon`, the button shows that icon rather than a square of the current
color.

```rust
use isonomic_ui::component::IconName;
use isonomic_ui::component::color_picker::{ColorPicker, ColorPickerState};
use isonomic_ui::*;

fn palette_button(state: &Entity<ColorPickerState>) -> impl IntoElement {
    ColorPicker::new(state).icon(IconName::Palette)
}
```

### With a label

`label` writes a caption beside the button and names it for screen
readers. `accessibility_label` changes only the announced name.

```rust
use isonomic_ui::component::color_picker::{ColorPicker, ColorPickerState};
use isonomic_ui::*;

fn labelled(state: &Entity<ColorPickerState>) -> impl IntoElement {
    ColorPicker::new(state)
        .label("Calendar color")
        .accessibility_label("Color of the team calendar")
}
```

### Where the popover opens

`anchor` picks the corner of the popover that attaches to the button.

```rust
use isonomic_ui::component::color_picker::{ColorPicker, ColorPickerState};
use isonomic_ui::*;

fn opens_upward(state: &Entity<ColorPickerState>) -> impl IntoElement {
    ColorPicker::new(state).anchor(Anchor::BottomLeft)
}
```

### Color select

`ColorSelect` shows the current swatch, its hex value and a caret inside a
framed field, the same height as the kit's inputs and selects. Use it
inside forms and keep `ColorPicker` for compact toolbars.

```rust
use isonomic_ui::component::Sizable as _;
use isonomic_ui::component::color_picker::{ColorPickerState, ColorSelect};
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

fn form_fields(
    border: &Entity<ColorPickerState>,
    fill: &Entity<ColorPickerState>,
) -> impl IntoElement {
    v_flex()
        .gap_3()
        .child(ColorSelect::new(border).accessibility_label("Border color"))
        .child(ColorSelect::new(fill).large().placeholder("No fill"))
}
```

## Color selection interface

### Color palettes

The palette tab lays out the theme's color families from light to dark:

- **Stone**: neutral greys
- **Red**, **Orange** and **Yellow**: the warm families
- **Green** and **Cyan**: the fresh families
- **Blue**, **Purple** and **Pink**: the cool families

Hovering a swatch previews it on the button; clicking picks it.

### Featured colors section

A row above the families. Without `featured_colors` it holds the theme's
red, blue, green, yellow, cyan and magenta, each with its light variant.

### Hex input field

The field under the palette takes a six-digit hex value such as
`#2F7DE1`. The color previews while you type and is picked when the value
is complete.

## Color formats

### RGB (red, green, blue)

Colors are `Hsla` values. Convert to `Rgba` when you need channels:

```rust
use isonomic_ui::*;

fn channels(color: Hsla) -> (f32, f32, f32) {
    let rgb = color.to_rgb();
    (rgb.r, rgb.g, rgb.b)
}
```

### HSL (hue, saturation, lightness)

The picker's own format. Every channel runs from 0 to 1, hue included.

```rust
use isonomic_ui::*;

fn teal() -> Hsla {
    hsla(0.5, 0.6, 0.42, 1.0)
}

fn is_dark(color: Hsla) -> bool {
    color.l < 0.5
}
```

### Hex format

The `Colorize` trait reads and writes hex strings.

```rust
use isonomic_ui::component::Colorize as _;
use isonomic_ui::*;

fn round_trip(text: &str) -> Option<String> {
    Hsla::parse_hex(text).ok().map(|color| color.to_hex())
}
```

## Alpha channel

The sliders tab has an opacity slider, and the picked color keeps its
alpha. In code, set it with `hsla` or `opacity`:

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::*;

fn overlay(cx: &App) -> Hsla {
    cx.theme().blue.opacity(0.35)
}

fn faint_ink() -> Hsla {
    hsla(0.0, 0.0, 0.1, 0.6)
}
```

## API Reference

- [`ColorPicker`]: the swatch button and its popover
- [`ColorSelect`]: the same popover behind a framed field
- [`ColorPickerState`]: the value, the open state and the active tab
- [`ColorPickerEvent`]: `Change(Option<Hsla>)`, emitted when the value
  changes

[`ColorPicker`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/color_picker.rs
[`ColorSelect`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/color_picker.rs
[`ColorPickerState`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/base/src/color_picker.rs
[`ColorPickerEvent`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/base/src/color_picker.rs

## Examples

### Theme editor

One state per editable color, each beside its name.

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::color_picker::{ColorPicker, ColorPickerState};
use isonomic_ui::component::{h_flex, v_flex};
use isonomic_ui::*;

struct PaletteEditor {
    slots: Vec<(&'static str, Entity<ColorPickerState>)>,
}

impl PaletteEditor {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let theme = cx.theme();
        let starts = [
            ("Links", theme.blue),
            ("Warnings", theme.yellow),
            ("Errors", theme.red),
        ];
        let slots = starts
            .into_iter()
            .map(|(name, start)| {
                (
                    name,
                    cx.new(|cx| ColorPickerState::new(window, cx).default_value(start)),
                )
            })
            .collect();
        Self { slots }
    }
}

impl Render for PaletteEditor {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let rows = self.slots.iter().map(|(name, state)| {
            h_flex()
                .justify_between()
                .child(*name)
                .child(ColorPicker::new(state))
        });
        v_flex().gap_3().children(rows)
    }
}
```

### Brand color selector

```rust
use isonomic_ui::component::Sizable as _;
use isonomic_ui::component::color_picker::{ColorPicker, ColorPickerState};
use isonomic_ui::*;

fn brand_picker(state: &Entity<ColorPickerState>) -> impl IntoElement {
    let brand = vec![
        hsla(0.03, 0.78, 0.56, 1.0),
        hsla(0.45, 0.55, 0.45, 1.0),
        hsla(0.62, 0.70, 0.50, 1.0),
    ];
    ColorPicker::new(state)
        .featured_colors(brand)
        .label("Brand")
        .large()
}
```

### Toolbar color picker

```rust
use isonomic_ui::component::color_picker::{ColorPicker, ColorPickerState};
use isonomic_ui::component::{IconName, Sizable as _};
use isonomic_ui::*;

fn ink_button(state: &Entity<ColorPickerState>) -> impl IntoElement {
    ColorPicker::new(state)
        .icon(IconName::ALargeSmall)
        .small()
        .accessibility_label("Text color")
        .anchor(Anchor::TopRight)
}
```

### Palette builder

Add a new state for every swatch the user creates.

```rust
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::component::color_picker::{ColorPicker, ColorPickerState};
use isonomic_ui::component::{IconName, Sizable as _, h_flex};
use isonomic_ui::*;

struct SwatchRow {
    swatches: Vec<Entity<ColorPickerState>>,
}

impl Render for SwatchRow {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let add = Button::new("new-swatch")
            .ghost()
            .icon(IconName::Plus)
            .accessibility_label("Add a swatch")
            .on_click(cx.listener(|this, _, window, cx| {
                let state = cx.new(|cx| ColorPickerState::new(window, cx));
                this.swatches.push(state);
                cx.notify();
            }));
        h_flex()
            .gap_1()
            .children(
                self.swatches
                    .iter()
                    .map(|state| ColorPicker::new(state).small()),
            )
            .child(add)
    }
}
```

### Checking a color before using it

React to the change event and keep only colors that pass your rule, such
as enough lightness for white text on top.

```rust
use isonomic_ui::component::color_picker::{ColorPickerEvent, ColorPickerState};
use isonomic_ui::*;

struct ButtonFill {
    applied: Hsla,
    too_light: bool,
    _watch: Subscription,
}

impl ButtonFill {
    fn watch(state: &Entity<ColorPickerState>, cx: &mut Context<Self>) -> Subscription {
        cx.subscribe(state, |this, _, event: &ColorPickerEvent, cx| {
            if let ColorPickerEvent::Change(Some(color)) = event {
                this.too_light = color.l > 0.7;
                if !this.too_light {
                    this.applied = *color;
                }
                cx.notify();
            }
        })
    }
}
```

## Overview

The swatch button for a color that belongs to something, such as a
project, a tag or a calendar. `ColorPicker` is the compact button;
`ColorSelect` is the same choice as a form field.

## When to use

- Choosing a color that belongs to a thing: a project, a label, an
  assistant, a calendar
- Theme or brand settings that accept every color, offering some featured
  ones as a starting point
- Inside a form, as a `ColorSelect` next to other fields

## When not to use

- Only four or five allowed colors: offer them as toggle buttons instead
- A color that really stands for a status or a kind: use a select with
  named options
- Small floating forms for other values: build them on the popover
  directly

## Installation

Add the kit to your application. Everything on this page lives in the
`isonomic-ui` crate.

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

Seed the state from your stored hex value and write it back when the user
picks another color.

```rust
use isonomic_ui::component::Colorize as _;
use isonomic_ui::component::color_picker::{ColorPicker, ColorPickerEvent, ColorPickerState};
use isonomic_ui::*;

struct ProjectColor {
    stored_hex: String,
    state: Entity<ColorPickerState>,
    _save: Subscription,
}

impl ProjectColor {
    fn new(stored_hex: String, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let start = Hsla::parse_hex(&stored_hex).ok();
        let state = cx.new(|cx| {
            let state = ColorPickerState::new(window, cx);
            match start {
                Some(color) => state.default_value(color),
                None => state,
            }
        });
        let save = cx.subscribe(&state, |this, _, event: &ColorPickerEvent, _cx| {
            if let ColorPickerEvent::Change(Some(color)) = event {
                this.stored_hex = color.to_hex();
            }
        });
        Self {
            stored_hex,
            state,
            _save: save,
        }
    }
}

impl Render for ProjectColor {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        ColorPicker::new(&self.state).label("Project color")
    }
}
```

## More examples

### Opacity in a form

Open the sliders tab to set opacity; the field shows the swatch with its
transparency.

```rust
use isonomic_ui::component::color_picker::{ColorPickerState, ColorSelect};
use isonomic_ui::*;

fn tinted_field(window: &mut Window, cx: &mut App) -> Entity<ColorPickerState> {
    let tint = hsla(0.58, 0.9, 0.5, 0.8);
    let state = cx.new(|cx| ColorPickerState::new(window, cx).default_value(tint));
    state.update(cx, |state, cx| state.set_active_tab(1, cx));
    state
}

fn tint_select(state: &Entity<ColorPickerState>) -> impl IntoElement {
    ColorSelect::new(state).accessibility_label("Highlight tint")
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `ColorPickerState::default_value` | `impl Into<Hsla>` | none | The starting color. |
| `ColorPickerState::set_value` / `clear_value` | `Hsla` | | Change or clear the color from code. |
| `ColorPickerState::value` | `Option<Hsla>` | | The picked color. |
| `ColorPickerState::set_open` / `is_open` | `bool` | `false` | Open or close the popover from code, and read whether it is open. |
| `ColorPickerState::set_active_tab` | `usize` | `0` | `0` for the palette, `1` for the sliders. |
| `ColorPicker::featured_colors` | `Vec<Hsla>` | theme colors | The top row of swatches. |
| `ColorPicker::icon` | `impl Into<Icon>` | none | Shows an icon in place of the swatch. |
| `ColorPicker::label` | `impl Into<SharedString>` | none | A visible caption that also names the button. |
| `ColorPicker::accessibility_label` | `impl Into<SharedString>` | label | The announced name only. |
| `ColorPicker::anchor` | `Anchor` | `TopLeft` | The popover corner attached to the button. |
| `ColorSelect::placeholder` | `impl Into<SharedString>` | none | Text shown while no color is picked. |
| `xsmall()` .. `large()` | `Sizable` | `medium()` | The size of the button or field. |

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Enter` / `Space` | On the button or field: opens the popover. |
| `Left` / `Right`, `Up` / `Down` | On a slider: one step down or up. |
| `Page Up` / `Page Down` | On a slider: a larger step. |
| `Home` / `End` | On a slider: the start or the end. |
| `Tab` | Moves through the tabs, the sliders and the hex field. |
| `Escape` | Closes the popover. |

## Accessibility

- The button is named by its `label`, or by `accessibility_label` when the
  caption is not the right name
- The hue, saturation, lightness and opacity controls are real sliders, so
  each is announced with its value
- The hex field is an ordinary text input, so the value can always be typed
  instead of dragged

## Motion

- The popover opens and closes with the kit's popover transition
- Hovering a swatch previews it on the button before it is picked

## Responsive behavior

- The popover stays on screen and opens from the corner you set with
  `anchor`
- Each slider track shows the gradient it moves through, drawn from the
  current color
- Colors and surfaces come from the active theme, so light and dark follow
  the application

## Related

- [Popover](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/popover.rs):
  the floating card the picker opens in
- [Text input](https://github.com/isonomic-org/isonomic-ui-kit/tree/main/crates/component/src/input):
  the field behind the hex value
- [Select](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/select.rs):
  choosing one named option
- [Slider](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/slider.rs):
  the control behind each channel
