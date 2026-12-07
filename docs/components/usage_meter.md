# Usage meter

A card for plan usage and credits: a stacked meter of what the allowance
went into, a small chart of each day's use, the plan's other limits, and a
button whose wording changes as the limit gets close.

## When to use

- The usage or billing page of a product sold by allowance, counted in
  credits, tokens, minutes or messages each cycle
- Showing what the usage was spent on next to the plan's other limits,
  such as seats and storage
- Prompting people to top up or move to a larger plan at the moment they
  see they are running out

## When not to use

- Trends across many months: a line chart such as
  [`MetricTrendCard`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/metric_trend_card.rs)
  reads better
- More than about five parts: the segments get too thin, so group the
  small ones into "Other"

## Installation

Add the kit and its extra components to your application. The meter lives
in the `isonomic-ui-extra` crate.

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

Give the meter an id and the allowance, then add what used it, the days of
the period and the plan's other limits. The meter keeps the chosen period
itself; pass the numbers of that period and update them from
`on_period_change`.

```rust
use std::time::Duration;

use isonomic_ui::*;
use isonomic_ui_extra::usage_meter::{UsageLevel, UsageLimit, UsageMeter, UsagePart};

fn plan_usage() -> impl IntoElement {
    let days = [320., 410., 380., 90., 60., 450., 470.]
        .into_iter()
        .map(Some)
        .chain([None; 3]);
    UsageMeter::new("studio-usage", 4_000.)
        .title("Studio workspace")
        .plan("Pro plan")
        .renews_in(Duration::from_secs(9 * 86_400))
        .unit("credits")
        .period("cycle", "This cycle")
        .period("previous", "Last cycle")
        .part(UsagePart::new("Chat", 1_240.))
        .part(UsagePart::new("Search", 690.))
        .part(UsagePart::new("Images", 310.))
        .daily(days)
        .limit(UsageLimit::new("Seats", 7.).cap(10.))
        .limit(UsageLimit::new("Storage", 31.5).cap(50.).unit("GB"))
        .limit(UsageLimit::new("Projects", 18.))
        .on_period_change(|id, _window, _cx| println!("show {id}"))
        .on_action(|level, _window, _cx| match level {
            UsageLevel::Fine => println!("open plans"),
            UsageLevel::Low | UsageLevel::Out => println!("open top-up"),
        })
}
```

## API reference

### UsageMeter

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `UsageMeter::new` | `(impl Into<ElementId>, f64)` | none | The id and the allowance of the plan, the meter's full width. |
| `part` | `UsagePart` | none | Something the allowance went into in the period shown. Without a colour, parts take lighter tints of the accent, then grey. |
| `limit` | `UsageLimit` | none | A thin meter under the main one, such as seats or storage. Without `cap` it shows as unlimited. |
| `period` | `(id, label)` | none | An option of the period switch; no switch without any. |
| `selected_period` | `impl Into<SharedString>` | first period | The period the numbers belong to. |
| `on_period_change` | `Fn(&SharedString, &mut Window, &mut App)` | none | Runs with the id of the period picked. |
| `renews_in` | `Duration` | none | Time until the allowance starts over, as "renews in 9 days". |
| `daily` | `impl IntoIterator<Item = Option<f64>>` | none | Use per day for the small chart; `None` is a day still to come. |
| `daily_label` | `impl Into<SharedString>` | `"Each day"` | The heading over the days. |
| `on_action` | `Fn(UsageLevel, &mut Window, &mut App)` | none | Shows the button and runs with the current level when it is pressed. |
| `title` | `impl Into<SharedString>` | `"Usage"` | The heading, such as the workspace name. |
| `plan` | `impl Into<SharedString>` | none | The plan name under the heading. |
| `unit` | `impl Into<SharedString>` | `"credits"` | What the allowance is counted in. |
| `warn_at` | `f32` | `0.8` | The share between 0 and 1 at which warnings begin, for the allowance and every limit. |
| `action_label` | `impl Into<SharedString>` | `"See plans"` | The button's label while there is room left. |
| `low_action_label` | `impl Into<SharedString>` | `"Top up"` | The button's label once the allowance is low or used up. |
| `history` | `UsageHistory` | none | Adds tokens and cost per day by model, against a budget. |
| Styled methods | `Styled` | none | Width and margins of the card. |

## More props

