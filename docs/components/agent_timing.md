# Agent timing

`AgentTiming` draws an agent run as a timing diagram. Every participant gets
its own signal line: the line lifts a little while that agent is thinking,
lifts higher while it calls a tool, and turns into a dashed amber step while
it waits. Hand-offs are drawn as straight lines from one row to the next at
the moment they happen.

## When to use

- You need to see when each agent was busy, for how long, and where it sat
  waiting
- You are hunting for lost time in a run: slow tool calls, idle agents, or
  a run stalled on a person
- You want a live picture of a run with several agents beside its chat or
  its log

## When not to use

- The order of messages between participants matters more than their
  timing: use the sequence diagram
- You want the nested spans of a single trace: use the trace timeline
- Agents are working in parallel on unrelated tasks: use the agent timeline
  lanes

## Installation

Add both crates to your application. The diagram lives in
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

Describe the rows with `TimingParticipant`, what happened on them with
`TimingSegment`, and pass both to `AgentTiming::new` with an id. All times
are seconds counted from the start of the run.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::agent_timing::{
    AgentTiming, ParticipantKind, SignalState, TimingParticipant, TimingSegment,
};

fn release_notes_run() -> impl IntoElement {
    let rows = [
        TimingParticipant::new("me", "Me").kind(ParticipantKind::Person),
        TimingParticipant::new("writer", "Writer"),
    ];
    let steps = [
        TimingSegment::new("writer", SignalState::Thinking, 0.0)
            .end(3.0)
            .label("Reading the changelog"),
        TimingSegment::new("writer", SignalState::Tool, 3.0)
            .end(7.5)
            .label("list_commits"),
    ];
    AgentTiming::new("release-notes", rows, steps).title("Draft release notes")
}
```

## Examples

### Follow a live run

Pass `now` while the run is still going. A step without an `end` keeps
growing up to the now line, and hand-offs appear as the clock passes them.
Re-render with a larger `now` each tick.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::agent_timing::{
    AgentTiming, ParticipantKind, SignalState, TimingHandoff, TimingParticipant, TimingSegment,
};

struct LiveRun {
    elapsed: f64,
}

impl Render for LiveRun {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let rows = [
            TimingParticipant::new("ops", "Operator").kind(ParticipantKind::Person),
            TimingParticipant::new("triage", "Triage"),
            TimingParticipant::new("fixer", "Fixer"),
        ];
        let steps = [
            TimingSegment::new("triage", SignalState::Thinking, 1.0)
                .end(5.0)
                .label("Reading the alert"),
            TimingSegment::new("fixer", SignalState::Tool, 6.0).label("restart_service"),
        ];
        let passes = [
            TimingHandoff::new("ops", "triage", 0.5).label("Pager fired"),
            TimingHandoff::new("triage", "fixer", 5.5).label("Restart the queue"),
        ];
        AgentTiming::new("incident-live", rows, steps)
            .title("Queue outage")
            .handoffs(passes)
            .now(self.elapsed)
            .duration(30.0)
    }
}
```

### A finished run

Leave `now` out once every step has an end. The axis then fits the length
of the run with a little room after it.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::agent_timing::{
    AgentTiming, SignalState, TimingHandoff, TimingParticipant, TimingSegment,
};

