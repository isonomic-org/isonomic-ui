# Isometric stacked bars

Rows of stacked bars drawn as solid boxes seen from an angle. The main row
stands at the back and a second row, for example rework or rejects, stands
in front of it on the same scale. Every layer of a box is shaded in three
tones so the stacks read as volume, and pointing at a box or stepping to it
with the arrow keys shows its values.

Two looks are shown in the kit: a week of daily bars in two rows with a
unit after each total, and a short two-row sample with wider cells and lower
boxes.

## Installation

The chart lives in the `isonomic-ui-extra` crate, next to the kit itself.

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

Name the series once, then add rows from the back to the front. Each bar
takes one value per series, stacked from the first. Here a print shop shows
sheets printed per day behind the sheets it had to reprint.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::isometric_stacked_bars::{IsoBar, IsoRow, IsometricStackedBars};

struct Day {
    name: SharedString,
    colour: f64,
    mono: f64,
    reprinted: f64,
}

fn press_output(days: &[Day]) -> impl IntoElement {
    let printed = days
        .iter()
        .map(|day| IsoBar::new(day.name.clone(), vec![day.colour, day.mono]))
        .collect();
    let reprints = days
        .iter()
        .map(|day| IsoBar::new(day.name.clone(), vec![day.reprinted, 0.]))
        .collect();
    IsometricStackedBars::new("press", "Sheets per day", ["Colour", "Mono"])
        .subtitle("Printed and reprinted, last ten days")
        .unit("sheets")
        .row(IsoRow::new("Printed", printed))
        .row(IsoRow::new("Reprinted", reprints))
        .on_select(|row, column, _window, _cx| {
            println!("picked row {row}, day {column}");
        })
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `IsometricStackedBars::new` | `(impl Into<ElementId>, impl Into<SharedString>, impl IntoIterator<Item = impl Into<SharedString>>)` | none | Id, title and the series names, bottom of the stack first. |
| `row` | `IsoRow` | none | Adds a row; the first one added stands at the back. Every row shares one scale. |
| `subtitle` | `impl Into<SharedString>` | none | A quieter line under the title. |
| `unit` | `impl Into<SharedString>` | empty | Said after a total in the readout, such as "kg". |
| `cell` | `impl Into<Pixels>` | `34px` | Ground taken by one bar and its gap; never below 12px. |
| `rise` | `impl Into<Pixels>` | `132px` | Height of the tallest bar; never below 24px. |
| `on_select` | `Fn(usize, usize, &mut Window, &mut App)` | none | Runs with the row and column of the bar the reader points at, presses or reaches with the arrow keys. |
| `Styled` | GPUI style methods | none | Size and place the chart like any element. |

Series take the theme's chart colours in order; each face is mixed from
that colour, lighter on top and deeper on the side turned away.

The bar and row types are plain values:

```rust
use isonomic_ui::*;
use isonomic_ui_extra::isometric_stacked_bars::{IsoBar, IsoRow};

fn quarter() -> IsoRow {
    // A label and one value per series; values are zero or more.
    IsoRow::new(
        "Warehouse",
        vec![
            IsoBar::new("Jan", vec![30., 12.]),
            IsoBar::new("Feb", vec![26., 18.]),
            IsoBar::new("Mar", vec![41., 9.]),
        ],
    )
}

fn biggest_month(row: &IsoRow) -> f64 {
    row.bars.iter().map(IsoBar::total).fold(0., f64::max)
}
```

Source: [`IsometricStackedBars`].

[`IsometricStackedBars`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/isometric_stacked_bars.rs
