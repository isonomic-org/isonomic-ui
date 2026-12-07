# Questionnaire

`Questionnaire` walks a person through a fixed series of questions, one at
a time, tracking the current question, answers, validation, progress and
navigation. The page, `GroupBox`, `Dialog` or `Sheet` around it still owns
closing, saving, sending and any product-specific branching.

## Import

```rust
use isonomic_ui::component::questionnaire::{
    Questionnaire, QuestionnaireActions, QuestionnaireChoice, QuestionnaireChoiceDescription,
    QuestionnaireChoices, QuestionnaireDescription, QuestionnaireError, QuestionnaireInput,
    QuestionnaireItem, QuestionnaireNext, QuestionnairePrevious, QuestionnaireProgress,
    QuestionnaireSkip, QuestionnaireState, QuestionnaireSubmit, QuestionnaireTitle,
};
```

## Usage

Describe the questions once as definitions, and create a single
`QuestionnaireState` entity from them. Every part reads that one entity.

```rust
use isonomic_ui::component::input::InputState;
use isonomic_ui::component::questionnaire::{
    QuestionnaireChoiceDefinition as Choice, QuestionnaireInputDefinition,
    QuestionnaireItemDefinition as Question, QuestionnaireState,
};
use isonomic_ui::*;

fn onboarding(window: &mut Window, cx: &mut App) -> Entity<QuestionnaireState> {
    let other_role = cx.new(|cx| InputState::new(window, cx).placeholder("Your role"));
    let questions = vec![
        Question::new("role", "What best describes your work?")
            .with_required(true)
            .with_description("Pick one, or describe it in your own words.")
            .with_choices([
                Choice::new("eng", "Engineering").with_description("Builds and ships software."),
                Choice::new("ops", "Operations"),
                Choice::new("fin", "Finance"),
            ])
            .with_input(QuestionnaireInputDefinition::new(
                other_role,
                "Another role",
            )),
        Question::new("team", "How large is your team?")
            .with_description("Skip this if it changes often.")
            .with_choices([
                Choice::new("solo", "Just me"),
                Choice::new("group", "Two or more"),
            ]),
    ];
    cx.new(|cx| QuestionnaireState::new(questions, cx).expect("names and values are unique"))
}
```

Then compose the parts, with one `QuestionnaireItem` for every definition.
Only the current item renders; an item you leave out of the composition
shows as an empty step when navigation reaches it.

```rust
use isonomic_ui::component::questionnaire::*;
use isonomic_ui::*;

fn question(
    survey: &Entity<QuestionnaireState>,
    name: &'static str,
    values: &[&'static str],
) -> QuestionnaireItem {
    let mut choices = QuestionnaireChoices::new(survey, name);
    for value in values {
        choices = choices.child(QuestionnaireChoice::new(survey, name, *value));
    }
    QuestionnaireItem::new(survey, name)
        .child(QuestionnaireTitle::new(survey, name))
        .child(QuestionnaireDescription::new(survey, name))
        .child(choices.child(QuestionnaireInput::new(survey, name)))
        .child(QuestionnaireError::new(survey, name))
}

fn onboarding_view(survey: &Entity<QuestionnaireState>) -> impl IntoElement {
    let buttons = QuestionnaireActions::new(survey)
        .child(QuestionnairePrevious::new(survey))
        .child(QuestionnaireSkip::new(survey))
        .child(QuestionnaireNext::new(survey))
        .child(QuestionnaireSubmit::new(survey));
    Questionnaire::new(survey)
        .child(QuestionnaireProgress::new(survey))
        .child(question(survey, "role", &["eng", "ops", "fin"]))
        .child(question(survey, "team", &["solo", "group"]))
        .child(buttons)
}
```

`QuestionnaireInput` draws nothing for an item without an input
definition, so the helper can add it to every item.

## Composition