fn finished_review() -> impl IntoElement {
    let rows = [
        TimingParticipant::new("reviewer", "Reviewer"),
        TimingParticipant::new("linter", "Linter").color(rgb(0x8a3ffc)),
    ];
    let steps = [
        TimingSegment::new("reviewer", SignalState::Thinking, 0.0)
            .end(4.0)
            .label("Reading the diff"),
        TimingSegment::new("linter", SignalState::Tool, 4.5)
            .end(9.0)
            .label("run_lints"),
        TimingSegment::new("reviewer", SignalState::Thinking, 9.5)
            .end(12.0)
            .label("Writing comments"),
    ];
    let passes = [
        TimingHandoff::new("reviewer", "linter", 4.2),
        TimingHandoff::new("linter", "reviewer", 9.2).label("Two warnings"),
    ];
    AgentTiming::new("review-done", rows, steps)
        .title("Review pull request")
        .handoffs(passes)
}
```

## API Reference

### AgentTiming

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `AgentTiming::new` | `(impl Into<ElementId>, rows, segments)` | none | The id, the participants (one row each) and what each one did. |
| `title` | `impl Into<SharedString>` | `"Agent timing"` | The name of the run, shown in the bar above the rows. |
| `handoffs` | `impl IntoIterator<Item = TimingHandoff>` | none | Work passed between rows, drawn as a thin line from one row to the other. |
| `now` | `f64` | none | Seconds since the run began; draws the now line and grows open steps to it. Omit it once the run is over. |
| `duration` | `f64` | run length plus room | Seconds the time axis covers. |
| `Styled` methods | `StyleRefinement` | none | Size and place the diagram like any other element. |

## More props

The diagram's data comes from three small builders and two enums.

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `TimingParticipant::new` | `(id, name)` | none | One row, referred to by its id from steps and hand-offs. |
| `TimingParticipant::kind` | `ParticipantKind` | `Agent` | `Person` marks the row of a human; `Agent` the row of an agent. |
| `TimingParticipant::color` | `impl Into<Hsla>` | palette | The row's own color instead of the next one from the theme. |
| `TimingSegment::new` | `(who, SignalState, f64)` | none | A step on the row `who`, starting at the given second. |
| `TimingSegment::end` | `f64` | none | When the step ended. Without it the step is still running. |
| `TimingSegment::label` | `impl Into<SharedString>` | none | The tool name, the topic of the thinking or what is awaited. |
| `TimingHandoff::new` | `(from, to, f64)` | none | A hand-off between two rows at the given second. |
| `TimingHandoff::label` | `impl Into<SharedString>` | none | What was passed along. |
| `SignalState` | `Thinking`, `Tool`, `Waiting` | `Thinking` | A low step, a high step, or a dashed amber step. |

[`AgentTiming`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/agent_timing.rs

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Tab` | Focuses the diagram as a single stop |
| `Left` / `Right` | Moves to the previous or next step on the same row and shows its card |
| `Up` / `Down` | Moves to the step closest in time on the row above or below |
| `Home` / `End` | Jumps to the first or last step of the row |
| `Escape` | Hides the card |

## Accessibility

- The diagram is announced with its title and how many steps it holds, and
  each step reads out its participant, its state, its label and its timing
- A run that is waiting on a person says so in words in the bar, so the
  amber color is never the only signal
- When a step is wide enough, its label is written inside it
- The focus highlight only appears when the diagram was reached with the
  keyboard

## Motion

- A running step stretches up to the now line, finishing in a gently
  pulsing dot
- Hand-offs show up as the now line reaches them
- Everything is computed from `now`, so the picture is correct no matter
  how often you render it

## Responsive behavior

- The time axis adapts to the width: ticks land roughly every 90 pixels,
  labelled in seconds, minutes or hours as the run needs
- On a narrow diagram the names column shrinks to each participant's mark
- Colors come from the active theme, so light and dark themes work without
  extra setup

## Implementation notes

- Express `start`, `end`, `at` and `now` as seconds since the run began
- Leave `end` off while a step runs, add it once the step is over, and
  never move its start
- Keep the participant ids stable: steps and hand-offs find their row by id,
  and those naming an unknown id are skipped

## Related

- [Sequence diagram](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/sequence_diagram.rs):
  who sent what to whom, in order
- [Trace timeline](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/trace_timeline.rs):
  every call of a run as a bar on a timeline
- [Agent timeline lanes](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/agent_timeline_lanes.rs):
  one lane per agent, with tasks growing toward now
- [Handoff relay](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/handoff_relay.rs):
  a task passed from agent to agent, with what travelled at each step
