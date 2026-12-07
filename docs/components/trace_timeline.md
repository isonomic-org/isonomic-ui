# Trace timeline

Where the time, tokens and money of an assistant's run went. Every step of
the run, whether a model call, a tool call or a helper assistant, is a span:
on the left the spans form a tree that folds, each one indented under the
span that started it; on the right each span is a bar on one shared time
axis, so overlaps and waits show at a glance and running spans reach the
live edge. Each row ends with its duration, tokens and cost, and the
selected span's figures and share of the whole run show underneath.

## When to use

- Finding out why a run was slow or expensive: the duration of every
  step, its share of the spend, and the call that held the rest up.
- A run view beside a chat or a log, with every model call, tool call and
  helper on one timeline.
- Live runs, to watch spans start and grow while the assistant works.

## When not to use

- Who started whom, at a glance: use the
  [agent run tree](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/agent_run_tree.rs).
- Several assistants side by side over a stretch of time: use the
  [agent timeline lanes](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/agent_timeline_lanes.rs).
- One assistant's plan as a list of steps: use the
  [plan editor](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/plan_editor.rs).

## Installation

The trace timeline is in the `isonomic-ui-extra` crate, which builds on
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

Build the run as a tree of `TraceSpan`s, with times in milliseconds from
the start of the run, and pass the current moment as `now`. The timeline
holds no state: keep the unfolded spans and the selected one on your view
and update them from `on_toggle` and `on_select`.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::trace_timeline::{TraceSpan, TraceTimeline};

fn research_run() -> Vec<TraceSpan> {
    vec![
        TraceSpan::new("outline", "Draft an outline", 0, 2_300).usage(5_200, 1_400),
        TraceSpan::new("gather", "Source gatherer", 2_400, 31_000)
            .usage(1_800, 450)
            .child(TraceSpan::new("search", "web.search", 2_500, 4_100).usage(300, 40))
            .child(TraceSpan::new("fetch", "page.fetch", 4_200, 19_800).failed())
            .child(TraceSpan::new("sum", "Summarise sources", 20_000, 30_800).usage(18_600, 5_100)),
        TraceSpan::new("write", "Write the report", 31_200, 0)
            .running()
            .usage(9_900, 2_700),
    ]
}

struct RunView {
    now: u32,
    open: Vec<SharedString>,
    selected: Option<SharedString>,
}

impl Render for RunView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (select, toggle) = (cx.entity(), cx.entity());
        TraceTimeline::new("research-trace", research_run(), self.now)
            .open(self.open.clone())
            .selected(self.selected.clone())
            .on_select(move |id, _window, cx| {
                select.update(cx, |this, cx| {
                    this.selected = Some(id.clone());
                    cx.notify();
                })
            })
            .on_toggle(move |id, _window, cx| {
                toggle.update(cx, |this, cx| {
                    if let Some(ix) = this.open.iter().position(|open| open == id) {
                        this.open.remove(ix);
                    } else {
                        this.open.push(id.clone());
                    }
                    cx.notify();
                })
            })
    }
}
```

## Examples

### Your own clock

The timeline draws the moment you give it; it does not tick by itself.
While a span runs, move `now` forward from a timer on your view, faster
than real time for a replay if you like. Once nothing runs, leave `now`
at the last end.

```rust
use std::time::Duration;

use isonomic_ui::*;

struct LiveClock {
    now: u32,
    _tick: Task<()>,
}

impl LiveClock {
    fn new(cx: &mut Context<Self>) -> Self {
        let tick = cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(250))
                    .await;
                let still_here = this.update(cx, |this, cx| {
                    this.now += 250;
                    cx.notify();
                });
                if still_here.is_err() {
                    break;
                }
            }
        });
        Self {
            now: 0,
            _tick: tick,
        }
    }
}
```

### Fold finished branches

Spans start folded; list the ids to unfold in `open`. To keep a live run
readable, unfold only the spans that still have running work below them.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::trace_timeline::TraceSpan;

fn still_running(span: &TraceSpan) -> bool {
    span.end.is_none() || span.children.iter().any(still_running)
}

fn open_live(spans: &[TraceSpan], out: &mut Vec<SharedString>) {
    for span in spans.iter().filter(|span| still_running(span)) {
        out.push(span.id.clone());
        open_live(&span.children, out);
    }
}
```

### Open a span from outside

Selection is yours to set. Select a span from somewhere else in your app,
such as a log line or a failed step in a chat, and unfold its parents with
`span_path` so the row is visible.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::trace_timeline::{TraceSpan, span_path};

