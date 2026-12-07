# DatePicker

A field that opens a calendar in a popup. It picks one day or a span of
days, can edit a time of day too, formats the value its own way, rules out
days that may not be chosen and offers shortcuts such as "Last 7 days".

## Import

```rust
use isonomic_ui::component::calendar::{Date, Matcher};
use isonomic_ui::component::date_picker::{
    DatePicker, DatePickerEvent, DatePickerState, DateRangePreset, DateTime,
};
use isonomic_ui::component::time_field::{HourCycle, TimePrecision};
```

Dates are `chrono::NaiveDate` values. The examples below parse them from
text so they need nothing else; add `chrono` to your own crate to build them
any other way.

## Usage

### Basic Date Picker

The value lives in a `DatePickerState` entity. Create it once in your view's
constructor and render a `DatePicker` from it.

```rust
use isonomic_ui::component::date_picker::{DatePicker, DatePickerState};
use isonomic_ui::*;

struct Form {
    due: Entity<DatePickerState>,
}

impl Form {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            due: cx.new(|cx| DatePickerState::new(window, cx)),
        }
    }
}

impl Render for Form {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        DatePicker::new(&self.due)
    }
}
```

### With Initial Date

`set_date` takes anything that turns into a `Date`: one day, or a pair of
days for a span.

```rust
use isonomic_ui::component::calendar::Date;
use isonomic_ui::component::date_picker::DatePickerState;
use isonomic_ui::*;

fn launch_day(window: &mut Window, cx: &mut App) -> Entity<DatePickerState> {
    cx.new(|cx| {
        let mut state = DatePickerState::new(window, cx);
        state.set_date(Date::Single("2026-03-02".parse().ok()), window, cx);
        state
    })
}
```

### Date Range Picker

`DatePickerState::range` picks a first and a last day. Two months side by
side make long spans easier.

```rust
use isonomic_ui::component::calendar::Date;
use isonomic_ui::component::date_picker::{DatePicker, DatePickerState};
use isonomic_ui::*;

fn stay(window: &mut Window, cx: &mut App) -> Entity<DatePickerState> {
    cx.new(|cx| {
        let mut state = DatePickerState::range(window, cx);
        let stay = Date::Range("2026-07-10".parse().ok(), "2026-07-17".parse().ok());
        state.set_date(stay, window, cx);
        state
    })
}

fn stay_field(state: &Entity<DatePickerState>) -> impl IntoElement {
    DatePicker::new(state).number_of_months(2)
}
```

### Date and Time

With a `time_precision` the popup shows a time field under the calendar and
stays open after a day is picked, so the time can be set next, and each
change is emitted straight away. Clicking the chosen day again, Enter, Escape or a
click outside closes it. Hours run on a 24-hour clock unless `hour_cycle`
asks for 12 hours with an AM/PM segment, and `default_time` is the time a
day gets before it is edited.

```rust
use isonomic_ui::component::date_picker::{DatePickerState, DateTime};
use isonomic_ui::component::time_field::{HourCycle, TimePrecision};
use isonomic_ui::*;

fn meeting(window: &mut Window, cx: &mut App) -> Entity<DatePickerState> {
    cx.new(|cx| {
        let state = DatePickerState::new(window, cx)
            .time_precision(TimePrecision::Minute)
            .hour_cycle(HourCycle::H12);
        match "14:30:00".parse() {
            Ok(time) => state.default_time(time),
            Err(_) => state,
        }
    })
}

fn read_meeting(state: &Entity<DatePickerState>, cx: &App) -> Option<String> {
    match state.read(cx).date_time() {
        DateTime::Single(Some(at)) => Some(at.format("%A %-d %B, %-I:%M %p").to_string()),
        _ => None,
    }
}
```

`date_time` and `set_date_time` read and write the whole value; `date` and
`set_date` keep the time. A range picker edits days only: for a span with
times, put two single pickers side by side.