### Parts, limits and levels

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `UsagePart::new` | `(label, f64)` | none | A part with the amount it used. |
| `UsagePart::color` | `impl Into<Hsla>` | accent tint | A colour of its own. |
| `UsageLimit::new` | `(label, f64)` | none | A limit with the amount used and no cap. |
| `UsageLimit::cap` | `f64` | unlimited | The most the plan allows. |
| `UsageLimit::unit` | `impl Into<SharedString>` | none | The unit after the cap, such as "GB". |
| `UsageLevel` | `Fine`, `Low`, `Out` | none | How close the allowance is to running out; `usage_level` works it out the same way. |

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Tab` | Reaches the day chart of the history and the button |
| `Left` or `Right` | In the history, steps through the days and reads each one out |
| `Home` or `End` | In the history, jumps to the first or last day |
| `Escape` | Lets go of the picked day |

## Accessibility

- The history chart is a group whose name describes the picked day, or
  says how to move between days
- The spending line under the history is an image named with the spend so
  far and where the pace leads
- Low and used-up states are said in words, such as "No credits
  remaining", so colour is never the only signal

## More on accessibility

- The share tag and the button change before the allowance runs out, so a
  reader sees the warning in the text as well as in the colour

## Motion

- Pointing at a part of the bar or at its row in the list dims the other
  parts and lights the matching row
- Switching periods swaps the numbers at once

## More on motion

- Near the limit the share tag changes colour and the button switches to
  its low label

## Responsive behavior

- The card fills its container up to 460 px
- Labels that run long are cut short with an ellipsis; a number never
  breaks away from its unit
- Colours come from the active theme and follow it between light and dark

## Related

- [`MetricTrendCard`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/metric_trend_card.rs):
  a metric card with a trend chart
- [`StackedBreakdownChart`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/stacked_breakdown_chart.rs):
  stacked bars with pickers and a table of the numbers
- [`BillingPhaseEditor`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/billing_phase_editor.rs):
  build one phase of a billing schedule
- [`OnboardingChecklist`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/onboarding_checklist.rs):
  a checklist with a progress bar

## Guides

- An agent dashboard puts this card beside
  [`MultiAgentDashboard`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/multi_agent_dashboard.rs)
  and
  [`CostBreakdownWaterfall`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/cost_breakdown_waterfall.rs):
  what is running, and what each run cost
- For what fills a model's context, see
  [`ContextUsageGrid`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/context_usage_grid.rs)
  and
  [`ContextTreemap`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/context_treemap.rs)

## Overview

`UsageSummary` is the companion card for spending over time: cost per day
stacked by model, the total with its change on the previous period, the
tokens and cost of each model, and a striped bar against a monthly budget.

## Usage with your data

Build a `UsageHistory` from your report, one `UsageModel` per model with its
tokens and cost for each day so far, and give it a budget:

```rust
use isonomic_ui::*;
use isonomic_ui_extra::usage_meter::{UsageHistory, UsageModel, UsageSummary};

struct Report {
    days: Vec<String>,
    models: Vec<(String, Vec<(f64, f64)>)>,
    previous_cost: f64,
}

fn billing(report: &Report) -> impl IntoElement {
    let history = report.models.iter().fold(
        UsageHistory::new(report.days.iter().cloned())
            .budget(500.)
            .currency("$"),
        |history, (name, days)| history.model(UsageModel::new(name.clone(), days.clone())),
    );
    UsageSummary::new("billing-usage", history)
        .title("Usage")
        .previous_cost(report.previous_cost)
        .budget_label("Monthly budget")
        .on_select_day(|day, _window, _cx| println!("open day {day}"))
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `UsageSummary::new` | `(impl Into<ElementId>, UsageHistory)` | none | The id and the history, which holds each model's tokens and cost for every day. |
| `previous_cost` | `f64` | none | Adds the change on the previous period beside the total. |
| `UsageHistory::budget` | `f64` | none | Adds the budget bar. |
| `UsageHistory::currency` | `impl Into<SharedString>` | `"$"` | The sign put before costs. |
| `warn_at` | `f32` | `0.8` | The share of the budget past which the bar warns. |
| `on_select_day` | `Fn(usize, &mut Window, &mut App)` | none | Runs with the day's index when its bar is pressed. |
| `title` | `impl Into<SharedString>` | `"Usage"` | The heading of the card. |
| `budget_label` | `impl Into<SharedString>` | `"Monthly budget"` | The name of the budget bar. |

The model and day types:

```rust
use isonomic_ui::*;
use isonomic_ui_extra::usage_meter::{UsageHistory, UsageMetric, UsageModel};

fn week() -> UsageHistory {
    let large = UsageModel::new("Large", [(42_000., 1.26), (38_500., 1.15)])
        .color(hsla(0.62, 0.7, 0.55, 1.));
    let small = UsageModel::new("Small", [(120_000., 0.36), (98_000., 0.29)]);
    UsageHistory::new(["Mon", "Tue", "Wed"])
        .model(large)
        .model(small)
        .metric(UsageMetric::Cost)
}
```
