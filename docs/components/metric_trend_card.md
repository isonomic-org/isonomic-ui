# Metric trend card

A card with one headline figure, its change against the period before, and
a small plot with one line per part of that figure. Pointing at the plot
opens a readout that follows the pointer and lists every line's value at
that point.

## When to use

- A dashboard tile that leads with a single total and shows how its parts
  moved over the last few days or weeks
- Setting a few sources, regions or plans side by side, point by point

## When not to use

- Plots with more than half a dozen lines: the readout grows long and the
  lines tangle
- Series with hundreds of points or a range the reader needs to zoom into:
  reach for the full chart components instead

## Installation

The card lives in the `isonomic-ui-extra` crate, next to the kit itself.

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

Give the card an id, a title and a value you have already formatted, then
add a `TrendSeries` per line. Every series holds one value per label.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::metric_trend_card::{MetricTrendCard, TrendSeries};

fn signups() -> impl IntoElement {
    MetricTrendCard::new("signups", "New accounts", "1,284")
        .delta(96.)
        .labels(["Mon", "Tue", "Wed", "Thu", "Fri"])
        .series(TrendSeries::new("Web", [180., 210., 195., 240., 230.]))
        .series(TrendSeries::new("Mobile", [40., 52., 47., 45., 45.]))
        .footer("Accounts opened per weekday")
}
```

## Examples

### Readout open at rest

`default_point` keeps the readout open on one point while nobody points at
the plot, so a still screenshot or a first glance already shows numbers.
`long_labels` gives the readout fuller names than the axis can fit.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::metric_trend_card::{MetricTrendCard, TrendSeries};

fn tickets() -> impl IntoElement {
    MetricTrendCard::new("tickets", "Tickets closed", "312")
        .delta(-18.)
        .labels(["W1", "W2", "W3", "W4"])
        .long_labels([
            "Week of 3 March",
            "Week of 10 March",
            "Week of 17 March",
            "Week of 24 March",
        ])
        .series(TrendSeries::new("Email", [44., 52., 39., 41.]))
        .series(TrendSeries::new("Chat", [31., 28., 36., 41.]))
        .default_point(3)
}
```

### Your own number format and colours

`format` decides how the axis, the readout and the change are written, and
`TrendSeries::color` replaces the theme's chart colour for one line.

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::*;
use isonomic_ui_extra::metric_trend_card::{MetricTrendCard, TrendSeries};

fn uptime(cx: &App) -> impl IntoElement {
    MetricTrendCard::new("uptime", "Availability", "99.2%")
        .delta(0.4)
        .format(|value| format!("{value:.1}%"))
        .labels(["Jan", "Feb", "Mar"])
        .series(TrendSeries::new("API", [98.6, 99.1, 99.4]).color(cx.theme().success))
        .series(TrendSeries::new("Dashboard", [99.0, 98.8, 99.3]))
}
```

### Nothing to plot

With no values, or only zeros, the plot shows a quiet line of text instead.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::metric_trend_card::{MetricTrendCard, TrendSeries};

fn no_chargebacks() -> impl IntoElement {
    MetricTrendCard::new("chargebacks", "Chargebacks", "0")
        .series(TrendSeries::new("Cards", [0., 0., 0., 0.]))
        .empty_text("No chargebacks this month")
}
```

## API reference

### MetricTrendCard

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `new` | `(impl Into<ElementId>, impl Into<SharedString>, impl Into<SharedString>)` | required | The id, the title above the figure and the figure itself, already formatted. |
| `delta` | `f64` | none | Change against the period before, with a sign and an arrow: green when it rose, red when it fell. |
| `labels` | `impl IntoIterator<Item = impl Into<SharedString>>` | none | One name per point, oldest first; the first, middle and last appear under the plot. |
| `long_labels` | `impl IntoIterator<Item = impl Into<SharedString>>` | the labels | Fuller names used as the readout's heading. |
| `series` | `TrendSeries` | none | Adds a line; call once per line. |
| `format` | `Fn(f64) -> String + 'static` | short forms such as `1.2k` | Writes the axis ticks, the readout values and the change. |
| `footer` | `impl Into<SharedString>` | none | A line of text under the plot. |
| `default_point` | `usize` | none | The point whose readout stays open while nothing is pointed at. |
| `empty_text` | `impl Into<SharedString>` | `"Nothing to plot yet"` | Replaces the plot when every value is missing or zero. |

The card also implements `Styled`, so width and margins can be set with the
usual GPUI style methods.

### TrendSeries

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `new` | `(impl Into<SharedString>, impl IntoIterator<Item = f64>)` | required | The line's name and one value per point. |
| `color` | `impl Into<Hsla>` | the theme's chart colours, in order | The colour of this line. |

The source is in [`metric_trend_card.rs`].

[`metric_trend_card.rs`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/metric_trend_card.rs

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Tab` | Moves focus to the plot |
| `Left` / `Right` | Steps to the point before or after |
| `Home` / `End` | Goes to the first point, or to the last |
| `Escape` | Closes the readout |

## Accessibility

- The plot takes keyboard focus and shows a focus ring, and the arrow keys
  read it point by point
- The plot's accessible name carries the current point's heading and every
  line's value there, so assistive technology reads what the readout shows
- The card as a whole is a named group built from its title and value

## Motion

- The guide line, the dots and the readout jump straight to the point
  being read, with no transition to sit through

## Responsive behavior

- The card fills the width it is given up to 460 px; the plot stretches and
  its lines keep their stroke width
- Colours come from the active theme, so the card follows light and dark
  themes without extra work

## Related

- [`progress_ring.rs`]: a circle that fills as work completes, for one
  share of a goal rather than a trend

[`progress_ring.rs`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/progress_ring.rs
