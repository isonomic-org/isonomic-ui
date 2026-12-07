# Agent state machine

`AgentStateMachine` draws a single agent as a state diagram. Each state is
a card, each transition a line labelled with what triggers it and the
number of times the run followed it, a retry inside one state is a loop, and the
state the agent is in right now glows.

## When to use

- Showing where an agent stands at this moment, together with every state
  it could reach, in the familiar shape of a state chart
- Looking back over a run: which paths it took, how often it went back and
  where it spent its time
- Runs that stop for a person, so someone can approve on the paused state
  itself

## When not to use

- A step-by-step log of each message and tool call: use a transcript or
  the trace timeline
- Several agents handing work to one another: use the agent message stream
  or the agent run tree
- How long each step took against a time axis: use the trace timeline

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

Give the diagram an id, the agent's name, its states and its transitions.
The first state in the list is where the start dot points. The diagram is
an element built on every render, so it holds no state of its own beyond
which card is open.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::agent_state_machine::{
    AgentStateMachine, MachineState, MachineTransition, StateKind,
};

fn support_agent() -> impl IntoElement {
    let states = [
        MachineState::new("read", "Reading ticket")
            .visits(5)
            .time(4_000.),
        MachineState::new("lookup", "Looking up order")
            .tools(["Orders", "Shipping"])
            .visits(6)
            .time(15_500.),
        MachineState::new("reply", "Replying")
            .visits(4)
            .time(9_000.),
        MachineState::new("closed", "Closed").kind(StateKind::Final),
    ];
    let transitions = [
        MachineTransition::new("read", "lookup", "has order number").count(5),
        MachineTransition::new("lookup", "lookup", "carrier slow").count(1),
        MachineTransition::new("lookup", "reply", "found it").count(4),
        MachineTransition::new("reply", "closed", "customer happy").count(4),
    ];
    AgentStateMachine::new("support-machine", "Helpdesk", states, transitions)
        .model("Small model")
        .current("reply")
}
```

## Examples

### Live

Keep the current state in your view and move it as your runtime reports
progress. The diagram notices the change and runs a short light along the
transition the agent just took; bump that transition's `count` at the same
time.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::agent_state_machine::{AgentStateMachine, MachineState, MachineTransition};

struct LiveRun {
    now: SharedString,
    drafts: usize,
}

impl LiveRun {
    fn moved(&mut self, to: &str, cx: &mut Context<Self>) {
        if to == "draft" {
            self.drafts += 1;
        }
        self.now = SharedString::from(to.to_string());
        cx.notify();
    }
}

impl Render for LiveRun {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let states = [
            MachineState::new("outline", "Outlining"),
            MachineState::new("draft", "Drafting"),
            MachineState::new("check", "Checking facts"),
        ];
        let transitions = [
            MachineTransition::new("outline", "draft", "outline ready").count(self.drafts),
            MachineTransition::new("draft", "check", "draft ready"),
            MachineTransition::new("check", "draft", "found an error"),
        ];
        AgentStateMachine::new("live-machine", "Writer", states, transitions)
            .current(self.now.clone())
    }
}
```

### Approve where the agent waits

Mark the states where a person has to act with `StateKind::Waiting`. When
the agent is in one of them, its card offers Approve, and Reject too once
`on_reject` is set. Both callbacks get the id of the waiting state; move
`current` on from there.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::agent_state_machine::{
    AgentStateMachine, MachineState, MachineTransition, StateKind,
};

struct Payout {
    now: SharedString,
}

impl Render for Payout {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (yes, no) = (cx.entity(), cx.entity());
        let states = [
            MachineState::new("prepare", "Preparing payout"),
            MachineState::new("confirm", "Needs sign-off")
                .kind(StateKind::Waiting)
                .description("Send 1,250 to the supplier"),
            MachineState::new("send", "Sending"),
            MachineState::new("stopped", "Cancelled").kind(StateKind::Error),
        ];
        let transitions = [
            MachineTransition::new("prepare", "confirm", "over the limit"),
            MachineTransition::new("confirm", "send", "signed off"),
            MachineTransition::new("confirm", "stopped", "refused"),
        ];
        AgentStateMachine::new("payout-machine", "Treasurer", states, transitions)
            .current(self.now.clone())
            .on_approve(move |_state, _window, cx| {
                yes.update(cx, |this, cx| {
                    this.now = "send".into();
                    cx.notify();
                })
            })
            .on_reject(move |_state, _window, cx| {
                no.update(cx, |this, cx| {
                    this.now = "stopped".into();
                    cx.notify();
                })
            })
    }
}
```

### Place the states yourself

States are laid out in columns by how far they are from the start. Pin a
state to a column and row with `at` when a line back to an earlier state
would cross a card, or to keep a long chain from shrinking the diagram.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::agent_state_machine::{
    AgentStateMachine, MachineState, MachineTransition, StateKind,
};

fn two_rows() -> impl IntoElement {
    let states = [
        MachineState::new("fetch", "Fetching").at(0, 0),
        MachineState::new("parse", "Parsing").at(1, 0),
        MachineState::new("store", "Storing").at(2, 0),
        MachineState::new("retry", "Backing off").at(1, 1),
        MachineState::new("end", "Imported")
            .kind(StateKind::Final)
            .at(3, 0),
    ];
    let transitions = [
        MachineTransition::new("fetch", "parse", "got file"),
        MachineTransition::new("fetch", "retry", "rate limited").count(2),
        MachineTransition::new("retry", "fetch", "waited"),
        MachineTransition::new("parse", "store", "rows valid"),
        MachineTransition::new("store", "end", "committed"),
    ];
    AgentStateMachine::new("import-machine", "Importer", states, transitions)
        .title("Nightly import")
}
```

