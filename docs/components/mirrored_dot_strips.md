# Mirrored dot strips

A chart of stacked dots, one row per period, with one series rising above
each row's line and a second series hanging below it. Every column shares
the same axis across the rows, so weeks, rounds or shifts can be compared at
a glance. Columns can carry a pinned label with a longer note, and pointing
at a column or stepping to it with the arrow keys reads out its counts.

The kit shows it two ways: a busy chart with pinned columns and an
emphasised latest row, and a short weekly chart where large counts collapse
so one dot stands for several samples.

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

Build the rows from your own records and give the chart its column labels
and the names of the two series. Here a support desk compares tickets
opened by customers against tickets the team closed, hour by hour, with the
last shift drawn with emphasis.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::mirrored_dot_strips::{MirroredDotStrips, StripMark, StripRow};

struct Shift {
    name: SharedString,
    date: SharedString,
    opened: Vec<u32>,
    closed: Vec<u32>,
}

fn desk_load(shifts: &[Shift], hours: Vec<SharedString>) -> impl IntoElement {
    let last = shifts.len().saturating_sub(1);
    let rows = shifts.iter().enumerate().map(|(ix, shift)| {
        let row = StripRow::new(
            shift.name.clone(),
            shift.opened.clone(),
            shift.closed.clone(),
        )
        .sublabel(shift.date.clone());
        if ix == last { row.current() } else { row }
    });
    MirroredDotStrips::new("desk-load", "Tickets per hour", hours, "Opened", "Closed")
        .subtitle(format!("{} shifts", shifts.len()))
        .rows(rows)
        .marks([StripMark::new(3, "outage").note("Payment outage, about forty minutes")])
        .unit("tickets")
        .on_select(|column, _window, _cx| {
            println!("looking at hour {column}");
        })
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `MirroredDotStrips::new` | `(impl Into<ElementId>, impl Into<SharedString>, Vec<SharedString>, impl Into<SharedString>, impl Into<SharedString>)` | none | Id, title, one label per column, and the names of the series above and below the line. Only some column labels are drawn, so they never crowd. |
| `rows` | `impl IntoIterator<Item = StripRow>` | none | The rows, top to bottom; each holds a count per column on both sides. |
| `colors` | `(impl Into<Hsla>, impl Into<Hsla>)` | ink above, data colour below | Colours of the two series. |
| `subtitle` | `impl Into<SharedString>` | none | A quieter line under the title. |
| `marks` | `impl IntoIterator<Item = StripMark>` | none | Pins columns, each drawn with a label over the chart; a mark's note shows when its column is picked. |
| `on_select` | `Fn(usize, &mut Window, &mut App)` | none | Runs with the column the reader points at or reaches with the arrow keys. |
| `unit` | `impl Into<SharedString>` | none | The plural name of one sample, used in the note shown when a dot stands for several. |
| `Styled` | GPUI style methods | none | Size and place the chart like any element. |

The row and mark types are small builders:

```rust
use isonomic_ui::*;
use isonomic_ui_extra::mirrored_dot_strips::{StripMark, StripRow};

fn latest_round() -> StripRow {
    // One count per column above the line, then one per column below it.
    StripRow::new("Round 4", [2, 0, 1, 3], [0, 1, 4, 2])
        .sublabel("12 March")
        .current()
}

fn pinned_clause() -> StripMark {
    // Pins column two with a short label and a longer note.
    StripMark::new(2, "7.3").note("Limitation of liability")
}

fn both_sides(row: &StripRow) -> u64 {
    row.total()
}
```

A stack holds up to five dots on each side; when a count is larger, every
dot stands for a group of samples, the same group size for the whole chart.

Source: [`MirroredDotStrips`].

[`MirroredDotStrips`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/mirrored_dot_strips.rs
