# Progress

Indicators that show how much of a task is done. The kit has three:

- **[Progress](#progress)**: a horizontal bar that fills from the start edge
- **[ProgressCircle](#progresscircle)**: a ring that fills clockwise
- **[SegmentedBar](#usage-with-your-data)**: one bar split into coloured
  parts of a total

The bar and the ring glide to a new value instead of jumping, both have a
loading mode for work of unknown length, and all three take their colours
from the active theme unless you pick your own.

## Progress

```rust
use isonomic_ui::component::progress::Progress;
```

### Usage

Give the bar an id and a percentage between 0 and 100:

```rust
use isonomic_ui::component::progress::Progress;
use isonomic_ui::*;

fn sync_bar() -> impl IntoElement {
    Progress::new("sync").value(60.)
}
```

### Different progress values

Values outside 0 to 100 are clamped, so an empty and a full bar are just
the two ends:

```rust
use isonomic_ui::component::progress::Progress;
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

fn steps() -> impl IntoElement {
    v_flex()
        .gap_3()
        .children([0., 30., 85., 100.].map(|percent: f32| {
            Progress::new(SharedString::from(format!("step-{percent}"))).value(percent)
        }))
}
```

### Loading state

`loading(true)` swaps the fill for a sweeping band, for work whose length
is not known yet. The value is ignored while it is on, so the same bar can
switch between the two:

```rust
use isonomic_ui::component::progress::Progress;
use isonomic_ui::*;

fn unknown_length() -> impl IntoElement {
    Progress::new("indexing").loading(true)
}

fn either(measuring: bool, percent: f32) -> impl IntoElement {
    Progress::new("export").loading(measuring).value(percent)
}
```

### Sizes

`Progress` implements `Sizable`. The default is a thin 4 px rule:

```rust
use isonomic_ui::component::Sizable as _;
use isonomic_ui::component::progress::Progress;
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

fn sizes() -> impl IntoElement {
    v_flex()
        .gap_3()
        .child(Progress::new("tiny").value(40.).xsmall()) // 2 px
        .child(Progress::new("compact").value(40.).small()) // 3 px
        .child(Progress::new("regular").value(40.)) // 4 px
        .child(Progress::new("headline").value(40.).large()) // 6 px
}
```

### Custom style

`Progress` implements `Styled`, so its height, corners and border can be
changed, and `color` sets the fill:

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::progress::Progress;
use isonomic_ui::*;

fn quota(cx: &App) -> impl IntoElement {
    Progress::new("quota")
        .value(48.)
        .h(px(12.))
        .rounded(px(3.))
        .color(cx.theme().success)
        .border_1()
        .border_color(cx.theme().border)
}
```

Stripes over the fill mark an amount that is still an estimate:

```rust
use isonomic_ui::component::progress::Progress;
use isonomic_ui::*;

fn estimate() -> impl IntoElement {
    Progress::new("estimate")
        .value(70.)
        .striped(true)
        .accessibility_label("Estimated print run")
}
```

### Dynamic progress updates

Keep the value in your view and render the bar from it; each change slides
the fill to its new width.

```rust
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::component::progress::Progress;
use isonomic_ui::component::{IconName, h_flex, v_flex};
use isonomic_ui::*;

struct Backup {
    percent: f32,
    waiting: bool,
}

impl Render for Backup {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let controls = h_flex()
            .gap_2()
            .child(
                Button::new("wait")
                    .label("Waiting")
                    .outline()
                    .on_click(cx.listener(|this, _, _window, cx| {
                        this.waiting = !this.waiting;
                        cx.notify();
                    })),
            )
            .child(
                Button::new("more")
                    .icon(IconName::Plus)
                    .on_click(cx.listener(|this, _, _window, cx| {
                        this.percent = (this.percent + 20.).min(100.);
                        cx.notify();
                    })),
            );
        v_flex().gap_3().child(controls).child(
            Progress::new("backup")
                .value(self.percent)
                .loading(self.waiting),
        )
    }
}
```

### API Reference

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `Progress::new` | `impl Into<ElementId>` | none | Creates a bar; the id keeps its glide between renders. |
| `value` | `f32` | `0.0` | The percentage done, clamped to 0 to 100. |
| `loading` | `bool` | `false` | Shows the sweeping band and ignores `value`. |
| `color` | `impl Into<Hsla>` | theme `progress_bar` | The fill colour. |
| `striped` | `bool` | `false` | Diagonal stripes over the fill. |
| `accessibility_label` | `impl Into<SharedString>` | none | The name screen readers give the bar. |
| `xsmall` / `small` / `large` | `Sizable` | medium | A preset height. |
| Styled methods | `Styled` | none | Height, corners, border and the rest. |

## ProgressCircle

A ring that fills as work moves on. It fits where a bar would be too wide:
next to a label, in a row of a list or on a download button.

```rust
use isonomic_ui::component::progress::ProgressCircle;
```

### Usage

```rust
use isonomic_ui::component::progress::ProgressCircle;
use isonomic_ui::*;

fn ring() -> impl IntoElement {
    ProgressCircle::new("render-ring").value(35.)
}
```

### Loading state

With `loading(true)` an arc turns round the ring and the value is ignored:

```rust
use isonomic_ui::component::progress::ProgressCircle;
use isonomic_ui::*;

fn spinning() -> impl IntoElement {
    ProgressCircle::new("connecting").loading(true)
}

fn ring_for(pending: bool, percent: f32) -> impl IntoElement {
    ProgressCircle::new("transcode")
        .loading(pending)
        .value(percent)
}
```

### Sizes

`ProgressCircle` implements `Sizable`, and the `Styled` size methods set
any other size:

```rust
use isonomic_ui::component::Sizable as _;
use isonomic_ui::component::h_flex;
use isonomic_ui::component::progress::ProgressCircle;
use isonomic_ui::*;

fn ring_sizes() -> impl IntoElement {
    h_flex()
        .gap_3()
        .child(ProgressCircle::new("ring-xs").value(60.).xsmall()) // 8 px
        .child(ProgressCircle::new("ring-sm").value(60.).small()) // 12 px
        .child(ProgressCircle::new("ring-md").value(60.)) // 16 px
        .child(ProgressCircle::new("ring-lg").value(60.).large()) // 20 px
        .child(ProgressCircle::new("ring-big").value(60.).size_16()) // 64 px
}
```

### Custom color

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::h_flex;
use isonomic_ui::component::progress::ProgressCircle;
use isonomic_ui::*;

fn coloured(cx: &App) -> impl IntoElement {
    h_flex()
        .gap_3()
        .child(
            ProgressCircle::new("healthy")
                .value(90.)
                .color(cx.theme().success),
        )
        .child(
            ProgressCircle::new("slow")
                .value(45.)
                .color(cx.theme().warning),
        )
        .child(
            ProgressCircle::new("failing")
                .value(15.)
                .color(cx.theme().danger),
        )
}
```

### With inner content

`ProgressCircle` implements `ParentElement`, so text or an icon can sit in
the middle of the ring:

```rust
use isonomic_ui::component::progress::ProgressCircle;
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

fn labelled_ring(percent: f32) -> impl IntoElement {
    ProgressCircle::new("score-ring")
        .value(percent)
        .size_20()
        .child(
            v_flex()
                .size_full()
                .items_center()
                .justify_center()
                .child(div().text_lg().child(format!("{percent:.0}%")))
                .child(div().text_xs().child("checked")),
        )
}
```

### Inline with label

```rust
use isonomic_ui::component::h_flex;
use isonomic_ui::component::progress::ProgressCircle;
use isonomic_ui::*;

fn uploading(percent: f32) -> impl IntoElement {
    h_flex()
        .gap_2()
        .items_center()
        .child(ProgressCircle::new("photo-upload").value(percent).size_4())
        .child("Uploading 12 photos")
}
```

### API Reference

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `ProgressCircle::new` | `impl Into<ElementId>` | none | Creates a ring. |
| `value` | `f32` | `0.0` | The percentage done, clamped to 0 to 100. |
| `loading` | `bool` | `false` | Turns an arc round the ring and ignores `value`. |
| `color` | `impl Into<Hsla>` | theme `progress_bar` | The arc colour; the track is the same colour, faded. |
| `accessibility_label` | `impl Into<SharedString>` | none | The name screen readers give the ring. |
| `xsmall` / `small` / `large` | `Sizable` | medium | A preset size. |
| `size`, `size_20`, ... | `Styled` | none | Any other size. |
| `child` | `ParentElement` | none | Content in the middle of the ring. |

## Examples

### File upload

```rust
use isonomic_ui::component::progress::Progress;
use isonomic_ui::component::{h_flex, v_flex};
use isonomic_ui::*;

struct Upload {
    sent: u64,
    size: u64,
}

impl Upload {
    fn percent(&self) -> f32 {
        if self.size == 0 {
            return 0.;
        }
        self.sent as f32 * 100. / self.size as f32
    }
}

impl Render for Upload {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let percent = self.percent();
        v_flex()
            .gap_2()
            .child(
                h_flex()
                    .justify_between()
                    .child("report.pdf")
                    .child(format!("{percent:.0}%")),
            )
            .child(Progress::new("report-upload").value(percent))
    }
}
```

### Starting up with a loading state

The ring and the bar can share one flag while the app has not measured its
work yet:

```rust
use isonomic_ui::component::progress::{Progress, ProgressCircle};
use isonomic_ui::component::{h_flex, v_flex};
use isonomic_ui::*;

struct Startup {
    measuring: bool,
    percent: f32,
}

impl Render for Startup {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let status = if self.measuring {
            "Checking files"
        } else {
            "Loading workspace"
        };
        v_flex()
            .gap_3()
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(
                        ProgressCircle::new("startup-ring")
                            .loading(self.measuring)
                            .value(self.percent)
                            .size_4(),
                    )
                    .child(status),
            )
            .child(
                Progress::new("startup-bar")
                    .loading(self.measuring)
                    .value(self.percent),
            )
    }
}
```

### Process with several steps

One bar for the whole job and a smaller one for the current step:

```rust
use isonomic_ui::component::Sizable as _;
use isonomic_ui::component::progress::Progress;
use isonomic_ui::component::{h_flex, v_flex};
use isonomic_ui::*;

struct Migration {
    done_tables: usize,
    tables: usize,
    table_percent: f32,
}

impl Migration {
    fn overall(&self) -> f32 {
        if self.tables == 0 {
            return 0.;
        }
        (self.done_tables as f32 * 100. + self.table_percent) / self.tables as f32
    }
}

impl Render for Migration {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let overall = self.overall();
        v_flex()
            .gap_2()
            .child(
                h_flex()
                    .justify_between()
                    .child(format!("Table {} of {}", self.done_tables + 1, self.tables))
                    .child(format!("{overall:.0}%")),
            )
            .child(Progress::new("migration").value(overall))
            .child(Progress::new("table").value(self.table_percent).small())
    }
}
```

## Overview

Bars for work moving toward done and for a level against a limit, in any
colour, with stripes on request, plus a `SegmentedBar` that stacks several
parts of one total in a single row.

## Installation

Add the kit to your application. Everything on this page lives in the
`isonomic-ui` crate.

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

A rate limit as a bar that turns to the warning colour when little is
left, and the parts of a context window as a stacked bar:

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::progress::{BarSegment, Progress, SegmentedBar};
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

struct Limit {
    remaining: u32,
    allowed: u32,
}

fn limits(limit: &Limit, cx: &App) -> impl IntoElement {
    let percent = limit.remaining as f32 * 100. / limit.allowed.max(1) as f32;
    let colour = if percent < 20. {
        cx.theme().warning
    } else {
        cx.theme().primary
    };
    let context = SegmentedBar::new("context-window", 128_000.)
        .label("Context window")
        .segment(BarSegment::new("Instructions", 6_000., cx.theme().chart_1))
        .segment(BarSegment::new("Files", 41_000., cx.theme().chart_2))
        .segment(BarSegment::new("Conversation", 23_500., cx.theme().chart_3));
    v_flex()
        .gap_3()
        .child(
            Progress::new("requests-left")
                .value(percent)
                .color(colour)
                .striped(true)
                .accessibility_label("Requests left"),
        )
        .child(context)
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `Progress::value` | `f32` | `0.0` | The current amount, as a percentage. |
| `Progress::color` | `impl Into<Hsla>` | theme `progress_bar` | Any colour for the fill, such as a theme status colour. |
| `Progress::xsmall` / `small` / `large` | `Sizable` | medium | 2, 3, 4 or 6 px tall. |
| `Progress::striped` | `bool` | `false` | Diagonal stripes on the fill. |
| `Progress::accessibility_label` | `impl Into<SharedString>` | none | The accessible name. |
| `SegmentedBar::new` | `(impl Into<ElementId>, f64)` | none | A bar whose full width stands for the given maximum. |
| `SegmentedBar::segment` / `segments` | `BarSegment` | none | The parts, in order: `BarSegment::new(label, value, colour)`. |
| `SegmentedBar::label` | `impl Into<SharedString>` | `"Breakdown"` | The accessible name. |
| `SegmentedBar::value_text` | `impl Into<SharedString>` | each part with its amount | The spoken value, such as "1,540 of 4,000 sheets". |
| `SegmentedBar::striped` | `bool` | `false` | Stripes over the parts. |

The bar fills from the right in a right-to-left layout.
