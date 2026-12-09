# Form

A layout for labelled fields with an optional footer for its buttons.
Your view keeps the values, checks and submits them.

## Overview

`Form` holds a list of `Field`s, each with a label, a control as its
child, and optionally a description, a required mark and a place in a
column grid. Every field shares the form's size, label width and label
text size.

## Import

```rust
use isonomic_ui::component::form::{Field, Form, field, h_form, v_form};
```

## Predictable composition

`Form::new()` starts with one column and labels above the controls.
`label_layout(Axis::Horizontal)` moves the labels beside the controls,
and `columns(2)` makes two columns of fields, independently of where the
labels go. `v_form()`, `h_form()` and `layout(Axis)` are shorthands.

```rust
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::component::form::{Field, Form};
use isonomic_ui::component::input::{Input, InputState};
use isonomic_ui::*;

fn shipping_form(city: &Entity<InputState>, postcode: &Entity<InputState>) -> impl IntoElement {
    Form::new()
        .label_layout(Axis::Horizontal)
        .columns(2)
        .child(Field::new().label("City").child(Input::new(city)))
        .child(Field::new().label("Postcode").child(Input::new(postcode)))
        .footer(Button::new("ship-continue").primary().label("Continue"))
}
```

Buttons belong in `footer`, which spans every column and sits at the
trailing edge. The form never submits by itself: wire the button's
`on_click` to your view.

## Usage

### Basic form

```rust
use isonomic_ui::component::form::{field, v_form};
use isonomic_ui::component::input::{Input, InputState};
use isonomic_ui::*;

fn newsletter(full_name: &Entity<InputState>, address: &Entity<InputState>) -> impl IntoElement {
    v_form()
        .child(field().label("Full name").child(Input::new(full_name)))
        .child(
            field()
                .label("Email address")
                .required(true)
                .child(Input::new(address)),
        )
}
```

### Horizontal form layout

```rust
use isonomic_ui::component::form::{field, h_form};
use isonomic_ui::component::input::{Input, InputState};
use isonomic_ui::*;

fn company_details(legal: &Entity<InputState>, vat: &Entity<InputState>) -> impl IntoElement {
    h_form()
        .label_width(px(110.))
        .child(field().label("Legal name").child(Input::new(legal)))
        .child(field().label("VAT number").child(Input::new(vat)))
}
```

### Multi-column form

```rust
use isonomic_ui::component::form::{field, v_form};
use isonomic_ui::component::input::{Input, InputState, Textarea, TextareaState};
use isonomic_ui::*;

fn event_form(
    starts: &Entity<InputState>,
    ends: &Entity<InputState>,
    agenda: &Entity<TextareaState>,
) -> impl IntoElement {
    v_form()
        .columns(2)
        .child(field().label("Starts").child(Input::new(starts)))
        .child(field().label("Ends").child(Input::new(ends)))
        .child(
            field()
                .label("Agenda")
                .col_span(2)
                .child(Textarea::new(agenda)),
        )
}
```

## Form Container and Layout

### Vertical layout (default)

Spacing and width are ordinary `Styled` methods.

```rust
use isonomic_ui::component::form::{field, v_form};
use isonomic_ui::component::input::{Input, InputState};
use isonomic_ui::*;

fn roomy(title: &Entity<InputState>, owner: &Entity<InputState>) -> impl IntoElement {
    v_form()
        .gap(px(16.))
        .max_w(px(420.))
        .child(field().label("Title").child(Input::new(title)))
        .child(field().label("Owner").child(Input::new(owner)))
}
```

### Horizontal layout

```rust
use isonomic_ui::component::form::{field, h_form};
use isonomic_ui::component::input::{Input, InputState};
use isonomic_ui::*;

fn proxy(host: &Entity<InputState>) -> impl IntoElement {
    h_form()
        .label_width(px(80.))
        .child(field().label("Host").child(Input::new(host)))
}
```

### Custom sizing

The form takes the kit's sizes through `Sizable` (`small()`, `large()`
and so on), and `label_text_size` sets the label text on its own.

```rust
use isonomic_ui::component::Sizable as _;
use isonomic_ui::component::form::{field, v_form};
use isonomic_ui::component::input::{Input, InputState};
use isonomic_ui::*;

fn headline_form(headline: &Entity<InputState>) -> impl IntoElement {
    v_form()
        .large()
        .label_text_size(rems(1.1))
        .child(field().label("Headline").child(Input::new(headline)))
}
```

## Form Validation

### Required fields

`required(true)` puts a red asterisk after the label. Checking the value
is up to your view.

```rust
use isonomic_ui::component::form::{Field, field};
use isonomic_ui::component::input::{Input, InputState};
use isonomic_ui::*;

fn iban_field(iban: &Entity<InputState>) -> Field {
    field().label("IBAN").required(true).child(Input::new(iban))
}
```

