# Switch

A two-state control for settings that take effect at once. The thumb
slides across the track with a spring, stretches while it is held down,
and the track fades to its "on" color. Switches come in several sizes, can
carry a label and a tooltip, and can be disabled.

The switch is controlled: `on_change` reports the value the person asked
for, and your view stores it and calls `cx.notify()`. `on_click` is an
older name for the same handler; whichever you call last wins.

## Import

```rust
use isonomic_ui::component::switch::Switch;
```

## Usage

### Basic switch

```rust
use isonomic_ui::component::switch::Switch;
use isonomic_ui::*;

fn dark_mode_switch() -> impl IntoElement {
    Switch::new("dark-mode")
        .checked(true)
        .on_change(|on, _window, _cx| println!("dark mode requested: {on}"))
}
```

### Controlled switch

Keep the value in your view and write the requested value back.

```rust
use isonomic_ui::component::switch::Switch;
use isonomic_ui::*;

struct AutoSave {
    enabled: bool,
}

impl Render for AutoSave {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Switch::new("auto-save")
            .checked(self.enabled)
            .on_change(cx.listener(|this, on: &bool, _, cx| {
                this.enabled = *on;
                cx.notify();
            }))
    }
}
```

### With a label

The label sits after the track, and pressing it toggles the switch too.

```rust
use isonomic_ui::component::switch::Switch;
use isonomic_ui::*;

fn labelled() -> impl IntoElement {
    Switch::new("show-hidden")
        .label("Show hidden files")
        .checked(false)
}
```

### Without a label

A switch with no visible text has no name for screen readers to announce.
Give it one with `accessibility_label`; nothing extra is drawn.

```rust
use isonomic_ui::component::switch::Switch;
use isonomic_ui::*;

fn unlabelled() -> impl IntoElement {
    Switch::new("row-enabled")
        .accessibility_label("Enable this rule")
        .checked(true)
}
```

### Sizes

The switch takes the kit's shared sizes through `Sizable`: small is
26 × 16, medium 32 × 20 and large 40 × 24.

```rust
use isonomic_ui::component::switch::Switch;
use isonomic_ui::component::{Sizable as _, Size, v_flex};
use isonomic_ui::*;

fn sizes() -> impl IntoElement {
    v_flex()
        .gap_2()
        .child(Switch::new("size-small").small().label("Small"))
        .child(Switch::new("size-medium").label("Medium"))
        .child(
            Switch::new("size-large")
                .with_size(Size::Large)
                .label("Large"),
        )
}
```

### Disabled

A disabled switch keeps showing its value and ignores presses; its
handler is never called.

```rust
use isonomic_ui::component::switch::Switch;
use isonomic_ui::component::{Disableable as _, v_flex};
use isonomic_ui::*;

fn locked() -> impl IntoElement {
    v_flex()
        .gap_2()
        .child(
            Switch::new("locked-off")
                .label("Managed by your admin")
                .disabled(true),
        )
        .child(
            Switch::new("locked-on")
                .label("Required for your plan")
                .checked(true)
                .disabled(true),
        )
}
```

### Custom color

`color` replaces the track color when the switch is on. A disabled switch
shows that color faded.

```rust
use isonomic_ui::component::switch::Switch;
use isonomic_ui::component::{ActiveTheme as _, v_flex};
use isonomic_ui::*;

fn colored(cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    v_flex()
        .gap_2()
        .child(
            Switch::new("healthy")
                .label("Health checks")
                .checked(true)
                .color(theme.success),
        )
        .child(
            Switch::new("purge")
                .label("Delete on sync")
                .checked(true)
                .color(theme.danger),
        )
}
```

### With a tooltip

```rust
use std::time::Duration;

use isonomic_ui::component::switch::Switch;
use isonomic_ui::*;

fn with_tip() -> impl IntoElement {
    Switch::new("offline")
        .label("Work offline")
        .tooltip("Changes are kept on this device until you reconnect")
        .tooltip_show_delay(Duration::from_millis(300))
}
```

### Keyboard focus

Switches join the Tab order by default. With focus, a ring in the theme's
focus style outlines the track, matching buttons and checkboxes. Call
`focus_ring(false)` if the row around it already shows focus; `tab_stop`
takes it out of the order and `tab_index` moves it within the order.

