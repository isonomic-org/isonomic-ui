# Slider

A track with a draggable thumb for picking a number between two bounds. It
holds either one value or a pair that marks out a span, lies flat or stands
upright, snaps to a step, and can show dots, labels and the current value
along the way.

## Import

```rust
use isonomic_ui::component::slider::{
    Slider, SliderEvent, SliderMark, SliderScale, SliderState, SliderValue, SliderValueLabel,
};
```

## Usage

### Basic Slider

The value lives in a `SliderState` entity. Create it once, keep it on your
view, and hand a reference to `Slider::new` on every render.

```rust
use isonomic_ui::component::slider::{Slider, SliderState};
use isonomic_ui::*;

struct Brightness {
    level: Entity<SliderState>,
}

impl Brightness {
    fn new(cx: &mut Context<Self>) -> Self {
        let level = cx.new(|_| {
            SliderState::new()
                .min(0.)
                .max(10.)
                .step(1.)
                .default_value(6.)
        });
        Self { level }
    }
}

impl Render for Brightness {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        Slider::new(&self.level)
    }
}
```

### Slider with Event Handling

The state emits a `SliderEvent`. Subscribe to it to keep your own copy of
the number, and keep the `Subscription` alive on the view.

```rust
use isonomic_ui::component::slider::{Slider, SliderEvent, SliderState};
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

struct FontSize {
    size: Entity<SliderState>,
    points: f32,
    _changes: Subscription,
}

impl FontSize {
    fn new(cx: &mut Context<Self>) -> Self {
        let size = cx.new(|_| {
            SliderState::new()
                .min(8.)
                .max(32.)
                .step(2.)
                .default_value(14.)
        });
        let changes = cx.subscribe(&size, |this, _, event: &SliderEvent, cx| {
            if let SliderEvent::Change(value) = event {
                this.points = value.start();
                cx.notify();
            }
        });
        Self {
            size,
            points: 14.,
            _changes: changes,
        }
    }
}

impl Render for FontSize {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .gap_2()
            .child(Slider::new(&self.size))
            .child(format!("{} pt", self.points))
    }
}
```

### Range Slider

Give `default_value` a `Range<f32>` (or a pair) and the slider draws two
thumbs, one for each end of the span.

```rust
use isonomic_ui::component::slider::{Slider, SliderState};
use isonomic_ui::*;

struct WorkHours {
    hours: Entity<SliderState>,
}

impl WorkHours {
    fn new(cx: &mut Context<Self>) -> Self {
        let hours = cx.new(|_| SliderState::new().min(0.).max(24.).default_value(9.0..17.0));
        Self { hours }
    }
}

impl Render for WorkHours {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        Slider::new(&self.hours)
    }
}
```

### Vertical Slider

`vertical()` stands the track upright. Give it a height, since it fills the
space its parent allows.

```rust
use isonomic_ui::component::slider::{Slider, SliderState};
use isonomic_ui::*;

fn upright(state: &Entity<SliderState>) -> impl IntoElement {
    Slider::new(state).vertical().h(px(160.))
}
```

### Custom Step Intervals

`step` sets the distance between the values the thumb can land on: a whole
number for counts, a fraction for fine control.

```rust
use isonomic_ui::component::slider::SliderState;

fn seats() -> SliderState {
    SliderState::new()
        .min(1.)
        .max(12.)
        .step(1.)
        .default_value(4.)
}

fn opacity() -> SliderState {
    SliderState::new()
        .min(0.)
        .max(1.)
        .step(0.05)
        .default_value(0.8)
}
```

### Min/Max Configuration

The bounds are any two numbers, negative ones included. Without them a
slider runs from 0 to 100 in steps of 1.

```rust
use isonomic_ui::component::slider::SliderState;

fn balance() -> SliderState {
    SliderState::new()
        .min(-50.)
        .max(50.)
        .step(5.)
        .default_value(0.)
}

fn freezer() -> SliderState {
    SliderState::new()
        .min(-24.)
        .max(-12.)
        .step(0.5)
        .default_value(-18.)
}
```

To move the thumb from code later, for example when a saved setting
loads, call `set_value` on the state. It does not emit an event.