struct TracePane {
    spans: Vec<TraceSpan>,
    open: Vec<SharedString>,
    selected: Option<SharedString>,
}

impl TracePane {
    fn reveal(&mut self, id: &str, cx: &mut Context<Self>) {
        let path = span_path(&self.spans, id);
        for parent in path.iter().rev().skip(1) {
            if !self.open.contains(&parent.id) {
                self.open.push(parent.id.clone());
            }
        }
        if let Some(span) = path.last() {
            self.selected = Some(span.id.clone());
        }
        cx.notify();
    }
}
```

### Cost units

Cost is a whole number in hundredths of a cent, the span's own share only;
the timeline adds up the children of every span. `TraceMetric::Cost`
writes an amount the way the rows do, in cents below a dollar.

```rust
use isonomic_ui_extra::trace_timeline::{TraceMetric, TraceSpan};

fn priced(id: &'static str, label: &'static str, dollars: f64) -> TraceSpan {
    let hundredths_of_a_cent = (dollars * 10_000.).round() as u32;
    TraceSpan::new(id, label, 0, 1_200).usage(0, hundredths_of_a_cent)
}

fn written(span: &TraceSpan) -> String {
    let (_tokens, cost) = span.totals();
    TraceMetric::Cost.amount(cost)
}
```

### Flame graph, zoom and breakdown

`view(TraceView::Flame)` draws every span as a block, stacked by depth
with its width set by its time; `on_view` adds a switch between the two
views. `zoom` narrows the axis to one span and what it started, with a
trail back out, and `breakdown` adds a strip splitting the zoomed span's
time, tokens or cost across its steps.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::trace_timeline::{TraceMetric, TraceSpan, TraceTimeline, TraceView};

struct FlameView {
    spans: Vec<TraceSpan>,
    now: u32,
    view: TraceView,
    zoom: Option<SharedString>,
    metric: TraceMetric,
}

impl Render for FlameView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (view, zoom, metric) = (cx.entity(), cx.entity(), cx.entity());
        TraceTimeline::new("flame", self.spans.clone(), self.now)
            .view(self.view)
            .zoom(self.zoom.clone())
            .breakdown(self.metric)
            .on_view(move |next, _window, cx| {
                view.update(cx, |this, cx| {
                    this.view = next;
                    cx.notify();
                })
            })
            .on_zoom(move |id, _window, cx| {
                zoom.update(cx, |this, cx| {
                    this.zoom = id.cloned();
                    cx.notify();
                })
            })
            .on_breakdown(move |next, _window, cx| {
                metric.update(cx, |this, cx| {
                    this.metric = next;
                    cx.notify();
                })
            })
    }
}
```

## API Reference

### TraceTimeline

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `new` | `(impl Into<ElementId>, Vec<TraceSpan>, u32)` | none | The id, the run's top-level spans and the moment `now`, in ms from the start. |
| `open` | `Vec<SharedString>` | empty | The ids of the unfolded spans. |
| `on_toggle` | `Fn(&SharedString, &mut Window, &mut App)` | none | A span's fold was pressed. |
| `selected` | `Option<SharedString>` | `None` | The span whose figures show underneath. |
| `on_select` | `Fn(&SharedString, &mut Window, &mut App)` | none | A row or block was picked. |
| `view` | `TraceView` | `Timeline` | `Timeline` or `Flame`. |
| `on_view` | `Fn(TraceView, &mut Window, &mut App)` | none | Shows the view switch and reports its use. |
| `zoom` | `Option<SharedString>` | `None` | The span the axis is narrowed to. |
| `on_zoom` | `Fn(Option<&SharedString>, &mut Window, &mut App)` | none | Lets people zoom in and back out; `None` is the whole run. |
| `breakdown` | `TraceMetric` | off | Shows the strip splitting `Time`, `Tokens` or `Cost`. |
| `on_breakdown` | `Fn(TraceMetric, &mut Window, &mut App)` | none | Shows the metric switch and reports its use. |
| `TraceSpan::new` | `(id, label, start, end)` | finished | One span; `start` and `end` are offsets in milliseconds. |
| `TraceSpan::running` | none | finished | No end yet: the bar grows to `now`. |
| `TraceSpan::failed` | none | `false` | Draws the span in the danger colour. |
| `TraceSpan::usage` | `(u32, u32)` | `0, 0` | Its own tokens and its cost in hundredths of a cent. |
| `TraceSpan::child` | `TraceSpan` | none | A span it started. |
| `TraceSpan::totals` | returns `(u64, u64)` | none | Tokens and cost including everything below it. |

