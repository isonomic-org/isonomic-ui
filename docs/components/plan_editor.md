# Plan editor

The steps an agent intends to take, laid out for review before it starts.
People rename, drag into a new order, remove or add steps, then press Run
plan; the same card then follows the run with a clock on each step, and
offers to try again from a step that failed.

## When to use

- Before an agent carries out a chain of actions, when a person should
  sign off on them
- Long or costly runs, such as tool calls, sent mail or writes, where a
  wrong order or one step too many wastes real time
- Following that same plan as it runs: which step is going, how long each
  took and where it stopped

## When not to use

- One action that needs a yes or a no: use
  [`ApprovalCard`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/approval_card.rs)
- The model's reasoning, with nothing to edit: use
  [`ReasoningStepsPanel`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/reasoning_steps_panel.rs)
- A person's own getting-started list: use
  [`OnboardingChecklist`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/onboarding_checklist.rs)

## Installation

Add the kit and its extra components to your application. The editor lives
in the `isonomic-ui-extra` crate.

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

The editor is a view that keeps the steps. Create it with `cx.new`, add the
proposed steps, and subscribe to its events. On `Run`, call `start` and carry
out the steps it hands you.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::plan_editor::{PlanEditor, PlanEditorEvent, PlanStep};

struct MoveOffices {
    plan: Entity<PlanEditor>,
    _events: Subscription,
}

impl MoveOffices {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let plan = cx.new(|cx| {
            PlanEditor::new(window, cx)
                .title("Move the team to the new office")
                .estimate("about 3 min")
                .cancellable(true)
                .step(PlanStep::new("desks", "Book desks for 14 people").tool("rooms.book"))
                .step(
                    PlanStep::new("notice", "Tell the building manager")
                        .detail("Arrival on the 3rd, before nine")
                        .tool("mail.send"),
                )
                .step(PlanStep::new("badges", "Order access badges").tool("security.order"))
        });
        let events = cx.subscribe(&plan, |_, plan, event, cx| match event {
            PlanEditorEvent::Edited(steps) => println!("plan now has {} steps", steps.len()),
            PlanEditorEvent::Run(steps) => {
                plan.update(cx, |plan, cx| plan.start(cx));
                println!("run {} steps", steps.len());
            }
            PlanEditorEvent::Cancel => println!("plan dropped"),
            PlanEditorEvent::Retry(id) => println!("run again from {id}"),
        });
        Self {
            plan,
            _events: events,
        }
    }
}

impl Render for MoveOffices {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.plan.clone()
    }
}
```

## Examples

### Stream step updates while it runs

As your agent reports progress, call `mark` with the step's id and its new
status, and `fail` with a message when it goes wrong. A step that turns
running starts its own clock; the run is finished once every step is done.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::plan_editor::{PlanEditor, PlanStepStatus};

fn report(plan: &Entity<PlanEditor>, id: &str, outcome: Result<(), String>, cx: &mut App) {
    plan.update(cx, |plan, cx| match outcome {
        Ok(()) => plan.mark(id, PlanStepStatus::Done, cx),
        Err(why) => plan.fail(id, why, cx),
    });
}

fn begin(plan: &Entity<PlanEditor>, first: &str, cx: &mut App) {
    plan.update(cx, |plan, cx| plan.mark(first, PlanStepStatus::Running, cx));
}
```

When your agent times its own steps, pass the time with `took` on the step
instead.

### Uncontrolled, just read the result

The editor keeps every edit itself. If you only need the final plan, ignore
`Edited` and read `plan()` when you need it.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::plan_editor::PlanEditor;

