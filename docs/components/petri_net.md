# Petri net

Agents that work side by side and wait on one another, drawn as a Petri
net. Places hold tokens, a step fires only once every one of its inputs
holds a token, and a step done by a person waits until they approve it.

## When to use

- Parallel agents that depend on each other: which of them can start, what
  each step needs and where a run has stalled
- Explaining why a step has not run yet: its card shows how many of its
  inputs are filled, and it goes off only once each one is
- Runs that include a human: their step stays amber until it is approved

## When not to use

- Who handles which step, lane by lane and in order: use
  [`HandoffSwimlanes`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/handoff_swimlanes.rs)
- The states and transitions of a single agent: use
  [`AgentStateMachine`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/agent_state_machine.rs)
- Steps laid out on a time axis with their duration: use
  [`TraceTimeline`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/trace_timeline.rs)
  or
  [`AgentTiming`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/agent_timing.rs)

## Installation

Add the kit and its extra components to your application. The net lives in
the `isonomic-ui-extra` crate.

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

The net is an entity: it keeps the tokens and a timer that moves them. Make
it once with its places and steps, position each by column and row, then
render the entity as a child. `run` gives the order in which steps go off
unattended; a group passed as an array goes off at the same moment.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::petri_net::{PetriNet, PetriPlace, PetriTransition, PlaceKind, RunStep};

struct Pipeline {
    net: Entity<PetriNet>,
}

impl Pipeline {
    fn new(cx: &mut Context<Self>) -> Self {
        let net = cx.new(|cx| {
            PetriNet::new(
                "import-run",
                "Nightly import",
                vec![
                    PetriPlace::new("files", "Files waiting", 0., 0.).tokens(1),
                    PetriPlace::new("rates", "Rates waiting", 0., 1.).tokens(1),
                    PetriPlace::new("parsed", "Parsed", 2., 0.),
                    PetriPlace::new("priced", "Priced", 2., 1.),
                    PetriPlace::new("report", "Report", 4., 0.5).kind(PlaceKind::End),
                ],
                vec![
                    PetriTransition::new("parse", "Parse files", 1., 0.)
                        .inputs(["files"])
                        .outputs(["parsed"])
                        .agent("Parser", None),
                    PetriTransition::new("price", "Fetch rates", 1., 1.)
                        .inputs(["rates"])
                        .outputs(["priced"])
                        .agent("Pricer", None),
                    PetriTransition::new("merge", "Merge", 3., 0.5)
                        .inputs(["parsed", "priced"])
                        .outputs(["report"])
                        .agent("Reporter", None),
                ],
                cx,
            )
            .run([RunStep::from(["parse", "price"]), "merge".into()])
        });
        Self { net }
    }
}

impl Render for Pipeline {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().w_full().child(self.net.clone())
    }
}
```

## Examples

### A person in the loop

`person` makes a step wait for someone's approval. Its card shows their
initial on a pulsing tile until they press Approve in the step's card; a
step fired from `run` goes ahead by itself after a pause, as if they had
decided.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::petri_net::{PetriNet, PetriPlace, PetriTransition, PlaceKind};

struct Signoff {
    net: Entity<PetriNet>,
}

impl Signoff {
    fn new(cx: &mut Context<Self>) -> Self {
        let net = cx.new(|cx| {
            PetriNet::new(
                "contract-signoff",
                "Contract review",
                vec![
                    PetriPlace::new("draft", "Draft", 0., 0.).tokens(1),
                    PetriPlace::new("marked", "Marked up", 2., 0.),
                    PetriPlace::new("signed", "Signed", 4., 0.).kind(PlaceKind::End),
                ],
                vec![
                    PetriTransition::new("redline", "Redline", 1., 0.)
                        .inputs(["draft"])
                        .outputs(["marked"])
                        .agent("Legal agent", Some(hsla(0.47, 0.6, 0.45, 1.))),
                    PetriTransition::new("sign", "Sign off", 3., 0.)
                        .inputs(["marked"])
                        .outputs(["signed"])
                        .person("Priya"),
                ],
                cx,
            )
            .run(["redline", "sign"])
            .looping(false)
        });
        Self { net }
    }
}

impl Render for Signoff {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        self.net.clone()
    }
}
```

### Firing by hand

Without `run`, nothing moves until someone opens a step's card and presses
Fire. The net emits `Fired` with the step's id each time one goes off, and
`fire`, `approve`, `reset` and `set_paused` drive it from your own code.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::petri_net::{Fired, PetriNet, PetriPlace, PetriTransition, PlaceKind};

struct Workshop {
    net: Entity<PetriNet>,
    log: Vec<SharedString>,
    _fired: Subscription,
}

