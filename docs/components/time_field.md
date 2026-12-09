# TimeField

A field for a time of day made of separate segments: the hour, the minute,
an optional second and, on a 12-hour clock, AM or PM. The keyboard edits one
segment at a time, and the digits have equal widths so the field does not
change size while someone types. The kit's date and time pickers use the
same segments to edit their times.

## Import

```rust
use isonomic_ui::component::time_field::{
    HourCycle, TimeField, TimeFieldEvent, TimeFieldState, TimePrecision,
};
```

## Usage

### Basic Time Field

The time lives in a `TimeFieldState` entity. Create it with `cx.new` and
pass a reference to `TimeField::new` when you render.

```rust
use isonomic_ui::component::time_field::{TimeField, TimeFieldState};
use isonomic_ui::*;

struct Alarm {
    wake: Entity<TimeFieldState>,
}

impl Alarm {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let wake = cx.new(|cx| TimeFieldState::new(window, cx));
        Self { wake }
    }
}

impl Render for Alarm {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        TimeField::new(&self.wake).accessibility_label("Wake-up time")
    }
}
```

A new field shows `00:00`. `set_time` takes a `chrono::NaiveTime` and puts
it in the field without sending a change event; `time` reads the current
value back. Here a second field is set to match the first:

```rust
use isonomic_ui::component::time_field::TimeFieldState;
use isonomic_ui::*;

fn match_start(
    start: &Entity<TimeFieldState>,
    end: &Entity<TimeFieldState>,
    window: &mut Window,
    cx: &mut App,
) {
    let time = start.read(cx).time();
    end.update(cx, |end, cx| end.set_time(time, window, cx));
}
```

### With Seconds

`TimePrecision::Second` adds a seconds segment, as in `14:05:30`.

```rust
use isonomic_ui::component::time_field::{TimeFieldState, TimePrecision};
use isonomic_ui::*;

fn lap_time(window: &mut Window, cx: &mut App) -> Entity<TimeFieldState> {
    cx.new(|cx| TimeFieldState::new(window, cx).precision(TimePrecision::Second))
}
```

### 12-Hour Clock

The default clock runs from `00` to `23` (`HourCycle::H23`). With
`HourCycle::H12` the hour runs from `12` through `11` and an AM/PM segment
follows, as in `02:05 PM`.

```rust
use isonomic_ui::component::time_field::{HourCycle, TimeFieldState};
use isonomic_ui::*;

fn pickup(window: &mut Window, cx: &mut App) -> Entity<TimeFieldState> {
    cx.new(|cx| TimeFieldState::new(window, cx).hour_cycle(HourCycle::H12))
}
```

Both settings can also change later, through `set_precision` and
`set_hour_cycle` on the state.

### Sizes, Disabled and Invalid

The field takes the kit's sizes through `Sizable` and can be disabled.
`invalid(true)` draws the error style for a result your own code worked out;
the field still accepts every edit.

```rust
use isonomic_ui::component::time_field::{TimeField, TimeFieldState};
use isonomic_ui::component::{Disableable as _, Sizable as _, v_flex};
use isonomic_ui::*;

fn variants(state: &Entity<TimeFieldState>, outside_hours: bool) -> impl IntoElement {
    v_flex()
        .gap_3()
        .child(TimeField::new(state).small())
        .child(TimeField::new(state).large())
        .child(TimeField::new(state).disabled(true))
        .child(TimeField::new(state).invalid(outside_hours))
}
```

## Handle Changes

Each edit made by the user sends `TimeFieldEvent::Change` carrying the new
time. Subscribe to the state and keep the subscription on your view.

```rust
use isonomic_ui::component::time_field::{TimeField, TimeFieldEvent, TimeFieldState};
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

struct Departure {
    leaves: Entity<TimeFieldState>,
    summary: SharedString,
    _changes: Subscription,
}

impl Departure {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let leaves = cx.new(|cx| TimeFieldState::new(window, cx));
        let changes = cx.subscribe(&leaves, |this, _, event: &TimeFieldEvent, cx| {
            let TimeFieldEvent::Change(time) = event;
            this.summary = format!("Leaves at {time}").into();
            cx.notify();
        });
        Self {
            leaves,
            summary: "Not set".into(),
            _changes: changes,
        }
    }
}

impl Render for Departure {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .gap_2()
            .child(TimeField::new(&self.leaves).accessibility_label("Departure"))
            .child(self.summary.clone())
    }
}
```

## Keyboard

| Key | Action |
| --- | --- |
| `Up` / `Down` | Steps the selected segment, wrapping round without touching the next one |
| `Left` / `Right` | Selects the previous or next segment |
| `Tab` / `Shift-Tab` | Selects the next or previous segment, and leaves the field after the last |
| `0`–`9` | Types into the selected segment, moving on when no further digit fits |
| `a` / `p` | Chooses AM or PM when the clock has twelve hours |
| `Backspace` / `Delete` | Resets the selected segment |

Source: [`time_field.rs`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/time/time_field.rs)