fn titles(plan: &Entity<PlanEditor>, cx: &App) -> Vec<SharedString> {
    plan.read(cx)
        .plan()
        .iter()
        .map(|step| step.title().clone())
        .collect()
}
```

## API reference

### PlanEditor

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `PlanEditor::new` | `(&mut Window, &mut Context<Self>)` | empty, in review | A plan with no steps. |
| `title` | `impl Into<SharedString>` | none | The goal of the plan, shown as its heading. |
| `estimate` | `impl Into<SharedString>` | none | An expected run time shown in review, such as "about 2 min". |
| `step` | `PlanStep` | none | Adds a step at the end. |
| `cancellable` | `bool` | `false` | Shows Cancel beside Run plan. |
| `plan` | returns `&[PlanStep]` | none | The steps as they stand. |
| `phase` | returns `PlanPhase` | `Review` | `Review`, `Running` or `Finished`; editing only works in review. |
| `set_steps` | `Vec<PlanStep>` | none | Replaces every step, such as for a new proposal. |
| `start` | none | none | Starts following a run; steps go back to pending and the clock starts. |
| `mark` | `(&str, PlanStepStatus)` | none | Reports where a step stands. |
| `fail` | `(&str, impl Into<SharedString>)` | none | Reports that a step failed, and why. |
| `retry_from` | `&str` | none | Puts a step and all after it back to pending. |
| `review` | none | none | Goes back to review, keeping the steps. |
| `PlanEditorEvent::Edited` | `Vec<PlanStep>` | none | A rename, move, removal or addition. |
| `PlanEditorEvent::Run` | `Vec<PlanStep>` | none | Run plan was pressed, with the steps in their final order; Run again once finished. |
| `PlanEditorEvent::Cancel` / `Retry` | none / `SharedString` | none | Cancel in review; Try again from here under a failed step. |

## More API reference

### PlanStep

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `PlanStep::new` | `(id, title)` | pending | A step with an id that stays the same through renames and moves. |
| `detail` | `impl Into<SharedString>` | none | A line under the title. |
| `tool` | `impl Into<SharedString>` | none | The tool it will call, as a small code tag. |
| `status` | `PlanStepStatus` | `Pending` | `Pending`, `Running`, `Done` or `Failed`. |
| `took` | `Duration` | measured | How long it took, when the agent reports it. |
| `error` | `impl Into<SharedString>` | none | Marks it failed, with what went wrong. |
| `id` / `title` / `current_status` | getters | none | Read a step back. |

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Tab` | Moves between the steps, their remove buttons, the Add a step field and the actions |
| `Up` or `Down` | Moves to the previous or next step |
| `Alt` with `Up` or `Down` | Moves the selected step up or down |
| `Enter` | Renames the selected step; Enter again saves. In Add a step, adds it at the end |
| `Escape` | Cancels a rename |
| `Delete` or `Backspace` | Removes the selected step |

## Accessibility

- Each remove button is named "Remove" and the step's title
- The heading counts the steps, and while running the last row says which
  step of how many is going, then where it stopped or how long it took
- Dragging the grip is for the pointer; Alt with an arrow does the same
  from the keyboard

## Motion

- A running step shows a spinner in place of its number, then a check;
  a failed one shows its error and Try again from here
- Once the run starts, Run plan and Cancel give way to a status line with
  the elapsed time, and at the end to "Done in" and the total

## Responsive behavior

- The card fills its container up to 460 pixels; titles and details wrap
- Colours come from the active theme, so light and dark follow the app

## Implementation notes

- Give each step an id that never changes: timers and moves follow the
  id, not the position
- Leave `took` out to have the card time a step from when it turned
  running; set it when the agent measures durations itself
- On `Retry`, the card has already put the failed step and the rest back
  to pending; carry on from that step
- Carry out the list that `Run` delivers rather than the original draft,
  since it may have been edited

## Related

- [`PlanEditor`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/plan_editor.rs):
  the source of this component
- [`OnboardingChecklist`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/onboarding_checklist.rs):
  a getting-started list with progress
- [`ToolCallCard`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/tool_call_card.rs):
  one tool call, folded open to its input and result
- [`ApprovalCard`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/approval_card.rs):
  an agent asks before one action

## Guides

- Agent dashboards: show what runs, who started it, what waits for a person
  and what it cost; the plan editor covers what a run is about to do.
- Keeping people in charge: approvals, permissions, autonomy levels,
  steering and review each have a component; a plan to edit comes first.
- Making agent work visible: the current step, the plan, the tool calls
  and a trace of time and spend answer different questions.
- Delegated tasks: a clear goal, visible progress, actions people can check
  and a result they can verify.