Helpers: `trace_rows` lists the visible rows with their depth,
`span_path` the spans from the top down to one id, and `span_time` writes
a duration as "640 ms", "2.4 s" or "1 m 5 s".

Source: [`trace_timeline.rs`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/trace_timeline.rs)

## Keyboard interactions

In the flame graph, which is one tab stop:

| Key | Action |
| --- | --- |
| `Tab` | Moves focus into the flame graph |
| `←` / `→` | Selects the previous or next sibling |
| `↑` / `↓` | Selects the parent, or the first child |
| `Home` | Selects the first top-level span |
| `Enter` | Zooms into the selected span |
| `Esc` | Zooms back out one level |

## Accessibility

- In the timeline the rows are list items named with the span's label and
  its duration, or "running"; a span with children reports whether it is
  unfolded, and the selected row is marked as selected.
- The flame graph is a named group that describes the zoomed span and the
  selected block.
- A failed span is named as failed, so the danger colour is not the only
  signal.

## Motion

- Bars move only when you move `now` or change the spans: a running span's
  bar grows with each new `now` you render.
- Folding, zooming and switching views redraw at once.

## Responsive behavior

- The tree keeps its column on the left and the bars take the rest of the
  width.
- Colours come from the theme, so dark mode follows the app.

## Notes

- Pass the whole tree on every render; ids keep each row in place.
- Times are milliseconds from the start of the run, not clock times:
  subtract the run's start from your span times.
- Tokens and cost are each span's own; the timeline adds up the children.
- Give a retry its own span and id, and leave the failed attempt in the
  tree, since it explains the delay.

## Related

- [Agent run tree](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/agent_run_tree.rs): which assistant started which, as a live tree.
- [Agent timeline lanes](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/agent_timeline_lanes.rs): one lane per assistant over time.
- [Plan editor](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/plan_editor.rs): an assistant's steps to review before it runs.
- [Run steering panel](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/run_steering_panel.rs): steer an assistant while it works.

## Guides

- Showing a run's cost: give each step its own tokens and cost, let the
  timeline sum the branches, and use the breakdown with `TraceMetric::Cost`
  to show which steps of a branch spent the most.
- Showing what an assistant is doing: pair the timeline with the chat or
  log of the run, select the span a message belongs to, and unfold its
  parents with `span_path`.

## Overview

A flame graph of a run, with zooming into any span and a breakdown of where
its time, tokens and cost went. The same `TraceTimeline` draws both the
timeline and the flame graph.

## Usage with your data

Map the spans of your tracer to `TraceSpan`: nest each span under its
parent, turn its start and end into offsets from the run's start, and
leave open spans running. Render again with a growing `now` while the run
is live.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::trace_timeline::{TraceSpan, TraceTimeline, TraceView};

struct RecordedSpan {
    id: String,
    parent: Option<String>,
    name: String,
    started_ms: u64,
    ended_ms: Option<u64>,
    tokens: u32,
    cost: u32,
    error: bool,
}

fn build(all: &[RecordedSpan], parent: Option<&str>, run_start: u64) -> Vec<TraceSpan> {
    all.iter()
        .filter(|span| span.parent.as_deref() == parent)
        .map(|span| {
            let start = (span.started_ms - run_start) as u32;
            let end = span.ended_ms.map(|end| (end - run_start) as u32);
            let mut out = TraceSpan::new(
                span.id.clone(),
                span.name.clone(),
                start,
                end.unwrap_or(start),
            )
            .usage(span.tokens, span.cost);
            if end.is_none() {
                out = out.running();
            }
            if span.error {
                out = out.failed();
            }
            build(all, Some(&span.id), run_start)
                .into_iter()
                .fold(out, TraceSpan::child)
        })
        .collect()
}

fn flame(all: &[RecordedSpan], run_start: u64, elapsed: u32) -> impl IntoElement {
    TraceTimeline::new("recorded", build(all, None, run_start), elapsed).view(TraceView::Flame)
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| spans and `now` | `Vec<TraceSpan>`, `u32` | none | One run's spans as offsets from its start; `now` drives running spans and the axis. |
| `view` | `TraceView` | `Timeline` | `Flame` stacks spans as blocks; `on_zoom` lets a press fill the width with a span, and the trail or Escape zooms back out. |
| `breakdown` | `TraceMetric` | off | Totals time, tokens or cost per step of the zoomed span. |
| `on_zoom` | `Fn(Option<&SharedString>, &mut Window, &mut App)` | none | Reports the span the reader zoomed to, or `None` for the full run. |
| Styled methods | `StyleRefinement` | none | Any extra style on the root. |
