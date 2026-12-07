# Hourly delivery heatmap

Delivery attempts by endpoint and by hour. Each cell fills as high as that
hour's volume, hours with too many failures stand out in the danger colour,
and a column of dots on top sums every endpoint for the hour. A footer
totals the attempts, the deliveries and the failures in view.

## Installation

Add the kit and its extra components to your application. The heatmap lives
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

For [`HourlyDeliveryHeatmap`], build one `HeatmapRow` per endpoint with one `HourBucket` per column, in the
same order as the column labels. The heatmap does no bucketing of its own:
when the reader picks another range with the switch from `ranges`, keep the
choice in your view and hand over new columns and rows on the next render.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::hourly_delivery_heatmap::{HeatmapRow, HourBucket, HourlyDeliveryHeatmap};

struct Deliveries {
    range: usize,
}

impl Deliveries {
    fn data(&self) -> (Vec<SharedString>, Vec<HeatmapRow>) {
        let columns: usize = if self.range == 0 { 12 } else { 24 };
        let labels = (0..columns).map(|ix| format!("{ix:02}").into()).collect();
        let row = |name: &str, base: u32| {
            let buckets = (0..columns as u32)
                .map(|ix| HourBucket::new(base + ix * 7, ix % 9))
                .collect();
            HeatmapRow::new(name.to_string(), buckets)
        };
        (labels, vec![row("invoices", 40), row("payouts", 25)])
    }
}

impl Render for Deliveries {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let deliveries = cx.entity();
        let (columns, rows) = self.data();
        HourlyDeliveryHeatmap::new("hooks", "Deliveries", columns, rows)
            .section("Callbacks")
            .date("4 March, UTC")
            .ranges(["Morning", "Whole day"], self.range, move |range, _, cx| {
                deliveries.update(cx, |this, cx| {
                    this.range = range;
                    cx.notify();
                })
            })
            .on_select(|row, column, _, _| println!("open attempts for row {row}, column {column}"))
    }
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `HourlyDeliveryHeatmap::new` | `(id, title, Vec<SharedString>, Vec<HeatmapRow>)` | required | The column labels, which set how many columns there are and name each cell, and the endpoints from the top row down. Each cell fills on five levels against the busiest cell in view. |
| `ticks` | `impl IntoIterator<Item = usize>` | an even spread | Which columns get an axis label. Without it the labels space themselves to suit the width. |
| `ranges` | `(choices, selected: usize, Fn(usize, &mut Window, &mut App))` | no switch | Shows a range switch and reports the choice; swap the data when it changes. |
| `fail_threshold` | `f64` | `0.05` | The share of failed attempts from which a cell reads as failing. `HourBucket::failing` overrides it for one bucket. |
| `failing_label` | `impl Into<SharedString>` | `"Failing hour"` | The legend's words for a failing cell, such as "Failing day" for a weekly view. |
| `section` | `impl Into<SharedString>` | none | What the title belongs to, shown before it. |
| `subtitle` | `impl Into<SharedString>` | none | A quieter line under the title. |
| `heading` | `impl Into<SharedString>` | `"Attempts by endpoint"` | The heading above the chart. |
| `date` | `impl Into<SharedString>` | none | The window shown beside the heading. |
| `on_select` | `Fn(usize, usize, &mut Window, &mut App)` | none | Runs with the row and column of a cell that is clicked or picked with Enter. Arrow keys move between cells; hover and focus show the cell's details. |

The heatmap also takes `Styled` methods for its outer box. Each cell comes
from a bucket:

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `HourBucket::new` | `(attempts: u32, failed: u32)` | required | The attempts in that slot, retries included, and how many failed. |
| `HourBucket::status` | `impl Into<SharedString>` | none | What the failures answered with, shown in the cell's details. |
| `HourBucket::failing` | `bool` | from the threshold | Marks the bucket failing or not, whatever its share of failures. |
| `HeatmapRow::new` | `(label, Vec<HourBucket>)` | required | One endpoint and its buckets, in column order. |

A week by day, with chosen axis labels, a stricter threshold and a bucket
marked by hand:

```rust
use isonomic_ui::*;
use isonomic_ui_extra::hourly_delivery_heatmap::{HeatmapRow, HourBucket, HourlyDeliveryHeatmap};

fn week() -> impl IntoElement {
    let days = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"].map(SharedString::from);
    let mut buckets: Vec<HourBucket> = [910, 870, 1020, 990, 1100, 430, 380]
        .into_iter()
        .map(|attempts| HourBucket::new(attempts, attempts / 100))
        .collect();
    buckets[3] = HourBucket::new(990, 12).status("429").failing(true);
    let rows = vec![HeatmapRow::new("mailer", buckets)];
    HourlyDeliveryHeatmap::new("week", "Deliveries", days.to_vec(), rows)
        .heading("Attempts by service")
        .ticks([0, 2, 4, 6])
        .fail_threshold(0.02)
        .failing_label("Failing day")
}
```

[`HourlyDeliveryHeatmap`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/hourly_delivery_heatmap.rs
