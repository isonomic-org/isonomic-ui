# Calendar

A month grid for picking one day or a span of days. It shows one or more
months side by side, lets the reader page between months and jump straight to
a month or a year, and dims the days you rule out so they cannot be picked.

- [`CalendarState`]: holds the selection, the month on screen and the rules
  for disabled days.
- [`Calendar`]: draws that state.

[`Calendar`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/time/calendar.rs
[`CalendarState`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/base/src/calendar.rs

## Import

```rust
use isonomic_ui::component::calendar::{Calendar, CalendarEvent, CalendarState, Date, Matcher};
```

## Usage

The state is an `Entity`, so keep it in a view and create it once, in the
view's constructor. Dates are `chrono::NaiveDate` values; add `chrono` to
your own crate to build them by hand. The examples on this page start from
the state's `today()` or parse a date from text, so they need nothing else.

### Basic Calendar

```rust
use isonomic_ui::component::calendar::{Calendar, CalendarState};
use isonomic_ui::*;

struct DueDate {
    calendar: Entity<CalendarState>,
}

impl DueDate {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            calendar: cx.new(|cx| CalendarState::new(window, cx)),
        }
    }
}

impl Render for DueDate {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Calendar::new(&self.calendar)
    }
}
```

### Calendar with Initial Date

`set_date` selects a day before the calendar is first drawn. Anything that
converts into `Date` works, including a single `NaiveDate`.

```rust
use isonomic_ui::component::calendar::CalendarState;
use isonomic_ui::*;

fn preselected(window: &mut Window, cx: &mut App) -> Entity<CalendarState> {
    cx.new(|cx| {
        let mut state = CalendarState::new(window, cx);
        let today = state.today();
        state.set_date(today, window, cx);
        state
    })
}
```

### Date Range Calendar

A `Date::Range` puts the calendar in range mode: the first press sets the
start, the second the end. Here the range runs from today to the day a week
later.

```rust
use isonomic_ui::component::calendar::{CalendarState, Date};
use isonomic_ui::*;

fn this_week(window: &mut Window, cx: &mut App) -> Entity<CalendarState> {
    cx.new(|cx| {
        let mut state = CalendarState::new(window, cx);
        let start = state.today();
        let end = start.iter_days().nth(7);
        state.set_date(Date::Range(Some(start), end), window, cx);
        state
    })
}
```

### Multiple Months Display

`number_of_months` lays several months out in a row, each one following the
last. The width grows with the count.

```rust
use isonomic_ui::component::calendar::{Calendar, CalendarState};
use isonomic_ui::*;

fn two_months(state: &Entity<CalendarState>) -> impl IntoElement {
    Calendar::new(state).number_of_months(2)
}

fn quarter(state: &Entity<CalendarState>) -> impl IntoElement {
    Calendar::new(state).number_of_months(3)
}
```

### Calendar Sizes

The calendar takes the kit's shared sizes through `Sizable`; medium is the
default.

```rust
use isonomic_ui::component::calendar::{Calendar, CalendarState};
use isonomic_ui::component::{Sizable as _, h_flex};
use isonomic_ui::*;

fn sizes(state: &Entity<CalendarState>) -> impl IntoElement {
    h_flex()
        .gap_4()
        .child(Calendar::new(state).small())
        .child(Calendar::new(state))
        .child(Calendar::new(state).large())
}
```

### First day of the week

Weeks start on Sunday. `first_day_of_week` takes a `chrono::Weekday`; the
weekday names parse from text too.

```rust
use isonomic_ui::component::calendar::{Calendar, CalendarState};
use isonomic_ui::*;

fn monday_first(state: &Entity<CalendarState>) -> impl IntoElement {
    Calendar::new(state).first_day_of_week("Monday".parse().expect("a weekday"))
}
```

## Date Restrictions

A disabled day is drawn dimmed and cannot be picked. Pass a `Matcher`, or
anything that converts into one, to `disabled_matcher` on the state.

### Disabled Weekends

A list of weekday numbers, counted from Sunday as 0, disables those days in
every week.

```rust
use isonomic_ui::component::calendar::CalendarState;
use isonomic_ui::*;

fn weekdays_only(window: &mut Window, cx: &mut App) -> Entity<CalendarState> {
    cx.new(|cx| CalendarState::new(window, cx).disabled_matcher(vec![0, 6]))
}
```

### Disabled Specific Weekdays

Any mix of weekdays works the same way. This one closes on Mondays and
Thursdays.

```rust
use isonomic_ui::component::calendar::CalendarState;
use isonomic_ui::*;

fn closed_mon_thu(window: &mut Window, cx: &mut App) -> Entity<CalendarState> {
    cx.new(|cx| CalendarState::new(window, cx).disabled_matcher(vec![1, 4]))
}
```

### Disabled Date Range

`Matcher::range` disables every day from one date to another, both ends
included.

```rust
use isonomic_ui::component::calendar::{CalendarState, Matcher};
use isonomic_ui::*;

fn blackout(window: &mut Window, cx: &mut App) -> Entity<CalendarState> {
    cx.new(|cx| {
        let state = CalendarState::new(window, cx);
        let from = state.today().iter_days().nth(3);
        let to = state.today().iter_days().nth(10);
        state.disabled_matcher(Matcher::range(from, to))
    })
}
```

### Disabled Date Interval

`Matcher::interval` is the opposite shape: it disables what lies before the
first date and after the second, leaving a window that can be picked.

```rust
use isonomic_ui::component::calendar::{CalendarState, Matcher};
use isonomic_ui::*;

fn next_two_weeks(window: &mut Window, cx: &mut App) -> Entity<CalendarState> {
    cx.new(|cx| {
        let state = CalendarState::new(window, cx);
        let today = state.today();
        state.disabled_matcher(Matcher::interval(Some(today), today.iter_days().nth(14)))
    })
}
```

For hard limits that also stop the month arrows, use `min_date` and
`max_date` on the state instead.

```rust
use isonomic_ui::component::calendar::CalendarState;
use isonomic_ui::*;

fn bounded(window: &mut Window, cx: &mut App) -> Entity<CalendarState> {
    cx.new(|cx| {
        let state = CalendarState::new(window, cx);
        let today = state.today();
        let last = today.iter_days().nth(60).unwrap_or(today);
        state.min_date(today).max_date(last)
    })
}
```

### Custom Disabled Dates

`Matcher::custom` takes a closure that is asked about each day and returns
`true` to disable it.

```rust
use isonomic_ui::component::calendar::{CalendarState, Matcher};
use isonomic_ui::*;

fn no_past_days(window: &mut Window, cx: &mut App) -> Entity<CalendarState> {
    cx.new(|cx| {
        let state = CalendarState::new(window, cx);
        let today = state.today();
        state.disabled_matcher(Matcher::custom(move |date| *date < today))
    })
}

fn odd_days_only(window: &mut Window, cx: &mut App) -> Entity<CalendarState> {
    cx.new(|cx| {
        CalendarState::new(window, cx).disabled_matcher(Matcher::custom(|date| {
            date.to_string().ends_with(['0', '2', '4', '6', '8'])
        }))
    })
}
```

## Month/Year Navigation

The header comes with its own controls:

- **Arrows**: step back or forward one month. An arrow past `min_date` or
  `max_date` is dimmed.
- **Month name**: opens a grid of the twelve months.
- **Year**: opens a page of years to choose from.
- **Year pages**: the arrows move a whole page at a time in the year view.

### Custom Year Range

`year_range` limits the years the year view offers. Out of the box it spans
fifty years either side of today.

```rust
use isonomic_ui::component::calendar::CalendarState;
use isonomic_ui::*;

fn fiscal_years(window: &mut Window, cx: &mut App) -> Entity<CalendarState> {
    cx.new(|cx| CalendarState::new(window, cx).year_range((2022, 2028)))
}
```

## Handle Selection Events

The state emits `CalendarEvent::Selected` with the new `Date` each time the
reader picks a day. Subscribe from the view that owns it and keep the
subscription alive in a field.

```rust
use isonomic_ui::component::calendar::{Calendar, CalendarEvent, CalendarState, Date};
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

struct TripDates {
    calendar: Entity<CalendarState>,
    summary: SharedString,
    _selected: Subscription,
}

impl TripDates {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let calendar = cx.new(|cx| {
            let mut state = CalendarState::new(window, cx);
            state.set_date(Date::Range(None, None), window, cx);
            state
        });
        let _selected = cx.subscribe(&calendar, |this, _, event: &CalendarEvent, cx| {
            let CalendarEvent::Selected(date) = event;
            this.summary = match date {
                Date::Range(Some(start), Some(end)) => format!("{start} until {end}").into(),
                Date::Range(Some(start), None) => format!("Leaving {start}").into(),
                Date::Single(Some(day)) => format!("On {day}").into(),
                _ => "No dates yet".into(),
            };
            cx.notify();
        });
        Self {
            calendar,
            summary: "No dates yet".into(),
            _selected,
        }
    }
}

impl Render for TripDates {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .gap_2()
            .child(Calendar::new(&self.calendar))
            .child(self.summary.clone())
    }
}
```

Read the current value at any time with `state.read(cx).date()`.

## Advanced Examples

### Business Days Only Calendar

```rust
use isonomic_ui::component::calendar::{Calendar, CalendarState};
use isonomic_ui::*;

struct WorkdayPicker {
    calendar: Entity<CalendarState>,
}

impl WorkdayPicker {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let calendar = cx.new(|cx| CalendarState::new(window, cx).disabled_matcher(vec![6, 0]));
        Self { calendar }
    }
}

impl Render for WorkdayPicker {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Calendar::new(&self.calendar).first_day_of_week("Mon".parse().expect("a weekday"))
    }
}
```

### Holiday Calendar

Keep your closed days in a set and look each day up in it. A date prints
as `YYYY-MM-DD`, so a set of strings is enough.

```rust
use std::collections::HashSet;

use isonomic_ui::component::calendar::{CalendarState, Matcher};
use isonomic_ui::*;

const CLOSED: [&str; 3] = ["2027-01-01", "2027-05-01", "2027-12-24"];

fn office_calendar(window: &mut Window, cx: &mut App) -> Entity<CalendarState> {
    let closed: HashSet<&str> = CLOSED.into_iter().collect();
    cx.new(|cx| {
        CalendarState::new(window, cx).disabled_matcher(Matcher::custom(move |date| {
            closed.contains(date.to_string().as_str())
        }))
    })
}
```

### Multi-Month Range Selector

An empty range puts the state in range mode with nothing chosen yet. Three
months make long spans easier to pick.

```rust
use isonomic_ui::component::calendar::{Calendar, CalendarState, Date};
use isonomic_ui::*;

fn empty_range(window: &mut Window, cx: &mut App) -> Entity<CalendarState> {
    cx.new(|cx| {
        let mut state = CalendarState::new(window, cx);
        state.set_date(Date::Range(None, None), window, cx);
        state
    })
}

fn long_span(state: &Entity<CalendarState>) -> impl IntoElement {
    Calendar::new(state).number_of_months(3)
}
```

### Quarterly View Calendar

Three months at a small size give a compact view of a quarter.

```rust
use isonomic_ui::component::Sizable as _;
use isonomic_ui::component::calendar::{Calendar, CalendarState};
use isonomic_ui::*;

fn quarter_overview(state: &Entity<CalendarState>) -> impl IntoElement {
    Calendar::new(state).number_of_months(3).small()
}
```

## Custom Styling

`Calendar` implements `Styled`, so the usual style methods apply on top of
its border, padding and width. Take colours from the theme.

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::calendar::{Calendar, CalendarState};
use isonomic_ui::*;

fn framed(state: &Entity<CalendarState>, cx: &App) -> impl IntoElement {
    Calendar::new(state)
        .p_5()
        .bg(cx.theme().secondary)
        .border_2()
        .border_color(cx.theme().primary)
        .rounded(px(16.))
        .w(px(320.))
}
```

## API Reference

- [`Calendar`]
- [`CalendarState`]
- [`Matcher`]: weekdays, a range, an interval or your own test.
- [`Date`]: a single day or a range, either end possibly empty.

[`Matcher`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/base/src/calendar.rs
[`Date`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/base/src/calendar.rs

## Examples

### Event Planning Calendar

No past days and no weekends, at the large size.

```rust
use isonomic_ui::component::Sizable as _;
use isonomic_ui::component::calendar::{Calendar, CalendarState, Matcher};
use isonomic_ui::*;

struct EventDay {
    calendar: Entity<CalendarState>,
}

impl EventDay {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let calendar = cx.new(|cx| {
            let state = CalendarState::new(window, cx);
            let today = state.today();
            let weekend = Matcher::from(vec![0, 6]);
            state.disabled_matcher(Matcher::custom(move |date| {
                *date < today || weekend.matched(date)
            }))
        });
        Self { calendar }
    }
}

impl Render for EventDay {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Calendar::new(&self.calendar).large()
    }
}
```

### Vacation Booking Calendar

```rust
use isonomic_ui::component::calendar::{Calendar, CalendarState, Date};
use isonomic_ui::*;