```rust
use isonomic_ui::component::switch::Switch;
use isonomic_ui::component::{FocusableExt as _, v_flex};
use isonomic_ui::*;

fn focus_options() -> impl IntoElement {
    v_flex()
        .gap_2()
        .child(
            Switch::new("first-in-order")
                .label("Comes first")
                .tab_index(1),
        )
        .child(
            Switch::new("row-ring")
                .label("Row draws the ring")
                .focus_ring(false),
        )
        .child(
            Switch::new("skipped")
                .label("Not in tab order")
                .tab_stop(false),
        )
}
```

## API Reference

### Switch

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `new` | `impl Into<ElementId>` | none | Creates a switch with an id. |
| `checked` | `bool` | `false` | Whether it is on. |
| `label` | `impl Into<Text>` | none | Text after the track; pressing it toggles. |
| `accessibility_label` | `impl Into<SharedString>` | label | The name screen readers announce. |
| `on_change` | `Fn(&bool, &mut Window, &mut App)` | none | Receives the requested value. |
| `on_click` | `Fn(&bool, &mut Window, &mut App)` | none | Older name for `on_change`. |
| `color` | `impl Into<Hsla>` | `theme.primary` | Track color when on. |
| `tooltip` | `impl Into<SharedString>` | none | Text shown on hover. |
| `tooltip_show_delay` | `Duration` | kit default | How long the pointer rests before the tooltip shows. |
| `focus_ring` | `bool` | `true` | Draws the focus ring around the track. |
| `tab_stop` | `bool` | `true` | Takes part in Tab order. |
| `tab_index` | `isize` | `0` | Position in the tab order. |
| `disabled` | `bool` | `false` | Ignores presses and fades the switch. |

### Styling

The switch implements `Sizable` and `Disableable`:

- `small()` (or `xsmall()`): a 26 × 16 track
- `medium()`: a 32 × 20 track, the default
- `large()`: a 40 × 24 track
- `with_size(size)`: any `Size`
- `disabled(bool)`

### Styling properties

The switch also implements `Styled`, so the usual layout methods apply:

- `w(width)` to give the row a fixed width, for example so labels line up
- margin and positioning methods

## Examples

### Settings panel

```rust
use isonomic_ui::component::switch::Switch;
use isonomic_ui::component::{ActiveTheme as _, h_flex, v_flex};
use isonomic_ui::*;

struct PrivacySettings {
    share_usage: bool,
    show_status: bool,
}

impl Render for PrivacySettings {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let quiet = cx.theme().muted_foreground;
        v_flex()
            .gap_4()
            .child(
                h_flex()
                    .justify_between()
                    .child(
                        v_flex().child("Share usage data").child(
                            div()
                                .text_sm()
                                .text_color(quiet)
                                .child("Helps us fix crashes"),
                        ),
                    )
                    .child(
                        Switch::new("share-usage")
                            .accessibility_label("Share usage data")
                            .checked(self.share_usage)
                            .on_change(cx.listener(|this, on: &bool, _, cx| {
                                this.share_usage = *on;
                                cx.notify();
                            })),
                    ),
            )
            .child(
                h_flex()
                    .justify_between()
                    .child("Show when I am online")
                    .child(
                        Switch::new("show-status")
                            .accessibility_label("Show when I am online")
                            .checked(self.show_status)
                            .on_change(cx.listener(|this, on: &bool, _, cx| {
                                this.show_status = *on;
                                cx.notify();
                            })),
                    ),
            )
    }
}
```

### Compact settings list

```rust
use isonomic_ui::component::switch::Switch;
use isonomic_ui::component::{Disableable as _, Sizable as _, v_flex};
use isonomic_ui::*;

fn radios() -> impl IntoElement {
    v_flex()
        .gap_2()
        .child(
            Switch::new("cellular")
                .small()
                .label("Mobile data")
                .checked(true),
        )
        .child(Switch::new("hotspot").small().label("Hotspot"))
        .child(
            Switch::new("roaming")
                .small()
                .label("Roaming")
                .disabled(true),
        )
}
```

### Form integration

