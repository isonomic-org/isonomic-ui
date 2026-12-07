# Task cell grid

`TaskCellGrid` shows one large job split across many workers. Each task is
a small cell on a grid that fills in as the workers get through it, and the
bar above says how far the job is, what it has cost so far and roughly how
long remains. Retries and failures stand out by color.

## When to use

- An agent splits one job across many workers, such as tagging tickets,
  translating pages or scoring evaluation cases, and you want to watch the
  whole batch fill in
- Big batches, where the pattern of retries and failures tells you more
  than a single cell does
- A live overview beside a run's log: progress, spend and time remaining

## When not to use

- A few agents and which one started which: use the agent run tree
- How the time of a single run is spent, step by step: use the trace
  timeline
- Comparing a few agents along a shared time axis: use the agent timeline
  lanes

## Installation

Add both crates to your application. The grid lives in
`isonomic-ui-extra`, on top of the kit in `isonomic-ui`.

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

Turn every task of the job into a `GridTask` and pass them all, with the
job's clock, each time something changes. Times count from the start of
the job, not from the wall clock.

```rust
use std::time::Duration;

use isonomic_ui::*;
use isonomic_ui_extra::task_cell_grid::{CellStatus, GridTask, TaskCellGrid};

struct Page {
    path: String,
    status: CellStatus,
    began: Option<Duration>,
    finished: Option<Duration>,
    spent: f64,
}

fn translation_grid(pages: &[Page], clock: Duration) -> impl IntoElement {
    let tasks = pages.iter().map(|page| {
        let task = GridTask::new(page.path.clone(), page.path.clone())
            .status(page.status)
            .cost(page.spent);
        match page.began {
            Some(began) => task.span(began, page.finished),
            None => task,
        }
    });
    TaskCellGrid::new("translate-docs", "Translation")
        .job("Translate 180 help pages into German")
        .tasks(tasks)
        .workers(12)
        .now(clock)
}
```

## Examples

### Opening a task's run

`on_select` fires when a cell is pinned with a click or Enter, and with
`None` when it is let go. `on_retry` adds a "Retry N failed" button while
any task has failed and receives their ids. Keep the same id when a task
is tried again; bump its attempts and mark it running.

```rust
use std::time::Duration;

use isonomic_ui::*;
use isonomic_ui_extra::task_cell_grid::{CellStatus, GridTask, TaskCellGrid};

struct LabelRun {
    tasks: Vec<(SharedString, CellStatus, u32)>,
    clock: Duration,
    open_run: Option<SharedString>,
}

impl Render for LabelRun {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (pick, retry) = (cx.entity(), cx.entity());
        let tasks = self.tasks.iter().map(|(id, status, tries)| {
            GridTask::new(id.clone(), format!("Ticket {id}"))
                .status(*status)
                .attempts(*tries)
        });
        TaskCellGrid::new("ticket-labels", "Labelling")
            .tasks(tasks)
            .now(self.clock)
            .on_select(move |id, _window, cx| {
                pick.update(cx, |this, cx| {
                    this.open_run = id.cloned();
                    cx.notify();
                });
            })
            .on_retry(move |ids, _window, cx| {
                retry.update(cx, |this, cx| {
                    for (id, status, tries) in &mut this.tasks {
                        if ids.contains(id) {
                            *status = CellStatus::Running;
                            *tries += 1;
                        }
                    }
                    cx.notify();
                });
            })
    }
}
```

### Credits instead of dollars

`format_cost` decides how every cost on the grid is written.

```rust
use std::time::Duration;

use isonomic_ui::*;
use isonomic_ui_extra::task_cell_grid::{CellStatus, GridTask, TaskCellGrid};

fn credit_grid() -> impl IntoElement {
    let tasks = (0..48).map(|n| {
        let status = if n < 30 {
            CellStatus::Done
        } else {
            CellStatus::Queued
        };
        GridTask::new(format!("case-{n}"), format!("Eval case {n}"))
            .status(status)
            .cost(3.0)
            .outcome("Scored")
    });
    TaskCellGrid::new("eval-batch", "Evaluation")
        .tasks(tasks)
        .columns(16)
        .now(Duration::from_secs(95))
        .format_cost(|amount| format!("{amount:.0} credits"))
}
```

