# Agent workbench

One agent working on one request, laid out as a small map. The person who
asked sits on the left with their message, the agent in the middle with a
work area of its latest steps, the files it was handed on the right, and
the tools it may call as cards in a row below. Soft connectors join them,
and a light runs along whichever connector the running step uses.

## When to use

- Following a single agent through a single request: the person behind
  it, the material it reads, the tools it reaches for and its current step
- An assistant that acts across someone's mail, calendar and files, where
  that person should see exactly what it touches
- A live panel beside a conversation, or a still view of how an agent is
  set up

## When not to use

- Many agents passing work between them: use a view built for a team of
  agents, such as
  [`AgentHierarchyCards`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/agent_hierarchy_cards.rs)
  or [`AgentRunTree`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/agent_run_tree.rs)
- Every tool call with its full input and output: use
  [`ToolCallCard`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/tool_call_card.rs)
- What an agent remembers: use
  [`MemoryManagerPanel`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/memory_manager_panel.rs)

## Installation

Add the kit and its extra components to your application. The workbench
lives in the `isonomic-ui-extra` crate.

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

The workbench is a view: create it with `cx.new` from the person who asked
and the agent, then give it tools, files and steps. Keep the entity, and
render it as a child wherever it belongs.

```rust
use isonomic_ui::assets::IconName as AssetIcon;
use isonomic_ui::*;
use isonomic_ui_extra::agent_workbench::{
    AgentWorkbench, StepAt, WorkbenchAgent, WorkbenchFile, WorkbenchStep, WorkbenchTool,
    WorkbenchUser,
};

struct SupportDesk {
    bench: Entity<AgentWorkbench>,
}

impl SupportDesk {
    fn new(cx: &mut App) -> Entity<Self> {
        cx.new(|cx| {
            let bench = cx.new(|cx| {
                AgentWorkbench::new(
                    WorkbenchUser::new("Lucia Moreno", "Refund order 8812 and tell the customer."),
                    WorkbenchAgent::new("desk-agent", "Support agent").subtitle("Billing queue"),
                    cx,
                )
                .title("Support agent at work")
                .tools(vec![
                    WorkbenchTool::new("tickets", "Tickets", AssetIcon::Ticket)
                        .scope("Read & reply · billing queue"),
                    WorkbenchTool::new("mail", "Mail", AssetIcon::Email)
                        .scope("Send · support inbox"),
                ])
                .files(vec![
                    WorkbenchFile::new("policy", "refund-policy.pdf").meta("2 pages"),
                ])
                .steps(vec![
                    WorkbenchStep::new("policy", "Checking the refund policy").at(StepAt::Files),
                    WorkbenchStep::new("ticket", "Opening order 8812")
                        .tool("tickets")
                        .running(true),
                ])
            });
            Self { bench }
        })
    }
}

impl Render for SupportDesk {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().max_w(px(960.)).child(self.bench.clone())
    }
}
```

## Examples

### Play a run

Feed the workbench new steps as your agent reports them. Mark only the
latest step as running; `set_reading` lights up the file being read and
`None` clears it.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::agent_workbench::{AgentWorkbench, StepAt, WorkbenchStep};

fn advance(bench: &Entity<AgentWorkbench>, cx: &mut App) {
    bench.update(cx, |bench, cx| {
        bench.set_reading(Some("policy".into()), cx);
        bench.set_steps(
            vec![
                WorkbenchStep::new("policy", "Reading the refund policy")
                    .at(StepAt::Files)
                    .running(true),
            ],
            cx,
        );
    });
}
```

### Info cards

The agent, every tool and every file opens an info card below itself. Give
each of them a few `detail` lines, a short label and a short value each.

```rust
use isonomic_ui::assets::IconName as AssetIcon;
use isonomic_ui_extra::agent_workbench::{WorkbenchAgent, WorkbenchFile, WorkbenchTool};

fn with_details() -> (WorkbenchAgent, WorkbenchTool, WorkbenchFile) {
    let agent = WorkbenchAgent::new("planner", "Planner")
        .detail("Model", "Fast")
        .detail("Asks before", "Spending money");
    let tool = WorkbenchTool::new("sheets", "Budget sheet", AssetIcon::Table)
        .detail("Sheet", "Q4 budget")
        .detail("May", "Read only");
    let file = WorkbenchFile::new("brief", "offsite-brief.docx").detail("Added", "Monday");
    (agent, tool, file)
}
```

The workbench emits `WorkbenchEvent::Open` when a card opens, and with
`None` when it closes, so a surrounding view can follow along:

```rust
use isonomic_ui::*;
use isonomic_ui_extra::agent_workbench::{AgentWorkbench, WorkbenchEvent};

struct Inspector {
    bench: Entity<AgentWorkbench>,
    open: Option<String>,
    _watch: Subscription,
}

impl Inspector {
    fn new(bench: Entity<AgentWorkbench>, cx: &mut Context<Self>) -> Self {
        let watch = cx.subscribe(&bench, |this: &mut Self, _, event: &WorkbenchEvent, cx| {
            let WorkbenchEvent::Open(target) = event;
            this.open = target.as_ref().map(|target| format!("{target:?}"));
            cx.notify();
        });
        Self {
            bench,
            open: None,
            _watch: watch,
        }
    }
}
```

### Finish

When the run is over, call `set_done(true)`. The status reads Done and
nothing is marked as running any more.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::agent_workbench::AgentWorkbench;

fn finish(bench: &Entity<AgentWorkbench>, cx: &mut App) {
    bench.update(cx, |bench, cx| {
        bench.set_reading(None, cx);
        bench.set_done(true, cx);
    });
}
```