### With Custom Date Format

`date_format` takes a strftime pattern for the value shown in the field.

```rust
use isonomic_ui::component::date_picker::DatePickerState;
use isonomic_ui::*;

fn written_out(window: &mut Window, cx: &mut App) -> Entity<DatePickerState> {
    cx.new(|cx| DatePickerState::new(window, cx).date_format("%-d %B %Y"))
}
```

### With Placeholder

```rust
use isonomic_ui::component::date_picker::{DatePicker, DatePickerState};
use isonomic_ui::*;

fn with_prompt(state: &Entity<DatePickerState>) -> impl IntoElement {
    DatePicker::new(state).placeholder("When should it ship?")
}
```

### Cleanable Date Picker

`cleanable(true)` adds a clear button once a day is chosen; Backspace and
Delete on the field clear it too.

```rust
use isonomic_ui::component::date_picker::{DatePicker, DatePickerState};
use isonomic_ui::*;

fn clearable(state: &Entity<DatePickerState>) -> impl IntoElement {
    DatePicker::new(state).cleanable(true)
}
```

### Different Sizes

```rust
use isonomic_ui::component::Sizable as _;
use isonomic_ui::component::date_picker::{DatePicker, DatePickerState};
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

fn sizes(state: &Entity<DatePickerState>) -> impl IntoElement {
    v_flex()
        .gap_2()
        .child(DatePicker::new(state).small())
        .child(DatePicker::new(state))
        .child(DatePicker::new(state).large())
}
```

### Disabled State

```rust
use isonomic_ui::component::Disableable as _;
use isonomic_ui::component::date_picker::{DatePicker, DatePickerState};
use isonomic_ui::*;

fn locked(state: &Entity<DatePickerState>) -> impl IntoElement {
    DatePicker::new(state).disabled(true)
}
```

### Custom Appearance

`appearance(false)` drops the field's frame so the picker can sit inside a
container of your own.

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::date_picker::{DatePicker, DatePickerState};
use isonomic_ui::*;

fn in_toolbar(state: &Entity<DatePickerState>, cx: &App) -> impl IntoElement {
    div()
        .px_3()
        .py_2()
        .border_b_1()
        .border_color(cx.theme().border)
        .bg(cx.theme().muted)
        .child(DatePicker::new(state).appearance(false))
}
```

## Date Restrictions

### Disabled Weekends

A list of weekday numbers, Sunday being 0, rules those days out every week.

```rust
use isonomic_ui::component::date_picker::DatePickerState;
use isonomic_ui::*;

fn weekdays(window: &mut Window, cx: &mut App) -> Entity<DatePickerState> {
    cx.new(|cx| DatePickerState::new(window, cx).disabled_matcher(vec![0, 6]))
}
```

### Disabled Date Range

`Matcher::range` rules out every day from one date to another, both
included.

```rust
use isonomic_ui::component::calendar::Matcher;
use isonomic_ui::component::date_picker::DatePickerState;
use isonomic_ui::*;

fn closed_for_works(window: &mut Window, cx: &mut App) -> Entity<DatePickerState> {
    let closed = Matcher::range("2026-08-03".parse().ok(), "2026-08-14".parse().ok());
    cx.new(|cx| DatePickerState::new(window, cx).disabled_matcher(closed))
}
```

### Disabled Date Interval

`Matcher::interval` is the other shape: it rules out what lies before the
first date and after the second.

```rust
use isonomic_ui::component::calendar::Matcher;
use isonomic_ui::component::date_picker::DatePickerState;
use isonomic_ui::*;

fn sign_up_window(window: &mut Window, cx: &mut App) -> Entity<DatePickerState> {
    let open = Matcher::interval("2026-09-01".parse().ok(), "2026-09-30".parse().ok());
    cx.new(|cx| DatePickerState::new(window, cx).disabled_matcher(open))
}
```

For hard limits that also stop the month arrows and disable presets that
fall outside, use `min_date` and `max_date` on the state.

### Custom Disabled Dates

`Matcher::custom` asks a closure about each day; `true` rules it out.

```rust
use isonomic_ui::component::calendar::Matcher;
use isonomic_ui::component::date_picker::DatePickerState;
use isonomic_ui::*;

