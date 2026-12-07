# Checkbox

A box people tick for a yes-or-no choice. It takes a label, an optional
second line, a mixed state for "select all" rows, a disabled state and the
kit's shared sizes.

The checkbox does not keep its own value. `on_change` hands you the value
the reader asked for; store it, call `cx.notify()`, and pass it back through
`checked`. `on_click` is an older name for the same callback: setting either
replaces the handler, so whichever is called last is the one that runs.

## Import

```rust
use isonomic_ui::component::checkbox::Checkbox;
```

## Usage

### Basic checkbox

Give it an id and a label, then react to the requested value.

```rust
use isonomic_ui::component::checkbox::Checkbox;
use isonomic_ui::*;

fn newsletter() -> impl IntoElement {
    Checkbox::new("weekly-digest")
        .label("Send me the weekly digest")
        .checked(false)
        .on_change(|wanted, _window, _cx| {
            println!("digest wanted: {wanted}");
        })
}
```

The callback runs on every press of the box, its label or the space bar,
and gets the value the checkbox should take next.

### Holding the value in your view

Keep the value in the view that renders the checkbox and write it back from
`on_change` before notifying:

```rust
use isonomic_ui::component::checkbox::Checkbox;
use isonomic_ui::*;

pub struct DarkModeSetting {
    enabled: bool,
}

impl DarkModeSetting {
    pub fn new() -> Self {
        Self { enabled: true }
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }
}

impl Render for DarkModeSetting {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Checkbox::new("dark-mode")
            .label("Use the dark theme at night")
            .checked(self.enabled)
            .on_change(cx.listener(|this, wanted: &bool, _window, cx| {
                this.enabled = *wanted;
                cx.notify();
            }))
    }
}
```

### Sizes

The checkbox takes the kit's shared sizes through `Sizable`; the box and
the label text grow together.

```rust
use isonomic_ui::component::Sizable as _;
use isonomic_ui::component::checkbox::Checkbox;
use isonomic_ui::*;

fn sizes() -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(Checkbox::new("tiny").xsmall().label("Extra small"))
        .child(Checkbox::new("compact").small().label("Small"))
        .child(Checkbox::new("regular").label("Medium, the default"))
        .child(Checkbox::new("big").large().label("Large"))
}
```

### Mixed state

`indeterminate(true)` marks a box that stands for a group in which only
some items are ticked. It draws a dash, tells screen readers the state is
mixed, and takes precedence over `checked`. Pressing it asks for `true`, so
one handler can tick or clear the whole group:

```rust
use isonomic_ui::component::checkbox::Checkbox;
use isonomic_ui::*;

struct Attachment {
    name: SharedString,
    keep: bool,
}

struct Attachments {
    items: Vec<Attachment>,
}

impl Render for Attachments {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let every = self.items.iter().all(|item| item.keep);
        let any = self.items.iter().any(|item| item.keep);
        Checkbox::new("keep-all")
            .label("Keep every attachment")
            .checked(every)
            .indeterminate(any && !every)
            .on_change(cx.listener(|this, wanted: &bool, _window, cx| {
                for item in &mut this.items {
                    item.keep = *wanted;
                }
                cx.notify();
            }))
    }
}
```

### Disabled

A disabled checkbox is drawn faded and never calls its handler.

```rust
use isonomic_ui::component::Disableable as _;
use isonomic_ui::component::checkbox::Checkbox;
use isonomic_ui::*;

fn locked_option() -> impl IntoElement {
    Checkbox::new("admin-only")
        .label("Managed by your administrator")
        .checked(true)
        .disabled(true)
}
```

### Without a label

A box with no visible text has no name for screen readers, so they cannot
tell it from its neighbours. Give it one with `accessibility_label`; nothing
extra is drawn:

```rust
use isonomic_ui::component::checkbox::Checkbox;
use isonomic_ui::*;

fn row_selector() -> impl IntoElement {
    Checkbox::new("select-row-7")
        .accessibility_label("Select invoice 1007")
        .checked(false)
}
```

### Tab order

