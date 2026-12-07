# Tool reach map

Every tool an assistant can reach, grouped by the service it belongs to,
with what it used, what failed and what it is not allowed to touch. Each
tool is a chip: quiet when it was never called, green with a count when it
was, red when a call failed, and dashed with a ban icon when the assistant
has no permission for it. Selecting a chip lists its calls underneath,
newest first, each with a Replay button that hands the call back to your
code.

## When to use

- To see at a glance which tools an assistant had access to during a run,
  which it actually called and which of those calls went wrong.
- Debugging a tool call: read the one-line summary of what went in and came
  out, then run that call again.
- Reviewing permissions: the tools an assistant may not use stay on the map,
  so a missing permission is as visible as a used one.

## When not to use

- Which assistant started which: use the
  [agent run tree](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/agent_run_tree.rs).
- Assistants and tools calling each other as one network: use the
  [agent network graph](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/agent_network_graph.rs).
- How calls fan out from tool to tool, with their volumes: use the
  [tool fan-out graph](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/tool_fanout_graph.rs).

## Installation

The map is in the `isonomic-ui-extra` crate, which builds on `isonomic-ui`.
Add both.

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

The map draws what you give it on each render. Keep the filter and the
selected tool on your view, feed them in, and update them from
`on_filter` and `on_select`.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::tool_reach_map::{ReachStanding, ReachTool, ToolCall, ToolReachMap};

fn travel_tools() -> Vec<ReachTool> {
    vec![
        ReachTool::new("fl-search", "Flights", "search_fares").calls(vec![
            ToolCall::ok("q1", "09:12", "LIS to OSL, 3 May \u{2192} 14 fares"),
            ToolCall::ok("q2", "09:15", "LIS to BGO, 3 May \u{2192} 6 fares"),
        ]),
        ReachTool::new("fl-book", "Flights", "book_seat").calls(vec![ToolCall::failed(
            "q3",
            "09:20",
            "fare 7 \u{2192} sold out",
        )]),
        ReachTool::new("fl-cancel", "Flights", "cancel_booking").blocked(),
        ReachTool::new("ht-search", "Hotels", "find_rooms"),
        ReachTool::new("pay-card", "Payments", "charge_card").blocked(),
    ]
}

struct TripDebugger {
    filter: Option<ReachStanding>,
    selected: Option<SharedString>,
}

impl Render for TripDebugger {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (on_select, on_filter) = (cx.entity(), cx.entity());
        ToolReachMap::new("trip-reach", "the trip planner", travel_tools())
            .filter(self.filter)
            .selected(self.selected.clone())
            .on_select(move |id, _window, cx| {
                on_select.update(cx, |this, cx| {
                    this.selected = id.cloned();
                    cx.notify();
                })
            })
            .on_filter(move |filter, _window, cx| {
                on_filter.update(cx, |this, cx| {
                    this.filter = filter;
                    cx.notify();
                })
            })
    }
}
```

## Examples

### Read only

Leave out the handlers and the map only displays: pass a selected tool to
show its calls, or none to show the chips alone.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::tool_reach_map::{ReachTool, ToolCall, ToolReachMap};

fn report(tools: Vec<ReachTool>) -> impl IntoElement {
    ToolReachMap::new("archived-run", "the archive bot", tools).selected(Some("mail-send".into()))
}

fn report_tools() -> Vec<ReachTool> {
    vec![
        ReachTool::new("mail-send", "Mail", "send").calls(vec![ToolCall::ok(
            "m1",
            "Mon 18:02",
            "to finance \u{2192} sent",
        )]),
        ReachTool::new("mail-delete", "Mail", "delete").blocked(),
    ]
}
```

### Follow the assistant you pick elsewhere

The map shows one assistant at a time. When a run has several, keep the
chosen one on your view, for example from a list or tabs beside the map,
and build the map from that assistant's tools. A new id per assistant
keeps each map's element state apart.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::tool_reach_map::{ReachTool, ToolReachMap};

struct Worker {
    id: SharedString,
    name: SharedString,
    tools: Vec<ReachTool>,
}