```text
Questionnaire
├── QuestionnaireProgress
├── QuestionnaireItem
│   ├── QuestionnaireTitle
│   ├── QuestionnaireDescription
│   ├── QuestionnaireChoices
│   │   ├── QuestionnaireChoice
│   │   │   └── QuestionnaireChoiceDescription (in a custom body)
│   │   └── QuestionnaireInput
│   └── QuestionnaireError
└── QuestionnaireActions
    ├── QuestionnairePrevious
    ├── QuestionnaireSkip
    ├── QuestionnaireNext
    └── QuestionnaireSubmit
```

Every part takes GPUI styling and mixes with the kit's buttons, inputs,
radios, progress bars, group boxes and dialogs. Give all parts the same
state; a part of your own reads it and calls its methods rather than
keeping its own copy of the answers.

`QuestionnaireChoice` brings its own indicator, label and shortcut hint.
Children replace the label and description but keep activation, focus,
state and accessibility. `indicator_style`, `content_style` and
`shortcut_style` restyle one region; `render_indicator` replaces one:

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::questionnaire::{
    QuestionnaireChoice, QuestionnaireChoiceDescription, QuestionnaireState,
};
use isonomic_ui::*;

fn square_mark(survey: &Entity<QuestionnaireState>) -> QuestionnaireChoice {
    let hint = QuestionnaireChoiceDescription::new().child("Builds and ships software.");
    QuestionnaireChoice::new(survey, "role", "eng")
        .shortcut_style(StyleRefinement::default().opacity(0.7))
        .render_indicator(|choice, _, cx| {
            let fill = if choice.is_selected() {
                cx.theme().primary
            } else {
                cx.theme().border
            };
            div().size_3().rounded_sm().bg(fill).into_any_element()
        })
        .child(div().child("Engineering").child(hint))
}
```

`render_shortcut` likewise replaces the `KeyHint` hint. A renderer owns its
region, so the matching style hook is ignored; the
`QuestionnaireChoiceState` it gets offers `shortcut`, `is_selected`,
`is_invalid` and `is_disabled`.

## Choices

Items take one answer by default. Activating a choice (click, `Space`,
`Enter` or its shortcut) answers and confirms the item: after a short pause
the next enabled item appears, or the form submits after the last. A
failing answer stays with its error. Re-picking the current answer confirms
at once, reduced motion drops the pause, and arrows or typing never confirm.

`with_multiple(true)` makes choices toggle, and `Next` moves on. Answers
read back in definition order; a choice disabled later leaves the answer.
Definitions set the start: a choice may start selected, and items, choices
or inputs may start disabled.

```rust
use isonomic_ui::component::questionnaire::{
    QuestionnaireChoiceDefinition as Choice, QuestionnaireItemDefinition as Question,
};

fn plan_questions() -> Vec<Question> {
    vec![
        Question::new("billing", "How do you want to pay?").with_choices([
            Choice::new("monthly", "Monthly"),
            Choice::new("yearly", "Yearly").with_default_selected(true),
        ]),
        Question::new("channels", "Where should alerts go?")
            .with_multiple(true)
            .with_choices([
                Choice::new("app", "In the app"),
                Choice::new("pager", "Pager (soon)").with_disabled(true),
            ]),
        Question::new("sso", "Single sign-on setup").with_disabled(true),
    ]
}
```

`QuestionnaireState::new` returns a `QuestionnaireSchemaError` for repeated
names or values, or two defaults on a single-answer item; setters return
it for unknown names.

## Freeform answer

A `QuestionnaireInputDefinition` lets people type an answer that is not
among the choices. Its second argument is the accessible label; a
placeholder does not replace it.

Text of only spaces is no answer. A draft survives picking a fixed choice
but is submitted only while it is the active answer; on a multiple-answer
item it can join selected choices.

## Validation

Required items are checked for you. For anything else, give an item a
synchronous validator: it receives a `QuestionnaireValidationContext` with
the item, its answer and every enabled answer. `Next` checks the current
item; `Submit` checks them all and moves to the first that fails.

```rust
use isonomic_ui::component::questionnaire::QuestionnaireItemDefinition;

