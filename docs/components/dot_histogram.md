# Dot histogram

A spread of samples drawn as columns of dots, so every sample, or every
small group of them, stays visible. Each column stacks its dots outward
from the middle and the whole reads like a violin. The median is a solid
line, the median and 95th percentile are written in the header, and with
a limit set, a dashed line marks it and the samples at or past it turn the
danger colour.

## Installation

The histogram lives in the `isonomic-ui-extra` crate, next to the kit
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

Hand the histogram the raw samples; it sorts them into columns and works
out the median and the 95th percentile itself. Here build durations are
checked against a ten-minute cap, and the view remembers the column the
reader last pointed at.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::dot_histogram::DotHistogram;

struct BuildTimes {
    minutes: Vec<f64>,
    focus: Option<(f64, f64)>,
}

impl Render for BuildTimes {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let handle = cx.entity();
        let subtitle = format!("{} builds on main, capped at 10 min", self.minutes.len());
        DotHistogram::new("build-times", "Build duration", self.minutes.clone())
            .subtitle(subtitle)
            .limit(10., "cancelled")
            .unit("builds")
            .format(|m| format!("{m:.1} min"))
            .on_select(move |bin, _window, cx| {
                handle.update(cx, |this, cx| {
                    this.focus = Some((bin.from, bin.to));
                    cx.notify();
                })
            })
    }
}
```

### A small sample

With only a few samples, fewer columns keep the dots from spreading too
thin.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::dot_histogram::DotHistogram;

fn jar_fill() -> impl IntoElement {
    let grams = vec![248., 249., 250., 250., 250., 251., 251., 252., 253., 255.];
    DotHistogram::new("jars", "Jar fill weight", grams)
        .columns(12)
        .unit("jars")
        .format(|g| format!("{g:.0} g"))
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `DotHistogram::new` | `(impl Into<ElementId>, impl Into<SharedString>, Vec<f64>)` | none | The id, the title and the raw samples, all zero or more. |
| `subtitle` | `impl Into<SharedString>` | none | A quieter line under the title. |
| `limit` | `(f64, impl Into<SharedString>)` | none | A limit and what passing it means, such as "late"; samples at or past it are marked and counted. |
| `columns` | `usize` | `48` | How many columns the range is split into. |
| `unit` | `impl Into<SharedString>` | `"samples"` | The plural name of one sample, used in the header, the readout and the footer. |
| `format` | `Fn(f64) -> String` | two decimals at most | How values are written on the axis, in the header and in the readout. |
| `on_select` | `Fn(&Bin, &mut Window, &mut App)` | none | Runs with the column the pointer rests on or the arrow keys reach. |
| `Styled` methods | `StyleRefinement` | none | Size and spacing of the card. |

Each `Bin` carries the range it covers and what fell in it:

```rust
use isonomic_ui_extra::dot_histogram::{Bin, bins, quantile};

fn slowest_column(samples: &[f64]) -> Option<Bin> {
    // 24 columns, with a column edge placed exactly on the limit of 30
    bins(samples, 24, Some(30.))
        .into_iter()
        .filter(|bin| bin.count > 0)
        .last()
}

fn p90(mut samples: Vec<f64>) -> f64 {
    samples.sort_by(f64::total_cmp);
    quantile(&samples, 0.9)
}
```

`Bin` has `from`, `to`, `count` and `flagged`, the last set when the
column sits at or past the limit. When a column would grow too tall, one
dot stands for several samples and the footer says how many, for example
"1 dot = 3 builds", so the chart keeps its height. Focus the chart and
use Left, Right, Home and End to move between filled columns; Escape
clears the readout. See the [`DotHistogram`] source.

[`DotHistogram`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/dot_histogram.rs
