# Agent console screen

An operator's view of a team of agents at work. One tab holds the fleet
beside the selected run's trace and its tool calls, another lists the
files every agent read and wrote, and a third shows what the run has used
next to its event log. The screen is not a single type: it is assembled
from components of `isonomic-ui-extra`, and this page shows how.

## Installation

Add both crates to your application. Every part of the console comes from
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

Keep the stateful parts, the fleet, the file finder and the event log, as
entities in your own view, and build the stateless ones, the trace and the
usage meter, on every render from the data your runtime reports. A tab bar
in the header switches between the three areas.

```rust
use std::time::Duration;

use isonomic_ui::component::tab::{Tab, TabBar};
use isonomic_ui::component::{ActiveTheme as _, h_flex, v_flex};
use isonomic_ui::*;
use isonomic_ui_extra::agent_finder::{AgentFinder, FinderAgent, FinderStatus};
use isonomic_ui_extra::agent_fleet::{AgentFleet, FleetAgent, FleetEvent, FleetStatus};
use isonomic_ui_extra::event_log_brush::{EventLogBrush, LogEvent, LogLevel};
use isonomic_ui_extra::trace_timeline::{TraceSpan, TraceTimeline};
use isonomic_ui_extra::usage_meter::{UsageMeter, UsagePart};

struct Console {
    tab: usize,
    fleet: Entity<AgentFleet>,
    files: Entity<AgentFinder>,
    log: Entity<EventLogBrush>,
    picked_span: Option<SharedString>,
    _fleet_events: Subscription,
}

impl Console {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let agents = vec![
            FleetAgent::new("intake", "Intake", "Sort this morning's support mail")
                .status(FleetStatus::Running)
                .cost(0.18)
                .took(Duration::from_secs(320)),
            FleetAgent::new("billing", "Billing", "Reconcile last month's invoices")
                .status(FleetStatus::Waiting)
                .ask("Refund the two duplicate charges?"),
        ];
        let fleet = cx.new(|cx| AgentFleet::new(agents, cx).title("Agents"));
        let fleet_events = cx.subscribe(&fleet, |_this: &mut Self, _, event, _cx| {
            if let FleetEvent::Answer(id, answer) = event {
                println!("{id}: {answer:?}");
            }
        });
        let files = cx.new(|cx| {
            let agent = FinderAgent::new("intake", "Intake").status(FinderStatus::Running);
            AgentFinder::new("Morning run", vec![agent], cx)
        });
        let log = cx.new(|cx| {
            let events = vec![
                LogEvent::new("start", 0.5, LogLevel::Info, "run", "Run started"),
                LogEvent::new(
                    "slow",
                    12.0,
                    LogLevel::Warning,
                    "mail",
                    "Mailbox answered slowly",
                ),
            ];
            EventLogBrush::new("console-log", "Run log", events, window, cx)
        });
        Self {
            tab: 0,
            fleet,
            files,
            log,
            picked_span: None,
            _fleet_events: fleet_events,
        }
    }

    fn trace(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let spans = vec![
            TraceSpan::new("read", "mail.read_inbox", 0, 4_200).usage(3_100, 200),
            TraceSpan::new("sort", "Sort by topic", 4_300, 0).running(),
        ];
        let view = cx.entity();
        TraceTimeline::new("console-trace", spans, 9_000)
            .selected(self.picked_span.clone())
            .on_select(move |id, _window, cx| {
                view.update(cx, |this, cx| {
                    this.picked_span = Some(id.clone());
                    cx.notify();
                })
            })
    }
}

impl Render for Console {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = match self.tab {
            0 => h_flex()
                .size_full()
                .items_start()
                .child(div().w(px(320.)).p_4().child(self.fleet.clone()))
                .child(div().flex_1().min_w_0().p_4().child(self.trace(cx)))
                .into_any_element(),
            1 => div().p_4().child(self.files.clone()).into_any_element(),
            _ => v_flex()
                .gap_4()
                .p_4()
                .child(
                    UsageMeter::new("console-usage", 20.)
                        .title("Support agents")
                        .unit("M tokens")
                        .part(UsagePart::new("Intake", 6.2))
                        .part(UsagePart::new("Billing", 2.9)),
                )
                .child(self.log.clone())
                .into_any_element(),
        };
        let header = h_flex()
            .h(px(48.))
            .px_4()
            .border_b_1()
            .border_color(cx.theme().border)
            .child(div().flex_1().child("Agents"))
            .child(
                TabBar::new("console-tabs")
                    .underline()
                    .selected_index(self.tab)
                    .on_click(cx.listener(|this, ix: &usize, _, cx| {
                        this.tab = *ix;
                        cx.notify();
                    }))
                    .children(["Agents", "Files", "Usage"].map(|label| Tab::new().label(label))),
            );
        v_flex().size_full().child(header).child(body)
    }
}
```

## Props

The parts of the console and what each one takes from your runtime.

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `AgentFleet::new` | `(Vec<FleetAgent>, &mut Context<AgentFleet>)` | none | The agents and their helpers as a tree, each with status, cost and time. |
| `AgentFleet::set_agents` | `(Vec<FleetAgent>, cx)` | none | Replaces the fleet when your runtime reports a change. |
| `FleetEvent::Open` | `Option<SharedString>` | none | Emitted when an agent's tree opens; load that agent's trace from here. |
| `FleetEvent::Answer` | `(SharedString, FleetAnswer)` | none | Emitted when someone approves, rejects, retries or dismisses a helper. |
| `TraceTimeline::new` | `(id, Vec<TraceSpan>, now_ms)` | none | The selected run's spans on a time axis. |
| `TraceTimeline::on_select` / `on_toggle` | `Fn(&SharedString, &mut Window, &mut App)` | none | A span was picked, or a span's children were shown or hidden. |
| `ToolFanoutGraph::new` | `(id, title, root)` | none | Optional: how many calls went to each tool, with their errors. |
| `AgentFinder::new` | `(title, Vec<FinderAgent>, cx)` | none | Every agent as a folder holding the files it produced. |
| `UsageMeter::new` | `(id, allowance)` | none | What the plan allows, split into parts, with a daily chart and limits. |
| `ContextUsageGrid::new` | `(id, window_tokens)` | none | Optional: what fills one agent's context window. |
| `EventLogBrush::new` | `(id, title, Vec<LogEvent>, &mut Window, cx)` | none | The run's events on a strip you can brush to narrow the list. |
| `TabBar::on_click` | `Fn(&usize, &mut Window, &mut App)` | none | Switches between the console's areas. |

Hold the data for the whole console in one struct of your own and hand
each part its slice:

```rust
use isonomic_ui::*;
use isonomic_ui_extra::agent_finder::FinderAgent;
use isonomic_ui_extra::agent_fleet::FleetAgent;
use isonomic_ui_extra::event_log_brush::LogEvent;
use isonomic_ui_extra::trace_timeline::TraceSpan;
use isonomic_ui_extra::usage_meter::{UsageLimit, UsagePart};

struct ConsoleData {
    title: SharedString,
    environment: Option<SharedString>,
    agents: Vec<FleetAgent>,
    selected_run: SharedString,
    spans: Vec<TraceSpan>,
    elapsed_ms: u32,
    files: Vec<FinderAgent>,
    allowance: f64,
    usage: Vec<UsagePart>,
    limits: Vec<UsageLimit>,
    events: Vec<LogEvent>,
}
```

The console takes all the room it is given, so set a height on the
container to let each area scroll by itself. Every color follows the
active theme.