fn no_fridays(window: &mut Window, cx: &mut App) -> Entity<DatePickerState> {
    let fridays = Matcher::custom(|day| day.format("%a").to_string() == "Fri");
    cx.new(|cx| DatePickerState::new(window, cx).disabled_matcher(fridays))
}
```

## Custom Year Range

The year view lists 50 years either side of this one. `set_year_range`
changes that with a half-open pair: the second year is left out.

```rust
use isonomic_ui::component::date_picker::DatePickerState;
use isonomic_ui::*;

fn date_of_birth(window: &mut Window, cx: &mut App) -> Entity<DatePickerState> {
    cx.new(|cx| {
        let mut state = DatePickerState::new(window, cx).date_format("%Y-%m-%d");
        state.set_year_range((1920, 2027), cx);
        state
    })
}
```

## Preset Ranges

### Single Date Presets

Presets sit beside the calendar as buttons that set the value at once.

```rust
use isonomic_ui::component::date_picker::{DatePicker, DatePickerState, DateRangePreset};
use isonomic_ui::*;

fn with_shortcuts(state: &Entity<DatePickerState>) -> impl IntoElement {
    let presets = [("New year", "2027-01-01"), ("Midsummer", "2026-06-21")]
        .into_iter()
        .filter_map(|(label, day)| Some(DateRangePreset::single(label, day.parse().ok()?)))
        .collect();
    DatePicker::new(state).presets(presets)
}
```

### Date Range Presets

```rust
use isonomic_ui::component::date_picker::{DatePicker, DatePickerState, DateRangePreset};
use isonomic_ui::*;

fn reporting(state: &Entity<DatePickerState>) -> impl IntoElement {
    let spans = [
        ("First half", "2026-01-01", "2026-06-30"),
        ("Second half", "2026-07-01", "2026-12-31"),
    ];
    let presets = spans
        .into_iter()
        .filter_map(|(label, from, to)| {
            Some(DateRangePreset::range(
                label,
                from.parse().ok()?,
                to.parse().ok()?,
            ))
        })
        .collect();
    DatePicker::new(state).number_of_months(2).presets(presets)
}
```

## Handle Date Selection Events

The state emits `DatePickerEvent::Change` with the new value. Its `date`
tells a single day from a span, and a span that has only its start.

```rust
use isonomic_ui::component::calendar::Date;
use isonomic_ui::component::date_picker::{DatePickerEvent, DatePickerState};
use isonomic_ui::*;

struct Trip {
    dates: Entity<DatePickerState>,
    summary: SharedString,
    _change: Subscription,
}

impl Trip {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let dates = cx.new(|cx| DatePickerState::range(window, cx));
        let change = cx.subscribe(&dates, |this, _, DatePickerEvent::Change(value), cx| {
            this.summary = match value.date() {
                Date::Range(Some(from), Some(to)) => format!("{from} to {to}").into(),
                Date::Range(Some(from), None) => format!("From {from}").into(),
                Date::Single(Some(day)) => day.to_string().into(),
                _ => "No dates".into(),
            };
            cx.notify();
        });
        Self {
            dates,
            summary: "No dates".into(),
            _change: change,
        }
    }
}
```

## Multiple Months Display

`number_of_months` sets how many months the popup shows side by side.

```rust
use isonomic_ui::component::date_picker::{DatePicker, DatePickerState};
use isonomic_ui::*;

fn quarter_view(state: &Entity<DatePickerState>) -> impl IntoElement {
    DatePicker::new(state).number_of_months(3)
}
```

## Advanced Examples

### Business Days Only

```rust
use isonomic_ui::component::calendar::Matcher;
use isonomic_ui::component::date_picker::DatePickerState;
use isonomic_ui::*;

