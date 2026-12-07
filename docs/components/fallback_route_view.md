# Fallback route view

One request working its way down a list of targets until one answers. The
targets, whether models, providers or regions, sit in the order they are
tried on a rail between the request and the response. Each says what
happened to it, so it is plain which one answered and why the ones before
it did not. Every state is written out in words, not only coloured.

## When to use

- When one call may be served by any of several models, providers or
  regions, and people want to know who replied and what stopped the rest.
- In model routers, gateways, retries across providers, and uptime or
  incident views.

## When not to use

- When a few models all reply in parallel and their replies are set side
  by side: use the attempt comparison list.
- When the whole timeline of one run matters: use the trace timeline.

## Installation

The view lives in the `isonomic-ui-extra` crate, next to the kit itself.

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

Create the view with an id and what was asked, then add the targets in the
order they are tried. Each `RouteAttempt` starts out waiting; set its
status as the request moves along. A note replaces the plain status words,
which suits the error of a failed try.

```rust
use std::time::Duration;

use isonomic_ui::*;
use isonomic_ui_extra::fallback_route_view::{AttemptStatus, FallbackRouteView, RouteAttempt};

fn translate_request() -> impl IntoElement {
    FallbackRouteView::new("translate", "Translate the onboarding email")
        .route("text/balanced")
        .total_cost("$0.0021")
        .attempt(
            RouteAttempt::new("Polyglot XL")
                .provider("East cluster")
                .status(AttemptStatus::Failed)
                .note("Rate limited, 429")
                .elapsed(Duration::from_millis(900)),
        )
        .attempt(
            RouteAttempt::new("Polyglot XL")
                .provider("South cluster")
                .status(AttemptStatus::Answered)
                .elapsed(Duration::from_millis(3100))
                .cost("$0.0021"),
        )
        .attempt(RouteAttempt::new("Polyglot Mini").status(AttemptStatus::Skipped))
}
```

### Offering a retry

`on_retry` adds a "Try again" button that shows only once every target
has failed. Reset the statuses in your handler and send the request again.

```rust
use std::time::Duration;

use isonomic_ui::*;
use isonomic_ui_extra::fallback_route_view::{AttemptStatus, FallbackRouteView, RouteAttempt};

fn all_down() -> impl IntoElement {
    let failed = |region: &str| {
        RouteAttempt::new("Summarizer")
            .provider(region.to_owned())
            .status(AttemptStatus::Failed)
            .note("Timed out")
            .elapsed(Duration::from_secs(10))
    };
    FallbackRouteView::new("summary", "Summarise the incident channel")
        .attempt(failed("Primary"))
        .attempt(failed("Backup"))
        .on_retry(|_window, _cx| println!("send the summary request again"))
}
```

## API reference

### FallbackRouteView

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `FallbackRouteView::new` | `(impl Into<ElementId>, impl Into<SharedString>)` | none | Creates the view from its id and a heading saying what was asked. |
| `route` | `impl Into<SharedString>` | none | The route the request takes, shown on the request row. |
| `attempt` | `RouteAttempt` | none | Adds a target after the ones already added; call once per target. |
| `total_cost` | `impl Into<SharedString>` | none | What the whole request cost, already formatted, shown in the header. |
| `on_retry` | `Fn(&mut Window, &mut App)` | no button | Shows "Try again" once every target has failed. |
| `RouteAttempt::new` | `impl Into<SharedString>` | none | A target by name, waiting for its turn. |
| `RouteAttempt::provider` | `impl Into<SharedString>` | none | Where the target runs, written beside its name. |
| `RouteAttempt::status` | `AttemptStatus` | `Waiting` | What happened to the target. |
| `RouteAttempt::note` | `impl Into<SharedString>` | the status words | Why, in place of the status words; for example an error. |
| `RouteAttempt::elapsed` | `Duration` | none | How long the try took, or has taken so far. |
| `RouteAttempt::cost` | `impl Into<SharedString>` | none | What the try cost, already formatted. |

`AttemptStatus` has five values:

- `Waiting`: not tried yet. Until a target answers, the first waiting one
  reads "Next in line".
- `Trying`: being tried now.
- `Failed`: tried, and it did not answer.
- `Answered`: tried, and it answered.
- `Skipped`: never tried, because an earlier target answered; it reads
  "Not reached".

The header sums up where the request stands from these statuses, such as
"Trying 2 of 4", "Answered on try 2 of 3" or "All 2 failed", and adds up
the time of every try. The view implements `Styled`.

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Tab` | Moves to "Try again" once every target has failed. |
| `Enter` or `Space` | On "Try again": runs `on_retry`. |

## Accessibility

- Every state is written in words ("Failed", "Trying now", "Not
  reached"), and a note can say exactly why, so nothing rests on colour.
- The header states the outcome in a sentence, and the response row says
  where the answer came from, or that there was none.
- Times are written short and in full units, such as "660 ms", "1.6 s" or
  "1 m 05 s".

## Responsive behavior

- The view fills its container up to 480 pixels wide; a long heading is
  cut short so the outcome and the totals keep their room.
- Colours come from the active theme, so light and dark modes follow the
  rest of the app.

## Guides

- [Tool call card](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/tool_call_card.rs):
  how to show the calls an agent makes, one readable row each, with the
  details on demand and a retry when one fails.
- [Model picker](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/model_picker.rs):
  how to let people choose the model a request goes to first.
- [Model router](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/model_router.rs):
  the rules that send each request to a model.
- [Source of the view](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/fallback_route_view.rs).