struct LeaveRequest {
    calendar: Entity<CalendarState>,
}

impl LeaveRequest {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let calendar = cx.new(|cx| {
            let mut state = CalendarState::new(window, cx);
            state.set_date(Date::Range(None, None), window, cx);
            state
        });
        Self { calendar }
    }
}

impl Render for LeaveRequest {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Calendar::new(&self.calendar).number_of_months(2)
    }
}
```

### Report Date Range Selector

A compact range picker limited to the years a report covers.

```rust
use isonomic_ui::component::Sizable as _;
use isonomic_ui::component::calendar::{Calendar, CalendarState, Date};
use isonomic_ui::*;

fn report_range(window: &mut Window, cx: &mut App) -> Entity<CalendarState> {
    cx.new(|cx| {
        let mut state = CalendarState::new(window, cx).year_range((2019, 2026));
        state.set_date(Date::Range(None, None), window, cx);
        state
    })
}

fn report_picker(state: &Entity<CalendarState>) -> impl IntoElement {
    Calendar::new(state).number_of_months(3).small()
}
```

### Availability Calendar

Days already booked come from your own data and are disabled.

```rust
use std::collections::HashSet;

use isonomic_ui::component::calendar::{Calendar, CalendarState, Matcher};
use isonomic_ui::*;

fn availability(booked: Vec<String>, window: &mut Window, cx: &mut App) -> Entity<CalendarState> {
    let booked: HashSet<String> = booked.into_iter().collect();
    cx.new(|cx| {
        CalendarState::new(window, cx).disabled_matcher(Matcher::custom(move |date| {
            booked.contains(&date.to_string())
        }))
    })
}

fn availability_view(state: &Entity<CalendarState>) -> impl IntoElement {
    Calendar::new(state).number_of_months(2)
}
```

The calendar is the base for the kit's date picker and works on its own
wherever a page needs a month grid, from a single due date to a booking
screen.