```rust
use isonomic_ui::component::switch::Switch;
use isonomic_ui::component::{ActiveTheme as _, Sizable as _, v_flex};
use isonomic_ui::*;

struct ShareDialog {
    allow_comments: bool,
    allow_download: bool,
}

impl Render for ShareDialog {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        v_flex()
            .gap_3()
            .p_4()
            .border_1()
            .border_color(theme.border)
            .rounded(theme.radius)
            .child(
                Switch::new("allow-comments")
                    .label("Anyone with the link can comment")
                    .tooltip("Comments are visible to everyone you share with")
                    .checked(self.allow_comments)
                    .on_change(cx.listener(|this, on: &bool, _, cx| {
                        this.allow_comments = *on;
                        cx.notify();
                    })),
            )
            .child(
                Switch::new("allow-download")
                    .label("Allow downloads")
                    .small()
                    .checked(self.allow_download)
                    .on_change(cx.listener(|this, on: &bool, _, cx| {
                        this.allow_download = *on;
                        cx.notify();
                    })),
            )
    }
}
```

### Custom styling

```rust
use isonomic_ui::component::switch::Switch;
use isonomic_ui::*;

fn wide_row() -> impl IntoElement {
    Switch::new("wide")
        .label("Fixed-width row")
        .w(px(240.))
        .mt_2()
        .checked(true)
}
```

## Animation

- The thumb moves on a spring, and reverses from wherever it is when the
  switch is flipped again mid-travel
- The track fades from its off color to its on color over the theme's
  normal duration
- While the pointer holds the switch down, the thumb stretches toward the
  side it will move to
- A toggle from the keyboard lands at once instead of sliding

## Overview

The kit's switch is meant for settings rows: a label, an optional second
line drawn by you, and a control that applies its value immediately.

## When to use

- Settings that take effect the moment they are flipped: alerts, features,
  a mode
- Settings rows with the text on the left and the switch at the far right

## When not to use

- Values submitted together with other fields, or consent to terms: use a
  checkbox
- More than two options: use a segmented switcher or a select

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

For a settings row with a second line and the switch at the end, lay the
text out yourself and name the switch after it. Save the value as soon as
it changes.

```rust
use isonomic_ui::component::switch::Switch;
use isonomic_ui::component::{ActiveTheme as _, h_flex, v_flex};
use isonomic_ui::*;

struct WeeklySummary {
    on: bool,
}

impl WeeklySummary {
    fn save(&self) {
        println!("weekly summary saved: {}", self.on);
    }
}

impl Render for WeeklySummary {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let quiet = cx.theme().muted_foreground;
        h_flex()
            .w_full()
            .gap_4()
            .justify_between()
            .child(
                v_flex().child("Weekly summary").child(
                    div()
                        .text_sm()
                        .text_color(quiet)
                        .child("Sent every Monday morning"),
                ),
            )
            .child(
                Switch::new("weekly-summary")
                    .accessibility_label("Weekly summary")
                    .checked(self.on)
                    .on_change(cx.listener(|this, on: &bool, _, cx| {
                        this.on = *on;
                        this.save();
                        cx.notify();
                    })),
            )
    }
}
```

## More props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `label` | `impl Into<Text>` | none | Shown after the track; pressing it toggles. |
| `with_size` / `small` / `large` | `Size` | medium | 26 × 16, 32 × 20 or 40 × 24. |
| `checked` / `on_change` / `disabled` | `bool` / `Fn(&bool, &mut Window, &mut App)` / `bool` | off / none / `false` | Value, change handler and availability. |
| `accessibility_label` | `impl Into<SharedString>` | none | The name to announce when there is no visible label. |

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Space` or `Enter` | Flips the value |
| `Tab` | Goes on to the following control |

## Accessibility

- The switch has the switch role, so screen readers announce it as on or
  off
- Its name comes from the label; without a visible label, set
  `accessibility_label`
- The focus ring follows the theme and can be turned off when a row draws
  its own

## Motion

- The thumb slides across on a spring and stretches while held down
- The track color blends from off to on
- With reduced motion, the switch changes at once

## Responsive behavior

- Long labels wrap, and the track stays on the first line
- Colors come from the active theme, so light and dark themes work without
  extra setup

## Related

- [Checkbox](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/checkbox.rs):
  a choice that is saved later, with a mixed state for "select all"
- [Segmented switcher](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/segmented_switcher.rs):
  pick one of two to six options
- [Select](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/select.rs):
  pick one option from a list
- [Setting toggle row](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/setting_toggle_row.rs):
  a settings row with a title, a description and a switch
