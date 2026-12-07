# Chart

Lines, bars, areas, pies, radars, candlesticks and sankey flows in one
module, coloured by the theme, drawn in on first show, with a tooltip for
whatever is under the cursor.

## Import

```rust
use isonomic_ui::component::chart::{
    AreaChart, BarChart, CandlestickChart, LineChart, PieChart, RadarChart, SankeyChart,
};
```

## Chart types

Each chart takes your rows and closures that read their fields. Charts
fill their parent, so give the parent a size.

### LineChart

Points joined by a line, for trends over time.

#### Basic line chart

```rust
use isonomic_ui::component::chart::LineChart;
use isonomic_ui::*;

#[derive(Clone)]
struct Visit {
    day: SharedString,
    count: f64,
}

fn visits(rows: Vec<Visit>) -> impl IntoElement {
    div()
        .h(px(220.))
        .child(LineChart::new(rows).x(|r| r.day.clone()).y(|r| r.count))
}
```

#### Line chart variants

The line is a smooth curve by default. `linear` draws straight segments,
`step_after` draws steps, `dot` marks every point and `stroke` sets the
colour.

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::chart::LineChart;
use isonomic_ui::*;

fn stepped(rows: Vec<(SharedString, f64)>, cx: &App) -> impl IntoElement {
    LineChart::new(rows)
        .x(|(label, _)| label.clone())
        .y(|(_, level)| *level)
        .step_after()
        .dot()
        .stroke(cx.theme().success)
}
```

#### Tick control

`tick_margin(n)` keeps every n-th label on the x axis; `tick_margin(1)`
labels every point.

#### Axes and guides

Shared by line and area charts. `y_axis(true)` adds value labels in a
gutter, or inside with `AxisLabelPlacement::Inside`. `y_tick_count`
and `y_tick_format` set the ticks and their text, `x_tick_count` spreads a
fixed number of x labels, `grid_columns` sets the vertical lines, a
solid grid comes from `grid_dashed(false)`, `reference_line` marks one value
with a dashed line, and `y_padding` sets the room above and below the data.

```rust
use isonomic_ui::component::chart::LineChart;
use isonomic_ui::component::plot::AxisLabelPlacement;
use isonomic_ui::*;

fn temperature(hours: Vec<(SharedString, f64)>) -> impl IntoElement {
    LineChart::new(hours)
        .x(|h| h.0.clone())
        .y(|h| h.1)
        .linear()
        .y_axis(true)
        .y_axis_label_placement(AxisLabelPlacement::Inside)
        .y_tick_count(4)
        .y_tick_format(|deg| format!("{deg:.0} °C"))
        .x_tick_count(4)
        .grid_dashed(false)
        .reference_line(20.)
        .y_padding(8., 8.)
}
```

### BarChart

Rectangles that compare categories, upright or on their side.

#### Basic bar chart

`band` reads the category and `value` its number. `label` writes text on
each bar, `label_axis(false)` hides the category axis, and `fill` colours
each bar from its row.

```rust
use isonomic_ui::component::chart::BarChart;
use isonomic_ui::*;

#[derive(Clone)]
struct Team {
    name: SharedString,
    tickets: f64,
    tint: Hsla,
}

fn tickets_per_team(teams: Vec<Team>) -> impl IntoElement {
    BarChart::new(teams)
        .band(|t| t.name.clone())
        .value(|t| t.tickets)
        .fill(|t, _, _, _| t.tint)
        .label(|t| format!("{}", t.tickets))
}
```

#### Gradient fills, alignment and corners

`fill_gradient` returns two colour stops from the bar's base (0) to its tip
(1); its third argument maps a chart value to that range, for one gradient
across the whole chart. `alignment` picks the side the bars grow from and
`corner_radii` rounds them.

```rust
use isonomic_ui::component::chart::BarChart;
use isonomic_ui::component::plot::shape::BarAlignment;
use isonomic_ui::*;