fn office_days(window: &mut Window, cx: &mut App) -> Entity<DatePickerState> {
    let weekend = Matcher::custom(|day| {
        let name = day.format("%a").to_string();
        name == "Sat" || name == "Sun"
    });
    cx.new(|cx| DatePickerState::new(window, cx).disabled_matcher(weekend))
}
```

### Date Range with Max Duration

Check a finished span in the change handler and cut it back to its start
when it runs too long. `subscribe_in` hands the handler a window, which
`set_date` needs.

```rust
use isonomic_ui::component::calendar::Date;
use isonomic_ui::component::date_picker::{DatePickerEvent, DatePickerState};
use isonomic_ui::*;

struct Leave {
    days: Entity<DatePickerState>,
    _change: Subscription,
}

impl Leave {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let days = cx.new(|cx| DatePickerState::range(window, cx));
        let change = cx.subscribe_in(&days, window, |_, picker, event, window, cx| {
            let DatePickerEvent::Change(value) = event;
            if let Date::Range(Some(from), Some(to)) = value.date()
                && (to - from).num_days() > 14
            {
                picker.update(cx, |state, cx| {
                    state.set_date(Date::Range(Some(from), None), window, cx)
                });
            }
        });
        Self {
            days,
            _change: change,
        }
    }
}
```

### Quarter Presets

```rust
use isonomic_ui::component::date_picker::DateRangePreset;

fn quarters(year: i32) -> Vec<DateRangePreset> {
    let quarters = [
        ("Q1", "01-01", "03-31"),
        ("Q2", "04-01", "06-30"),
        ("Q3", "07-01", "09-30"),
        ("Q4", "10-01", "12-31"),
    ];
    quarters
        .into_iter()
        .filter_map(|(label, from, to)| {
            let from = format!("{year}-{from}").parse().ok()?;
            let to = format!("{year}-{to}").parse().ok()?;
            Some(DateRangePreset::range(label, from, to))
        })
        .collect()
}
```

## Examples

### Event Date Picker

```rust
use isonomic_ui::component::date_picker::{DatePicker, DatePickerState};
use isonomic_ui::*;

fn concert(state: &Entity<DatePickerState>) -> impl IntoElement {
    DatePicker::new(state)
        .placeholder("Pick the night")
        .cleanable(true)
}
```

### Booking System Date Range

```rust
use isonomic_ui::component::date_picker::{DatePicker, DatePickerState, DateRangePreset};
use isonomic_ui::*;

fn check_in_out(
    state: &Entity<DatePickerState>,
    presets: Vec<DateRangePreset>,
) -> impl IntoElement {
    DatePicker::new(state)
        .number_of_months(2)
        .presets(presets)
        .placeholder("Arrival and departure")
}
```

### Financial Period Selector

```rust
use isonomic_ui::component::date_picker::{DatePicker, DatePickerState, DateRangePreset};
use isonomic_ui::*;

fn period(state: &Entity<DatePickerState>, quarters: Vec<DateRangePreset>) -> impl IntoElement {
    DatePicker::new(state)
        .number_of_months(3)
        .presets(quarters)
        .placeholder("Reporting period")
}
```

## Overview

In a form row the field shares the input's height, frame and invalid look,
marks today, and keeps ruled-out days visible but dimmed.

## When to use

- A single day inside a form, such as a deadline or a go-live date
- A settings row beside text inputs and selects, matching their look

## When not to use

- Only an hour and minute: pick them with `TimePicker` instead
- A birthday or another date people know by heart: a
  [`DateField`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/time/date_field.rs)
  is quicker to type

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

Give the form row a label and a hint of your own, keep picks inside your
limits with `min_date` and `max_date`, and mark the field `invalid` when
your check fails.

```rust
use isonomic_ui::component::date_picker::{DatePicker, DatePickerState};
use isonomic_ui::component::{ActiveTheme as _, v_flex};
use isonomic_ui::*;