### What a tool did

After a tool has done its part, replace the tools with one whose `last`
says what it did and when. Its card shows that line until the next call.

```rust
use isonomic_ui::assets::IconName as AssetIcon;
use isonomic_ui::*;
use isonomic_ui_extra::agent_workbench::{AgentWorkbench, WorkbenchTool};

fn report_mail(bench: &Entity<AgentWorkbench>, cx: &mut App) {
    let mail = WorkbenchTool::new("mail", "Mail", AssetIcon::Email)
        .scope("Send · support inbox")
        .last("Emailed the refund receipt", "Just now");
    bench.update(cx, |bench, cx| bench.set_tools(vec![mail], cx));
}
```

## API reference

### AgentWorkbench

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `AgentWorkbench::new` | `(WorkbenchUser, WorkbenchAgent, &mut Context<Self>)` | none | The person who asked, with their message, and the agent in the middle, whose pixel mark comes from its id. |
| `title` | `impl Into<SharedString>` | none | The section's accessible name. |
| `tools` / `set_tools` | `Vec<WorkbenchTool>` | empty | The tool cards below; up to four show, and the last spot then sums up the rest. |
| `files` | `Vec<WorkbenchFile>` | empty | What it was given, listed on the right; up to four, then a count of the rest. |
| `steps` / `set_steps` | `Vec<WorkbenchStep>` | empty | Every step so far in the order they happened; the work area shows the latest three with the newest on top. |
| `set_reading` | `Option<SharedString>` | `None` | Highlights the file with this id as the one being read. |
| `done` / `set_done` | `bool` | `false` | Marks the run finished. |
| `opened` | `Option<&WorkbenchTarget>` | `None` | The info card that is open, if any. |
| `WorkbenchAgent::subtitle` / `detail` | text / `(label, value)` | none | The line under its name, and the lines of its info card. |
| `WorkbenchTool::new` | `(id, name, AssetIcon)` | none | A tool with a stable id, a name and an icon from the full catalog. |
| `WorkbenchTool::scope` / `color` | text / `Hsla` | none | What it may do and where, and the tint of its icon. |
| `WorkbenchTool::last` | `(what, when)` | none | Its last action and when it happened. |
| `WorkbenchFile::new` / `icon` / `meta` | `(id, name)` / `(AssetIcon, Hsla)` / text | plain page | A file, its icon and a short note such as "48 KB". |
| `WorkbenchStep::new` | `(id, text)` | finished | One step, with a stable id. |
| `WorkbenchStep::at` / `tool` | `StepAt` / tool id | none | Where it reaches: `StepAt::User`, `StepAt::Files` or a tool. |
| `WorkbenchStep::running` | `bool` | `false` | Marks the step as in progress; a light travels along its connector. |

## Accessibility

- The work area is a list, and each new step is announced politely as it
  arrives
- Status is spelled out in words (Working, Done, Calling, Used, Ready), so
  colour is never the only signal
- The agent, each tool and each file is a button named after itself and
  reports whether its card is expanded; `Enter` or `Space` opens it
- Only one info card is open at a time; pressing its button again,
  clicking outside or pressing `Escape` closes it, and `Escape` returns
  focus to the button
- The focus ring appears for keyboard use only

## Motion

- A light travels along the active connector, towards the agent for the
  request or away from it towards a file or a tool, bright at its head and
  fading behind
- Each new step slides down into the work area and shimmers until it
  completes, and the agent's mark twinkles as it works
- A tool in use shows its current action, and a file being read is
  highlighted
- Info cards fade and lift into place under their button, and leave faster
  than they came
- With reduced motion turned on, nothing animates: new steps and cards
  show up at once

## Responsive behavior

- The workbench spans its container, with the requester, agent and files
  side by side and the tool cards on a row underneath
- Below 720 pixels of width it becomes a single column, requester first
  and tools last, and the connectors move out of the way
- Long names, scopes and steps are cut short with an ellipsis, and the
  message is kept to a few lines
- Missing data still reads well: a tool with no last action and a run
  with no steps yet each get a short stand-in line
- With only one or two tools, the cards keep their size and sit centred
  rather than spread out
- The work area always reserves room for three equal rows, so arriving
  steps never change its height
- Colours come from the active theme, light or dark

## Implementation notes

- Ids must stay the same from one update to the next, for steps as for
  tools; a step targets a tool id, `StepAt::Files` or `StepAt::User`
- Write running steps as brief present tense phrases, and let only one be
  running at once
- Once a tool is finished with, refresh its `last` line
- List the attachments from the request as files, and name the open one
  with `set_reading`
- A handful of short label and value pairs is enough for each info card

## Related

- [`AgentWorkbench`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/agent_workbench.rs):
  the source of this component
- [`AgentHierarchyCards`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/agent_hierarchy_cards.rs):
  a lead agent and the agents it hands work to
- [`ReasoningSummary`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/reasoning_summary.rs):
  a breakdown of where the time on a single answer went
