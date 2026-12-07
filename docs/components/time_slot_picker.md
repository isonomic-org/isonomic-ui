# Time slot picker

A field for a start time, chosen from slots a fixed number of minutes apart
within working hours. Its menu lists every slot from the first to the last,
ticks the one that is picked and greys out slots that are already booked.
Times are written the 12-hour or the 24-hour way, and with a length set the
field shows the end time too, such as "9:30 – 10:00 am".

## When to use

- Choosing the hour in a form: when a report runs, when a reminder goes out,
  the start of a call
- In a settings row or next to a date field, where people choose from a
  regular grid of times rather than typing one

## When not to use

- Choosing a day, or a range of days: use the date picker
- A length of time ("for 45 minutes") or a repeat ("every two hours"):
  prefer a number field or a select
- Only a handful of fixed options: a segmented switcher or a select is
  simpler

## Installation

The picker lives in the `isonomic-ui-extra` crate, next to the kit.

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

Times are minutes after midnight. The picker holds no state: pass the
picked time in and store the one `on_pick` reports.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::time_slot_picker::{TimeSlotPicker, write_time};

struct Digest {
    send_at: Option<u32>,
}

impl Render for Digest {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let me = cx.entity().downgrade();
        TimeSlotPicker::new("digest", self.send_at)
            .hours(7 * 60, 11 * 60, 15)
            .label("Send the digest at")
            .on_pick(move |minutes, _window, cx| {
                println!("digest at {}", write_time(minutes, true));
                let _ = me.update(cx, |this, cx| {
                    this.send_at = Some(minutes);
                    cx.notify();
                });
            })
    }
}
```

## API reference

### TimeSlotPicker

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `TimeSlotPicker::new` | `(impl Into<ElementId>, Option<u32>)` | 9 am to 5 pm, every 30 minutes | Id and the picked start, in minutes after midnight; `None` shows nothing picked. |
| `hours` | `(u32, u32, u32)` | `540, 1020, 30` | First and last slot and the step between them, in minutes. |
| `length` | `u32` | none | Minutes per slot; the field then shows the end time too. |
| `booked` | `impl IntoIterator<Item = u32>` | none | Start times that show greyed out and cannot be picked. |
| `twenty_four_hour` | none | 12-hour | Writes times as 21:30 rather than 9:30 pm. |
| `label` | `impl Into<SharedString>` | `"Start time"` | The field's name for screen readers. |
| `on_pick` | `Fn(u32, &mut Window, &mut App)` | none | Runs with the start time picked. |
| `Styled` | GPUI style methods | none | Width and placement, such as a fixed width in a settings row. |

The module also writes times for you: `write_time(minutes, twelve_hour)`
gives "9:30 am" or "09:30", and `write_span(start, length, twelve_hour)`
gives the range.

Source: [`TimeSlotPicker`].

[`TimeSlotPicker`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/time_slot_picker.rs

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Tab` | Moves to the field, and through every part of the panel. |
| `Enter` / `Space` | Opens the menu of slots, or presses the focused day, slot or button. |
| `Up` / `Down` | Moves through the open menu of slots. |
| `Escape` | Closes the menu. |

## Accessibility

- The field is a button named by `label`, and reads the picked time
- Booked slots stay in the menu so the day's shape is clear, but they cannot
  be chosen
- Every part of the panel, days, slots, the zone menu and the confirm step,
  is a button, so Tab reaches it and Enter or Space presses it

## Motion

- The menu opens under the field and ticks the slot that is picked
- Picking a slot closes the menu and the field shows the new time at once

## Responsive behavior

- The field takes the width you give it; the menu matches it
- Colours come from the active theme, so light and dark follow the
  application

## Related

- [Due date picker](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/due_date_picker.rs):
  picks a single day
- [Period picker](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/period_picker.rs):
  picks a span of days
- [Form select](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/form_select.rs):
  one option from a list, in a form field's look
- [Labelled field](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/labelled_field.rs):
  a label, hint and error around any control

## Overview

Given a set of days, the picker opens up into a panel for choosing a time
someone proposed: a strip of days with the number of free slots on each, the
free slots of the chosen day as a grid, a time zone menu that rewrites every
time in that zone, and a confirm step that reads the pick back in full.

## Usage with your data

Feed the panel your days and their bookings, and keep the chosen day, zone
and the confirm steps in your view.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::time_slot_picker::{SlotDay, SlotZone, TimeSlotPicker};

#[derive(Default)]
struct Booking {
    day: Option<SharedString>,
    zone: usize,
    start: Option<u32>,
    confirming: bool,
    confirmed: bool,
}

impl Render for Booking {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let days = vec![
            SlotDay::new("mon", "Mon", "9", "Monday 9 March").booked([10 * 60]),
            SlotDay::new("tue", "Tue", "10", "Tuesday 10 March"),
        ];
        let me = cx.entity().downgrade();
        let (on_day, on_zone) = (me.clone(), me.clone());
        let (on_pick, on_confirm) = (me.clone(), me.clone());
        TimeSlotPicker::new("intro-call", self.start)
            .label("Pick a time for the intro call")
            .hours(9 * 60, 12 * 60, 30)
            .length(30)
            .days(days)
            .day(self.day.clone())
            .zones(vec![
                SlotZone::new("Lisbon", 0),
                SlotZone::new("Chicago", -360),
            ])
            .zone(self.zone)
            .confirming(self.confirming)
            .confirmed(self.confirmed)
            .on_day(move |id, _, cx| {
                let _ = on_day.update(cx, |this, cx| {
                    (this.day, this.start) = (Some(id.clone()), None);
                    cx.notify();
                });
            })
            .on_zone(move |ix, _, cx| {
                let _ = on_zone.update(cx, |this, cx| {
                    this.zone = ix;
                    cx.notify();
                });
            })
            .on_pick(move |start, _, cx| {
                let _ = on_pick.update(cx, |this, cx| {
                    (this.start, this.confirming) = (Some(start), true);
                    cx.notify();
                });
            })
            .on_confirm(move |_day, _start, _, cx| {
                let _ = on_confirm.update(cx, |this, cx| {
                    this.confirmed = true;
                    cx.notify();
                });
            })
            .on_back(move |_, cx| {
                let _ = me.update(cx, |this, cx| {
                    (this.confirming, this.confirmed) = (false, false);
                    cx.notify();
                });
            })
    }
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `days` | `Vec<SlotDay>` | none | Opens the panel over these days, each with its own bookings. |
| `day` / `on_day` | `Option<SharedString>` / `Fn(&SharedString, &mut Window, &mut App)` | first day with a free slot | The day showing, and the callback when another is chosen. |
| `zones` | `Vec<SlotZone>` | none | Time zones for the menu; the first is the one the slots are given in. |
| `zone` / `on_zone` | `usize` / `Fn(usize, &mut Window, &mut App)` | `0` | The zone the times show in, and the callback when another is picked. |
| `confirming` | `bool` | `false` | Shows the confirm step for the picked slot. |
| `on_confirm` | `Fn(&SharedString, u32, &mut Window, &mut App)` | none | Runs with the day and start when Confirm is pressed. |
| `confirmed` | `bool` | `false` | Shows the confirm step as done. |
| `on_back` | `Fn(&mut Window, &mut App)` | none | Runs when Change is pressed on the confirm step, to pick again. |

`SlotDay::new(id, weekday, date, long)` takes the short weekday and date for
the strip and the whole day in words for the confirm step; `booked` marks
start times as taken. `SlotZone::new(name, offset)` names a zone and how
many minutes ahead of the slots' own zone it is, negative for behind.