fn sideways(rows: Vec<(SharedString, f64)>, tone: Hsla) -> impl IntoElement {
    BarChart::new(rows)
        .band(|r| r.0.clone())
        .value(|r| r.1)
        .alignment(BarAlignment::Left)
        .corner_radii(px(3.))
        .fill_gradient(move |_, _, _| {
            [linear_color_stop(tone.opacity(0.25), 0.), linear_color_stop(tone, 1.)]
        })
}
```

#### Negative values

Negative values grow the other way from zero, labels on the empty side.

#### Value axis, labels and spacing

`value_axis` shows the value scale with `value_tick_count` ticks and
`value_tick_format` text. `band_count` lays out room for more bands than
you have yet, `band_tick_count` thins the category labels, `label_color`
colours bar labels, `padding_inner` and `padding_outer` set the gaps, and
`min_length` keeps a stub for zero.

```rust
use isonomic_ui::component::chart::BarChart;
use isonomic_ui::*;

fn this_month(days: Vec<(SharedString, f64)>, ink: Hsla) -> impl IntoElement {
    BarChart::new(days)
        .band(|d| d.0.clone())
        .value(|d| d.1)
        .value_axis(true)
        .value_tick_count(3)
        .value_tick_format(|v| format!("{v:.0} h"))
        .band_count(30)
        .band_tick_count(5)
        .label(|d| format!("{:+.0}", d.1))
        .label_color(move |_| ink)
        .padding_inner(0.5)
        .min_length(2.)
}
```

### AreaChart

A line with the space beneath it filled.

#### Basic and stacked area charts

Each `y` adds a series; the `stroke`, `fill` and `name` after it belong to
that series. A fill can be a colour or a `linear_gradient`.

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::chart::AreaChart;
use isonomic_ui::*;

#[derive(Clone)]
struct Load {
    at: SharedString,
    reads: f64,
    writes: f64,
}

fn disk_load(rows: Vec<Load>, cx: &App) -> impl IntoElement {
    let t = cx.theme();
    AreaChart::new(rows)
        .x(|r| r.at.clone())
        .y(|r| r.reads)
        .name("Reads")
        .stroke(t.chart_1)
        .fill(linear_gradient(
            0.,
            linear_color_stop(t.chart_1.opacity(0.35), 1.),
            linear_color_stop(t.background.opacity(0.2), 0.),
        ))
        .y(|r| r.writes)
        .name("Writes")
        .stroke(t.chart_3)
        .fill(t.chart_3.opacity(0.3))
}
```

#### Pinned axis and unfinished series

`y_domain` fixes the value range instead of fitting from zero, and
`point_count` leaves room for points still to come. Line charts take both.
Prefer `linear` in a tight range, where a curve can overshoot.

```rust
use isonomic_ui::component::chart::AreaChart;
use isonomic_ui::*;

fn battery_today(minutes: Vec<(SharedString, f64)>) -> impl IntoElement {
    AreaChart::new(minutes)
        .x(|m| m.0.clone())
        .y(|m| m.1)
        .linear()
        .y_domain(3.2, 4.2)
        .point_count(1440)
        .x_axis(false)
        .grid(false)
}
```

### PieChart

Slices of a circle, for parts of a whole. `inner_radius` (pixels) or
`inner_radius_ratio` (share of the ring) makes a donut, `pad_angle` adds
gaps and `color` colours each slice.

```rust
use isonomic_ui::component::chart::PieChart;
use isonomic_ui::*;

#[derive(Clone)]
struct Slice {
    kind: SharedString,
    bytes: f32,
    tint: Hsla,
}

fn storage(slices: Vec<Slice>) -> impl IntoElement {
    PieChart::new(slices)
        .value(|s| s.bytes)
        .color(|s| s.tint)
        .outer_radius(90.)
        .inner_radius_ratio(0.6)
        .pad_angle(0.03)
}
```

### RadarChart

Several measures around a centre, one polygon per series. Each `value`
adds a series with its own `stroke` and `fill`. `label` takes text or any
element, `dot` marks the corners, and `max_value`, `grid_levels` and
`outer_radius` shape the rings.

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::chart::RadarChart;
use isonomic_ui::*;

#[derive(Clone)]
struct Trait {
    axis: SharedString,
    ours: f64,
    rival: f64,
}

