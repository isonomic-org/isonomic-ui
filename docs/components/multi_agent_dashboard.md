# Multi-agent dashboard

All the assistants working for you at once, shown either as a grid of
live tiles under a strip of totals, or as a compact dock of pills that
opens into the one you pick. Each tile carries the assistant's task, how
far along it is, what it has spent and when it last reported, with
buttons to pause, resume, stop or open it.

## Installation

The dashboard lives in the `isonomic-ui-extra` crate, next to the kit.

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

Hand the dashboard your assistants and connect its callbacks to whatever
runs them. It changes nothing by itself: the filter, the expanded pill and
every action come back to your view, which updates its data and renders
again.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::multi_agent_dashboard::{
    FleetAction, FleetAgent, FleetLayout, FleetState, MultiAgentDashboard,
};

struct Crew {
    agents: Vec<FleetAgent>,
    filter: Option<FleetState>,
    open: Option<SharedString>,
    docked: bool,
}

impl Crew {
    fn sample() -> Vec<FleetAgent> {
        vec![
            FleetAgent::new("tests", "Test fixer", "Make the flaky upload test pass")
                .progress(0.4)
                .usage(18, 52, "8s ago")
                .live("Running the upload suite again")
                .step("2m ago", "Found a race in the retry timer"),
            FleetAgent::new("notes", "Release writer", "Draft the notes for 5.1")
                .state(FleetState::Waiting)
                .progress(0.8)
                .usage(9, 21, "1m ago"),
            FleetAgent::new("deps", "Dependency bot", "Bump the image libraries")
                .state(FleetState::Done)
                .usage(31, 140, "12m ago"),
        ]
    }

    fn act(&mut self, id: &SharedString, action: FleetAction) {
        let Some(agent) = self.agents.iter_mut().find(|agent| &agent.id == id) else {
            return;
        };
        match action {
            FleetAction::Pause => agent.state = FleetState::Paused,
            FleetAction::Resume => agent.state = FleetState::Working,
            FleetAction::Stop => agent.state = FleetState::Failed,
            FleetAction::Open => self.open = Some(id.clone()),
        }
    }
}

impl Render for Crew {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let layout = if self.docked {
            FleetLayout::Dock
        } else {
            FleetLayout::Grid
        };
        let (on_filter, on_expand, on_action) = (cx.entity(), cx.entity(), cx.entity());
        MultiAgentDashboard::new("crew", self.agents.clone())
            .title("Background work")
            .layout(layout)
            .budget(500)
            .filter(self.filter)
            .expanded(self.open.clone())
            .on_filter(move |state, _window, cx| {
                on_filter.update(cx, |this, cx| {
                    this.filter = state;
                    cx.notify();
                })
            })
            .on_expand(move |id, _window, cx| {
                let id = id.cloned();
                on_expand.update(cx, |this, cx| {
                    this.open = id;
                    cx.notify();
                })
            })
            .on_action(move |id, action, _window, cx| {
                on_action.update(cx, |this, cx| {
                    this.act(id, action);
                    cx.notify();
                })
            })
    }
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `MultiAgentDashboard::new` | `(impl Into<ElementId>, Vec<FleetAgent>)` | none | The assistants to show, in your order. A tile fills from the bottom as its progress grows. |
| `layout` | `FleetLayout` | `Grid` | `Grid` gives every assistant a live tile; `Dock` is one row of pills that opens into the chosen assistant. |
| `on_action` | `Fn(&SharedString, FleetAction, &mut Window, &mut App)` | none | Runs with the assistant's id when Pause, Resume, Stop or Open is pressed on a tile or in the dock panel. Change the assistant's state yourself. |
| `expanded` | `Option<SharedString>` | `None` | Which assistant the dock shows opened; `None` folds the panel away. |
| `on_expand` | `Fn(Option<&SharedString>, &mut Window, &mut App)` | none | Runs when a pill is pressed or the panel is folded, with the id to open or `None`. |
| `filter` | `Option<FleetState>` | `None` | Shows only the assistants in one state; `None` shows them all. |
| `on_filter` | `Fn(Option<FleetState>, &mut Window, &mut App)` | none | Runs when a state chip in the totals strip is pressed. |
| `title` | `impl Into<SharedString>` | `"Assistants"` | The heading over the grid. |
| `budget` | `u32` (cents) | none | Compares the total spend with a budget in the totals strip. |
| `Styled` methods | `StyleRefinement` | | Size and spacing of the dashboard's root. |

Which buttons a tile offers depends on its state, and `actions_for` gives
the same list: Pause, Stop and Open while working or waiting; Resume, Stop
and Open when paused; Resume and Open after a failure; Open when done.

Each assistant is a `FleetAgent`:

```rust
use isonomic_ui::*;
use isonomic_ui_extra::multi_agent_dashboard::{FleetAgent, FleetState};

fn describe(agent: &FleetAgent) -> String {
    let FleetAgent {
        id: _,       // identifies the assistant in callbacks
        name,        // shown on the tile and the pill
        task,        // what it is doing, in a sentence
        state,       // Working, Waiting, Paused, Failed or Done
        progress,    // Some(0.0..=1.0) when known
        steps,       // steps taken so far
        spent_cents, // what it has spent
        last_seen,   // when it last reported, as written
        live,        // the line it is on right now
        activity: _, // recent steps, oldest first, shown when opened
    } = agent;
    let at = progress
        .map(|p| format!("{:.0}%", p * 100.))
        .unwrap_or_default();
    let now = live.clone().unwrap_or_else(|| SharedString::from(""));
    let working = *state == FleetState::Working;
    format!("{name}: {task} {at} {steps} steps {spent_cents}c {last_seen} {now} {working}")
}
```

`count_in(&agents, state)` counts assistants in a state, and
`dollars(cents)` writes a spend the way the dashboard does.
