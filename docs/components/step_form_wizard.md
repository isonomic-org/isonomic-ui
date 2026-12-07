# Step form wizard

A long form broken into short steps for setup, sign-up or checkout. A row
of thin bars at the top shows the way: steps fill in as they are reached
and get a check once done, and done steps can be clicked to go back. Each
step holds a few fields, checks them when people press Continue, and the
last step is a review of everything entered, followed by a success panel.

## When to use

- Setting up an account, a workspace or an order, where one long form
  would be too much to face at once
- Flows where later answers build on earlier ones and a review should
  come before anything gets made

## When not to use

- Two or three fields: one plain form is quicker
- Settings people move around in freely: use tabs or sections

## Installation

The wizard lives in the `isonomic-ui-extra` crate, next to the kit.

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

The wizard is a view: create it once with its steps and subscribe to
`StepFormEvent`. A review step follows the last step you add. When Finish
is pressed you get every value in `Submit`; do the work, then call
`complete` with the result to show the success panel or an error beside
the button.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::step_form_wizard::{
    StepFormEvent, StepFormWizard, WizardChoice, WizardField, WizardStep, WizardValue,
};

struct NewShop {
    wizard: Entity<StepFormWizard>,
    _events: Subscription,
}

fn not_shouting(text: &str) -> Option<String> {
    (text.len() > 3 && text.chars().all(|c| !c.is_lowercase()))
        .then(|| "Please do not use only capitals".to_string())
}

impl NewShop {
    fn new(cx: &mut Context<Self>) -> Self {
        let store = WizardStep::new("Store")
            .heading("Name your shop")
            .description("Customers see this name on every receipt.")
            .field(WizardField::text("name", "Shop name").check(not_shouting))
            .field(
                WizardField::text("url", "Web address")
                    .prefix("shop.example/")
                    .slug_of("name")
                    .hint("Filled in from the name until you edit it"),
            );
        let staff = WizardStep::new("Staff").field(
            WizardField::tags("staff", "Invite staff")
                .placeholder("someone@example.com")
                .max(5)
                .optional()
                .review_empty("Nobody yet"),
        );
        let plan = WizardStep::new("Plan").field(
            WizardField::choice("plan", "Plan")
                .default("starter")
                .option(WizardChoice::new("starter", "Starter").aside("Free"))
                .option(
                    WizardChoice::new("grow", "Grow")
                        .aside("12.00 a month")
                        .description("Discount codes and gift cards")
                        .badge("Popular"),
                ),
        );
        let wizard = cx.new(|cx| {
            StepFormWizard::new(cx)
                .step(store)
                .step(staff)
                .step(plan)
                .review("Check and open", "You can change all of this later.")
                .submit_label("Open shop", "Opening\u{2026}")
                .success("Your shop is open", "Invites have gone out to your staff.")
        });
        let events = cx.subscribe(&wizard, |_this, wizard, event: &StepFormEvent, cx| {
            if let StepFormEvent::Submit(values) = event {
                let named = values.iter().any(|(name, value)| {
                    name == "name" && *value != WizardValue::Text(String::new())
                });
                let result = if named {
                    Ok(())
                } else {
                    Err("The shop needs a name".into())
                };
                wizard.update(cx, |wizard, cx| wizard.complete(result, cx));
            }
        });
        Self {
            wizard,
            _events: events,
        }
    }
}

impl Render for NewShop {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().w_full().child(self.wizard.clone())
    }
}
```

## API reference

### StepFormWizard

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `StepFormWizard::new` | `&mut Context<Self>` | none | An empty wizard. |
| `step` | `WizardStep` | none | Adds a step; a review step always follows the last one. Values are shared by all steps, so going back keeps what was typed. |
| `review` | `(heading, description)` | | The review step's heading and line. Each row of the review has an Edit link back to its step. |
| `submit_label` | `(label, submitting)` | `"Finish"`, `"Creating…"` | The finish button's label, and its label while you do the work. |
| `success` | `(heading, line)` | | The heading and line of the panel that replaces the steps once done, with a check and a Start over button. |
| `complete` | `(Result<(), SharedString>, &mut Context<Self>)` | | Ends finishing: `Ok` shows the success panel, `Err` shows the message next to the button. |
| `values` | `fn(&self, &App) -> Vec<(SharedString, WizardValue)>` | | Every field's value as it stands. |

`StepFormEvent` has three cases: `StepChanged(index)` whenever the step
changes (the review is the index after the last step), `Submit(values)`
when Finish is pressed, and `Reset` when the success panel starts over.

### WizardStep and WizardField

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `WizardStep::new` | `impl Into<SharedString>` | none | A step; its title shows in the step bar and the review. |
| `WizardStep::heading` / `description` | `impl Into<SharedString>` | the title / none | The heading and line over the step's fields. |
| `WizardStep::field` | `WizardField` | none | Adds a field. |
| `WizardField::text` | `(name, label)` | none | A one-line text field. |
| `WizardField::tags` | `(name, label)` | none | A field that turns entries into chips; Enter, a comma or a pasted list adds, the chip's remove button or Backspace in the empty field takes one off. Entries are checked as email addresses unless `check` says otherwise. |
| `WizardField::choice` | `(name, label)` | none | Cards to pick one from, filled with `option`. |
| `hint` / `placeholder` | `impl Into<SharedString>` | none | Help under the field, and text in an empty field. |
| `prefix` | `impl Into<SharedString>` | none | Fixed text before a text field's value, such as an address. |
| `default` | `impl Into<SharedString>` | empty | The starting text, or the starting choice's value. |
| `optional` | | required | Lets the field stay empty and marks it Optional. |
| `check` | `Fn(&str) -> Option<String>` | none | Checks a text value, or each chip, returning the message to show. |
| `slug_of` | `impl Into<SharedString>` | none | Fills the field with a web-safe form of another field until it is edited by hand. |
| `max` | `usize` | none | The most chips a chip field takes. |
| `review_empty` | `impl Into<SharedString>` | none | What the review shows for a field left empty. |
| `WizardChoice::new` | `(value, title)` | none | A card, with optional `aside`, `description` and `badge`. |

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Enter` | Continues; in a chip field, adds what was typed first |
| `Tab` | Goes from field to field, then to the Back and Continue buttons |
| `Left`, `Right`, `Up` or `Down` | In choice cards, moves to and picks the next card; `Enter` then continues |
| `,` | In a chip field, adds what was typed |
| `Backspace` | In an empty chip field, removes the last chip |

## Accessibility

- Done steps in the bar are buttons that go back to them
- Moving to a step puts focus in its first field, and a failed Continue
  puts it in the first field with a problem
- Each field shows its message right under it, in the danger colour, and
  optional fields are labelled as such

## Motion

- Reached steps fill their bar and done ones show a check
- A field's message appears under it when Continue finds a problem
- The success panel shows a check in the success colour

## Responsive behavior

- The wizard fills its container up to 520 pixels
- Step titles in the bar stay on one line and end in an ellipsis when
  space is short
- Colours come from the active theme, so light and dark follow the
  application

## Related

- [Grouped setup checklist](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/grouped_setup_checklist.rs):
  a setup panel with a progress bar and groups of tasks
- [Onboarding checklist](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/onboarding_checklist.rs):
  a short list of first steps with a progress bar and auto play
- [Combobox](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/combobox.rs):
  pick one or several items from a searchable list
- [Segmented switcher](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/segmented_switcher.rs):
  switch between a few options in one control