fn workspace_name() -> QuestionnaireItemDefinition {
    QuestionnaireItemDefinition::new("workspace", "Name your workspace")
        .with_required(true)
        .with_validator(|check| {
            let typed = check
                .answer()
                .freeform()
                .map_or(0, |text| text.trim().len());
            if typed > 40 {
                Err("Keep it under 40 characters.".into())
            } else {
                Ok(())
            }
        })
}
```

A blank optional item is invalid until skipped; skipped is valid. Disabled
parts are never checked. A failed submit opens the first invalid item and
focuses its answer, or its first enabled control.

Errors from your server or elsewhere go through the external error calls.
They stay until you clear them.

```rust
use isonomic_ui::component::questionnaire::QuestionnaireState;
use isonomic_ui::*;

fn name_taken(survey: &Entity<QuestionnaireState>, taken: bool, cx: &mut App) {
    survey.update(cx, |survey, cx| {
        let result = if taken {
            survey.set_external_error("workspace", "That name is in use.", cx)
        } else {
            survey.clear_external_error("workspace", cx)
        };
        result.ok();
    });
}
```

`reset` clears the internal checks and their errors but leaves external
errors in place.

## Navigation and submission

The state reports the current item, each item's state and what navigation
allows, for layouts of your own.

```rust
use isonomic_ui::component::questionnaire::{QuestionnaireItemStatus, QuestionnaireState};
use isonomic_ui::*;

fn summary(survey: &Entity<QuestionnaireState>, cx: &App) -> (usize, bool, bool) {
    let survey = survey.read(cx);
    let skipped = survey.item_state("team").map(|item| item.status());
    let can_skip = survey.navigation_state().is_skip_visible();
    (
        survey.progress().current(),
        skipped == Some(QuestionnaireItemStatus::Skipped),
        can_skip,
    )
}
```

`QuestionnaireNavigationState` covers Back, Next, Submit and
`is_confirmable`. Back leads, Next sits between items, Skip shows only on
an optional item and Submit ends the last; hidden buttons take no focus.
Items are `Unanswered`, `Answered` or `Skipped`.

### Skipping

`QuestionnaireSkip` clears an optional item's answer and moves on; required
items cannot be skipped. Answering later removes the skip, and skipping the
last item asks to submit.

### Events and submission

`QuestionnaireEvent` reports a new current item, a changed answer, the
moment the form becomes complete, and each successful submit. On the first
good submit `Completed` arrives before `Submit`; changing an answer clears
completion, so a later submit sends `Completed` again.

```rust
use isonomic_ui::component::questionnaire::{QuestionnaireEvent, QuestionnaireState};
use isonomic_ui::*;

fn listen(survey: &Entity<QuestionnaireState>, cx: &mut App) {
    cx.subscribe(survey, |_, event: &QuestionnaireEvent, _| match event {
        QuestionnaireEvent::AnswerChanged(change) => println!("{} changed", change.item()),
        QuestionnaireEvent::Submit(sent) => println!("{} answers sent", sent.items().len()),
        _ => {}
    })
    .detach();
}
```

`detach` listens for as long as the entities live; keep the `Subscription`
instead to stop earlier. A submission lists the enabled items in order with
name, status and answer; saving it is up to your application.

## Controlling the state

To restore a saved answer or move to an item yourself, use the quiet
setters. They update the view and focus but send no interaction events.

```rust
use isonomic_ui::component::questionnaire::{QuestionnaireAnswer, QuestionnaireState};
use isonomic_ui::*;