## API reference

### AgentStateMachine

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `new` | `(id, agent, impl IntoIterator<Item = MachineState>, impl IntoIterator<Item = MachineTransition>)` | none | The diagram, the agent's name and its states and transitions. |
| `title` | `impl Into<SharedString>` | the agent's name | The heading; the agent's mark and name then move into the header row. |
| `model` | `impl Into<SharedString>` | none | The model the agent runs on, in the header. |
| `current` | `impl Into<SharedString>` | none | The id of the state the agent is in; it glows, and the header reads "In" and its label. |
| `on_approve` | `Fn(&SharedString, &mut Window, &mut App)` | none | Adds Approve to the card of the waiting state while the agent sits in it. |
| `on_reject` | `Fn(&SharedString, &mut Window, &mut App)` | none | Shows Reject beside Approve. |
| `on_select` | `Fn(Option<&MachineSelection>, &mut Window, &mut App)` | none | A state's or a transition's card opened, or `None` when it closed. |
| `format_time` | `Fn(f64) -> String` | `format_time` | Writes the time spent in a state, given in milliseconds: "12s", "2m 05s". |
| `Styled` methods | `StyleRefinement` | none | Size and place the diagram like any other element. |

## More props

### MachineState

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `new` | `(id, label)` | none | A state with its id and a short name. |
| `kind` | `StateKind` | `Normal` | `Waiting` turns amber and can be approved, `Error` turns red, `Final` turns green once reached. |
| `description` | `impl Into<SharedString>` | none | A sentence shown in the state's card. |
| `color` | `impl Into<Hsla>` | the theme's | The colour of the state's dot. |
| `tools` | `impl IntoIterator<Item = impl Into<SharedString>>` | none | The tools used in this state, as small tiles; past three, two tiles and "+n". |
| `time` | `f64` | none | Milliseconds spent in the state so far. |
| `visits` | `usize` | none | How often the run entered it. |
| `at` | `(usize, usize)` | laid out for you | Pins the state to a column and row. |

### MachineTransition

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `new` | `(from, to, label)` | none | A way from one state id to another, or to itself for a loop. |
| `count` | `usize` | none | The number of times the run followed it, written as "3×". |
| `detail` | `impl Into<SharedString>` | none | More words in the transition's card. |
| `id` | `impl Into<SharedString>` | made from the ends | An id of your own, reported through `MachineSelection::Transition`. |

[`AgentStateMachine`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/agent_state_machine.rs

## Accessibility

- States and counts are buttons: `Enter` or `Space` opens the card of the
  focused one and `Escape` closes it
- The arrow keys move the focus to the nearest card in that direction, and
  `Home` and `End` go to the first state or the final one
- A state is announced with its name, whether the agent is in it now, its
  number of visits and the time spent in it; a count is announced with its
  label, the two states it joins and its number
- Where the agent is now sits in a status region, so screen readers hear
  it change
- The lines and the light are drawn on a canvas and carry no meaning of
  their own; each card lists where its state leads

## Motion

- When the agent moves on, a light runs once along the transition it took
- The current state's border pulses slowly in the agent's colour, and a
  waiting state's fill breathes amber
- Hovering a state highlights the lines that touch it and dims the others

## Responsive behavior

- The diagram takes the full width it is given; extra width goes into the
  space between columns, and when width runs short that space narrows
  first and the cards shrink after
- Long state names end in an ellipsis; the full name is in the card
- Large counts are grouped with commas, "1,284×", and shortened once they
  reach ten thousand, "12K×"
- Transitions that point at missing states and repeated ids are left out
- A line returning to an earlier state is routed above the cards when that
  space is free and below them otherwise; pin states with `at` where lines
  would cross
- Colors come from the active theme, so light and dark themes work without
  extra setup

## Implementation notes

- Name states in a few words and label each transition with its cause,
  such as "needs data" or "tool result"
- Put the starting state first in the list
- Work out the counts and visits from your event log, pass them in, and
  update `current` whenever the agent moves
- Use `StateKind::Waiting` for each state that needs someone's decision,
  and wire `on_approve`

## Related

- [Agent run tree](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/agent_run_tree.rs):
  the lead agent and the helpers it started, with status, cost and time
- [Trace timeline](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/trace_timeline.rs):
  every call of a run as a bar on a time axis
- [Agent message stream](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/agent_message_stream.rs):
  the messages the agents of a run exchange
