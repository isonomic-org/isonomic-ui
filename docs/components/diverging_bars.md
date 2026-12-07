# Diverging bars

Daily columns built from stacked series, with one more series hanging under
the zero line on a scale of its own. It suits pairs such as handled and
escalated, or sold and returned, where the smaller count matters as much as
the bigger one and would vanish if both shared one axis.

## Overview

One chart with a header, an optional headline figure, a legend that switches
series on and off, and a column readout for whichever day the reader points
at or steps to with the arrow keys.

## Installation

Diverging bars live in the `isonomic-ui-extra` crate, next to the kit
itself.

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

Build the chart from your own figures and handle `on_select` to react to the
day the reader picks.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::diverging_bars::{BarSeries, DivergingBars};

struct Day {
    label: SharedString,
    email: f64,
    chat: f64,
    phone: f64,
    escalated: f64,
}

fn support_month(days: &[Day]) -> impl IntoElement {
    let labels = days.iter().map(|day| day.label.clone()).collect();
    let column = |pick: fn(&Day) -> f64| days.iter().map(pick).collect::<Vec<_>>();
    let handled: f64 = days
        .iter()
        .map(|day| day.email + day.chat + day.phone)
        .sum();
    DivergingBars::new("support", "Tickets by channel", labels)
        .subtitle("Help desk, last 30 days")
        .series([
            BarSeries::new("Email", column(|day| day.email)),
            BarSeries::new("Chat", column(|day| day.chat)),
            BarSeries::new("Phone", column(|day| day.phone)),
        ])
        .below(BarSeries::new("Escalated", column(|day| day.escalated)))
        .headline(format!("{handled}"))
        .caption("tickets handled")
        .aside("68% solved on first reply")
        .on_select(|day, _window, _cx| println!("open day {day}"))
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `DivergingBars::new` | `(impl Into<ElementId>, impl Into<SharedString>, Vec<SharedString>)` | none | An id, the title, and one label per column; a few of the labels are drawn under the chart. |
| `series` | `impl IntoIterator<Item = BarSeries>` | empty | Stacked upward as separate segments, the first at the bottom. Colours follow the chart palette in order. |
| `below` | `BarSeries` | none | One series drawn beneath zero, measured against a separate, smaller axis. It takes the danger colour unless it has one. |
| `subtitle` | `impl Into<SharedString>` | none | A quieter line under the title. |
| `headline` | `impl Into<SharedString>` | none | A large figure above the chart that rolls to its new value when it changes. |
| `caption` | `impl Into<SharedString>` | none | Words beside the headline; set it after `headline`. |
| `aside` | `impl IntoElement` | none | The far end of the headline row, such as a second figure. |
| `format` | `Fn(f64) -> String` | short numbers, such as `1.2k` | How values are written on the scale and in the readout. |
| `on_select` | `Fn(usize, &mut Window, &mut App)` | none | Called with the column the reader points at, clicks or reaches with the arrow keys. |

The chart also implements `Styled`, so width, height and margins work as on
any element.

`BarSeries` describes one series:

```rust
use isonomic_ui::*;
use isonomic_ui_extra::diverging_bars::BarSeries;

fn returns(values: Vec<f64>, accent: Hsla) -> BarSeries {
    // One value per column label; the colour is optional.
    BarSeries::new("Returned", values).color(accent)
}
```

- The legend's chips switch series off and on, and at least one stacked
  series always stays visible
- The readout's total adds up the stacked series only; the series below is
  listed but left out of the sum

Source: [`diverging_bars.rs`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/diverging_bars.rs)
