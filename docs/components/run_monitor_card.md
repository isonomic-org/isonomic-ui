# Run monitor card

One agent run kept in view as a card: what it is doing right now, how long
it has been going, what it has spent against a budget and the steps it has
already finished. Folded, it shrinks to a single bar with the current step,
the clock and a thin progress line, small enough for a corner of the screen.

## When to use

- A tile on a dashboard, or a side panel, keeping one run visible while people
  get on with other work
- Runs where people may want to pause or stop the work part way, and where
  the time and money so far help them decide
- A run with a known number of planned steps, so the progress line can say
  how far along it is

## When not to use

- Every tool call with its arguments and result is needed: use a trace view
  such as the run tree
- Several agents work at once: use the agent run tree or timeline lanes,
  which keep them side by side
- All you need is a single "thinking" line: a shimmering label is enough

## Installation

The run monitor card lives in the `isonomic-ui-extra` crate, next to the kit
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

The card draws whatever your view tells it. Keep the run's state, its clock
and its finished steps in your view, update them from your agent's events,
and handle fold, pause and stop there too.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::run_monitor_card::{FinishedStep, MonitorState, RunMonitorCard};

struct ImportRun {
    finished: Vec<FinishedStep>,
    seconds: u32,
    cents: u32,
    paused: bool,
    folded: bool,
}

impl Render for ImportRun {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let fold = cx.entity();
        let pause = cx.entity();
        let state = if self.paused {
            MonitorState::Paused
        } else {
            MonitorState::Running
        };
        RunMonitorCard::new("catalog-import", "Catalog import")
            .state(state, "Resizing 312 product photos")
            .usage(self.seconds, self.cents)
            .budget(250)
            .steps(self.finished.clone(), Some(6))
            .folded(self.folded)
            .on_fold(move |_window, cx| {
                fold.update(cx, |run, cx| {
                    run.folded = !run.folded;
                    cx.notify();
                })
            })
            .on_pause(move |_window, cx| {
                pause.update(cx, |run, cx| {
                    run.paused = !run.paused;
                    cx.notify();
                })
            })
            .on_stop(|_window, _cx| println!("cancel the import"))
    }
}

fn first_steps() -> Vec<FinishedStep> {
    vec![
        FinishedStep::new("Downloaded the supplier feed", 14),
        FinishedStep::new("Checked 1,204 rows", 38),
        FinishedStep::new("Matched images to SKUs", 71).failed(),
    ]
}
```

## API reference

### RunMonitorCard

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `new` | `(impl Into<ElementId>, impl Into<SharedString>)` | running, nothing done | An id and the run's title, shown at the top of the card. |
| `state` | `(MonitorState, impl Into<SharedString>)` | `Running`, empty | Where the run is and the sentence for what it is doing now. |
| `usage` | `(elapsed_secs: u32, spent_cents: u32)` | `0`, `0` | The time taken so far and the money spent, in cents. |
| `budget` | `u32` | none | A spending limit in cents; the spend reads "of" it and turns red once it is passed. |
| `steps` | `(Vec<FinishedStep>, Option<usize>)` | empty, `None` | The finished steps, oldest first, and how many are planned in all if you know. |
| `folded` | `bool` | `false` | Shows the small bar instead of the full card. |
| `on_fold` | `Fn(&mut Window, &mut App)` | none | Called by the chevron that folds and unfolds the card; flip `folded` in your view. |
| `on_pause` | `Fn(&mut Window, &mut App)` | none | Called by Pause, which reads Resume while the run is paused. |
| `on_stop` | `Fn(&mut Window, &mut App)` | none | Called by Stop. |

`MonitorState` is one of `Running`, `Paused`, `Done` or `Failed`. Each has
its own tag and mark: a spinner while running, a pause icon, a check, or a
cross. While done, the heading over the current sentence reads "Finished
with"; once failed, "Stopped at".

`FinishedStep::new(label, secs)` is a step that went well; `.failed()` marks
it as one that did not. The card lists the latest five and counts the rest
as earlier ones.

The module also exports `clock`, which writes seconds as `"42s"`, `"3:05"`
or `"1:02:09"`, and `run_share`, the share of the run that is done when the
number of planned steps is known. The card implements `Styled`.

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Tab` | Moves to the fold button, then Stop and Pause or Resume while the run is live |
| `Enter` / `Space` | Presses the focused button |

## Accessibility

- The card is a group named with the run's title and its state; folded, the
  name adds the current step too
- The fold button is named for what it does: "Fold run to a bar" or "Show
  run details"
- The state is written out as a word beside its colour, and each finished
  step shows a check or a cross, never colour alone
- Time and spend sit under the words Time and Spent, so they read as
  labelled values

## Motion

- The spinner turns while the run is working; everything else changes as
  soon as your view passes new values
- For a ticking clock, update `usage` from a timer in your view about once
  a second

## Responsive behavior

- The card fills its container up to 420px; long step names end in an
  ellipsis instead of wrapping
- The three figures wrap onto another line when the card is narrow
- Colours, type and shadows come from the active theme, light or dark

## Notes

- Pause and Stop only appear while the run is running or paused, so a done
  or failed card shows the record without controls
- Rename a step once it is finished ("Resizing photos" becomes "Resized
  312 photos") so the list reads as a record of what happened
- Pass the planned step count when you have it: without it the progress
  line stays empty until the run is done

## Related

- Agent run tree: every step of a run and its sub-agents as a tree
- Run status bar: one line with the state, time and spend of a run
- Approval card: an agent's request to go ahead, allowed or declined
- Tool call card: one tool call with its arguments and result
