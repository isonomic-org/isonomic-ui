# Form select

A form field that settles on one value from a list. The options can be
split into named groups, the field shows a quieter placeholder until
something is chosen, and it can carry a required mark, an error line under
it and a "Clear" entry that empties it again.

## Overview

The field is a full-width outlined button with the chosen label and an
up-and-down chevron. Pressing it opens a menu that lists each group under
its heading, ticks the current value and greys out options that are not
available. It sits next to text inputs in a form with the same outline, so
a column of fields reads as one.

## When to use

- Choosing a single value in a form: an account to post to, a tax rate, a
  region, a plan.
- Long-ish lists that fall naturally into a few groups, where a heading
  per group helps people find their option.

## When not to use

- Two to four choices that should all stay in view: use a segmented
  switcher or radio buttons.
- Lists people need to search, or several choices at once: use the
  combobox.
- Commands such as Rename or Archive rather than a value: use a dropdown
  menu.

## Installation

The field lives in the `isonomic-ui-extra` crate, which builds on
`isonomic-ui`. Add both to your application.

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

The field keeps no state. Hold the chosen value in your view, pass it to
`value`, and store whatever `on_pick` reports. `on_pick` gets `None` when
the reader picks "Clear".

```rust
use isonomic_ui::*;
use isonomic_ui_extra::form_select::{FormSelect, SelectGroup, SelectOption};

struct ShippingForm {
    carrier: Option<SharedString>,
}

fn carriers() -> Vec<SelectGroup> {
    vec![
        SelectGroup::new(
            "Ground",
            vec![
                SelectOption::new("post", "Standard post, 3 days"),
                SelectOption::new("van", "Local van, next day"),
            ],
        ),
        SelectGroup::new(
            "Air",
            vec![
                SelectOption::new("express", "Express air"),
                SelectOption::new("charter", "Charter (paused)").disabled(),
            ],
        ),
    ]
}

impl Render for ShippingForm {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity().downgrade();
        FormSelect::new("carrier", "Carrier", carriers())
            .placeholder("Pick a carrier")
            .clearable()
            .value(self.carrier.clone())
            .on_pick(move |value, _window, cx| {
                view.update(cx, |form, cx| {
                    form.carrier = value;
                    cx.notify();
                })
                .ok();
            })
            .w(px(280.))
    }
}
```

### Required fields and errors

`required` adds a red star after the label and says "required" to
assistive technology. The field does not check anything itself: test the
value when the form is sent and pass the message to `error`, which colours
the outline and shows the text under the field.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::form_select::{FormSelect, SelectGroup, SelectOption};

fn region_field(region: Option<SharedString>, submitted: bool) -> impl IntoElement {
    let error = (submitted && region.is_none()).then(|| "Choose where the data is kept.".into());
    FormSelect::new(
        "region",
        "Data region",
        vec![SelectGroup::new(
            "",
            vec![
                SelectOption::new("eu", "Frankfurt"),
                SelectOption::new("us", "Virginia"),
                SelectOption::new("ap", "Singapore"),
            ],
        )],
    )
    .required()
    .value(region)
    .error(error)
}
```

A group with an empty name shows its options with no heading above them,
which suits a short flat list.

## API reference

### FormSelect

[`FormSelect`] is a `RenderOnce` element that also implements `Styled`, so
width and margins can be set on it directly.

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `new` | `(impl Into<ElementId>, impl Into<SharedString>, Vec<SelectGroup>)` | required | The field's id, its label and the grouped options. |
| `value` | `Option<SharedString>` | `None` | The chosen value; `None` shows the placeholder. |
| `placeholder` | `impl Into<SharedString>` | `"Choose…"` | Shown in muted ink while nothing is chosen. |
| `required` | none | off | Adds a star after the label and "required" to its spoken name. |
| `clearable` | none | off | Adds "Clear" at the end of the menu once a value is chosen. |
| `error` | `Option<SharedString>` | `None` | Outlines the field in the danger colour and shows the message under it. |
| `on_pick` | `Fn(Option<SharedString>, &mut Window, &mut App)` | none | Called with the value picked, or `None` after "Clear". |

### SelectGroup and SelectOption

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `SelectGroup::new` | `(impl Into<SharedString>, Vec<SelectOption>)` | required | A heading and its options; an empty heading is not drawn. |
| `SelectOption::new` | `(impl Into<SharedString>, impl Into<SharedString>)` | required | The value reported when picked and the label shown. |
| `SelectOption::disabled` | none | enabled | Greys the option out so it cannot be picked. |

`label_for(groups, value)` looks up the label of a value across every
group, which is handy for showing the choice elsewhere.

[`FormSelect`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/form_select.rs

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Enter` or `Space` | On the field, opens the menu |
| `Up` or `Down` | Moves the highlight through the options |
| `Enter` | Picks the highlighted option and closes the menu |
| `Escape` | Closes the menu and leaves the value as it was |
| `Tab` | Moves on to the next field |

## Accessibility

- The field is a button whose spoken name joins the label, "required"
  when set, and the chosen label or "nothing picked", for example
  "Carrier, required: Express air".
- The chosen option carries a check mark in the menu, so the state does
  not depend on colour alone.
- An error is written out under the field next to an alert icon, not only
  shown by the red outline.

## Motion

- The menu opens and closes with the kit's popup menu animation, and the
  highlight follows the pointer and the arrow keys.
- Under the kit's reduced-motion setting the menu appears at once.

## Responsive behavior

- The field fills the width it is given; a long label is cut short with an
  ellipsis.
- The menu is at least 240 px wide and scrolls once it passes 320 px in
  height.
- Colours come from the active theme, so light and dark themes follow
  without extra work.

## Related

- Input: free text with the same outline, label and error line.
- Combobox: search a long list, or pick several values.
- Segmented switcher: two to a handful of options, all visible.
- Filter menu: grouped filters with removable chips.