fn restore_draft(survey: &Entity<QuestionnaireState>, window: &mut Window, cx: &mut App) {
    survey.update(cx, |survey, cx| {
        let saved = QuestionnaireAnswer::new().with_choices(["ops"]);
        survey.set_answer("role", saved, window, cx).ok();
        survey.set_input_value("role", "Platform", window, cx).ok();
        survey.set_current_item("team", window, cx).ok();
    });
}
```

`go_next`, `go_previous`, `choose`, `confirm_current`, `skip_current` and
`submit` act as the person would and send events; `activate_choice`
changes an answer without confirming. Disabling the current item with
`set_item_disabled` moves focus to a neighbour.

### Reset

`reset(window, cx)` restores the starting choices, drafts and item, clears
skips, checks and completion, and focuses the item; external errors stay.
`with_current_item`, `with_default_selected` and
`InputState::default_value` define that start; the setters above do not move it.

### Conditional items

There is no branching engine. Work out from an earlier answer whether an
item applies and pass that to `set_item_disabled`; the questionnaire
keeps ordering, focus, progress, validation and submission.

```rust
use isonomic_ui::component::questionnaire::QuestionnaireState;
use isonomic_ui::*;

fn follow_role(survey: &Entity<QuestionnaireState>, window: &mut Window, cx: &mut App) {
    let engineer = survey
        .read(cx)
        .answer("role")
        .is_some_and(|answer| answer.choices().iter().any(|value| value == "eng"));
    survey.update(cx, |survey, cx| {
        survey.set_item_disabled("sso", !engineer, window, cx).ok();
    });
}
```

Run it from your answer-change handler. A disabled item drops out of
progress, navigation, checks, focus, shortcuts and the submission.

## Keyboard shortcuts

`with_shortcuts` turns on letter or number keys for the current item's
enabled choices. Repeated keys, typing, input composition and keys with
modifiers are left alone.

```rust
use isonomic_ui::component::questionnaire::{
    QuestionnaireItemDefinition, QuestionnaireShortcutMode, QuestionnaireState,
};
use isonomic_ui::*;

fn numbered(
    questions: Vec<QuestionnaireItemDefinition>,
    cx: &mut App,
) -> Entity<QuestionnaireState> {
    cx.new(|cx| {
        QuestionnaireState::new(questions, cx)
            .expect("question names are unique")
            .with_shortcuts(QuestionnaireShortcutMode::Numbers)
    })
}
```

Radios move the native way; elsewhere `Up` and `Down` step through enabled
choices and the input, and an input holding text keeps its editing keys.
`Left` and `Right` change item outside inputs and radios (`Right` needs a
confirmable item). `Enter` confirms a filled answer, `Space` or `Enter`
picks and confirms a choice, and `Cmd`/`Ctrl` + `Enter` confirms the item;
an empty answer never submits. Labels run `A` to `Z` or `1` to `9` over
enabled choices.

## Progress

`QuestionnaireProgress` reads "Question 2 of 4". The same numbers can feed
another indicator:

```rust
use isonomic_ui::component::progress::Progress;
use isonomic_ui::component::questionnaire::QuestionnaireState;
use isonomic_ui::*;

fn bar(survey: &Entity<QuestionnaireState>, cx: &App) -> Progress {
    let step = survey.read(cx).progress();
    let share = step.current() as f32 / step.total().max(1) as f32;
    Progress::new("survey-bar").value(share * 100.)
}
```

Both count enabled items only, so a stepper must build its steps from the
same enabled set.

## Sizes and theming

The size set on `Questionnaire` reaches every part under it; a part given
its own size keeps it.

```rust
use isonomic_ui::component::questionnaire::{
    Questionnaire, QuestionnaireProgress, QuestionnaireState,
};
use isonomic_ui::component::{Sizable as _, Size};
use isonomic_ui::*;