fn map_for(workers: &[Worker], chosen: usize) -> Option<impl IntoElement> {
    let worker = workers.get(chosen)?;
    let id = SharedString::from(format!("reach-{}", worker.id));
    Some(ToolReachMap::new(
        id,
        worker.name.clone(),
        worker.tools.clone(),
    ))
}
```

### Replay into your data

`on_replay` receives the tool id and the call id. Run the call again with
your own runtime and append the new result to that tool's calls, so it
appears at the top of the list on the next render.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::tool_reach_map::{ReachTool, ToolCall, ToolReachMap};

struct ReplayBench {
    tools: Vec<ReachTool>,
    selected: Option<SharedString>,
}

impl ReplayBench {
    fn replay(&mut self, tool: &SharedString, call: &SharedString) {
        let Some(tool) = self.tools.iter_mut().find(|t| &t.id == tool) else {
            return;
        };
        let again = format!("{call}-again");
        tool.calls.push(ToolCall::ok(
            again,
            "just now",
            format!("replay of {call} \u{2192} ok"),
        ));
    }
}

impl Render for ReplayBench {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        ToolReachMap::new("bench", "the test assistant", self.tools.clone())
            .selected(self.selected.clone())
            .on_replay(move |tool, call, _window, cx| {
                view.update(cx, |this, cx| {
                    this.replay(tool, call);
                    cx.notify();
                })
            })
    }
}
```

## API Reference

### ToolReachMap

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `new` | `(impl Into<ElementId>, impl Into<SharedString>, Vec<ReachTool>)` | none | The id, the assistant's name for the header ("What … can reach") and its tools, in the order they are laid out. |
| `filter` | `Option<ReachStanding>` | `None` | Shows only tools in this standing; `None` shows all. |
| `selected` | `Option<SharedString>` | `None` | The id of the tool whose calls are listed. |
| `on_select` | `Fn(Option<&SharedString>, &mut Window, &mut App)` | none | A chip was clicked; `None` when the selected chip is clicked again. |
| `on_filter` | `Fn(Option<ReachStanding>, &mut Window, &mut App)` | none | A filter chip was clicked. |
| `on_replay` | `Fn(&SharedString, &SharedString, &mut Window, &mut App)` | none | Replay was pressed, with the tool id and the call id. |
| `ReachTool::new` | `(id, service, name)` | allowed, no calls | One tool; tools with the same service form a group. |
| `ReachTool::blocked` | none | allowed | The assistant may not use this tool. |
| `ReachTool::calls` | `Vec<ToolCall>` | empty | Its calls, oldest first. |
| `ReachTool::standing` | returns `ReachStanding` | none | `Unused`, `Used`, `Failed` (a call failed) or `Blocked`. |
| `ToolCall::ok` / `failed` | `(id, when, summary)` | none | One call: an id, when it happened as text, and a one-line summary. |

`services(&tools)` returns the service names in the order they first
appear, as the map groups them.

Source: [`tool_reach_map.rs`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/tool_reach_map.rs)

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Tab` | Moves through the Replay buttons of the listed calls |
| `Space` or `Enter` | Presses the focused Replay button |

The tool and filter chips respond to the pointer only.

## Accessibility

- Each tool chip is a button whose name says the tool and how it stands:
  "never called", "called 3 times", "1 of 2 calls failed" or "not allowed".
- The selected chip and the active filter are marked as selected.
- Standing is never colour alone: blocked tools are dashed and carry a ban
  icon, and calls show a tick or a cross next to their summary.
- Each Replay button is named after the call and the tool, such as "Replay
  the 09:20 call to book_seat".

## Motion

- Chips and filters tint while pressed. Nothing else moves: selecting a
  tool or a filter redraws the map at once.

## Responsive behavior

- The chips of a service wrap onto new lines as the width shrinks, and so
  do the filter chips.
- A long call summary is shortened with an ellipsis.
- Colours come from the theme, so dark mode follows the app.

## Notes

- Pass every tool the assistant could reach, and mark the ones it may not
  use with `blocked`; they stay on the map, dashed.
- Keep each tool's calls oldest first and append new ones; the list shows
  them newest first.
- Give tools stable ids: the selection and replays refer to them.

## Related

- [Agent run tree](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/agent_run_tree.rs): which assistant started which, as a tree.
- [Agent network graph](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/agent_network_graph.rs): assistants and their tools as one network.
- [Tool fan-out graph](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/tool_fanout_graph.rs): call counts, latency and errors on every edge.
- [Checkpoint timeline](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/checkpoint_timeline.rs): a run as a line of checkpoints to return to.