### Field descriptions

```rust
use isonomic_ui::component::form::{Field, field};
use isonomic_ui::component::input::{Input, InputState};
use isonomic_ui::*;

fn username_field(username: &Entity<InputState>) -> Field {
    field()
        .label("Username")
        .description("Letters, digits and dashes; you can change it later.")
        .child(Input::new(username))
}
```

### Dynamic descriptions

`description_fn` builds the description on each draw, such as a live
character count.

```rust
use isonomic_ui::component::form::{Field, field};
use isonomic_ui::component::input::{Textarea, TextareaState};
use isonomic_ui::*;

fn summary_field(summary: &Entity<TextareaState>) -> Field {
    let watched = summary.clone();
    field()
        .label("Summary")
        .description_fn(move |_window, cx| {
            let used = watched.read(cx).value().chars().count();
            div().child(format!("{used} of 280 characters"))
        })
        .child(Textarea::new(summary))
}
```

### Field visibility

A field with `visible(false)` takes no space in the form.

```rust
use isonomic_ui::component::form::{Field, field};
use isonomic_ui::component::switch::Switch;
use isonomic_ui::*;

fn debug_field(is_developer: bool) -> Field {
    field()
        .label("Verbose logging")
        .visible(is_developer)
        .child(Switch::new("verbose-logs"))
}
```

### Naming controls for screen readers