fn compact(survey: &Entity<QuestionnaireState>) -> Questionnaire {
    Questionnaire::new(survey)
        .with_size(Size::Small)
        .child(QuestionnaireProgress::new(survey).large())
}
```

Sizes are `XSmall`, `Small`, `Medium` (default), `Large` or
`Size::Size(px)`. Spacing, type, radius and colours come from the theme;
`Styled` methods apply on top. The stateless
`QuestionnaireChoiceDescription` defaults to `Medium`.

## Card and Dialog composition

The questionnaire runs the questions and the container owns the surface
and closing. Put progress, all items and the buttons inside the container
so the next question stays in view.

```rust
use isonomic_ui::component::group_box::{GroupBox, GroupBoxVariants as _};
use isonomic_ui::*;

fn in_a_card(questionnaire: impl IntoElement) -> impl IntoElement {
    GroupBox::new()
        .outline()
        .title("Tell us about your team")
        .child(questionnaire)
}
```

In a dialog, put the dialog's own Cancel beside the questionnaire's buttons
in the footer, and close the dialog when a submit succeeds.

```rust
use isonomic_ui::component::WindowExt as _;
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::component::dialog::{
    Dialog, DialogClose, DialogFooter, DialogHeader, DialogTitle,
};
use isonomic_ui::component::questionnaire::*;
use isonomic_ui::*;

fn close_on_submit(survey: &Entity<QuestionnaireState>, window: &mut Window, cx: &mut App) {
    window
        .subscribe(survey, cx, |_, event: &QuestionnaireEvent, window, cx| {
            if let QuestionnaireEvent::Submit(_) = event {
                window.close_dialog(cx);
            }
        })
        .detach();
}

fn setup_dialog(survey: Entity<QuestionnaireState>, cx: &mut App) -> Dialog {
    Dialog::new(cx)
        .trigger(Button::new("start-setup").outline().label("Start setup"))
        .content(move |content, _, _| {
            let cancel = DialogClose::new().child(Button::new("stop-setup").label("Cancel"));
            let buttons = QuestionnaireActions::new(&survey)
                .child(QuestionnaireNext::new(&survey))
                .child(QuestionnaireSubmit::new(&survey));
            let footer = DialogFooter::new().child(cancel).child(buttons);
            content
                .child(DialogHeader::new().child(DialogTitle::new().child("Team setup")))
                .child(Questionnaire::new(&survey).child(footer))
        })
}
```

Add progress and the items before the footer, as in Usage. Cancel always
closes; Submit closes only once every enabled item passes, and its event
carries the checked `QuestionnaireSubmission` to send.

## Accessibility

The root has the form role. Each item is a group named and described by
its definition, even when custom children change what is drawn.
`QuestionnaireError` acts as an alert, and only while its item fails. Choices
keep radio or checkbox semantics, progress exposes its values, and the
buttons are real buttons.

Inactive items and hidden buttons leave the tab order. After a successful
move focus goes to the new item; after a failed check it goes to the
chosen or filled control, then the first available one. Give every
freeform input an accessible label. With no invalid-state attribute
available, the alert, group state, focus and danger styling convey it.

## Current scope

One question shows at a time, so this does not build a page of many
questions. The questions are fixed when the state is made (they can be
disabled, not added or reordered), and validators are synchronous. Saving
and sending belong to the container, which listens to `QuestionnaireEvent`.

## API reference

The parts, from [`Questionnaire`] to `QuestionnaireSubmit`, are listed in
Composition and all implement `Sizable`. [`QuestionnaireState`] holds the
answers; the definitions, `QuestionnaireAnswer`, `QuestionnaireAnswers`,
`QuestionnaireItemStatus`, `QuestionnaireShortcutMode`, the progress, item,
choice and navigation snapshots, `QuestionnaireValidationContext`,
`QuestionnaireValidator`, `QuestionnaireAnswerChange`,
`QuestionnaireSubmission`, `QuestionnaireSubmissionItem`,
`QuestionnaireEvent` and `QuestionnaireSchemaError` come with it.

[`Questionnaire`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/questionnaire/components.rs
[`QuestionnaireState`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/base/src/questionnaire/state.rs