fn compare(rows: Vec<Trait>, cx: &App) -> impl IntoElement {
    RadarChart::new(rows)
        .label(|r| r.axis.clone())
        .value(|r| r.ours)
        .stroke(cx.theme().chart_2)
        .fill(cx.theme().chart_2.opacity(0.2))
        .value(|r| r.rival)
        .stroke(cx.theme().chart_4)
        .dot()
        .max_value(10.)
        .grid_levels(5)
}
```

### CandlestickChart

Open, high, low and close per period. `body_width_ratio` narrows the
bodies, and `bullish` and `bearish` swap the rise and fall colours.

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::chart::CandlestickChart;
use isonomic_ui::*;

#[derive(Clone)]
struct Session {
    week: SharedString,
    first: f64,
    peak: f64,
    floor: f64,
    last: f64,
}

fn weekly(rows: Vec<Session>, cx: &App) -> impl IntoElement {
    CandlestickChart::new(rows)
        .x(|s| s.week.clone())
        .open(|s| s.first)
        .high(|s| s.peak)
        .low(|s| s.floor)
        .close(|s| s.last)
        .body_width_ratio(0.5)
        .bullish(cx.theme().danger)
        .bearish(cx.theme().success)
}
```

### SankeyChart

Flows between nodes. Links point at nodes by index. `node_align`,
`node_width`, `node_padding`, `link_opacity` and `value_scale` shape the
layout, and `labels` writes several lines per node, each a `SankeyLabel`.

```rust
use isonomic_ui::component::chart::{SankeyChart, SankeyLabel};
use isonomic_ui::component::plot::shape::{SankeyAlign, SankeyLink, SankeyValueScale};
use isonomic_ui::*;

fn energy(muted: Hsla) -> impl IntoElement {
    let nodes: Vec<SharedString> = vec!["Solar".into(), "Grid".into(), "Home".into()];
    let links = [SankeyLink::new(0, 2, 6.5), SankeyLink::new(1, 2, 3.1)];
    SankeyChart::new(nodes, links)
        .node_align(SankeyAlign::Left)
        .node_width(8.)
        .link_opacity(0.4)
        .value_scale(SankeyValueScale::Sqrt)
        .labels(move |name, kwh| {
            vec![
                SankeyLabel::new(format!("{kwh:.1} kWh")),
                SankeyLabel::new(name.clone()).color(muted),
            ]
        })
}
```

## Hover and tooltips

Every chart follows the cursor with no setup: a crosshair and dots on
lines and areas, a band on bars and candles, a lifted pie slice, a dot on
each radar polygon, and lit links on a sankey. `name` names a series in
the tooltip.

### Tooltip content

`tooltip_title`, `tooltip_value` and `tooltip_value_color` rewrite the
tooltip from the hovered row. On pie and sankey charts, `tooltip_name`
names the row. `tooltip_content` replaces the whole box.

```rust
use isonomic_ui::component::chart::BarChart;
use isonomic_ui::*;

fn profit(rows: Vec<(SharedString, f64)>, up: Hsla, down: Hsla) -> impl IntoElement {
    BarChart::new(rows)
        .band(|r| r.0.clone())
        .value(|r| r.1)
        .tooltip_title(|r| format!("Quarter {}", r.0).into())
        .tooltip_value(|_, v| format!("{v:+.1} k").into())
        .tooltip_value_color(move |_, v| if v >= 0. { up } else { down })
}
```

### Identity

Hover state and caches are keyed on an id taken from where the chart is
built; give sibling charts built by one line their own `id`.

```rust
use isonomic_ui::component::chart::PieChart;
use isonomic_ui::*;

fn small_pies(sets: Vec<Vec<f32>>) -> Vec<impl IntoElement> {
    sets.into_iter()
        .enumerate()
        .map(|(ix, set)| PieChart::new(set).value(|v| *v).id(("mini-pie", ix)))
        .collect()
}
```

### Turning it off

`interactive(false)` removes hover, for decorative charts or charts under
other controls.

### Motion

Hover marks glide on the theme's springs and fade in and out; with
reduced motion on, they jump instead.

### Appear

Data draws in once per id: lines sweep from the left, bars grow, a pie
sweeps round, a radar grows from its centre. `appear_key` replays it when
the chart shows something new, `appear(false)` skips it, and
`PlotAppearScope` keeps charts in a scrolling list from drawing in again.

```rust
use isonomic_ui::component::chart::LineChart;
use isonomic_ui::component::plot::PlotAppearScope;
use isonomic_ui::*;

fn per_sensor(sensor: SharedString, rows: Vec<f64>) -> impl IntoElement {
    let chart = LineChart::new(rows)
        .x(|v| format!("{v}"))
        .y(|v| *v)
        .appear_key(sensor.clone());
    PlotAppearScope::new(sensor, div().child(chart))
}
```

