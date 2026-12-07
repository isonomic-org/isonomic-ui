# Run steering panel

Correct an agent while it is still working. A note typed into the field
waits in a queue for the next step and moves under that step when the agent
reaches it; a note sent with Ctrl or Cmd and Enter goes to the running step
straight away. Each note stays with the step it changed.

## When to use

- An agent runs for a while and someone spots a thing it should do
  differently, without wanting to stop it
- Long runs where a correction at the next step costs less than starting
  over
- Leaving a trail that ties every correction to the step it affected,
  for anyone reading the run later

## When not to use

- Reviewing a plan before the run begins: use
  [`PlanEditor`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/plan_editor.rs)
- Watching many background runs at once: use
  [`TaskInboxBoard`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/task_inbox_board.rs)
- Asking permission once, ahead of one action: use
  [`ApprovalCard`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/approval_card.rs)

## Installation

Add the kit and its extra components to your application. The panel lives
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

The panel is a view. Create it with `cx.new`, give it the run's title, the
agent and the steps, and subscribe to its events. As your agent moves on,
call `start_step`: the step before is marked done and every queued note
moves under the new one. Call `finish` at the end.

```rust
use std::time::Duration;

use isonomic_ui::*;
use isonomic_ui_extra::run_steering_panel::{RunSteeringEvent, RunSteeringPanel, SteerStep};

struct Migration {
    panel: Entity<RunSteeringPanel>,
    _events: Subscription,
}

impl Migration {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let panel = cx.new(|cx| {
            RunSteeringPanel::new(window, cx)
                .title("Move the wiki to the new space")
                .agent("Docs agent")
                .started_ago(Duration::from_secs(40))
                .step(SteerStep::new("list", "List every page").done(Duration::from_secs(6)))
                .step(SteerStep::new("copy", "Copy pages over").active_for(Duration::from_secs(9)))
                .step(SteerStep::new("links", "Rewrite internal links"))
        });
        let events = cx.subscribe(&panel, |_, _, event, _| match event {
            RunSteeringEvent::Queued(note) => println!("for the next step: {}", note.text()),
            RunSteeringEvent::Interrupt(note) => println!("tell the agent now: {}", note.text()),
            RunSteeringEvent::PickedUp { step, notes } => {
                println!("{step} starts with {} notes", notes.len())
            }
            RunSteeringEvent::Removed(id) => println!("drop note {id}"),
            RunSteeringEvent::Pause | RunSteeringEvent::Resume => println!("pause toggled"),
        });
        Self {
            panel,
            _events: events,
        }
    }

    fn agent_moved_on(&mut self, step: &str, cx: &mut Context<Self>) {
        self.panel
            .update(cx, |panel, cx| panel.start_step(step, cx));
    }
}

impl Render for Migration {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.panel.clone()
    }
}
```

## Examples

### Apply a note right away

When a note must reach the agent now, the panel already shows it under the
running step and sends `Interrupt`. Pass it to your agent from there. A
queued note's Now button does the same.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::run_steering_panel::{RunSteeringEvent, RunSteeringPanel};

fn forward_now(cx: &mut Context<RunSteeringPanel>) -> Subscription {
    cx.subscribe_self(|_, event, _| {
        if let RunSteeringEvent::Interrupt(note) = event {
            println!("inject into the current step: {}", note.text());
        }
    })
}
```

### A note that changes the step

Start the panel with a note already waiting, and read the notes each step
took in with `steps` and `notes`; `timing` says whether a note was queued,
taken in at the step's start or applied at once.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::run_steering_panel::{NoteTiming, RunSteeringPanel, SteerNote, SteerStep};

fn with_waiting_note(window: &mut Window, cx: &mut App) -> Entity<RunSteeringPanel> {
    cx.new(|cx| {
        RunSteeringPanel::new(window, cx)
            .title("Tidy the customer list")
            .step(SteerStep::new("dedupe", "Merge duplicate contacts"))
            .step(SteerStep::new("tags", "Tag contacts by region"))
            .queued(SteerNote::new("eu", "Treat Switzerland as part of Europe"))
    })
}

fn changed_steps(panel: &Entity<RunSteeringPanel>, cx: &App) -> Vec<SharedString> {
    panel
        .read(cx)
        .steps()
        .iter()
        .filter(|step| {
            step.notes()
                .iter()
                .any(|note| note.timing() != NoteTiming::Queued)
        })
        .map(|step| step.id().clone())
        .collect()
}
```

## API reference

### RunSteeringPanel

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `RunSteeringPanel::new` | `(&mut Window, &mut Context<Self>)` | running, no steps | A panel whose clock starts now. |
| `title` | `impl Into<SharedString>` | none | What the agent is working on, as the heading. |
| `agent` | `impl Into<SharedString>` | none | The agent or model, under the title. |
| `step` | `SteerStep` | none | Adds a step to the plan. |
| `queued` | `SteerNote` | none | Starts with a note already waiting. |
| `started_ago` | `Duration` | now | When the run began, for the header clock. |
| `pausable` | `bool` | `true` | `false` hides the Pause and Resume button. |
| `steps` / `queue` | getters | none | The steps with their notes, and the notes still waiting. |
| `start_step` | `&str` | none | Starts a step; the last one is done and queued notes move under the new one. |
| `finish` | none | none | Ends the run and closes the field. |
| `set_state` | `RunState` | `Running` | `Running`, `Paused` or `Done`; the clock holds while paused. |
| `SteerStep::new` | `(id, title)` | pending | A step of the plan. |
| `SteerStep::done` / `active_for` | `Duration` | none | Finished with how long it took, or going for this long already. |
| `SteerNote::new` | `(id, text)` | queued | A note for the agent. |
| `RunSteeringEvent` | `Queued`, `Interrupt`, `Removed`, `PickedUp`, `Pause`, `Resume` | none | What people asked of the run. |

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Enter` | Queues the note for the next step |
| `Ctrl` or `Cmd` with `Enter` | Applies the note to the running step right away |
| `Escape` | Clears the field |
| `Tab` | Moves to Pause, each queued note's Now and Remove, and the send button |

## Accessibility

- The steps are a list named "Steps", each item describing its step and
  status; the run's state is a status line
- Queued notes are list items read as "Waiting for the next step" and the
  note
- The field is named "Note for the agent"
- Icon buttons have names: Pause, Resume, "Remove" and the note, and Queue
  for the next step

## Motion

- The running step shows a spinner and its clock ticks; finished steps show
  a check and how long they took
- The card grows and shrinks with its content as the queue fills and
  empties

## Responsive behavior

- The panel fills its container up to 460 pixels
- Colours come from the active theme, so light and dark follow the app

## Implementation notes

- The panel runs nothing itself: it shows the steps and the queue and
  reports what people asked for through its events
- Call `start_step` when your agent moves on; the panel moves the waiting
  notes under that step and sends `PickedUp` with them
- Give each step an id that stays the same, and pass `active_for` when a
  step was already going, so its clock is right

## Related

- [`RunSteeringPanel`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/run_steering_panel.rs):
  the source of this component
- [`PlanEditor`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/plan_editor.rs):
  review and edit the steps before a run
- [`TaskInboxBoard`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/task_inbox_board.rs):
  background runs in one list
- [`ToolCallCard`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/tool_call_card.rs):
  one tool call, folded open to its input and result

## Guides

- Agent dashboards: show what runs, who started it, what waits for a
  person and what it cost, with steering beside the run that is live.
- Keeping people in charge: approvals before an action, autonomy levels,
  and steering during the run each give people a say at a different moment.
