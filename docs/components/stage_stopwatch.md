# Stage stopwatch

A pipeline timed stage by stage on a stopwatch dial. The rim is cut into one
sector per stage, the hand sweeps through the current stage's sector, and a
table of splits below the dial shows how each stage did against last run.

## Overview

The dial gives each stage a sector as wide as that stage took last run.
While the watch runs, the hand fills the current sector behind itself, in
the warning color once the stage runs past last run's time. Finished stages
get a thin outer arc, green when they beat last run and red when they lost
time. Start, Stop and Reset buttons sit under the table.

## Installation

The stopwatch is in `isonomic-ui-extra`; add it beside the kit.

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

Pass the stages in order, each with last run's time and, once finished, its
split; the first stage without a split is the one running. Feed `elapsed`
from your own clock and redraw about ten times a second while the run is
live.

```rust
use std::time::{Duration, Instant};

use isonomic_ui::*;
use isonomic_ui_extra::stage_stopwatch::{StageStopwatch, StopwatchStage};

struct EvalRun {
    id: SharedString,
    started: Instant,
    finished: Option<Instant>,
    /// Each stage: its name, last run's time, and this run's split once done.
    stages: Vec<(SharedString, Duration, Option<Duration>)>,
    _ticker: Task<()>,
}

impl EvalRun {
    /// Redraws ten times a second until the run has finished.
    fn ticker(cx: &mut Context<Self>) -> Task<()> {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_millis(100)).await;
                let live = this.update(cx, |this, cx| {
                    cx.notify();
                    this.finished.is_none()
                });
                if !matches!(live, Ok(true)) {
                    break;
                }
            }
        })
    }

    fn elapsed(&self) -> Duration {
        self.finished.unwrap_or_else(Instant::now) - self.started
    }
}

impl Render for EvalRun {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let stages = self
            .stages
            .iter()
            .map(|(name, last_run, split)| {
                let stage = StopwatchStage::new(name.clone()).previous(*last_run);
                match split {
                    Some(split) => stage.split(*split),
                    None => stage,
                }
            })
            .collect();
        StageStopwatch::new("eval-run", "Evaluation run", stages)
            .subtitle(format!("run {}", self.id))
            .elapsed(self.elapsed())
            .running(self.finished.is_none())
    }
}
```

The buttons call back so you can drive your own clock:

```rust
use std::time::Duration;

use isonomic_ui::*;
use isonomic_ui_extra::stage_stopwatch::{StageStopwatch, StopwatchStage};

struct Rehearsal {
    elapsed: Duration,
    running: bool,
}

impl Render for Rehearsal {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (start, stop, reset) = (cx.entity(), cx.entity(), cx.entity());
        let stages = vec![
            StopwatchStage::new("Warm up").previous(Duration::from_secs(30)),
            StopwatchStage::new("Main set").previous(Duration::from_secs(90)),
        ];
        StageStopwatch::new("rehearsal", "Rehearsal", stages)
            .elapsed(self.elapsed)
            .running(self.running)
            .on_start(move |_window, cx| {
                start.update(cx, |this, cx| {
                    this.running = true;
                    cx.notify();
                })
            })
            .on_stop(move |_window, cx| {
                stop.update(cx, |this, cx| {
                    this.running = false;
                    cx.notify();
                })
            })
            .on_reset(move |_window, cx| {
                reset.update(cx, |this, cx| {
                    this.elapsed = Duration::ZERO;
                    this.running = false;
                    cx.notify();
                })
            })
            .on_select(|stage, _window, _cx| println!("looking at stage {stage:?}"))
    }
}
```

## Props

### StageStopwatch

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `StageStopwatch::new` | `(id, title, Vec<StopwatchStage>)` | none | The stages in order, under a heading. |
| `subtitle` | `impl Into<SharedString>` | none | A quieter line under the title, such as the commit or run id. |
| `elapsed` | `Duration` | zero | The total time on the watch; drives the hand and the clock. |
| `running` | `bool` | `false` | Whether the watch is counting. With every stage split, the watch reads finished. |
| `on_start` | `Fn(&mut Window, &mut App)` | none | Start or Resume was pressed. |
| `on_stop` | `Fn(&mut Window, &mut App)` | none | Stop was pressed. |
| `on_reset` | `Fn(&mut Window, &mut App)` | none | Reset was pressed. |
| `on_select` | `Fn(Option<usize>, &mut Window, &mut App)` | none | The stage pointed at or stepped to with the keys, or `None` when let go. |
| `status` | `StopwatchStatus` | `Ready` | Reads where the watch is: `Ready`, `Running`, `Paused` or `Finished`. |
| `Styled` methods | `w`, `mt_4`, ... | none | Size and place the card; the dial is drawn at most 260 px wide. |

### StopwatchStage

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `StopwatchStage::new` | `impl Into<SharedString>` | none | A stage that has not finished yet. |
| `split` | `Duration` | none | How long it took this run, once finished. |
| `previous` | `Duration` | none | How long it took last run; sets the sector's width and the comparison. |

Stages without a time from last run take the average of those that have
one, or an equal share when none do.

### Helpers

- `format_clock(time)`: the clock as the watch shows it, "0:41.2", or
  "1:02:05" past an hour
- `format_delta(ms)` and `spoken_delta(ms)`: a change against last run as
  "+2.1s" and as "2.1 seconds slower than last run"
- `running_delta(&stages, elapsed)`: how far ahead or behind the run is
  right now

```rust
use std::time::Duration;

use isonomic_ui_extra::stage_stopwatch::{format_clock, format_delta, spoken_delta};

fn summary_line(total: Duration, delta_ms: i64) -> String {
    format!(
        "{} ({}, {})",
        format_clock(total),
        format_delta(delta_ms),
        spoken_delta(delta_ms)
    )
}
```

[`StageStopwatch`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/stage_stopwatch.rs
