# Agent run tree

Everything a single run did, laid out as a folding outline next to a detail
pane. Each row is a step: a thought, a tool call, a helper the run started
or a message it sent. Steps that hold other steps fold away, and the step
you pick shows what went in and what came out.

## When to use

- Runs where the main agent starts helpers, and those helpers make tool
  calls of their own
- Spotting quickly which branch failed, which is still going and which one
  took the longest
- A run summary beside a chat or a log, where picking a row explains what
  that step did

## When not to use

- Showing when things happened along a time axis: use the agent timeline
  lanes
- Walking through one agent's plan before it runs: use the agent loop or a
  checklist
- Assigning work to agents by hand: use the assignment board

## Installation

The agent run tree lives in the `isonomic-ui-extra` crate, next to the kit
itself.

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

The tree is a plain element. Your view owns which steps are open and which
one is selected, passes them in on every render and updates them from the
two callbacks.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::agent_run_tree::{AgentRunTree, RunStep, RunStepKind, RunStepOutcome};

struct TriageRun {
    open: Vec<SharedString>,
    selected: Option<SharedString>,
}

fn steps() -> Vec<RunStep> {
    vec![
        RunStep::new("read", RunStepKind::Thought, "Read the incoming tickets")
            .took(RunStepOutcome::Ok, 1_200)
            .io("38 new tickets", "12 bugs, 26 questions"),
        RunStep::new("labeler", RunStepKind::Helper, "Labeler")
            .took(RunStepOutcome::Running, 0)
            .child(
                RunStep::new("label", RunStepKind::Tool, "tracker.add_labels(batch=12)")
                    .took(RunStepOutcome::Ok, 640)
                    .io("12 bug tickets", "Labelled 12"),
            ),
    ]
}

impl Render for TriageRun {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let on_select = cx.entity();
        let on_toggle = cx.entity();
        AgentRunTree::new("triage", steps())
            .title("Morning triage")
            .open(self.open.clone())
            .selected(self.selected.clone())
            .on_select(move |id, _window, cx| {
                on_select.update(cx, |this, cx| {
                    this.selected = Some(id.clone());
                    cx.notify();
                })
            })
            .on_toggle(move |id, _window, cx| {
                on_toggle.update(cx, |this, cx| {
                    match this.open.iter().position(|open| open == id) {
                        Some(at) => {
                            this.open.remove(at);
                        }
                        None => this.open.push(id.clone()),
                    }
                    cx.notify();
                })
            })
    }
}
```

## Examples

### Fold finished branches

Since the open list is yours, you can fold every branch that has ended and
leave only the busy ones expanded.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::agent_run_tree::{RunStep, RunStepOutcome};

fn still_busy(steps: &[RunStep]) -> Vec<SharedString> {
    let mut open = Vec::new();
    for step in steps {
        if step.children.is_empty() {
            continue;
        }
        if step.outcome == RunStepOutcome::Running {
            open.push(step.id.clone());
        }
        open.extend(still_busy(&step.children));
    }
    open
}
```

### Durations in words

Steps carry their time in milliseconds. `duration_words` writes it the way
the tree does, which helps when you show the same numbers somewhere else.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::agent_run_tree::{RunStep, duration_words};

fn total_time(steps: &[RunStep]) -> SharedString {
    let millis: u32 = steps.iter().map(|step| step.millis).sum();
    format!("Took {}", duration_words(millis)).into()
}
```

## API reference

### AgentRunTree

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `AgentRunTree::new` | `(impl Into<ElementId>, Vec<RunStep>)` | none | The run's top level steps. |
| `title` | `impl Into<SharedString>` | `"Run"` | The heading above the outline. |
| `open` | `Vec<SharedString>` | empty | Ids of the steps that are unfolded. |
| `selected` | `Option<SharedString>` | `None` | The step whose input and output fill the detail pane. |
| `on_select` | `Fn(&SharedString, &mut Window, &mut App)` | none | A row was picked; store the id. |
| `on_toggle` | `Fn(&SharedString, &mut Window, &mut App)` | none | A branch was folded or unfolded; flip the id in your open list. |
| `RunStep::new` | `(id, RunStepKind, label)` | finished well, no time | One step. |
| `RunStep::took` | `(RunStepOutcome, u32)` | `Ok`, `0` | How the step ended and how many milliseconds it took. |
| `RunStep::io` | `(input, output)` | none | Text for the detail pane; a failed step shows its output as the problem. |
| `RunStep::child` | `RunStep` | none | A step inside this one. |
| `RunStepKind` | `Thought`, `Tool`, `Helper`, `Message` | none | Picks the row's icon and its spoken kind. |
| `RunStepOutcome` | `Running`, `Ok`, `Failed`, `Skipped` | `Ok` | The row's status mark. |

The tree also implements `Styled`, so size and placement work as on any
element.

Source: [`agent_run_tree.rs`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/agent_run_tree.rs)

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Tab` | Moves focus to the outline, which is a single stop |
| `Up` / `Down` | Selects the row above or below |
| `Right` | Unfolds a closed branch, or steps into an open one |
| `Left` | Folds an open branch, or goes back to the parent step |

## Accessibility

- The outline is a tree, and its label says how many steps are showing
- Every row is a tree item read as its kind, its label, its outcome and its
  time, such as "Tool call, tracker.add_labels(batch=12), ok, 640 ms"
- Rows with steps inside report whether they are expanded, and the selected
  row reports that it is selected
- The heading sums up the run: how many steps, how long it took, and how
  many failed or are still running

## Motion

- Rows show and hide at once as branches fold, so the outline never jumps
  around while you read it
- Hover and selection use the theme's colours rather than animation

## Responsive behavior

- The outline and the detail pane share the width they are given; long
  labels are cut short with an ellipsis instead of wrapping
- Colours, fonts and corner radii come from the theme, so light and dark
  themes work without extra setup

## Notes

- Rebuild the steps from your run data whenever it changes; ids keep the
  open and selected state attached to the right rows
- A retried step reads best as a new step with an id of its own, next to the
  failed one, so the history stays visible
- Keep inputs and outputs short: the detail pane shows them as they are, in
  the theme's mono font

## Related

- Agent finder: the same kind of run, browsed one folder at a time
- Agent timeline lanes: each agent's work placed on a shared time axis
- Agent loop: one agent's repeating plan, act and check cycle
- Assignment board: hand tasks to agents yourself
