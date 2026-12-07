# Tick gauge

A level drawn as a row of short ticks bent around an arc. An optional goal
puts a marker on the arc, and the ticks between the level and the goal turn
red so the gap reads at once. It suits success rates, service targets and
budgets.

## Overview

`TickGauge` shows a value between 0 and 1 with a large figure in the middle
of the dial. It comes in two forms: a plain level, and a level measured
against a target, where the shortfall is drawn in the danger color and the
target's label sits under the far end of the arc. A header holds a title, a
quieter subtitle and an optional element at its far end, such as a status
tag.

## Installation

Add the kit and its extra crate. `TickGauge` lives in `isonomic-ui-extra`,
which builds on `isonomic-ui`.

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

Work out the share from your own counts, set a goal, and put a tag in the
header that says whether the goal is met.

```rust
use isonomic_ui::component::tag::Tag;
use isonomic_ui::*;
use isonomic_ui_extra::tick_gauge::TickGauge;

fn build_pass_rate(passed: u32, runs: u32) -> impl IntoElement {
    let share = passed as f32 / runs.max(1) as f32;
    let on_goal = share >= 0.95;
    TickGauge::new("ci-pass-rate", "Builds passing", share)
        .subtitle("main branch, last 7 days")
        .target(0.95, "Goal 95%")
        .caption(format!("{} of {runs} broke", runs - passed))
        .aside(if on_goal {
            Tag::success().child("Healthy")
        } else {
            Tag::danger().child("Needs a look")
        })
}
```

A level with no goal can write its own figure and use fewer ticks:

```rust
use isonomic_ui::*;
use isonomic_ui_extra::tick_gauge::TickGauge;

fn disk_usage() -> impl IntoElement {
    TickGauge::new("disk", "Disk in use", 0.48)
        .figure("240 of 500 GB")
        .ticks(30)
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `TickGauge::new` | `impl Into<ElementId>`, `impl Into<SharedString>`, `f32` | none | An id, the header title and the value, from 0 to 1. |
| `subtitle` | `impl Into<SharedString>` | none | A quieter line under the title. |
| `target` | `f32`, `impl Into<SharedString>` | none | The goal, from 0 to 1, and the label under the arc's end. Ticks between the value and the goal turn red. |
| `caption` | `impl Into<SharedString>` | none | A line under the big figure. |
| `figure` | `impl Into<SharedString>` | percent with one decimal | Writes the big figure yourself. |
| `ticks` | `usize` | `44` | How many ticks the arc has. |
| `aside` | `impl IntoElement` | none | The far end of the header, such as a status tag. |
| `Styled` methods | | | Refine the outer frame. The dial is drawn at most 288 pixels wide. |

The module also exports the helpers it draws with: `tick_state` tells which
state tick `ix` of `count` is in for a value and a target, and
`percent_label` writes a share the way the default figure does.

```text
The gauge is a meter: screen readers hear the title, the figure, the
caption and the target label, with the value between 0 and 1.
When it appears the ticks fill one after another; a later value recolors
them in place.
```
