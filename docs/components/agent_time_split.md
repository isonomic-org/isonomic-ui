# Agent time split

A card that answers where an agent's hours went: working, calling tools,
waiting on a person or sitting idle. The total sits on top, a strip of thin
ticks splits it into coloured parts, and a legend underneath gives each
part's time and share.

## When to use

- To sum up an agent's day or week, and in particular how long it spent
  waiting for people.
- As a tile on a dashboard beside other agent cards of the same size.

## When not to use

- To compare how long each agent in one run took for its share of the
  work: use agent timing.
- To follow the time of a single run step by step: use the trace timeline.

## Installation

The card lives in the `isonomic-ui-extra` crate, next to the kit itself.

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

Pass an id and the parts in reading order. Each `TimeSlice` takes an id, a
label and its length in milliseconds.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::agent_time_split::{AgentTimeSplit, TimeSlice};

const MIN: f64 = 60_000.;

fn billing_agent_today() -> impl IntoElement {
    AgentTimeSplit::new(
        "billing-today",
        [
            TimeSlice::new("busy", "Working", 312. * MIN),
            TimeSlice::new("calls", "Tool calls", 95. * MIN),
            TimeSlice::new("held", "Waiting on finance", 47. * MIN),
            TimeSlice::new("rest", "Idle", 18. * MIN),
        ],
    )
    .title("Billing agent today")
}
```

## Examples

### Your own parts and colors

Parts take the chart palette in order unless you give them a colour with
`color`. Any names work, and the time format can be swapped with
`format_duration`, which receives whole milliseconds.

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::*;
use isonomic_ui_extra::agent_time_split::{AgentTimeSplit, TimeSlice};

fn shift_split(cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    AgentTimeSplit::new(
        "night-shift",
        [
            TimeSlice::new("scan", "Scanning logs", 4_200_000.).color(theme.chart_1),
            TimeSlice::new("page", "Paging on-call", 600_000.).color(theme.danger),
            TimeSlice::new("sleep", "Quiet", 9_000_000.).color(theme.muted_foreground),
        ],
    )
    .title("Night watch")
    .format_duration(|ms| format!("{} min", ms / 60_000))
}
```

### Live, with fewer ticks and a button

`live(true)` makes the last tick of the first part shimmer while the agent
is at work, so put the working part first. `ticks` sets how fine the strip
is, and `on_action` puts a button in the card's header.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::agent_time_split::{AgentTimeSplit, TimeSlice};

fn live_split() -> impl IntoElement {
    AgentTimeSplit::new(
        "crawler-now",
        [
            TimeSlice::new("crawl", "Crawling", 7_400_000.),
            TimeSlice::new("parse", "Parsing", 2_100_000.),
        ],
    )
    .title("Crawler")
    .live(true)
    .ticks(30)
    .on_action("Details", |_window, _cx| {
        println!("open the crawler page");
    })
}
```

## API reference

### AgentTimeSplit

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `AgentTimeSplit::new` | `(impl Into<ElementId>, impl IntoIterator<Item = TimeSlice>)` | none | Creates the card from its id and its parts, in the order they read. |
| `title` | `impl Into<SharedString>` | `"Agent time split"` | Heading on the card. |
| `live` | `bool` | `false` | Marks the agent as busy right now, which makes the first part's final tick shimmer. |
| `ticks` | `usize` | `60` | How many ticks the strip has, from 12 to 160. Every part with time gets at least one. |
| `on_action` | `(impl Into<SharedString>, Fn(&mut Window, &mut App))` | no button | Adds a button with this label at the top end of the card. |
| `format_duration` | `Fn(u64) -> String` | `"38h 48m"` style | Formats every time on the card from milliseconds. |
| `TimeSlice::new` | `(id, label, f64)` | none | One part and its length in milliseconds. |
| `TimeSlice::color` | `Hsla` | chart palette | Overrides the part's colour. |

The card implements `Styled`, so width and layout styles apply to it. The
module also exports `format_duration`, `fold_parts`, `apportion` and
`shares`, the helpers the card uses for its text and tick counts.

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Tab` | Moves through the parts in the legend; the focused part keeps its colour while the rest step back. Then on to the button, if there is one. |

## Accessibility

- Every legend entry can take focus and announces the part's name, its
  time and its share; the strip only draws those same numbers.
- Shares are rounded so they always add up to 100 percent, and a tiny part
  reads "<1%" instead of disappearing.

## Motion

- On first draw a wave sweeps across the strip, filling the ticks one by one.
- While the agent is live, the last working tick shimmers.
- Hovering or focusing a part fades the other parts, in the strip and in
  the legend.

## Responsive behavior

- The card fills its container up to 420 pixels wide, the same width as
  the other agent chart cards.
- Ticks share the strip's width, so the strip stretches or shrinks with
  the card.
- Colours come from the active theme, so light and dark modes follow the
  rest of the app.

## Implementation notes

A short list of what matters when wiring the card up.

- With more than four parts, the three largest stay and the rest join one
  grey "Other (n)" part at the end.
- Times past 100 hours read in days, such as "4d 12h".
- Lengths are milliseconds as `f64`; broken or negative values count as
  zero.
- Put the working part first, since `live` shimmers its last tick.
- Override colours per part with `TimeSlice::color`, ideally from the
  theme.

## Related

- [Tool activity](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/tool_activity.rs):
  the tools an agent called, as a grid of days.
- [Latency range](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/latency_range.rs):
  response times per hour, from the median to the slow tail.
- [Agent timing](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/agent_timing.rs):
  a run as a timing diagram, one signal line per agent.
- [Source of the card](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/agent_time_split.rs).