A field with a text label also names the control inside it, so a screen
reader announces "Project name" on the input below. The control's own
`accessibility_label`, and then its own visible label (such as a
checkbox's), still come first. When the label is an element built with
`label_fn`, name the control with `Field::accessibility_label`.

```rust
use isonomic_ui::component::form::{field, v_form};
use isonomic_ui::component::input::{Input, InputState};
use isonomic_ui::component::rating::Rating;
use isonomic_ui::*;

fn project(name: &Entity<InputState>) -> impl IntoElement {
    v_form()
        .child(field().label("Project name").child(Input::new(name)))
        .child(
            field()
                .label_fn(|_, _| div().child("★ Stars"))
                .accessibility_label("Hotel rating")
                .child(Rating::new("hotel-rating")),
        )
}
```

The first form control laid out in the field takes the label. A control
built from others, such as a number input with its text box, is named
once; a second control in the same field needs its own
`accessibility_label`. In a field that holds no form control, such as a
button that opens a popover, a control in the open popover takes the label,
so name that control itself.

## Submit Handling

### Basic submit pattern

Read and check the values when the button is pressed.

```rust
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::component::form::{field, v_form};
use isonomic_ui::component::input::{Input, InputState};
use isonomic_ui::*;

struct Feedback {
    topic: Entity<InputState>,
    details: Entity<InputState>,
}

impl Feedback {
    fn send(&mut self, cx: &mut Context<Self>) {
        let topic = self.topic.read(cx).value();
        if topic.trim().is_empty() {
            return;
        }
        println!("sending {topic}: {}", self.details.read(cx).value());
    }
}

impl Render for Feedback {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_form()
            .child(field().label("Topic").child(Input::new(&self.topic)))
            .child(field().label("Details").child(Input::new(&self.details)))
            .footer(
                Button::new("feedback-send")
                    .primary()
                    .label("Send feedback")
                    .on_click(cx.listener(|this, _, _, cx| this.send(cx))),
            )
    }
}
```

### Form with action buttons

```rust
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::component::form::{field, v_form};
use isonomic_ui::component::h_flex;
use isonomic_ui::component::input::{Input, InputState};
use isonomic_ui::*;

fn draft_post(heading: &Entity<InputState>) -> impl IntoElement {
    v_form()
        .child(field().label("Heading").child(Input::new(heading)))
        .footer(
            h_flex()
                .gap_2()
                .child(Button::new("post-discard").ghost().label("Discard"))
                .child(Button::new("post-preview").outline().label("Preview"))
                .child(Button::new("post-publish").primary().label("Publish")),
        )
}
```

## Field Groups

### Related fields

A field's child can be a layout of several controls. `items_start` keeps
the label at the top when the content is tall.

```rust
use isonomic_ui::component::form::{field, v_form};
use isonomic_ui::component::input::{Input, InputState};
use isonomic_ui::component::{h_flex, v_flex};
use isonomic_ui::*;

fn billing_address(
    line1: &Entity<InputState>,
    town: &Entity<InputState>,
    zip: &Entity<InputState>,
) -> impl IntoElement {
    v_form().child(
        field().label("Billing address").items_start().child(
            v_flex().gap_2().child(Input::new(line1)).child(
                h_flex()
                    .gap_2()
                    .child(div().flex_1().child(Input::new(town)))
                    .child(div().w(px(96.)).child(Input::new(zip))),
            ),
        ),
    )
}
```

### Custom field components

Any control can go in a field, such as a date picker or a color select.

```rust
use isonomic_ui::component::color_picker::{ColorPickerState, ColorSelect};
use isonomic_ui::component::date_picker::{DatePicker, DatePickerState};
use isonomic_ui::component::form::{field, v_form};
use isonomic_ui::component::switch::Switch;
use isonomic_ui::*;

fn calendar_settings(
    accent: &Entity<ColorPickerState>,
    holiday: &Entity<DatePickerState>,
) -> impl IntoElement {
    v_form()
        .child(
            field()
                .label("Calendar color")
                .child(ColorSelect::new(accent)),
        )
        .child(
            field()
                .label("First day off")
                .description("Shown on the team calendar.")
                .child(DatePicker::new(holiday)),
        )
        .child(
            field()
                .label("Reminders")
                .child(Switch::new("remind").label("The day before")),
        )
}
```

### Conditional fields

```rust
use isonomic_ui::component::form::{field, v_form};
use isonomic_ui::component::input::{Input, InputState};
use isonomic_ui::component::select::{Select, SelectState};
use isonomic_ui::*;

fn payout_form(
    method: &Entity<SelectState<Vec<String>>>,
    swift: &Entity<InputState>,
    paying_abroad: bool,
) -> impl IntoElement {
    v_form()
        .child(field().label("Payout method").child(Select::new(method)))
        .child(
            field()
                .label("SWIFT code")
                .visible(paying_abroad)
                .required(paying_abroad)
                .child(Input::new(swift)),
        )
}
```

## Grid Layout and Positioning

### Column spanning

```rust
use isonomic_ui::component::form::{field, v_form};
use isonomic_ui::component::input::{Input, InputState};
use isonomic_ui::*;

fn card_form(inputs: [&Entity<InputState>; 4]) -> impl IntoElement {
    let [number, month, year, holder] = inputs;
    v_form()
        .columns(3)
        .child(field().label("Card number").child(Input::new(number)))
        .child(field().label("Month").child(Input::new(month)))
        .child(field().label("Year").child(Input::new(year)))
        .child(
            field()
                .label("Name on card")
                .col_span(3)
                .child(Input::new(holder)),
        )
}
```

### Column positioning

`col_start` and `col_end` place a field on a given column line.

```rust
use isonomic_ui::component::form::{field, v_form};
use isonomic_ui::component::input::{Input, InputState};
use isonomic_ui::*;

fn offset_note(code: &Entity<InputState>, note: &Entity<InputState>) -> impl IntoElement {
    v_form()
        .columns(4)
        .child(field().label("Code").child(Input::new(code)))
        .child(
            field()
                .label("Note")
                .col_start(2)
                .col_end(5)
                .child(Input::new(note)),
        )
}
```

### Responsive layout

Pick the column count from the window's width.

```rust
use isonomic_ui::component::form::{field, v_form};
use isonomic_ui::component::input::{Input, InputState};
use isonomic_ui::prelude::FluentBuilder as _;
use isonomic_ui::*;

fn profile(
    window: &Window,
    who: &Entity<InputState>,
    about: &Entity<InputState>,
) -> impl IntoElement {
    let narrow = window.viewport_size().width < px(640.);
    v_form()
        .columns(if narrow { 1 } else { 2 })
        .child(field().label("Display name").child(Input::new(who)))
        .child(
            field()
                .label("About")
                .when(!narrow, |about| about.col_span(2))
                .child(Input::new(about)),
        )
}
```

## Examples

### Sign-up form

```rust
use isonomic_ui::component::Disableable as _;
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::component::checkbox::Checkbox;
use isonomic_ui::component::form::{field, v_form};
use isonomic_ui::component::input::{Input, InputState};
use isonomic_ui::*;

struct SignUp {
    email: Entity<InputState>,
    password: Entity<InputState>,
    accepted: bool,
}

impl Render for SignUp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_form()
            .child(
                field()
                    .label("Email")
                    .required(true)
                    .child(Input::new(&self.email)),
            )
            .child(
                field()
                    .label("Password")
                    .required(true)
                    .description("Twelve characters or more.")
                    .child(Input::new(&self.password)),
            )
            .child(
                field().label_indent(false).child(
                    Checkbox::new("accept-policy")
                        .label("I accept the privacy policy")
                        .checked(self.accepted)
                        .on_click(cx.listener(|this, checked: &bool, _, cx| {
                            this.accepted = *checked;
                            cx.notify();
                        })),
                ),
            )
            .footer(
                Button::new("sign-up")
                    .primary()
                    .disabled(!self.accepted)
                    .label("Create workspace"),
            )
    }
}
```

### Settings form with sections

A full-width field with no control but a separator makes a section
heading.

```rust
use isonomic_ui::component::form::{field, v_form};
use isonomic_ui::component::input::{Input, InputState};
use isonomic_ui::component::separator::Separator;
use isonomic_ui::component::switch::Switch;
use isonomic_ui::*;

fn workspace_settings(name: &Entity<InputState>, domain: &Entity<InputState>) -> impl IntoElement {
    v_form()
        .columns(2)
        .child(
            field()
                .label("Workspace")
                .col_span(2)
                .child(Separator::horizontal()),
        )
        .child(field().label("Name").child(Input::new(name)))
        .child(field().label("Domain").child(Input::new(domain)))
        .child(
            field()
                .col_span(2)
                .child(Switch::new("sso").label("Single sign-on")),
        )
}
```

### Support request

```rust
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::component::form::{field, v_form};
use isonomic_ui::component::input::{Input, InputState, Textarea, TextareaState};
use isonomic_ui::*;

fn support(mail: &Entity<InputState>, problem: &Entity<TextareaState>) -> impl IntoElement {
    v_form()
        .child(field().label("Email").child(Input::new(mail)))
        .child(
            field()
                .label("What went wrong?")
                .required(true)
                .items_start()
                .description("Steps to reproduce help us most.")
                .child(Textarea::new(problem)),
        )
        .footer(Button::new("request-send").primary().label("Send request"))
}
```

## When to use

- Any control that needs a label, a description and a required mark it
  does not draw itself.
- Forms that mix different controls and should still line up, with the
  same spacing and type for every label and description.

## When not to use

- A single checkbox or switch: its own label sits beside it.
- A list of settings rows with titles and descriptions on the left and a
  control on the right: use the kit's settings page.

## Usage with your data

The form has no error state of its own: check the value in your view and
show a message in the description, in the theme's danger color.

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::form::{Field, field};
use isonomic_ui::component::input::{Input, InputState};
use isonomic_ui::prelude::FluentBuilder as _;
use isonomic_ui::*;

fn budget_field(budget: &Entity<InputState>, cx: &App) -> Field {
    let over = budget
        .read(cx)
        .value()
        .parse::<f64>()
        .is_ok_and(|amount| amount > 100.);
    let warning = cx.theme().danger;
    field()
        .label("Budget per run")
        .child(Input::new(budget))
        .description_fn(move |_window, _cx| {
            div()
                .text_color(warning)
                .when(over, |line| line.child("The limit is 100 per run."))
        })
}
```

## API reference

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `Form::new` / `v_form` | | | A one-column form with labels above the controls. |
| `Form::horizontal` / `h_form` | | | Labels beside the controls. |
| `label_layout` / `layout` | `Axis` | `Axis::Vertical` | Where labels sit relative to their controls. |
| `columns` | `usize` | `1` | How many columns of fields. |
| `label_width` | `Pixels` | `px(140.)` | Label width in a horizontal form. |
| `label_text_size` | `Rems` | the form's size | Label text size. |
| `child` / `children` | `impl Into<Field>` / `impl IntoIterator<Item = Field>` | none | Adds fields. |
| `footer` | `impl IntoElement` | none | A full-width row after the fields. |
| `Field::label` / `label_fn` | text or element | none | The label, or a closure that builds it. A text label also names the control inside. |
| `Field::accessibility_label` | `impl Into<SharedString>` | the text label | The name given to the control inside, for an element label or a different spoken name. |
| `Field::description` / `description_fn` | text or element | none | A quiet line under the control. |
| `Field::required` | `bool` | `false` | A red asterisk after the label. |
| `Field::visible` | `bool` | `true` | Hides the field and the space it takes. |
| `Field::label_indent` | `bool` | `true` | Whether an unlabelled field keeps the label's space. |
| `Field::items_start` / `items_center` / `items_end` | | start | How the label lines up with the control. |
| `Field::col_span` / `col_start` / `col_end` | `u16` / `i16` / `i16` | `1` / auto / auto | The field's place in the column grid. |

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Tab` | Moves from control to control; labels and descriptions are not stops |

## Accessibility

- A text label names the first form control inside the field for
  assistive technology. The control's own `accessibility_label` or visible
  label comes first; `Field::accessibility_label` names it when the label
  is an element.
- Say what is required in the description too, so the red asterisk is not
  the only cue.

## Motion

- None.

## Responsive behavior

- The form fills its container and fields share the columns evenly; pick
  `columns` from the space you have.

## Related

- [Form source](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/form/form.rs)
- [Input](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/input/input.rs):
  the text field most forms are made of.
