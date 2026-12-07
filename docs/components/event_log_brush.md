# Event log brush

Every event of a run as a dot on a time track, with a brush that narrows
the log underneath to a stretch of time. Each event in the log opens into
its attempts, with how each one ended, how long it took and the error it
stopped on.

## Overview

One view in three layers: a track with a lane per level, errors on top; a
row of toggles and a text field that filter the log by level, by kind and by
words; and the log itself, where the picked event lists its attempts.

## Installation

The event log brush lives in the `isonomic-ui-extra` crate, next to the kit
itself.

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

The log is an entity. Map your run's records to `LogEvent`s, create the log,
and subscribe to hear which event was picked and which window the brush
settled on.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::event_log_brush::{
    AttemptStatus, EventLogBrush, EventLogEvent, LogAttempt, LogEvent, LogLevel,
};

struct Delivery {
    id: SharedString,
    sent_at: f64,
    topic: SharedString,
    tries: Vec<(bool, f64, Option<SharedString>)>,
}

fn to_event(delivery: &Delivery) -> LogEvent {
    let failed = delivery.tries.last().is_some_and(|(ok, _, _)| !ok);
    let level = if failed {
        LogLevel::Error
    } else {
        LogLevel::Info
    };
    let summary = format!("{} delivery", delivery.topic);
    let mut event = LogEvent::new(
        delivery.id.clone(),
        delivery.sent_at,
        level,
        delivery.topic.clone(),
        summary,
    );
    for (ok, millis, error) in &delivery.tries {
        let status = if *ok {
            AttemptStatus::Succeeded
        } else {
            AttemptStatus::Failed
        };
        let mut attempt = LogAttempt::new(status, *millis);
        if let Some(error) = error {
            attempt = attempt.error(error.clone());
        }
        event = event.attempt(attempt);
    }
    event
}

struct Deliveries {
    log: Entity<EventLogBrush>,
    _events: Subscription,
}

impl Deliveries {
    fn new(records: &[Delivery], window: &mut Window, cx: &mut Context<Self>) -> Self {
        let events = records.iter().map(to_event).collect();
        let log = cx.new(|cx| {
            let mut log = EventLogBrush::new("hooks", "Outgoing hooks", events, window, cx)
                .subtitle("Last hour");
            log.set_window(Some((3_000., 3_600.)), cx);
            log
        });
        let events = cx.subscribe(&log, |_: &mut Self, _, event, _cx| match event {
            EventLogEvent::Picked(Some(id)) => println!("opened {id}"),
            EventLogEvent::Picked(None) => println!("closed"),
            EventLogEvent::WindowChanged(window) => println!("window {window:?}"),
        });
        Self {
            log,
            _events: events,
        }
    }
}

impl Render for Deliveries {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        self.log.clone()
    }
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `EventLogBrush::new` | `(id, title, Vec<LogEvent>, &mut Window, &mut Context<Self>)` | none | Events in any order. The title also names the log for screen readers. |
| `subtitle` | `impl Into<SharedString>` | none | A quieter line under the title. |
| `set_window` | `(Option<(f64, f64)>, &mut Context<Self>)` | `None` | Narrow the log to a window of time, in seconds from the start of the run; `None` shows everything. |
| `pick` | `(&str, &mut Context<Self>)` | none | Open the event with this id, as if it had been clicked. |
| `EventLogEvent::Picked` | `Option<SharedString>` | none | Emitted when an event is opened, or with `None` when the pick clears. |
| `EventLogEvent::WindowChanged` | `Option<(f64, f64)>` | none | Emitted when the brush settles on a window, or with `None` when it is cleared. |
| `LogEvent::new` | `(id, at, LogLevel, kind, message)` | none | One event, `at` seconds into the run. The kind, such as `"fetch"`, gets its own filter toggle. |
| `LogEvent::attempt` | `LogAttempt` | none | Add a try at the event's work, first to last. |
| `LogAttempt::new` | `(AttemptStatus, f64)` | none | How a try ended and how many milliseconds it took. |
| `LogAttempt::error` | `impl Into<SharedString>` | none | The error the try ended with. |
| `LogLevel` | `Debug`, `Info`, `Warning`, `Error` | none | Picks the event's lane and colour; errors sit on the top lane. |
| `AttemptStatus` | `Succeeded`, `Failed`, `TimedOut`, `Running` | none | How a try went. |

How the track and the log are driven:

- Drag across the track to draw a window, drag inside it to move it and drag
  one of its edges to resize it; a click on empty track clears it
- A click on a dot opens that event in the log
- With the track focused, Left and Right move the window, Shift with them
  resizes it, Home and End send it to either end and Escape clears it
- In the log, Up and Down move the pick, while Home and End jump to the first
  or the last row
- The text field matches the event's message, kind and id, and the level and kind toggles
  hide whole groups

```rust
use isonomic_ui_extra::event_log_brush::{AttemptStatus, LogAttempt, LogEvent, LogLevel};

fn retried_upload() -> LogEvent {
    // Two tries: a timeout, then a success.
    LogEvent::new(
        "up-17",
        42.5,
        LogLevel::Warning,
        "upload",
        "Uploaded the report",
    )
    .attempt(LogAttempt::new(AttemptStatus::TimedOut, 5_000.).error("no reply in 5 s"))
    .attempt(LogAttempt::new(AttemptStatus::Succeeded, 830.))
}
```

Source: [`event_log_brush.rs`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/event_log_brush.rs)
