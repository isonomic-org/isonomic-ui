# Agent loop

A run made of fixed stages, such as Plan, Build, QA, Review and Security,
drawn as a row of cards. Every time the run went back from a later stage to
an earlier one is drawn as an arc under the row with a count on it, and what
each stage produced, such as screenshots and logs, sits in a grid below.

## When to use

- Following a run whose agents take the same stages in order and return to
  an earlier stage when a check fails
- Seeing at once how often a run went back and for what reason, such as
  "QA back to Build, 2 times"
- Keeping what a stage produced, like a screenshot or a scan log, next to
  the stage that made it

## When not to use

- A single agent moving freely between states: use the agent state machine
- How long each stage took along a time axis: use the trace timeline
- Agents that hand work down to sub-agents: use the agent hierarchy cards

## Installation

The loop lives in the `isonomic-ui-extra` crate, next to the kit.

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

`AgentLoop` is an element built fresh on every render. List the stages in
order, then the times the run went back, naming stages by their ids.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::agent_loop::{AgentLoop, LoopBack, LoopStep, StepStatus};

fn release_loop() -> impl IntoElement {
    AgentLoop::new(
        "release",
        [
            LoopStep::new("spec", "Spec")
                .status(StepStatus::Done)
                .summary("Listed the three endpoints")
                .time(41_000.)
                .tokens(8_300.),
            LoopStep::new("code", "Code")
                .status(StepStatus::Running)
                .model("Code model")
                .summary("Adding pagination")
                .progress(0.65)
                .tools(["Repo", "Shell"]),
            LoopStep::new("test", "Test").status(StepStatus::Queued),
        ],
    )
    .title("API loop")
    .subtitle("orders service")
    .loops([LoopBack::new("test", "code", 1).label("tests failed")])
}
```

## Examples

### Live

Build the loop from your run's state each time it changes. The running
stage gets a wash in its agent's colour and a progress bar that fills with
`progress`, or sweeps when the progress is unknown; a failed stage gets a
red edge.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::agent_loop::{AgentLoop, LoopBack, LoopStep, StepStatus};

struct Stage {
    id: &'static str,
    name: &'static str,
    status: StepStatus,
    progress: Option<f32>,
}

struct LiveRun {
    stages: Vec<Stage>,
    retries: usize,
}

impl Render for LiveRun {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let steps = self.stages.iter().map(|stage| {
            let step = LoopStep::new(stage.id, stage.name).status(stage.status);
            match stage.progress {
                Some(done) => step.progress(done),
                None => step,
            }
        });
        AgentLoop::new("live-run", steps)
            .title("Nightly loop")
            .loops([LoopBack::new("check", "write", self.retries).label("lint errors")])
    }
}
```

### What each stage made

Artifacts are laid out under the row. Tie each to the stage that made it
with `step`, mark it passed or failed, and give a log its lines or a
screenshot a short note.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::agent_loop::{
    AgentLoop, ArtifactKind, ArtifactStatus, LoopArtifact, LoopStep, StepStatus,
};

fn with_outputs() -> impl IntoElement {
    AgentLoop::new(
        "outputs",
        [
            LoopStep::new("render", "Render").status(StepStatus::Done),
            LoopStep::new("compare", "Compare").status(StepStatus::Failed),
        ],
    )
    .artifacts([
        LoopArtifact::new("home", "Home page, mobile", ArtifactKind::Screenshot)
            .step("render")
            .status(ArtifactStatus::Pass)
            .meta("390 × 844"),
        LoopArtifact::new("diff", "Pixel diff", ArtifactKind::Log)
            .step("compare")
            .status(ArtifactStatus::Fail)
            .lines(["$ compare home.png", "3.2% of pixels differ"]),
    ])
}
```

### Your own time format

Times are given in milliseconds and read "12s" or "2m 05s" by default.
`format_time` replaces that, and `iteration` overrides the count shown in
the header.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::agent_loop::{AgentLoop, LoopStep, StepStatus};

fn in_seconds() -> impl IntoElement {
    AgentLoop::new(
        "seconds",
        [LoopStep::new("fetch", "Fetch")
            .status(StepStatus::Done)
            .time(8_400.)],
    )
    .format_time(|ms| format!("{:.1} s", ms / 1000.))
    .iteration(3)
}
```

### Reacting to a selection

`on_select` runs when the card of a stage, a count or an artifact opens,
with `None` when it closes.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::agent_loop::{AgentLoop, LoopSelection, LoopStep};