## API Reference

### TaskCellGrid

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `new` | `(impl Into<ElementId>, impl Into<SharedString>)` | none | The id and the heading of the bar. |
| `job` | `impl Into<SharedString>` | none | What the whole job does, beside the heading. |
| `tasks` | `impl IntoIterator<Item = GridTask>` | empty | Every task, in cell order. Pass all of them on each change. |
| `workers` | `usize` | running tasks | How many workers run at once, for the time left. |
| `columns` | `usize` | `30` | How many cells make a row. |
| `now` | `Duration` | zero | The job's clock, from its start. |
| `format_cost` | `Fn(f64) -> String` | two decimals | How costs are written. |
| `on_retry` | `Fn(&[SharedString], &mut Window, &mut App)` | none | Shows "Retry N failed" while tasks have failed, with their ids. |
| `on_select` | `Fn(Option<&SharedString>, &mut Window, &mut App)` | none | A task was pinned, or `None` when let go. |
| `GridTask::new` | `(id, label)` | queued | One task; the id keeps its cell in place. |
| `GridTask::status` | `CellStatus` | `Queued` | `Queued`, `Running`, `Retrying`, `Done` or `Failed`; sets the cell's tint. |
| `GridTask::worker` | `impl Into<SharedString>` | none | The worker on it, in the details. |
| `GridTask::span` | `(Duration, Option<Duration>)` | none | Start and, once over, end, both from the job's start. |
| `GridTask::cost` | `f64` | none | What the task cost. |
| `GridTask::attempts` | `u32` | 1 | Tries so far; two or more show in the details. |
| `GridTask::outcome` | `impl Into<SharedString>` | none | A line about the result, or the error of a failed task. |

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Tab` | Moves into the grid as a single stop, then on to Retry |
| `Left`, `Right`, `Up`, `Down` | Walk the cells and show each one's details |
| `Home` or `End` | Go straight to the opening or closing cell |
| `Enter` or `Space` | Pin the details open, or let them go |
| `Escape` | Let go of the details |

## More keyboard interactions

The counts under the grid filter it to one state when pressed; pressing
the same count again shows every cell. They are pointer controls.

## Accessibility

- The grid is one tab stop with a group role, named after its heading, and
  describes that the arrow keys move between tasks
- Each state has its own tint and a count with a colored swatch below the
  grid

## More accessibility

- The details of the cell in view show its label, status, worker, time,
  cost, attempts and outcome as text

## Motion

- Cells change tint as their status changes; nothing moves on its own

## Responsive behavior

- The grid fills the width it is given and breaks its cells into rows of
  `columns`
- Colors come from the active theme, so light and dark themes work without
  extra setup

## Implementation notes

- Hand over the complete task list on every update; stable ids hold each
  cell where it is
- `span` takes times from the start of the job, not timestamps
- No estimate of remaining time appears until three tasks are done; set
  `workers` so the estimate reflects real parallelism

## More implementation notes

- On a retry, reuse the task's id, bump `attempts`, and switch its status
  to `Running` or `Retrying`
- Use `outcome` for the error text of a failed task so the details explain
  what went wrong

## Related

- [Agent run tree](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/agent_run_tree.rs):
  a coordinating agent with the helpers it launched, updated live
- [Trace timeline](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/trace_timeline.rs):
  where the time of one run goes, call by call
- [Agent timeline lanes](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/agent_timeline_lanes.rs):
  one lane per agent, with tasks growing toward now
- [Job queue view](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/job_queue_view.rs):
  work waiting for agents and how fast it drains

## Guides

- Make spend visible at every level, from the whole run down to a single
  step, alongside token use and budgets
- When many agents share a job, show which one launched which, which are
  busy, what was handed over and what is still queued
