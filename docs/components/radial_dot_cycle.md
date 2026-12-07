# Radial dot cycle

A daily or weekly rhythm drawn as rings of dots round a dial. Each spoke is
one slot, such as an hour or a weekday, running clockwise from the top; its
dots stack outward by series, so the busiest slots reach the rim. A headline
sits in the middle.

## Installation

Add the kit and its extra components to your application. The dial lives in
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

Give [`RadialDotCycle`] an id, a title, one label per slot and the headline
for the middle, then add a `CycleSeries` per group with one value per slot.
`on_select` reports the slot the reader points at or reaches with the arrow
keys; while a slot is picked, the middle shows its label and total.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::radial_dot_cycle::{CycleSeries, RadialDotCycle};

fn builds_by_hour(manual: Vec<f64>, nightly: Vec<f64>) -> impl IntoElement {
    let hours: Vec<SharedString> = (0..24).map(|hour| format!("{hour:02}").into()).collect();
    RadialDotCycle::new("builds", "Builds by hour", hours, "4 min")
        .subtitle("Past fortnight")
        .caption("median build")
        .series(CycleSeries::new("Pushed by hand", manual))
        .series(CycleSeries::new("Nightly", nightly))
        .on_select(|hour, _window, _cx| println!("show builds started at {hour:02}:00"))
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `RadialDotCycle::new` | `(id, title, Vec<SharedString>, headline)` | required | The dial, one label per slot clockwise from the top, and the text in its middle. |
| `series` | `CycleSeries` | none | Adds a series; series stack outward in the order added. The busiest slot fills every ring. |
| `subtitle` | `impl Into<SharedString>` | none | A quieter line under the title. |
| `caption` | `impl Into<SharedString>` | none | A line under the headline. |
| `axis` | `impl IntoIterator<Item = usize>` | the four quarters | Which slots get a label on the rim. |
| `format` | `Fn(f64) -> String` | whole numbers | How a slot's total is written when it is picked. |
| `on_select` | `Fn(usize, &mut Window, &mut App)` | none | Runs with the slot under the pointer or stepped to with the arrow keys. |
| `CycleSeries::new` | `(name, impl IntoIterator<Item = f64>)` | required | A named series with one value per slot; negative values count as zero. |
| `CycleSeries::color` | `impl Into<Hsla>` | data colour, then ink, then a quieter ink | Overrides the series colour. |

The dial also takes `Styled` methods, so its outer box can be sized and
placed like any element. A week with custom rim labels and a coloured series:

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::*;
use isonomic_ui_extra::radial_dot_cycle::{CycleSeries, RadialDotCycle};

fn visits_by_day(cx: &App) -> impl IntoElement {
    let days = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"].map(SharedString::from);
    RadialDotCycle::new("visits", "Visits by weekday", days.to_vec(), "812")
        .caption("visits this week")
        .axis([0, 3, 5])
        .format(|visits| format!("{visits:.0} visits"))
        .series(
            CycleSeries::new("Visits", [96., 120., 131., 118., 140., 115., 92.])
                .color(cx.theme().success),
        )
}
```

[`RadialDotCycle`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/radial_dot_cycle.rs