### Caching

Shapes are kept between frames while data and size stay the same; the
cache follows the id.

### Custom plots

Your own plot implements the `Plot` trait from `isonomic_ui::component::plot`
and builds its overlay with `Tooltip`, which glides and fades on its own.

```rust
use isonomic_ui::component::plot::tooltip::{CrossLine, Tooltip};
use isonomic_ui::*;

fn overlay(cursor: Point<Pixels>, area: Size<Pixels>, swatch: Hsla) -> Tooltip {
    Tooltip::new(cursor, area)
        .cross_line(CrossLine::new(cursor).band(px(16.)))
        .title("Week 12")
        .row(swatch, "Builds", "84")
        .plain_row("Failed", "3")
}
```

## Data structures

Rows are any `Clone` type; the closures pick the fields. Sankey links are
`SankeyLink { source, target, value }` from `isonomic_ui::component::plot::shape`.

### Example data types

```rust
use isonomic_ui::*;

#[derive(Clone)]
struct Reading {
    taken: SharedString,
    indoor: f64,
    outdoor: f64,
}

#[derive(Clone)]
struct Day {
    date: SharedString,
    ohlc: [f64; 4],
    shares: u64,
}
```

## Chart configuration

### Container setup

```rust
use isonomic_ui::component::{ActiveTheme as _, v_flex};
use isonomic_ui::*;

fn chart_card(heading: &str, chart: impl IntoElement, cx: &App) -> impl IntoElement {
    v_flex()
        .p_4()
        .gap_2()
        .border_1()
        .border_color(cx.theme().border)
        .rounded(cx.theme().radius_lg)
        .child(heading.to_owned())
        .child(div().h(px(240.)).child(chart))
}
```

### Theme integration

Charts use `chart_1` to `chart_5` from `cx.theme()` by default; pass any
of them, or any `Hsla`, to `stroke`, `fill` or `color`.

## API Reference

- [`LineChart`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/chart/line_chart.rs)
- [`BarChart`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/chart/bar_chart.rs)
- [`AreaChart`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/chart/area_chart.rs)
- [`PieChart`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/chart/pie_chart.rs)
- [`RadarChart`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/chart/radar_chart.rs)
- [`CandlestickChart`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/chart/candlestick_chart.rs)
- [`SankeyChart`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/chart/sankey_chart.rs)

## Examples

### A small dashboard

```rust
use isonomic_ui::component::chart::{BarChart, PieChart};
use isonomic_ui::component::h_flex;
use isonomic_ui::*;

#[derive(Clone)]
struct Store {
    city: SharedString,
    sales: f64,
    tint: Hsla,
}

fn dashboard(stores: Vec<Store>) -> impl IntoElement {
    h_flex()
        .h(px(200.))
        .gap_4()
        .child(PieChart::new(stores.clone()).value(|s| s.sales as f32).color(|s| s.tint))
        .child(BarChart::new(stores).band(|s| s.city.clone()).value(|s| s.sales))
}
```

### Several series over time

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::chart::AreaChart;
use isonomic_ui::*;

fn climate(rows: Vec<(SharedString, f64, f64)>, cx: &App) -> impl IntoElement {
    let t = cx.theme();
    AreaChart::new(rows)
        .x(|r| r.0.clone())
        .y(|r| r.1)
        .name("Indoor")
        .stroke(t.chart_2)
        .fill(t.chart_2.opacity(0.25))
        .y(|r| r.2)
        .name("Outdoor")
        .stroke(t.chart_5)
        .fill(t.chart_5.opacity(0.25))
        .tick_margin(4)
}
```

### Prices and volume

```rust
use isonomic_ui::component::chart::{BarChart, CandlestickChart};
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