fn inspectable(steps: Vec<LoopStep>) -> impl IntoElement {
    AgentLoop::new("inspect", steps).on_select(|picked, _window, _cx| match picked {
        Some(LoopSelection::Step(id)) => println!("stage {id}"),
        Some(LoopSelection::Loop(id)) => println!("loop {id}"),
        Some(LoopSelection::Artifact(id)) => println!("artifact {id}"),
        None => println!("closed"),
    })
}
```

## API reference

### AgentLoop

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `AgentLoop::new` | `(impl Into<ElementId>, impl IntoIterator<Item = LoopStep>)` | none | Id and every stage, in order. |
| `title` / `subtitle` | `impl Into<SharedString>` | none | The header, with the subtitle beside it in a quieter tone. |
| `loops` | `impl IntoIterator<Item = LoopBack>` | none | The times the run went back, drawn as counted arcs. |
| `artifacts` | `impl IntoIterator<Item = LoopArtifact>` | none | What the stages made, in a grid under the row. |
| `iteration` | `usize` | one plus every return | The iteration shown in the header. |
| `on_select` | `Fn(Option<&LoopSelection>, &mut Window, &mut App)` | none | A card of a stage, count or artifact opened, or `None` when it closed. |
| `format_time` | `Fn(f64) -> String` | `"12s"`, `"2m 05s"` | Formats stage times, given in milliseconds. |
| `Styled` | GPUI style methods | none | Size and place the loop like any element. |

### LoopStep

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `LoopStep::new` | `(impl Into<SharedString>, impl Into<SharedString>)` | none | Id and label. |
| `status` | `StepStatus` | `Queued` | `Queued`, `Running`, `Done` or `Failed`. |
| `agent` / `color` | `impl Into<SharedString>` / `impl Into<Hsla>` | the step id / a palette colour | The agent's name, from which its pixel mark is drawn, and its colour. |
| `model` | `impl Into<SharedString>` | none | The model the stage runs on. |
| `summary` | `impl Into<SharedString>` | none | What the stage did, in one short line. |
| `time` / `tokens` | `f64` | none | Duration in milliseconds and tokens used. |
| `progress` | `f32` | none | 0 to 1 on the running stage; without it the bar sweeps. |
| `tools` | `impl IntoIterator<Item = impl Into<SharedString>>` | none | The tools the stage works with, as small tiles. |

### LoopBack and LoopArtifact

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `LoopBack::new` | `(from, to, usize)` | none | Ids of the later and earlier stage, or the same one, and how often it happened. |
| `LoopBack::label` / `reasons` / `id` | text / list of text / text | none | The trigger, one reason per return, and an id for `on_select`. |
| `LoopArtifact::new` | `(id, title, ArtifactKind)` | none | `Screenshot` or `Log`. |
| `LoopArtifact::step` / `status` | text / `ArtifactStatus` | none | The stage that made it and `Pass` or `Fail`. |
| `LoopArtifact::lines` / `meta` | list of text / text | none | A log's lines and a short note under the title. |

Source: [`AgentLoop`].

[`AgentLoop`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/agent_loop.rs

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Tab` | Moves focus to the row of stages. |
| `Left` / `Right` | The previous or next stage; `Up` and `Down` when the stages are stacked. |
| `Home` / `End` | The first or last stage. |
| `Enter` / `Space` | Opens or closes the card of the focused stage. |
| `Escape` | Closes the open card. |

## Accessibility

- Every stage, count and artifact is a button that reports whether its card
  is open
- A stage reads its name, its place in the row, its status, its model and
  what it did, such as "Code, step 2 of 3, running, Code model, Adding
  pagination"
- A count reads its trigger and route, such as "tests failed: Test back to
  Code, 1 time"
- The run's state is a live status, such as "Running · Code" or "Done", so
  changes are announced
- The row is a labelled group with the title and that state

## Motion

- Arrowheads sit in the gaps between cards, and each arc stays slightly
  clear of the cards it joins
- The running stage's agent mark twinkles and its progress bar carries a
  moving sheen
- Every so often a short spark travels along each arc the run actually
  took; a return that never happened is drawn dashed
- Hovering a stage highlights its arcs and artifacts while everything else
  dims; hovering a count highlights the two stages it joins

## Responsive behavior

- The loop fills the width of its container, and the cards share it,
  between 124 and 260 pixels each
- Below 560 pixels the stages stack and the arcs run down the side
- Each card keeps three fixed lines, so nothing jumps while a run changes;
  long text ends in an ellipsis
- Token counts are shortened, such as 4.8K, 48K or 1.2M
- Returns that point at missing stages, forward returns and duplicate ids
  are dropped
- Artifacts sit in a wrapping grid of 118 pixel tiles
- Colours come from the active theme, so light and dark follow the
  application

## Implementation notes

- Keep stage labels to a single word and summaries to one short line
- Derive each count from the events of the run, with one reason per
  return in `reasons`
- Pass returns that never happened with a count of zero: they are drawn
  dashed, so people see the paths that exist
- Give every artifact its `step`, so hovering a stage highlights its output

## Related

- [Agent state machine](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/agent_state_machine.rs):
  one agent as states joined by counted transitions
- [Trace timeline](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/trace_timeline.rs):
  where the time and cost of a run go, step by step
- [Agent hierarchy cards](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/agent_hierarchy_cards.rs):
  a lead agent and the helpers it handed work to
- [Approval stack](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/approval_stack.rs):
  requests from a run that wait for a person
