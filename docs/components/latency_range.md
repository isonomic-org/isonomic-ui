# Latency range

A card that shows how quickly an agent replies across the day. Each hour is
a bar reaching from its median (p50) up to its 95th percentile (p95), the
part of a bar above your target turns from pink to orange, and the current
hour is drawn wider and in blue.

## When to use

- Following an agent's reply times through a day: the usual answer, the
  slow tail and whether it keeps under a target
- A tile on a dashboard beside other agent cards, refreshed as each new
  hour arrives

## When not to use

- Breaking one run down into the time each step took: use
  [`TraceTimeline`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/trace_timeline.rs)
- Comparing how long each agent spends on its share of a run: use
  [`AgentTiming`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/agent_timing.rs)

## Installation

Add the kit and its extra components to your application. The card lives
in the `isonomic-ui-extra` crate.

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

Pass an id and the hours, oldest first, so the last point is the current
hour. A target draws a line across the plot, and `on_action` adds a button
to the top right of the card.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::latency_range::{LatencyPoint, LatencyRange};

const HOURS: [(&str, f64, f64, u32); 8] = [
    ("9", 380., 900., 40),
    ("10", 420., 1_100., 52),
    ("11", 450., 1_350., 61),
    ("12", 400., 1_020., 47),
    ("13", 470., 1_900., 70),
    ("14", 510., 2_250., 76),
    ("15", 430., 1_240., 58),
    ("16", 390., 1_060., 44),
];

fn billing_agent() -> impl IntoElement {
    let points = HOURS
        .iter()
        .map(|&(hour, p50, p95, runs)| LatencyPoint::new(hour, p50, p95).runs(runs));
    LatencyRange::new("billing-latency", points)
        .title("Billing agent replies")
        .target(1_400.)
        .on_action("Details", |_window, _cx| {
            println!("open the latency report");
        })
}
```

## Examples

### Times in your own format

`format_ms` replaces the built-in formatter for every time on the card: the
header line, the description of each hour and the target.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::latency_range::{LatencyPoint, LatencyRange};

fn seconds_only() -> impl IntoElement {
    let points = (0..12).map(|ix| {
        let base = 600. + ix as f64 * 40.;
        LatencyPoint::new(format!("{}", ix + 8), base, base * 2.5)
    });
    LatencyRange::new("seconds-latency", points)
        .title("Search agent")
        .target(2_000.)
        .format_ms(|ms| format!("{:.2} s", ms / 1_000.))
}
```

## API reference

### LatencyRange

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `LatencyRange::new` | `(impl Into<ElementId>, impl IntoIterator<Item = LatencyPoint>)` | none | The id that keeps the card's state, and the hours, oldest first; the last one is now. |
| `title` | `impl Into<SharedString>` | `"Latency range"` | The heading of the card. |
| `target` | `f64` | none | A p95 ceiling in milliseconds. A pink line marks it, and any stretch of a bar over it shades into orange. Values that are not positive are ignored. |
| `on_action` | `(impl Into<SharedString>, Fn(&mut Window, &mut App))` | none | Shows a button with this label at the top right and runs the closure when it is pressed. |
| `format_ms` | `Fn(f64) -> String` | `"840ms"`, `"2.4s"` | Formats every time on the card. |
| Styled methods | `Styled` | none | Width, margins and the rest of GPUI's styling for the card. |

### LatencyPoint

| Field or method | Type | Description |
| --- | --- | --- |
| `LatencyPoint::new` | `(impl Into<SharedString>, f64, f64)` | The label, the p50 and the p95 of one hour, in ms. |
| `runs` | `u32` | How many runs the hour had, read out with its numbers. |
| `label`, `p50`, `p95`, `runs` | public fields | The same values, for reading back. |

The module also exports the helpers the card uses, so other views can agree
with it: `format_ms`, `hour_label`, `clean_points`, `scale_top` and
`labelled`.

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Tab` | Focuses the chart as one stop, then moves on to the action button |
| `Left` or `Right` | Steps through the hours, showing each hour's numbers in the header |
| `Home` or `End` | Jumps to the oldest hour or to now |
| `Escape` | Lets go of the picked hour |

## Accessibility

- The chart is one focus stop, labelled with the number of hours and the
  figures for now; the picked hour becomes its description, with p50, p95
  and the number of runs
- An hour above the target is described with the words "above target", so
  the pink colour is never the only sign

## Motion

- The bars grow out from their middle when the card first appears
- A change of scale moves the bars and the target line smoothly to where
  they now belong
- Picking an hour dims the others
- With reduced motion on, the scale and the dimming change at once

## Responsive behavior

- The card is at most 420 px wide and its bars share the width, so it fits
  a narrow column as it is
- The three oldest hours fade in toward the left edge
- Colours come from the active theme and follow it between light and dark

## Notes

- The scale is set by the usual hours rather than one outlier: it leaves
  room above the 90th percentile of the p95 values and above the target. A
  bar that goes past the top is cut with a small break, and its real value
  shows when the hour is picked
- About six hour labels show, counted back from now; a bare hour such as
  `"14"` reads as 14:00
- Times are in milliseconds. A point whose p95 is below its p50 is turned
  round, and points with broken values are left out
- Keep to roughly 12 to 24 points: the card is a view of one day, not a
  long history

## Integration notes

- The colours are the theme's cyan for past hours, blue for now, and
  magenta into yellow above the target; change the theme to recolour the
  card
- Each hour's dimming is keyed by its position, so when you append a new
  hour, drop the oldest one too to keep the card at a steady length

## Related

- [`AgentTiming`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/agent_timing.rs):
  a run drawn as a timing diagram, one signal line per agent
- [`TraceTimeline`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/trace_timeline.rs):
  where the time of a run goes, step by step
- [`MetricTrendCard`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/metric_trend_card.rs):
  a metric card with a trend chart