fn market(days: Vec<(SharedString, [f64; 4], f64)>) -> impl IntoElement {
    let candles = CandlestickChart::new(days.clone())
        .x(|d| d.0.clone())
        .open(|d| d.1[0])
        .high(|d| d.1[1])
        .low(|d| d.1[2])
        .close(|d| d.1[3]);
    let volume = BarChart::new(days)
        .band(|d| d.0.clone())
        .value(|d| d.2);
    v_flex()
        .gap_2()
        .child(div().h(px(180.)).child(candles))
        .child(div().h(px(80.)).child(volume))
}
```

## Customization options

### Color schemes

Prefer theme colours, which follow light and dark modes, or index your
own palette in `fill` or `color`.

### Responsive design

Charts take their parent's size: give the parent `flex_1`, `w_full` and a
`min_h`/`max_h` and the chart follows.

### Grid and axis styling

By default: a dashed grid in the theme's grid colour, x labels thinned by
`tick_margin`, and values from zero.

## Performance considerations

### Large datasets

Thin long series, and their labels, before handing them over.

```rust
use isonomic_ui::component::chart::LineChart;
use isonomic_ui::*;

fn thinned(samples: &[(SharedString, f64)]) -> impl IntoElement {
    let every_tenth: Vec<_> = samples.iter().step_by(10).cloned().collect();
    LineChart::new(every_tenth).x(|s| s.0.clone()).y(|s| s.1).tick_margin(4)
}
```

### Memory optimization

Read fields directly in the closures, and clone only the label text.

## Integration examples

### With state management

```rust
use isonomic_ui::component::chart::{BarChart, LineChart};
use isonomic_ui::*;

struct Metrics {
    rows: Vec<(SharedString, f64)>,
    as_bars: bool,
}

impl Render for Metrics {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let rows = self.rows.clone();
        if self.as_bars {
            BarChart::new(rows).band(|r| r.0.clone()).value(|r| r.1).into_any_element()
        } else {
            LineChart::new(rows).x(|r| r.0.clone()).y(|r| r.1).into_any_element()
        }
    }
}
```

### Real-time updates

Push rows, drop the oldest and notify; the chart redraws in place.

```rust
use isonomic_ui::component::chart::LineChart;
use isonomic_ui::*;

struct Ticker {
    window: Vec<(SharedString, f64)>,
}

impl Ticker {
    fn push(&mut self, label: SharedString, price: f64, cx: &mut Context<Self>) {
        self.window.push((label, price));
        if self.window.len() > 120 {
            self.window.remove(0);
        }
        cx.notify();
    }
}

impl Render for Ticker {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        LineChart::new(self.window.clone()).x(|p| p.0.clone()).y(|p| p.1).linear()
    }
}
```

## Overview

The radar chart also scores people or models across several axes: a
filled polygon for the group, a dashed outline for the bar to meet, and a
dot per member on every spoke.

## Installation

Everything on this page lives in the `isonomic-ui` crate.

Cargo.toml

```toml
[dependencies]
isonomic-ui = { git = "https://github.com/isonomic-org/isonomic-ui-kit" }
```

cargo add

```sh
cargo add isonomic-ui --git https://github.com/isonomic-org/isonomic-ui-kit
```

## Usage with your data

```rust
use isonomic_ui::component::chart::RadarChart;
use isonomic_ui::*;

#[derive(Clone)]
struct Skill {
    name: SharedString,
    team: f64,
    bar: f64,
    people: Vec<f64>,
}

fn skills(rows: Vec<Skill>, colors: Vec<Hsla>) -> impl IntoElement {
    RadarChart::new(rows)
        .label(|s| s.name.clone())
        .value(|s| s.team)
        .name("Team average")
        .target(|s| s.bar)
        .member_dots(|s| s.people.clone())
        .member_colors(colors)
        .max_value(4.)
        .grid_levels(4)
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `label` | `Fn(&T) -> impl Into<RadarLabel>` | none | Names each spoke, starting at twelve o'clock; text or an element. |
| `value` | `Fn(&T) -> Y` | none | Adds a filled series, such as a team average. |
| `max_value` | `Y` | largest value | The value of the outer ring. |
| `grid_levels` | `usize` | `4` | How many rings the grid draws. |
| `target` / `target_stroke` | `Fn(&T) -> Y` / `Hsla` | none | A dashed outline to measure against, and its colour. |
| `member_dots` | `Fn(&T) -> Vec<Y>` | none | One dot per member on each spoke, in the same order every time. |
| `member_colors` | `IntoIterator<Item = impl Into<Hsla>>` | muted | Colours for the member dots, by member. |
| `name` | `impl Into<SharedString>` | none | The series name in the tooltip. |
| `interactive` | `bool` | `true` | Turns hover and the tooltip on or off. |