fn first_run(window: &mut Window, cx: &mut App) -> Entity<DatePickerState> {
    cx.new(|cx| {
        let state = DatePickerState::new(window, cx).disabled_matcher(vec![0, 6]);
        match "2026-12-07".parse() {
            Ok(today) => state.min_date(today),
            Err(_) => state,
        }
    })
}

fn first_run_row(state: &Entity<DatePickerState>, missing: bool, cx: &App) -> impl IntoElement {
    v_flex()
        .gap_1()
        .child("First run")
        .child(DatePicker::new(state).invalid(missing))
        .child(
            div()
                .text_xs()
                .text_color(cx.theme().muted_foreground)
                .child("Reports only run on weekdays."),
        )
}
```

## API reference

### DatePicker

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `new` | `&Entity<DatePickerState>` | none | The field for a state. |
| `placeholder` | `impl Into<SharedString>` | "Select date" | Shown while nothing is chosen. |
| `cleanable` | `bool` | `false` | Adds a clear button once a day is chosen. |
| `presets` | `Vec<DateRangePreset>` | none | Shortcut buttons beside the calendar. |
| `number_of_months` | `usize` | `1` | Months shown side by side. |
| `invalid` | `bool` | `false` | The danger ring and fill of an invalid input. |
| `appearance` | `bool` | `true` | `false` drops the field's frame. |
| `disabled` | `bool` | `false` | Dims the field and ignores input. |
| `small` / `large` | `Sizable` | medium | The kit's shared sizes. |

## More API reference

### DatePickerState

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `new` / `range` | `(&mut Window, &mut Context<Self>)` | none | A state for one day, or for a span. |
| `date` / `set_date` | `Date` | empty | The chosen day or span. |
| `date_time` / `set_date_time` | `DateTime` | empty | The value with its time of day. |
| `date_format` | strftime pattern | `%Y/%m/%d` | How the value is written in the field. |
| `time_precision` | `TimePrecision` | none | Edit the time too, to the minute or second. |
| `hour_cycle` | `HourCycle` | `H23` | 24 hours, or 12 with AM and PM. |
| `default_time` | `NaiveTime` | `00:00` | The time a day gets before it is edited. |
| `disabled_matcher` | `impl Into<Matcher>` | none | Days that cannot be picked. |
| `min_date` / `max_date` / `set_bounds` | `NaiveDate` | none | Hard limits; the month arrows stop there. |
| `first_day_of_week` | `chrono::Weekday` | Sunday | The column the week starts in. |
| `set_year_range` | `(i32, i32)` | 50 years either side | The years the year view offers. |
| `DatePickerEvent::Change` | `DateTime` | none | Emitted on every change. |

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Enter` | Confirms the value and closes the popup |
| `Escape` | Closes the popup |
| `Backspace` or `Delete` | Clears the value |
| `Up` / `Down`, `Left` / `Right` | In the time field: change the segment, or move between segments |

## Accessibility

- The field is a combo box that reports whether its popup is open, and
  reads its value once a day is chosen
- The calendar is a group named "Calendar"; days are buttons that report
  whether they are selected, weekday heads are column headers, and the
  month arrows are named Previous and Next

## Motion

- The popup appears and closes at once; switching months does not slide

## Responsive behavior

- The field fills its container's width
- The popup draws above other content, so a card's clipping never cuts it
- Colours come from the active theme, so light and dark follow the app

## Related

- [`Calendar`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/time/calendar.rs):
  the calendar on its own, without a field
- [`TimePicker`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/time/time_picker.rs):
  a time of day
- [`DateField`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/time/date_field.rs):
  a date typed segment by segment
- [`Input`](https://github.com/isonomic-org/isonomic-ui-kit/tree/main/crates/component/src/input):
  the text input whose frame the field shares
