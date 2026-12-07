# Tool fan-out graph

An assistant on the left and the tools it called fanning out to the right,
one column per hop, so tools that call further tools get their own column.
Each line is one caller-to-tool edge: it grows thicker with the number of
calls, turns to the warning or danger colour when many of its calls fail,
and carries its call count, average latency and error rate. The busiest
route through the graph, taking the busiest edge at every hop, is drawn in
the accent colour. A readout under the graph describes whatever node or
line is picked.

## Installation

The graph is in the `isonomic-ui-extra` crate, which builds on
`isonomic-ui`. Add both.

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

Build one `FanoutCall` per tool from your own call statistics, nest the
calls a tool made in turn with `child`, and hand the top-level ones to the
graph with `call`. `on_select` tells you what the reader picked, for
example to open the traces of that tool.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::tool_fanout_graph::{FanPick, FanoutCall, ToolFanoutGraph};

struct ToolStat {
    name: SharedString,
    calls: u32,
    failed: u32,
    mean_ms: f64,
    downstream: Vec<ToolStat>,
}

fn to_call(stat: &ToolStat) -> FanoutCall {
    let call = FanoutCall::new(stat.name.clone(), stat.calls, stat.mean_ms).errors(stat.failed);
    stat.downstream
        .iter()
        .fold(call, |call, next| call.child(to_call(next)))
}

fn support_bot(stats: &[ToolStat], total: u32) -> impl IntoElement {
    stats
        .iter()
        .fold(
            ToolFanoutGraph::new("support-tools", "Tool calls", "Support bot")
                .subtitle(format!("Support bot, last 24 hours, {total} calls")),
            |graph, stat| graph.call(to_call(stat)),
        )
        .on_select(|pick, _window, _cx| match pick {
            Some(FanPick::Node(ix)) => println!("open traces for node {ix}"),
            Some(FanPick::Edge(ix)) => println!("open calls into node {ix}"),
            None => {}
        })
}
```

A small graph written out by hand:

```rust
use isonomic_ui::*;
use isonomic_ui_extra::tool_fanout_graph::{FanoutCall, ToolFanoutGraph};

fn refunds() -> impl IntoElement {
    ToolFanoutGraph::new("refund-tools", "Tool calls", "Refund assistant")
        .subtitle("Today")
        .call(
            FanoutCall::new("Order lookup", 320, 140.)
                .errors(2)
                .child(FanoutCall::new("Warehouse status", 180, 610.).errors(21)),
        )
        .call(
            FanoutCall::new("Issue refund", 95, 880.)
                .errors(1)
                .child(FanoutCall::new("Send receipt", 94, 230.)),
        )
        .call(FanoutCall::new("Policy search", 41, 75.))
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `ToolFanoutGraph::new` | `(impl Into<ElementId>, impl Into<SharedString>, impl Into<SharedString>)` | none | The id, the title in the header and the assistant's name on the left node. |
| `subtitle` | `impl Into<SharedString>` | none | A quieter line under the title, such as the time window and total calls. |
| `call` | `FanoutCall` | none | Adds the calls to one tool; tools are drawn top to bottom in the order added and keep their places. |
| `on_select` | `Fn(Option<FanPick>, &mut Window, &mut App)` | none | Called with the picked node or line, or `None` when the pick is cleared. |
| Styled methods | `StyleRefinement` | none | Any extra style on the root, such as a width. |
| `FanoutCall::new` | `(impl Into<SharedString>, u32, f64)` | none | The tool's name, its call count and its average latency in milliseconds. |
| `FanoutCall::errors` | `u32` | `0` | How many of the calls failed. |
| `FanoutCall::child` | `FanoutCall` | none | A tool this one called in turn, drawn one column further right. |

`FanPick::Node(ix)` names a node and `FanPick::Edge(ix)` the line into
node `ix`. Node `0` is the assistant; the tools follow depth first in the
order you added them.

An edge's error rate decides its colour: under 1% it stays neutral, from
1% it takes the warning colour and from 10% the danger colour
(`error_level`). Latency reads as "180ms", "1.4s" or "12s" (`latency_text`)
and rates as "0%", "2.4%" or "12%" (`rate_text`).

The pieces the graph is built from are public too, for tests or a view of
your own: `flatten` lays the calls out as `FanNode` rows, `hottest_path`
returns the busiest route, and `error_rate` gives the failed share of a
count.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::tool_fanout_graph::{FanoutCall, flatten, hottest_path};

fn hot_route(agent: SharedString, calls: &[FanoutCall]) -> Vec<SharedString> {
    let nodes = flatten(&agent, calls);
    hottest_path(&nodes)
        .into_iter()
        .map(|ix| nodes[ix].label.clone())
        .collect()
}
```

The graph is one tab stop. Right moves from a node to its busiest
outgoing line and on to the tool at its end, Left goes back, Up and Down
move between siblings, Home returns to the assistant and Escape clears the
pick. Pointing at a node or a line picks it too.

Source: [`tool_fanout_graph.rs`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/tool_fanout_graph.rs)