```rust
use isonomic_ui::component::slider::SliderState;
use isonomic_ui::*;

fn restore(state: &Entity<SliderState>, saved: f32, window: &mut Window, cx: &mut App) {
    state.update(cx, |state, cx| state.set_value(saved, window, cx));
}
```

### Disabled State

A disabled slider dims and ignores the pointer and the keyboard.

```rust
use isonomic_ui::component::slider::{Slider, SliderState};
use isonomic_ui::*;

fn locked(state: &Entity<SliderState>) -> impl IntoElement {
    Slider::new(state).disabled(true)
}
```

### Accessibility

`accessibility_label` gives the slider a name for screen readers without
drawing any text.

```rust
use isonomic_ui::component::slider::{Slider, SliderState};
use isonomic_ui::*;

fn named(state: &Entity<SliderState>) -> impl IntoElement {
    Slider::new(state).accessibility_label("Playback volume")
}
```

The slider takes part in the tab order and shows a focus ring on its thumb,
from where the [keys below](#keyboard-shortcuts) work. Use `tab_stop` and
`tab_index` to take it out of the order or move it within it.

```rust
use isonomic_ui::component::slider::{Slider, SliderState};
use isonomic_ui::*;

fn skipped_by_tab(state: &Entity<SliderState>) -> impl IntoElement {
    Slider::new(state).tab_stop(false)
}
```

### Custom Styling

The slider reads three `Styled` settings: the background colours the
filled part of the track, the text colour paints the thumb, and corner
radii shape the track.

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::slider::{Slider, SliderState};
use isonomic_ui::*;

fn tinted(state: &Entity<SliderState>, cx: &App) -> impl IntoElement {
    Slider::new(state)
        .bg(cx.theme().warning)
        .text_color(cx.theme().background)
        .rounded(px(2.))
}
```

### Mapping

`SliderScale` decides how a thumb position turns into a value:

- `SliderScale::Linear`, the default: equal distances give equal changes.
- `SliderScale::Logarithmic`: equal distances multiply the value by the same
  factor, which leaves more room for the small end of a wide range.

```rust
use isonomic_ui::component::slider::{SliderScale, SliderState};

fn zoom() -> SliderState {
    // A logarithmic scale needs a minimum above zero.
    SliderState::new()
        .min(0.1)
        .max(10.)
        .step(0.1)
        .default_value(1.)
        .scale(SliderScale::Logarithmic)
}
```

On a logarithmic scale the value at fraction `p` of the track is:

```text
value = min * (max / min) ^ p
```

For the zoom slider above, from 0.1 to 10:

- a quarter of the way along gives about `0.32`,
- halfway gives `1.0`,
- three quarters gives about `3.16`,
- the far end gives `10.0`.

#### Conversions

`SliderValue` is either `Single(f32)` or `Range(f32, f32)`, and converts from
a number, a pair or a range.

```rust
use isonomic_ui::component::slider::SliderValue;

fn values() -> [SliderValue; 3] {
    let one: SliderValue = 3.5.into();
    let pair: SliderValue = (2., 8.).into();
    let span: SliderValue = (25.0..75.0).into();
    [one, pair, span]
}
```

### SliderEvent

| Event | Description |
| --- | --- |
| `Change(SliderValue)` | Sent on every movement of a thumb, while dragging and on each key press. |
| `Release(SliderValue)` | Sent once a drag or click ends, and after each keyboard or assistive step. |

### Styling

Through `Styled` you can change:

- the colour of the filled track, with `bg`,
- the colour of the thumb, with `text_color`,
- the corner radius of the track, with `rounded` and its relatives,
- the size of the slider, with `w`, `h`, `flex_1` and the like.

## Examples

### Color Picker

Four upright sliders, one for each channel of an `Hsla`, share one
subscription callback that rebuilds the colour.

```rust
use isonomic_ui::component::slider::{Slider, SliderEvent, SliderState};
use isonomic_ui::component::{h_flex, v_flex};
use isonomic_ui::*;

struct HslaMixer {
    channels: [Entity<SliderState>; 4],
    color: Hsla,
    _subscriptions: Vec<Subscription>,
}

impl HslaMixer {
    fn new(cx: &mut Context<Self>) -> Self {
        let channels = [0.6, 0.7, 0.5, 1.0].map(|start| {
            cx.new(|_| {
                SliderState::new()
                    .min(0.)
                    .max(1.)
                    .step(0.01)
                    .default_value(start)
            })
        });
        let subscriptions = channels
            .iter()
            .map(|channel| {
                cx.subscribe(channel, |this, _, event: &SliderEvent, cx| {
                    if let SliderEvent::Change(_) = event {
                        this.refresh(cx);
                    }
                })
            })
            .collect();
        Self {
            channels,
            color: hsla(0.6, 0.7, 0.5, 1.),
            _subscriptions: subscriptions,
        }
    }

    fn refresh(&mut self, cx: &mut Context<Self>) {
        let [h, s, l, a] = self.channels.each_ref().map(|c| c.read(cx).value().start());
        self.color = hsla(h, s, l, a);
        cx.notify();
    }
}

impl Render for HslaMixer {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let names = ["H", "S", "L", "A"];
        h_flex()
            .gap_6()
            .children(self.channels.iter().zip(names).map(|(channel, name)| {
                v_flex()
                    .items_center()
                    .gap_2()
                    .child(Slider::new(channel).vertical().h(px(128.)))
                    .child(name)
            }))
            .child(div().size_12().rounded_md().bg(self.color))
    }
}
```

### Volume Control

An icon, a slider that takes the free width, and the level written out.

```rust
use isonomic_ui::component::slider::{Slider, SliderEvent, SliderState};
use isonomic_ui::component::{Icon, IconName, h_flex};
use isonomic_ui::*;

