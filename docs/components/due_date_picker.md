# Due date picker

A month calendar for choosing one day, with one-click presets for the dates
people reach for most: today, a week out, thirty days out and the end of the
month. Today wears a ring, the chosen day is filled, and days outside the
allowed span or on a ruled-out weekend stay in the grid, struck through, so
the month keeps its shape. A range mode picks a first and a last day.

## When to use

- One day for a piece of work: when an invoice falls due, when a review
  closes, when a trial ends.
- A short span such as a leave request or a freeze window, through the
  range mode.
- Anywhere the common answers are "today", "next week" or "end of month",
  so most people never touch the grid.

## When not to use

- Choosing an hour or minute: the time picker does that, and the time slot
  picker offers open slots on a schedule.
- A field that opens a calendar from a text box in a form: use the kit's
  date picker.
- A birthday or another date people know by heart: a plain text input is
  faster to type.

## Installation

The picker lives in the `isonomic-ui-extra` crate, next to the kit itself.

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

The picker holds no state of its own beyond hover and focus. Keep the chosen
day and the keyboard cursor in your view, hand them back on every render,
and update them in `on_pick` and `on_cursor`.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::due_date_picker::{Day, DueDatePicker};

struct ReviewDeadline {
    today: Day,
    due: Option<Day>,
    cursor: Option<Day>,
}

impl Render for ReviewDeadline {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (on_pick, on_cursor) = (cx.entity(), cx.entity());
        DueDatePicker::new("review-deadline", self.today)
            .picked(self.due)
            .cursor(self.cursor)
            .earliest(self.today)
            .weekends(false)
            .on_pick(move |day, _, cx| {
                on_pick.update(cx, |this, cx| {
                    this.due = Some(day);
                    this.cursor = Some(day);
                    cx.notify();
                })
            })
            .on_cursor(move |day, _, cx| {
                on_cursor.update(cx, |this, cx| {
                    this.cursor = Some(day);
                    cx.notify();
                })
            })
    }
}
```

## API reference

### DueDatePicker

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `DueDatePicker::new` | `(impl Into<ElementId>, Day)` | none | Creates the picker from its id and today's date; today's month shows first. |
| `picked` | `Option<Day>` | `None` | The chosen day. Its month is shown unless the cursor sits in another. |
| `cursor` | `Option<Day>` | the picked day | The day the keyboard is on; its month is shown. |
| `earliest` | `Day` | no limit | Days before it cannot be picked, and the previous-month arrow stops at its month. |
| `latest` | `Day` | no limit | Days after it cannot be picked, and the next-month arrow stops at its month. |
| `weekends` | `bool` | `true` | `false` rules out Saturdays and Sundays; they stay visible, struck through. |
| `range` | `DayRange` | single day | Switches to range mode with the first and last day so far. |
| `on_pick` | `Fn(Day, &mut Window, &mut App)` | none | Runs when a day, a preset or `Enter` picks a day. |
| `on_cursor` | `Fn(Day, &mut Window, &mut App)` | none | Runs when the arrow keys or the month buttons move the cursor. |

The picker implements `Styled`, so margins and placement apply to it.
`Day` is a plain `Copy` value with `year`, `month` and `day` fields, and
helpers such as `add_days`, `add_months`, `end_of_month`, `weekday` and
`words` ("Fri 3 April 2026").

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Tab` | Moves focus to the presets, the month arrows and the grid, which is one stop. |
| `Left` or `Right` | The day before or after; mirrored in right-to-left layouts. |
| `Up` or `Down` | The same weekday a week earlier or later. |
| `Home` or `End` | Monday or Sunday of the cursor's week. |
| `Page Up` or `Page Down` | The same day a month earlier or later. |
| `Enter` or `Space` | Picks the day under the cursor, when it is allowed. |

The cursor never leaves the allowed days: a step past `earliest` or `latest`
lands on the limit instead.

## Accessibility

- The grid has the grid role and is named after what it holds, such as
  "Due date, Fri 15 May 2026" or "Due date, none picked".
- Each day is a grid cell read in full, with "today", "first day", "last
  day", "in range" or "not available" added where it applies; the chosen
  day is marked selected.
- The month arrows are labelled "Previous month" and "Next month" and turn
  off when the next month holds no allowed day.
- Each preset carries the full date as its tooltip and turns off when that
  date is not allowed.
- A line under the grid repeats the choice in words, so the state never
  rests on colour alone.

## Motion

- Hovering a day fades a soft fill in and out behind it.
- Months change in place, and the grid is always six weeks tall, so the
  card never jumps between months.

## Responsive behavior

- The card is a fixed 280 pixels wide, with 34-pixel days; place it in a
  popover, a side panel or beside a form.
- Presets wrap onto a second line when their labels need the room.
- Colours come from the active theme, so light and dark modes follow the
  rest of the app.

## Related

- [Date picker](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/time/date_picker.rs):
  a form field that opens a calendar.
- [Calendar](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/time/calendar.rs):
  the kit's plain month grid.
- [Time slot picker](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/time_slot_picker.rs):
  pick a free slot of time on a day.
- [Source of the picker](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/due_date_picker.rs).

## Overview

A calendar for deadlines and short spans: a month grid with presets, a
range mode with a live preview, keyboard movement and earliest and latest
days it keeps to.

## Usage with your data

For a span, keep a `DayRange` and pass every pick through `next_range`: the
first pick starts the span, a later day ends it, and an earlier day starts
over. While only the first day is set, the days up to the one under the
pointer or the cursor are tinted as a preview.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::due_date_picker::{Day, DayRange, DueDatePicker, next_range};

struct FreezeWindow {
    today: Day,
    span: DayRange,
    cursor: Option<Day>,
}

impl Render for FreezeWindow {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (on_pick, on_cursor) = (cx.entity(), cx.entity());
        DueDatePicker::new("freeze-window", self.today)
            .range(self.span)
            .cursor(self.cursor)
            .earliest(self.today.add_days(1))
            .latest(self.today.add_months(3).end_of_month())
            .on_pick(move |day, _, cx| {
                on_pick.update(cx, |this, cx| {
                    this.span = next_range(this.span, day);
                    this.cursor = Some(day);
                    cx.notify();
                })
            })
            .on_cursor(move |day, _, cx| {
                on_cursor.update(cx, |this, cx| {
                    this.cursor = Some(day);
                    cx.notify();
                })
            })
    }
}
```

## More props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `range` | `(Option<Day>, Option<Day>)` | none | The span so far: first day, then last day. |
| `next_range` | `fn(DayRange, Day) -> DayRange` | none | What a pick does to a span: start it, end it, or start again. |
| `range_span` | `fn(DayRange, Option<Day>) -> Option<(Day, Day)>` | none | The days a span covers, with a preview end while only the first is set. |
| `range_words` | `fn(DayRange) -> String` | none | The span read out, such as "3 April 2026 to 9 April 2026, 7 days". |
| `month_grid` | `fn(i32, u32) -> Vec<Day>` | none | The 42 days of a month's grid, from the Monday on or before the 1st. |
| `clamp_day` | `fn(Day, Option<Day>, Option<Day>) -> Day` | none | Pulls a day inside the earliest and latest days. |
