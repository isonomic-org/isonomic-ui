# Hexagon density map

A scatter of many points gathered into hexagons, where a deeper colour means
more points. A threshold line splits the plot in two, and each half has a
colour ramp of its own, so the map answers two questions at once: where the
points crowd, and which side of the line they fall on. The legend shows
both ramps with the number of points on either side, and pointing at a
hexagon, or stepping to it with the arrow keys, reads out its place, count
and side.

The kit shows it two ways: a busy month of delivery trips split by a sloped
promise line, and a small chart of oven readings with larger hexagons under
a flat alarm level.

## Installation

The map lives in the `isonomic-ui-extra` crate, next to the kit itself.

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

Pass the raw `(x, y)` samples; the map bins them itself. Here a search
service plots each query's response time against the size of its result,
with a flat line at the 300 ms target.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::hexagon_density_map::HexagonDensityMap;

struct Query {
    results: f64,
    millis: f64,
}

fn latency_map(queries: &[Query]) -> impl IntoElement {
    let points = queries.iter().map(|q| (q.results, q.millis)).collect();
    HexagonDensityMap::new("latency", "Query latency", points)
        .subtitle(format!("{} queries today", queries.len()))
        .axes("Results returned", "Milliseconds")
        .threshold(0., 300., "300 ms target")
        .sides("Slow", "Fast")
        .format(|value| format!("{value:.0}"))
        .on_select(|cell, _window, _cx| {
            println!("{} queries in this hexagon", cell.count);
        })
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `HexagonDensityMap::new` | `(impl Into<ElementId>, impl Into<SharedString>, Vec<(f64, f64)>)` | none | Id, title and the raw samples. The axes fit the data. |
| `subtitle` | `impl Into<SharedString>` | none | A quieter line under the title. |
| `axes` | `(impl Into<SharedString>, impl Into<SharedString>)` | `"x"`, `"y"` | What the horizontal and vertical axes measure. |
| `threshold` | `(f64, f64, impl Into<SharedString>)` | `0., 0., "threshold"` | The line `y = slope * x + intercept` that splits the plot, and its name. |
| `sides` | `(impl Into<SharedString>, impl Into<SharedString>)` | `"Above"`, `"Below"` | What the hexagons above and below the line are called. |
| `radius` | `impl Into<Pixels>` | `11px` | Radius of every hexagon. |
| `height` | `impl Into<Pixels>` | `260px` | Height of the plot. |
| `format` | `Fn(f64) -> String` | one decimal, trailing zeros dropped | How values are written on the axes and in the readout. |
| `on_select` | `Fn(&HexCell, &mut Window, &mut App)` | none | Runs with the hexagon the reader points at or reaches with the keys. |
| `Styled` | GPUI style methods | none | Size and place the map like any element. |

A hexagon tells you where it is and what it holds:

```rust
use isonomic_ui_extra::hexagon_density_map::{HexCell, Side};

fn describe(cell: &HexCell) -> String {
    let side = match cell.side {
        Side::Above => "above",
        Side::Below => "below",
    };
    // `q` and `r` are the axial column and row; `center` is in plot pixels.
    format!(
        "hexagon {}:{} holds {} points, {side} the line",
        cell.q, cell.r, cell.count
    )
}
```

A hexagon belongs to the side its centre lies on. The colour of each
deepens with the square root of its count against the fullest hexagon, so
sparse areas stay visible next to dense ones. Focus the map, then use the
arrow keys to move between filled hexagons, Home and End to jump to the
first and last, and Escape to clear the pick.

Source: [`HexagonDensityMap`].

[`HexagonDensityMap`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/hexagon_density_map.rs
