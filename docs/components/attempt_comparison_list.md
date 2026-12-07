# Attempt comparison list

One task tried several ways at once, with the best result kept. Every
attempt is a row with its name, what it is doing and a bar for how far it
has got; finished attempts get a score, the highest is marked Best, and the
one in use is picked out until someone chooses another.

## When to use

- An agent works on a task several ways in parallel, with different
  models, prompts or approaches, and the strongest result is used.
- Best-of-several runs, where people want to watch them progress, compare
  scores and still have the final say over which one is used.
- Fixes, drafts or plans that cost little to try side by side and are easy
  to score.

## When not to use

- A single run and where its time goes: use the trace timeline.
- Many small tasks handed out to workers: use the task cell grid.
- One choice the agent cannot make on its own: use the option tree.

## Installation

Add the kit and its extra components to your application. The list lives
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

Add an `Attempt` per run to an [`AttemptComparisonList`], in the order the
rows should appear, and rebuild it whenever a run reports progress. An
attempt starts out running; set its state, score and note as it finishes.

```rust
use std::time::Duration;

use isonomic_ui::*;
use isonomic_ui_extra::attempt_comparison_list::{Attempt, AttemptComparisonList, AttemptState};

fn summaries() -> impl IntoElement {
    AttemptComparisonList::new("summaries")
        .task("Summarise the quarterly report in 200 words")
        .attempt(
            Attempt::new("short", "Short prompt")
                .approach("One instruction, no examples")
                .state(AttemptState::Done)
                .score(64)
                .note("Missed the revenue figures")
                .took(Duration::from_secs(21))
                .cost(0.03),
        )
        .attempt(
            Attempt::new("outline", "Outline first")
                .approach("Draft headings, then fill them in")
                .state(AttemptState::Done)
                .score(88)
                .note("Covers every section, 196 words")
                .took(Duration::from_secs(54))
                .cost(0.07),
        )
        .attempt(
            Attempt::new("quotes", "Quote-led")
                .approach("Pull key quotes, then summarise")
                .progress(0.4)
                .step("Reading page 9 of 22")
                .took(Duration::from_secs(33)),
        )
}
```

## Examples

### Your own pick

Without `picked`, the list uses the best finished attempt until someone
presses "Use this" on another row. To keep the choice in your own state,
pass it to `picked` and update it from `on_pick`.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::attempt_comparison_list::{Attempt, AttemptComparisonList, AttemptState};

struct Drafts {
    chosen: Option<SharedString>,
}

impl Render for Drafts {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let drafts = cx.entity();
        AttemptComparisonList::new("drafts")
            .title("Three drafts")
            .picked(self.chosen.clone())
            .attempt(
                Attempt::new("warm", "Warm tone")
                    .state(AttemptState::Done)
                    .score(81),
            )
            .attempt(
                Attempt::new("brief", "Brief tone")
                    .state(AttemptState::Done)
                    .score(77),
            )
            .attempt(
                Attempt::new("formal", "Formal tone")
                    .state(AttemptState::Failed)
                    .progress(0.7)
                    .note("Ran out of time"),
            )
            .on_pick(move |id, _, cx| {
                let id = id.clone();
                drafts.update(cx, |this, cx| {
                    this.chosen = Some(id);
                    cx.notify();
                })
            })
    }
}
```

### Icons on the tiles

Each row starts with a small tile holding the first letter of the name. Give
an attempt an `IconName` to show that instead, such as an icon for the kind
of model or tool behind it.

```rust
use isonomic_ui::component::IconName;
use isonomic_ui::*;
use isonomic_ui_extra::attempt_comparison_list::{Attempt, AttemptComparisonList};

