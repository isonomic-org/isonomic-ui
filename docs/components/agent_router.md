# Agent router

A live map of a router agent handing incoming requests to the agents that
deal with them. Each time a request is sent on, a light travels from the
request through the router to the chosen agent, the router shows how sure it
was, and requests it cannot place go to a person instead.

## When to use

- A help desk, support queue or inbox where an agent picks which agent, or
  which person, takes each request
- Making the routing visible and explainable: how sure the router was, the
  score it gave every agent, and the reason, all one press away
- Watching it live as requests arrive, get read and get handed on

## When not to use

- One task split by a lead among helpers: show it with
  [`AgentOrgChart`] or [`AgentRunTree`]
- A single run, step by step: use [`AgentMessageStream`]
- Work passed along a chain from agent to agent: use [`HandoffRelay`]

[`AgentOrgChart`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/agent_org_chart.rs
[`AgentRunTree`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/agent_run_tree.rs
[`AgentMessageStream`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/agent_message_stream.rs
[`HandoffRelay`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/handoff_relay.rs

## Installation

The router lives in the `isonomic-ui-extra` crate, next to the kit itself.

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

`AgentRouter` is a view: create it with `cx.new`, give it the agents it can
send to and the requests, newest first, and render the entity.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::agent_router::{
    AgentRouter, RouteChannel, RouteRequest, RouteStatus, RouterAgent,
};

struct Desk {
    router: Entity<AgentRouter>,
}

impl Desk {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let router = cx.new(|cx| {
            AgentRouter::new(
                "front-desk",
                "Front desk",
                RouterAgent::new("triage", "Triage").model("Sorter small"),
                window,
                cx,
            )
            .agents(vec![
                RouterAgent::new("accounts", "Accounts").load(0.3),
                RouterAgent::new("setup", "Setup help").activity("Reading the install log"),
                RouterAgent::human("lead", "Shift lead"),
            ])
            .requests(vec![
                RouteRequest::new("r2", "Cannot finish the installer")
                    .from("Priya", RouteChannel::Chat)
                    .status(RouteStatus::Routing),
                RouteRequest::new("r1", "Invoice shows the wrong address")
                    .from("ops@harbour.example", RouteChannel::Email)
                    .status(RouteStatus::Routed)
                    .to("accounts", 0.88),
            ])
        });
        Self { router }
    }
}

impl Render for Desk {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().max_w(px(880.)).child(self.router.clone())
    }
}
```

## Examples

### Stream decisions from your router

Keep the requests in your own model and hand the whole list to
`set_requests` whenever it changes. A request whose status moved to
`Routed` or `Escalated`, or whose target changed, runs the light once and
drops into its agent's queue.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::agent_router::{AgentRouter, RouteRequest, RouteStatus};

fn decided(
    router: &Entity<AgentRouter>,
    mut requests: Vec<RouteRequest>,
    id: &str,
    agent: &str,
    sure: f32,
    cx: &mut App,
) {
    requests = requests
        .into_iter()
        .map(|request| {
            if request.id().as_ref() == id {
                request
                    .status(RouteStatus::Routed)
                    .to(agent.to_string(), sure)
                    .reason("Matched the words in the subject line.")
            } else {
                request
            }
        })
        .collect();
    router.update(cx, |router, cx| router.set_requests(requests, cx));
}
```

### Let people send a request elsewhere

An opened request lists every agent as a button. Pressing one emits
`AgentRouterEvent::Reroute` with the request and agent ids; update the
request's target and pass the list back; the light then travels to
the agent you picked. `Select` tells you which request was opened.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::agent_router::{AgentRouter, AgentRouterEvent};

struct Console {
    router: Entity<AgentRouter>,
    note: SharedString,
    _watch: Subscription,
}

impl Console {
    fn new(router: Entity<AgentRouter>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let watch = cx.subscribe_in(
            &router,
            window,
            |this: &mut Self, _, event: &AgentRouterEvent, _, cx| {
                this.note = match event {
                    AgentRouterEvent::Select(id) => format!("Looking at {id}"),
                    AgentRouterEvent::Reroute(id, agent) => format!("Moving {id} to {agent}"),
                }
                .into();
                cx.notify();
            },
        );
        Self {
            router,
            note: SharedString::default(),
            _watch: watch,
        }
    }
}

impl Render for Console {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(self.router.clone())
            .child(self.note.clone())
    }
}
```

## API reference

### AgentRouter

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `AgentRouter::new` | `(id, title, RouterAgent, &mut Window, &mut Context<Self>)` | none | The map, its header title and the router agent in the middle. |
| `agents` | `Vec<RouterAgent>` | empty | Who requests go to. Agents get a card and a column; people made with `RouterAgent::human` get a line off the router's side with a count of what waits for them. |
| `requests` | `Vec<RouteRequest>` | empty | The requests, newest first. The one being routed, or else the oldest new one, sits on top. |
| `set_requests` | `(Vec<RouteRequest>, &mut Context<Self>)` | none | Replaces the list; a request newly sent on runs the light. |
| `set_router` | `(RouterAgent, &mut Context<Self>)` | none | Updates the router's model, activity or load. |
| `open_request` | `(Option<SharedString>, &mut Context<Self>)` | none | Opens a request by id, or closes the open one with `None`. |
| `opened` / `spotlight` | `Option<&SharedString>` | `None` | The open request, and the agent whose requests are kept clear. |
| event `Select` | `AgentRouterEvent::Select(id)` | none | A request was opened. |
| event `Reroute` | `AgentRouterEvent::Reroute(request, agent)` | none | A person asked to send a request to another agent. |

### RouterAgent

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `RouterAgent::new` / `human` | `(id, name)` | none | An agent with a card, or a person with a side line. |
| `model` | `impl Into<SharedString>` | none | The model it runs on, shown under the name. |
| `activity` | `impl Into<SharedString>` | none | What it is doing right now. |
| `load` | `f32` | `0.0` | How busy it is, from 0 to 1. |
| `color` | `Hsla` | theme | Its color on the card, the light and the glow. |

### RouteRequest

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `RouteRequest::new` | `(id, title)` | none | A request with a stable id and a short subject. |
| `from` | `(impl Into<SharedString>, RouteChannel)` | email | The sender and where it came in: `Email`, `Chat`, `Ticket` or `Call`. |
| `preview` | `impl Into<SharedString>` | none | The first line of the message. |
| `status` | `RouteStatus` | `New` | `New`, `Routing`, `Routed`, `Escalated` or `Done`. |
| `to` | `(agent id, f32)` | none | Who it went to and how sure the router was, from 0 to 1. |
| `scores` | `&[(&str, f32)]` | empty | Every agent's score, shown when the request is open. |
| `reason` | `impl Into<SharedString>` | none | Why it went where it went. |
| `tags` | `&[&str]` | empty | Up to three small tags on its queue card. |

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Tab` | Focuses the whole map as one stop |
| Arrow keys | Step through the incoming request, the router card, every agent card and finally the queued requests |
| `Enter` or `Space` | On a request, opens the scores and reason; on an agent, highlights only what it holds and dims everything else |
| `Escape` | Shuts the open request, or drops the agent highlight |

## Accessibility

- Every request card is announced with its subject, sender, status, target
  and confidence, for example "Invoice shows the wrong address, from
  ops@harbour.example: Routed, to Accounts, 88% sure"
- In an open request each agent is a button whose label says whether the
  request was sent there or can be sent there
- The connectors and the light only decorate; what they show is also in
  the card labels
- Focus rings follow the theme in light and dark

## Motion

- The light travels down the line from the request to the router and
  carries on to whichever agent receives it, and the request lands in that agent's
  queue
- The receiving card glows in the agent's color from the side the light
  arrived on
- The router's line shimmers while it is reading a request
- With reduced motion turned on, changes show at once and no light runs

## Responsive behavior

- Wide: the request on top, the router below it, then every agent side by
  side with its queue under it; columns share the available width
- Long subjects, senders and activity lines are cut off with an ellipsis
- Light and dark come from the active theme

## Implementation notes

- Give every request and agent an id that does not change; the light and
  the open request follow it
- Move a request from `New` to `Routing` to `Routed` or `Escalated`; each
  step that sends it on runs the light once
- Keep the title to a subject line and put the start of the message in
  `preview`
- Send requests the router is unsure about to a `RouterAgent::human` with
  the `Escalated` status

## Related

- [`AgentOrgChart`]: a lead and its helpers drawn as a chart of cards
- [`AgentRunTree`]: who started whom, as a tree with status on each node
- [`AgentMessageStream`]: one run as a stream of messages
- [`HandoffRelay`]: a task passed from one agent to the next