```rust
use isonomic_ui::component::checkbox::Checkbox;
use isonomic_ui::*;

fn ordered() -> impl IntoElement {
    Checkbox::new("second-stop")
        .label("Reached second with Tab")
        .tab_index(2)
        .tab_stop(true)
}
```

## API Reference

- [`Checkbox`]

### Styling

`Checkbox` implements `Sizable`, `Disableable`, `Selectable` and `Styled`:

- `xsmall()`: the smallest box and text
- `small()`: a compact size
- `medium()`: the default
- `large()`: a larger box and text
- `disabled(bool)`: the disabled state
- `selected(bool)`: the same as `checked`

[`Checkbox`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/checkbox.rs

## Examples

### A list of options

```rust
use isonomic_ui::component::checkbox::Checkbox;
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

fn toppings() -> impl IntoElement {
    v_flex()
        .gap_2()
        .child(Checkbox::new("olives").label("Olives").checked(true))
        .child(Checkbox::new("peppers").label("Peppers"))
        .child(Checkbox::new("onions").label("Onions"))
}
```

### In a form

```rust
use isonomic_ui::component::checkbox::Checkbox;
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

struct SignUp {
    accepted_rules: bool,
    wants_tips: bool,
}

impl Render for SignUp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let column = v_flex().gap_3();
        column
            .child(
                Checkbox::new("rules")
                    .label("I have read the house rules")
                    .checked(self.accepted_rules)
                    .on_change(cx.listener(|this, wanted: &bool, _window, cx| {
                        this.accepted_rules = *wanted;
                        cx.notify();
                    })),
            )
            .child(
                Checkbox::new("tips")
                    .label("Email me getting-started tips")
                    .checked(self.wants_tips)
                    .on_change(cx.listener(|this, wanted: &bool, _window, cx| {
                        this.wants_tips = *wanted;
                        cx.notify();
                    })),
            )
    }
}
```

## Overview

A real checkbox with a label and an optional quiet second line, a mixed
state for "select all", and a check mark that fades in. It sits with
the kit's other choice controls: `Switch` for settings that apply at once
and `RadioGroup` for one choice among several, the radios moved with the
arrow keys.

## When to use

- Yes-or-no answers saved together with a form: accepting rules, picking
  several items from a list, opting in to something
- A "select all" over a list, where the mixed state draws a dash until
  every item, or none, is ticked

## When not to use

- A setting that takes effect the moment it is flipped: use a `Switch`
- One answer out of several: use a `RadioGroup`, a segmented switcher or a
  select

## Installation

Add the kit to your application. The checkbox lives in the `isonomic-ui`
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

Build the boxes from your own records, with a "select all" row on top that
shows the mixed state while only part of the list is chosen. Anything added
with `child` appears as a quieter line under the label.

```rust
use isonomic_ui::component::checkbox::Checkbox;
use isonomic_ui::component::{ActiveTheme as _, v_flex};
use isonomic_ui::*;

struct Alerts {
    kinds: Vec<(SharedString, SharedString)>,
    chosen: Vec<SharedString>,
}

impl Render for Alerts {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let total = self.kinds.len();
        let picked = self.chosen.len();
        let quiet = cx.theme().muted_foreground;
        let head = Checkbox::new("alerts-all")
            .label("All alerts")
            .checked(picked == total)
            .indeterminate(picked > 0 && picked < total)
            .on_change(cx.listener(|this, wanted: &bool, _window, cx| {
                this.chosen = if *wanted {
                    this.kinds.iter().map(|(id, _)| id.clone()).collect()
                } else {
                    Vec::new()
                };
                cx.notify();
            }));
        let rows = self.kinds.iter().map(|(id, hint)| {
            let key = id.clone();
            Checkbox::new(ElementId::Name(id.clone()))
                .label(id.clone())
                .checked(self.chosen.contains(id))
                .child(div().text_sm().text_color(quiet).child(hint.clone()))
                .on_change(cx.listener(move |this, wanted: &bool, _window, cx| {
                    this.chosen.retain(|other| other != &key);
                    if *wanted {
                        this.chosen.push(key.clone());
                    }
                    cx.notify();
                }))
        });
        v_flex().gap_2().child(head).children(rows)
    }
}
```

## More API reference

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `Checkbox::new` | `impl Into<ElementId>` | none | A checkbox with its id. |
| `label` | `impl Into<Text>` | none | Drawn beside the box; pressing it toggles too. |
| `child` / `children` | `impl IntoElement` | none | Extra content under the label, such as a quiet second line. |
| `checked` | `bool` | `false` | Whether the box is ticked. |
| `indeterminate` | `bool` | `false` | Draws a dash and reports the mixed state; wins over `checked`. |
| `on_change` | `Fn(&bool, &mut Window, &mut App)` | none | Receives the value the reader asked for. `on_click` is the same callback. |
| `disabled` | `bool` | `false` | Fades the box and ignores presses. |
| `accessibility_label` | `impl Into<SharedString>` | none | The name screen readers announce, in place of the visible label. |
| `tooltip` | `impl Into<SharedString>` | none | A tooltip on hover. |
| `tab_index` / `tab_stop` | `isize` / `bool` | `0` / `true` | Where it sits in the tab order, and whether it is in it at all. |

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Space` | Toggles the focused checkbox |
| `Tab` | Moves to the next control; every checkbox is its own stop |

## Accessibility

- The checkbox reports its role and its checked, unchecked or mixed state
  to assistive technology, named by its label or `accessibility_label`
- Put related boxes under a heading so the question is clear next to each
  choice
- The focus ring follows keyboard focus and uses the theme's ring color

## Motion

- The box fills and the check mark fades in on a spring; the dash fades
  in the same way for the mixed state
- With reduced motion turned on, the change is immediate

## Responsive behavior

- A long label wraps, and the box stays level with its first line
- Light and dark follow the active theme

## Related

- [`Switch`]: on or off for a setting that applies at once
- [`Radio`]: one choice out of a small group
- [`Select`]: one choice from a longer list in a dropdown

[`Switch`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/switch.rs
[`Radio`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/radio.rs
[`Select`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/select.rs

## Usage with other choice controls

A settings group often mixes the three: a `Switch` for something that
applies at once, a `Checkbox` to remember a choice, and a `RadioGroup` for
one level out of several.

```rust
use isonomic_ui::component::checkbox::Checkbox;
use isonomic_ui::component::radio::{Radio, RadioGroup};
use isonomic_ui::component::switch::Switch;
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

struct Playback {
    autoplay: bool,
    remember: bool,
    quality: usize,
}

impl Render for Playback {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let column = v_flex().gap_3();
        column
            .child(
                Switch::new("autoplay")
                    .label("Play the next episode")
                    .checked(self.autoplay)
                    .on_change(cx.listener(|this, on: &bool, _window, cx| {
                        this.autoplay = *on;
                        cx.notify();
                    })),
            )
            .child(
                Checkbox::new("remember-quality")
                    .label("Remember this quality")
                    .checked(self.remember)
                    .on_change(cx.listener(|this, on: &bool, _window, cx| {
                        this.remember = *on;
                        cx.notify();
                    })),
            )
            .child(
                RadioGroup::vertical("quality")
                    .child(Radio::new("q-data").label("Save data"))
                    .child(Radio::new("q-best").label("Best picture"))
                    .selected_index(Some(self.quality))
                    .on_change(cx.listener(|this, ix: &usize, _window, cx| {
                        this.quality = *ix;
                        cx.notify();
                    })),
            )
    }
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `Checkbox::checked` / `Switch::checked` | `bool` | `false` | The value, always held by your view. |
| `on_change` | `Fn(&bool, &mut Window, &mut App)` | none | Called on every toggle with the requested value. |
| `label` | `impl Into<Text>` | none | The visible label; pressing it toggles. Without one, set `accessibility_label`. |
| `Checkbox::child` | `impl IntoElement` | none | A second line under the label. |
| `RadioGroup::selected_index` | `Option<usize>` | `None` | The chosen radio. |
| `RadioGroup::on_change` | `Fn(&usize, &mut Window, &mut App)` | none | Called when a radio is picked by pointer or arrow keys. |
| `RadioGroup::vertical` / `horizontal` | `impl Into<ElementId>` | vertical | The group, stacked or in a row. |
