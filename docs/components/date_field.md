# DateField

A date typed in place, segment by segment, in the same frame as the kit's
text inputs. The year, the month and the day are separate segments: the
arrow keys step the one that is selected and digits type it, in whichever
order your readers write dates.

## When to use

- One day in a form that people know without looking it up: a date of
  birth, the day an invoice was issued, a contract's start date
- Rows of a settings form next to inputs and selects, sharing their height,
  frame and invalid style

## When not to use

- Choosing a day by looking at a month: use the `DatePicker`, which opens a
  calendar
- A start and an end: use a `DatePicker` in range mode
- A time of day: use the `TimeField` or `TimePicker`, and place it beside
  the date when you need both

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

## Usage

The date lives in a `DateFieldState` entity, and `DateField` draws it.
Subscribe to the state for `DateFieldEvent::Change`, which carries the new
date (a `chrono::NaiveDate`) after each edit. The state starts on today's
date; `set_date` replaces it without sending an event.

```rust
use isonomic_ui::component::date_field::{DateField, DateFieldEvent, DateFieldState, DateOrder};
use isonomic_ui::component::form::field;
use isonomic_ui::*;

struct InvoiceForm {
    issued: Entity<DateFieldState>,
    issued_text: SharedString,
    _issued_changes: Subscription,
}

impl InvoiceForm {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let issued = cx.new(|cx| DateFieldState::new(window, cx).order(DateOrder::DayMonthYear));
        let today = issued.read(cx).date();
        let watch = cx.subscribe(&issued, |this: &mut Self, _, event, cx| {
            let DateFieldEvent::Change(date) = event;
            this.issued_text = date.format("%Y-%m-%d").to_string().into();
            cx.notify();
        });
        Self {
            issued,
            issued_text: today.format("%Y-%m-%d").to_string().into(),
            _issued_changes: watch,
        }
    }
}

impl Render for InvoiceForm {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        field()
            .label("Issued on")
            .description(format!("Saved as {}", self.issued_text))
            .child(
                DateField::new(&self.issued)
                    .aria_label("Issued on")
                    .separator("."),
            )
    }
}
```

## API reference

### DateField

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `DateField::new` | `&Entity<DateFieldState>` | none | Draws the field for this state. |
| `separator` | `impl Into<SharedString>` | `"/"` | What stands between the segments, such as `.` or `-`. |
| `aria_label` | `impl Into<SharedString>` | none | The name read out when no visible label is tied to the field. |
| `invalid` | `bool` | `false` | Shows the invalid style for your own validation; edits are never refused. |
| `disabled` | `bool` | `false` | Dims the field and ignores input. |
| `with_size` / `small` / `large` | `Size` | `Size::Medium` | The field's height and text size, as for the kit's inputs. |
| `Styled` methods | `StyleRefinement` | none | Width, margins and other layout. |

## More API reference

### DateFieldState

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `DateFieldState::new` | `(&mut Window, &mut Context<Self>)` | today | A state showing today's date. |
| `order` / `set_order` | `DateOrder` | `YearMonthDay` | Reading order: `YearMonthDay`, `MonthDayYear` or `DayMonthYear`. |
| `date` | returns `NaiveDate` | today | The date shown. |
| `set_date` | `NaiveDate` | none | Replaces the date without emitting a change. |
| `min_date` / `max_date` | `NaiveDate` | none | The range `is_in_range` checks; a date outside it shows as invalid. |
| `set_range` | `(Option<NaiveDate>, Option<NaiveDate>)` | none | Changes or clears the range later. |
| `is_in_range` | returns `bool` | `true` | Whether the date lies within the range. |
| `selected_segment` | returns `DateSegment` | year | The segment the keyboard edits. |
| `focus` | `(&mut Window, &mut App)` | none | Moves the focus into the field, for example after a failed check. |
| `DateFieldEvent::Change` | `NaiveDate` | none | Emitted after each keyboard edit. |

A range is reported, not enforced, so a year can be typed digit by digit
without being pushed back. Here dates before today are marked invalid:

```rust
use isonomic_ui::component::date_field::{DateField, DateFieldState};
use isonomic_ui::*;

struct Departure {
    day: Entity<DateFieldState>,
}

impl Departure {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let day = cx.new(|cx| {
            let state = DateFieldState::new(window, cx);
            let today = state.date();
            state.min_date(today)
        });
        Self { day }
    }
}

impl Render for Departure {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let note = if self.day.read(cx).is_in_range() {
            "Looks good"
        } else {
            "Pick today or a later day"
        };
        div()
            .child(DateField::new(&self.day).aria_label("Departure"))
            .child(note)
    }
}
```

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Tab` | Enters the field; inside it, moves to the next segment, then out |
| `Shift` + `Tab` | Moves to the previous segment |
| `←` or `→` | Selects the segment before or after |
| `↑` or `↓` | Steps the selected segment up or down; month and day wrap, the year stops at its ends |
| digits | Fill in the selected segment, jumping ahead when it is full |
| `Backspace` or `Delete` | Resets the selected segment |

## Accessibility

- The whole field is a single tab stop, named by `aria_label` or by the
  label of the form field around it
- The invalid style follows both the range and your own `invalid` flag, so
  pair it with a message in the field's description
- The focus ring appears on the frame while the caret is inside it

## Motion

- The field has no animation; the selected segment changes at once, so
  reduced motion needs no special handling

## Responsive behavior

- The field keeps the height of the kit's inputs at each size and sizes
  itself to its segments; give it a width with `Styled` methods to line it
  up in a settings row
- A day past the end of a shorter month moves back to that month's last
  day, and returns when a longer month is chosen
- Colours come from the active theme, light or dark

## Related

- [`DateField` source](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/time/date_field.rs)
- [`DatePicker`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/time/date_picker.rs):
  a button that opens a calendar, for one day or a range
- [`TimeField`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/time/time_field.rs):
  the same segmented editing for a time of day
- [`Input`](https://github.com/isonomic-org/isonomic-ui-kit/tree/main/crates/component/src/input):
  the kit's text input, whose frame this field shares
