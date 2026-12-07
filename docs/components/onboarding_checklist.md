# Onboarding checklist

A small card of first steps with a progress bar above them. People tick the
steps off in any order; the bar and the count keep up. For a demo or an
empty state, the card can also tick its open steps by itself, one after
another, until someone clicks or types.

## When to use

- A list of first steps that walks a new account through setting up
- Any short set of tasks where seeing progress makes finishing feel good

## When not to use

- Many steps: beyond about eight, the card stops being easy to take in
- Wordy steps: each one keeps to a single line and is cut off with an
  ellipsis
- Steps that have to be done in order: use a stepper that unlocks one step
  at a time

## Installation

The checklist lives in the `isonomic-ui-extra` crate, next to the kit.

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

Give the checklist an id and its steps. It remembers which steps are ticked
under that id, so keep the id the same between renders. `on_change`
reports every step with its state each time one is ticked or unticked.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::onboarding_checklist::{ChecklistStep, OnboardingChecklist};

fn first_week() -> impl IntoElement {
    OnboardingChecklist::new("first-week")
        .title("Your first week")
        .step(ChecklistStep::new("invite", "Invite two teammates"))
        .step(ChecklistStep::new("calendar", "Link your calendar"))
        .step(ChecklistStep::new("profile", "Add a profile photo").done(true))
        .on_change(|steps, _window, _cx| {
            let ticked = steps.iter().filter(|(_, done)| *done).count();
            println!("{ticked} of {} steps done", steps.len());
        })
}
```

## Examples

### Plays by itself

`auto_play(true)` ticks the first open step after each `interval`, and when
every step is done it rests a little longer and starts again from the
steps that began ticked. The first click or key press on the card stops it
for good.

```rust
use std::time::Duration;

use isonomic_ui::*;
use isonomic_ui_extra::onboarding_checklist::{ChecklistStep, OnboardingChecklist};

fn demo_card() -> impl IntoElement {
    OnboardingChecklist::new("demo-setup")
        .steps([
            ChecklistStep::new("import", "Import last year's invoices"),
            ChecklistStep::new("tax", "Set your tax rate"),
            ChecklistStep::new("logo", "Upload your logo"),
        ])
        .auto_play(true)
        .interval(Duration::from_millis(1800))
}
```

### With app icons

`icon` puts a small icon at the end of a step's row, for example the place
where the step happens.

```rust
use isonomic_ui::component::IconName;
use isonomic_ui::*;
use isonomic_ui_extra::onboarding_checklist::{ChecklistStep, OnboardingChecklist};

fn connected_steps() -> impl IntoElement {
    OnboardingChecklist::new("connect")
        .title("Connect your tools")
        .step(ChecklistStep::new("mail", "Forward receipts by email").icon(IconName::Inbox))
        .step(ChecklistStep::new("alerts", "Choose your alerts").icon(IconName::Bell))
        .step(ChecklistStep::new("code", "Add the repository").icon(IconName::Github))
}
```

## API reference

### OnboardingChecklist

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `OnboardingChecklist::new` | `impl Into<ElementId>` | none | An empty checklist; the id keeps its ticks between renders. |
| `step` / `steps` | `ChecklistStep` / `impl IntoIterator<Item = ChecklistStep>` | none | Adds one step, or several, in order. |
| `title` | `impl Into<SharedString>` | `"Getting set up"` | The heading above the bar. |
| `auto_play` | `bool` | `false` | Ticks the open steps in turn, then begins again; the first click or key press ends it. |
| `interval` | `Duration` | 2.2 seconds | The pause between two automatic ticks. |
| `on_change` | `Fn(&[(SharedString, bool)], &mut Window, &mut App)` | none | Runs after a tick or untick with every step's id and whether it is done. |
| `Styled` methods | `StyleRefinement` | | Size and spacing of the card, which is at most 380 pixels wide. |

### ChecklistStep

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `ChecklistStep::new` | `(id, label)` | none | An open step. |
| `done` | `bool` | `false` | Whether the step starts ticked. A step added later brings its own starting state. |
| `icon` | `impl Into<Icon>` | none | A small icon at the end of the row. |

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Tab` | Moves between the steps |
| `Space` or `Enter` | Ticks or unticks the focused step |

## Accessibility

- Every step is a checkbox named after its label, and the bar is a progress
  bar named after the title
- The count beside the title is plain text, so it is read along with the
  heading
- Automatic ticking ends the moment someone clicks or types, so it never
  works against the person using the card

## Motion

- The progress bar eases to its new length when a step changes
- A ticked step fills its ring with the accent colour, shows a check mark,
  and its label turns quiet and is struck through
- Rows fade in a light wash on hover
- Steps never move when they are ticked, so nothing jumps

## Responsive behavior

- The card fills its container up to 380 pixels
- Long titles and step labels stay on one line and end in an ellipsis
- Colours come from the active theme, so light and dark follow the
  application

## Related

- [Button](https://github.com/isonomic-org/isonomic-ui-kit/tree/main/crates/component/src/button):
  primary, secondary, ghost and danger buttons with icons, sizes and a
  loading state
- [Prompt composer](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/prompt_composer.rs):
  the box for writing to an assistant, with attachments and a send button
- [Grouped setup checklist](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/grouped_setup_checklist.rs):
  a longer setup list split into groups