struct MicGain {
    volume: Entity<SliderState>,
    percent: f32,
    _changes: Subscription,
}

impl MicGain {
    fn new(cx: &mut Context<Self>) -> Self {
        let volume = cx.new(|_| SliderState::new().default_value(30.));
        let changes = cx.subscribe(&volume, |this, _, event: &SliderEvent, cx| {
            if let SliderEvent::Change(value) = event {
                this.percent = value.start();
                cx.notify();
            }
        });
        Self {
            volume,
            percent: 30.,
            _changes: changes,
        }
    }
}

impl Render for MicGain {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        h_flex()
            .w(px(280.))
            .items_center()
            .gap_3()
            .child(Icon::new(IconName::Mic))
            .child(
                Slider::new(&self.volume)
                    .accessibility_label("Microphone gain")
                    .flex_1(),
            )
            .child(format!("{:.0}%", self.percent))
    }
}
```

### Price Range Filter

A two-thumb slider that filters on `Release`, so the list is not refreshed
on every pixel of a drag.

```rust
use isonomic_ui::component::slider::{Slider, SliderEvent, SliderState, SliderValue};
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

struct NightlyRate {
    rate: Entity<SliderState>,
    chosen: SliderValue,
    _changes: Subscription,
}

impl NightlyRate {
    fn new(cx: &mut Context<Self>) -> Self {
        let rate = cx.new(|_| {
            SliderState::new()
                .min(40.)
                .max(400.)
                .step(20.)
                .default_value(80.0..240.0)
        });
        let changes = cx.subscribe(&rate, |this, _, event: &SliderEvent, cx| {
            if let SliderEvent::Release(value) = event {
                this.chosen = *value;
                cx.notify();
            }
        });
        Self {
            rate,
            chosen: (80., 240.).into(),
            _changes: changes,
        }
    }
}

impl Render for NightlyRate {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .gap_2()
            .child("Price per night")
            .child(Slider::new(&self.rate).striped(true))
            .child(format!(
                "{:.0} to {:.0}",
                self.chosen.start(),
                self.chosen.end()
            ))
    }
}
```

### Temperature Slider with Custom Styling

The fill colour follows the value: cool, comfortable or hot.

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::slider::{Slider, SliderState};
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

struct Thermostat {
    target: Entity<SliderState>,
}

impl Render for Thermostat {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let degrees = self.target.read(cx).value().start();
        let fill = match degrees {
            d if d < 17. => cx.theme().info,
            d if d > 24. => cx.theme().danger,
            _ => cx.theme().success,
        };
        v_flex()
            .gap_2()
            .child(Slider::new(&self.target).bg(fill).rounded(px(6.)))
            .child(format!("{degrees:.1} °C"))
    }
}
```