impl Workshop {
    fn new(cx: &mut Context<Self>) -> Self {
        let net = cx.new(|cx| {
            PetriNet::new(
                "workshop",
                "Translate and proof",
                vec![
                    PetriPlace::new("source", "Source text", 0., 0.).tokens(3),
                    PetriPlace::new("translated", "Translated", 2., 0.),
                    PetriPlace::new("proofed", "Proofed", 4., 0.).kind(PlaceKind::End),
                ],
                vec![
                    PetriTransition::new("translate", "Translate", 1., 0.)
                        .inputs(["source"])
                        .outputs(["translated"])
                        .agent("Translator", None),
                    PetriTransition::new("proof", "Proofread", 3., 0.)
                        .inputs(["translated"])
                        .outputs(["proofed"])
                        .agent("Proofreader", None),
                ],
                cx,
            )
        });
        let fired = cx.subscribe(&net, |this, _net, event: &Fired, cx| {
            this.log.push(event.0.clone());
            cx.notify();
        });
        Self {
            net,
            log: Vec::new(),
            _fired: fired,
        }
    }

    fn start_over(&mut self, cx: &mut Context<Self>) {
        self.log.clear();
        self.net.update(cx, |net, cx| net.reset(cx));
    }
}

impl Render for Workshop {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(self.net.clone())
            .child(format!("{} steps fired", self.log.len()))
    }
}
```

## API reference

### PetriNet

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `PetriNet::new` | `(impl Into<ElementId>, impl Into<SharedString>, Vec<PetriPlace>, Vec<PetriTransition>, &mut Context<PetriNet>)` | none | The id, the run's name shown in the header, the places and the steps. |
| `run` | `impl IntoIterator<Item = impl Into<RunStep>>` | none | Steps that go off unattended, one after another; an array of ids goes off as a group. Each one holds until its inputs are filled. Adds Pause and Reset to the header. Unknown ids are left out. |
| `looping` | `bool` | `true` | Starts the run over once it is done. |
| `pace` | `Duration` | 650 ms | How long a step takes to take and give its tokens; its agent works twice as long. |
| `fire` | `(usize, &mut Context<PetriNet>)` | none | Fires the step at this index now, if it can. |
| `approve` | `&mut Context<PetriNet>` | none | Approves the person's step that is waiting. |
| `reset` | `&mut Context<PetriNet>` | none | Puts every token back where it started. |
| `set_paused` | `(bool, &mut Context<PetriNet>)` | `false` | Pauses or resumes the run. |
| `Fired` | event | none | Emitted with the step's id whenever a step fires. |

### PetriPlace

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `PetriPlace::new` | `(id, label, col: f32, row: f32)` | none | A circle that holds tokens; halves of a column or row are allowed. |
| `tokens` | `u32` | `0` | The tokens it starts with, drawn as small dots, or a number above five. |
| `kind` | `PlaceKind` | `Normal` | `PlaceKind::End` shows a check once a token arrives. |

## More props

### PetriTransition

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `PetriTransition::new` | `(id, label, col: f32, row: f32)` | none | A step, drawn as a card with its doer, its name, a ring for how many inputs are ready and its state. |
| `inputs` | `impl IntoIterator<Item = impl Into<SharedString>>` | none | The places it takes a token from; it fires when each holds one. |
| `outputs` | `impl IntoIterator<Item = impl Into<SharedString>>` | none | The places it puts a token into. |
| `agent` | `(impl Into<SharedString>, Option<Hsla>)` | none | An agent does it: its mark on a tile tinted with the colour, or the next theme colour when `None`. |
| `person` | `impl Into<SharedString>` | none | A person does it, and the step waits for their approval. |

The module also exports the rules the net uses, so other views can agree
with it: `arcs`, `enabled`, `ready` and `all_enabled`, along with the
`StepState` words shown in each card.

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Tab` | Visits the Pause and Reset buttons first, then the steps one by one |
| `Enter` or `Space` | Shows the step's details, its inputs and outputs, plus a Fire or Approve button once it is ready |
| `Escape` | Closes the open card |

## Accessibility

- Each step is a button that announces its name, its doer and its current
  state, such as "Waiting for approval" or "Working"
- Places announce their label together with their token count
- A hidden status region reports the busy step, the person being waited
  on and the last step to go off
- The focus ring shows only when moving with the keyboard

## Motion

- While a step is busy, a light travels along its input arcs again and
  again, its card's agent mark twinkles, and the light then carries on down
  the outgoing arcs while a token lands in every following place
- While a human decides, their tile glows amber in a slow pulse, and the
  foot of the card names the state
- With reduced motion on, nothing travels or pulses: tokens just move from
  place to place

## Responsive behavior

- The net is drawn at its own size inside the card; when the card is
  narrower, the net scrolls sideways
- Colours come from the active theme and follow it between light and dark

## Notes

- Lay the net out from left to right: places and steps take turns by
  column, and rows keep parallel work apart
- Set a joining step halfway between the branches it merges, for example
  at row 0.5 when they sit on rows 0 and 1, which lets the arcs join neatly
- Hand each agent its own colour, or let the net use the theme's: each
  tile takes a light tint of its colour, so parallel lanes stay easy to tell
  apart

## Related

- [`HandoffSwimlanes`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/handoff_swimlanes.rs):
  who does what in a run, a lane each, with handoffs between them
- [`AgentStateMachine`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/agent_state_machine.rs):
  one agent as a state diagram, with a count on every transition
- [`DecisionTable`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/decision_table.rs):
  an agent deciding by a table of rules checked row by row
- [`TaskCellGrid`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/task_cell_grid.rs):
  one large job split across many workers, a cell per task
