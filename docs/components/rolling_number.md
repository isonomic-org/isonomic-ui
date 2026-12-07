# Rolling number

A figure drawn like an odometer: each digit sits on its own wheel and turns
to its new value, the rightmost first, while units and separators such as
"k", "%" or "," stay where they are.

## When to use

- Key figures, prices and counters that change while someone watches, as
  on a dashboard or a live status panel
- A headline number that should draw the eye when it moves

## When not to use

- Dense tables full of numbers: rolling digits everywhere turn into noise
- Values that change many times a second: the wheels never come to rest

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

## Usage

Give it an id and the figure already written out, or a whole number for
`grouped` to split into thousands. Render it again with a new value and the
digits roll there. Set `line_height` together with the text size, so each
wheel is exactly one line tall.

```rust
use isonomic_ui::component::rolling_number::RollingNumber;
use isonomic_ui::*;

fn booked_revenue(pounds: u64) -> impl IntoElement {
    div()
        .flex()
        .text_size(px(36.))
        .font_weight(FontWeight::SEMIBOLD)
        .child("£")
        .child(RollingNumber::grouped("revenue", pounds).line_height(px(44.)))
}
```

## API reference

### RollingNumber

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `RollingNumber::new` | `(impl Into<ElementId>, impl Into<SharedString>)` | none | A figure that is already written out, such as "87.2k" or "64%". Only its digits roll. |
| `RollingNumber::grouped` | `(impl Into<ElementId>, u64)` | none | A whole number, grouped in thousands with commas. |
| `line_height` | `impl Into<Pixels>` | `20px` | The height of one line, and so of each wheel. |
| `stagger` | `Duration` | `24ms` | The delay between neighbouring digits, from right to left. |
| `Styled` methods | GPUI styles | inherited | Text size, weight and colour come from the parent unless set here. |

The id keys each wheel's motion, so keep it the same for one figure from
render to render.

## Accessibility

- The figure is a label whose name is the whole value as written, so a
  screen reader reads "87.2k" rather than the separate wheels

## Motion

- Each digit rolls up when it grows and down when it shrinks, over the
  theme's long motion duration with its entering ease
- Wheels are counted from the right, so a figure that gains a digit (9,999
  to 10,000) keeps the ones it had
- With reduced motion turned on, the new figure shows at once

## Responsive behavior

- Text size and weight are inherited from the surrounding element, and each wheel is as
  wide as a zero, so the figure keeps its width while it rolls
- Colours come from the parent or the active theme, so light and dark
  follow the app

## Guides

- Costs and tokens: show what each run, step and agent costs, with token
  counts and budgets beside them; a rolling figure suits a running total.

## Overview

Only digits roll: units, separators and any other character keep their
place, so a preformatted figure such as "87.2k" or "$4.20" stays steady
while its numbers change.

## Usage with your data

Write the figure the way your product does, then hand the text over.
`stagger` spreads the turn of the wheels further apart.

```rust
use std::time::Duration;

use isonomic_ui::component::rolling_number::RollingNumber;
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

fn tokens_label(used: u64) -> String {
    if used >= 1_000 {
        format!("{:.1}k", used as f64 / 1_000.)
    } else {
        used.to_string()
    }
}

fn session_figures(used: u64, cost_cents: u64) -> impl IntoElement {
    v_flex()
        .gap_1()
        .child(
            RollingNumber::new("tokens", tokens_label(used))
                .text_size(px(24.))
                .line_height(px(32.)),
        )
        .child(
            RollingNumber::new(
                "cost",
                format!("${}.{:02}", cost_cents / 100, cost_cents % 100),
            )
            .stagger(Duration::from_millis(40)),
        )
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `RollingNumber::new` | `impl Into<SharedString>` | none | A preformatted figure such as "87.2k"; only the digits roll. |
| `RollingNumber::grouped` | `u64` | none | A number written with thousands grouped by commas. |
| `stagger` | `Duration` | `24ms` | Delay between neighbouring digits, right to left. |
| `line_height` | `impl Into<Pixels>` | `20px` | One line of the figure; match it to the text size. |
| `Styled` methods | GPUI styles | inherited | Typography is inherited unless set. |

The source is in
[`rolling_number.rs`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/rolling_number.rs).