## Keyboard Shortcuts

| Key | Action |
| --- | --- |
| `←` / `↓` | One step down |
| `→` / `↑` | One step up |
| `Page Down` | Ten steps down |
| `Page Up` | Ten steps up |
| `Home` | Jump to the minimum |
| `End` | Jump to the maximum |
| `Tab` | Focus the next control |
| `Shift + Tab` | Focus the previous control |

The keys act while the slider is focused; on a range slider they move the
upper thumb. Each press emits `Change` followed by `Release`. When the
layout runs from right to left, the left and right arrows trade places on
a flat slider. Keys held with a modifier are left to the app.

## Overview

One slider covers both forms: a single thumb for one setting, such as a
temperature or a length, and two thumbs for a span, such as a budget. Either
form can snap to steps, show labelled marks under the track and show its
value over the thumb.

## Installation

Add the kit to your application. The slider lives in the `isonomic-ui`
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

Wire the slider to a setting of your app. Here a sampling setting shows one
decimal over the thumb while it is touched, and a length setting shows both
ends of its span with marks under the track.

```rust
use isonomic_ui::component::slider::{Slider, SliderMark, SliderState, SliderValueLabel};
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

struct ModelSettings {
    sampling: Entity<SliderState>,
    length: Entity<SliderState>,
}

impl ModelSettings {
    fn new(cx: &mut Context<Self>) -> Self {
        let sampling = cx.new(|_| {
            SliderState::new()
                .min(0.)
                .max(2.)
                .step(0.1)
                .default_value(0.8)
        });
        let length = cx.new(|_| {
            SliderState::new()
                .min(0.)
                .max(2000.)
                .step(100.)
                .default_value(200.0..900.0)
        });
        Self { sampling, length }
    }
}

impl Render for ModelSettings {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .gap_6()
            .child(
                Slider::new(&self.sampling)
                    .accessibility_label("Sampling")
                    .value_label(SliderValueLabel::WhileActive)
                    .format_value(|v| format!("{v:.1}").into()),
            )
            .child(
                Slider::new(&self.length)
                    .accessibility_label("Answer length")
                    .value_label(SliderValueLabel::Always)
                    .striped(true)
                    .marks([0., 1000., 2000.].map(|v| SliderMark::new(v).label(format!("{v:.0}")))),
            )
    }
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `SliderState::default_value` | `impl Into<SliderValue>` | `0.0` | Starting value; a pair or range gives two thumbs. |
| `SliderState::set_value` | `impl Into<SliderValue>` | none | Moves the thumbs from code, without an event. |
| `SliderState::value` | `SliderValue` | none | Reads the current value. |
| `SliderState::min` / `max` / `step` | `f32` | `0.0` / `100.0` / `1.0` | The bounds and the snapping distance. |
| `SliderState::scale` | `SliderScale` | `Linear` | How position maps to value. |
| `SliderEvent::Change` | `SliderValue` | none | Sent while a thumb moves. |
| `SliderEvent::Release` | `SliderValue` | none | Sent when a drag, click or key press ends. |
| `Slider::marks` | `impl IntoIterator<Item = SliderMark>` | none | Dots on the track, each with an optional label. |
| `Slider::step_marks` | `bool` | `false` | A dot at every step, up to 40 of them. |
| `Slider::value_label` | `SliderValueLabel` | `Hidden` | When the value shows over the thumb. |
| `Slider::format_value` | `Fn(f32) -> SharedString` | step decimals | How the value label writes a number. |
| `Slider::striped` | `bool` | `false` | Diagonal stripes over the filled track. |
| `Slider::reverse` | none | off | Fills from the thumb to the maximum instead. |
| `Slider::horizontal` / `vertical` | none | horizontal | The direction of the track. |
| `Slider::accessibility_label` | `impl Into<SharedString>` | none | The name read by screen readers. |
| `Slider::disabled` | `bool` | `false` | Dims the slider and locks it. |
| `Slider::tab_stop` / `tab_index` | `bool` / `isize` | `true` / `0` | Its place in the tab order. |

Source: [`slider.rs`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/slider.rs)