fn with_icons() -> impl IntoElement {
    AttemptComparisonList::new("searchers")
        .attempt(
            Attempt::new("web", "Web search")
                .icon(IconName::Globe)
                .progress(0.3),
        )
        .attempt(
            Attempt::new("docs", "Docs search")
                .icon(IconName::BookOpen)
                .progress(0.8),
        )
        .format_cost(|amount| format!("\u{20ac}{amount:.3}"))
}
```

## API reference

### AttemptComparisonList

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `AttemptComparisonList::new` | `impl Into<ElementId>` | required | An empty list; the id keys the pick made inside it. |
| `attempt` | `Attempt` | none | Adds a row after the ones already added. |
| `task` | `impl Into<SharedString>` | none | What every attempt is trying to do, beside the title. |
| `title` | `impl Into<SharedString>` | `"Best of N"` | The heading. |
| `picked` | `Option<SharedString>` | the best finished attempt | Controls which attempt is in use, by id. |
| `on_pick` | `Fn(&SharedString, &mut Window, &mut App)` | none | Runs with the id of the attempt chosen with "Use this". |
| `format_cost` | `Fn(f64) -> String` | two decimals | How every cost is written. |

The list also takes `Styled` methods for its outer box.

### Attempt

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `Attempt::new` | `(id, name)` | required | A running attempt, usually named after what runs it. |
| `approach` | `impl Into<SharedString>` | none | How this attempt goes about the task. |
| `icon` | `IconName` | first letter of the name | The icon on the tile before the name. |
| `state` | `AttemptState` | `Running` | `Running` tints the bar with the info colour, `Done` with success, `Failed` with danger. |
| `progress` | `f32` | `0.0` | How far along it is, 0 to 1. A failed attempt keeps where it stopped. |
| `step` | `impl Into<SharedString>` | none | What it is doing right now, shown while it runs. |
| `score` | `u32` | none | 0 to 100, set when it finishes; the top score earns the Best tag. |
| `note` | `impl Into<SharedString>` | none | A short line on how it went, or what went wrong. |
| `took` | `Duration` | none | How long it took, or has taken so far. |
| `cost` | `f64` | none | What it cost; the list totals what was spent. |

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Tab` | Moves to the "Use this" buttons of the finished attempts. |
| `Enter` or `Space` | Switches to the attempt whose button has focus. |

## Accessibility

- Every state is written out beside the bar: the current step while an
  attempt runs, then its note, its score and "Best", "Failed" or "In use".
- The bars only repeat what the text already says.

## Motion

- As soon as an attempt is over, its bar changes to green or red and the line under
  its name changes to the outcome in place, so rows keep their height.
- The attempt in use gets a soft green wash; the others fade back a little
  until the pointer rests on them.

## Responsive behavior

- Rows fill the width you give the list; name, bar and score share one line.
- Colours come from the active theme, so light and dark themes need no
  extra setup.

## Implementation notes

- Rebuild the list with every attempt each time one changes; the ids keep
  the rows and the pick in place.
- `progress` runs from 0 to 1, and a failed attempt keeps the value where
  it stopped.
- Scores mean whatever you decide, such as tests passed or a grader's mark;
  only their order decides which one is Best.
- Colours come from the theme: `success`, `danger` and `info`.

## More notes

- Leave `picked` out to let the list keep the choice itself; pass it when
  the choice is stored elsewhere, such as on a server.
- Costs are summed across attempts for the header; set `format_cost` once
  for your currency.

## Related

- [Task cell grid](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/task_cell_grid.rs):
  one big job split over many workers, a cell per task.
- [Agent timeline lanes](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/agent_timeline_lanes.rs):
  a lane per agent, with when each piece of work ran.
- [Trace timeline](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/trace_timeline.rs):
  where the time of one run goes, call by call.
- [Option tree](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/option_tree.rs):
  a choice laid out as branches, for a person to settle.
- [Source of the list](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/attempt_comparison_list.rs).

## Guides

- Letting people choose a model: when trying several at once is cheap,
  this list shows which one did best on the task at hand.
- Several agents at once: use the lanes for who is busy, and this list when
  they all try the same thing and only one result is kept.
