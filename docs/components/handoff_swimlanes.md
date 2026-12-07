# Handoff swimlanes

Who does what in an assistant run, and where the work passes from one
participant to the next. Each person, assistant and tool gets a lane,
handoffs are drawn as arrows between steps, and approvals are diamonds that
can be approved right in the diagram.

## When to use

- A run where several assistants, tools and people share the work, and the
  reader needs to see where it changes hands
- A run that stops at an approval, so the person it waits on can see the
  request in context and approve it there
- Explaining a fixed process, such as a release or an onboarding, as a
  lane diagram

## When not to use

- A full, ordered log of the messages and tool calls in a run: use the
  sequence diagram
- Assistants starting sub-assistants as a tree: use the agent run tree
- Step durations laid out against a clock: use the trace timeline

## Installation

The diagram lives in the `isonomic-ui-extra` crate, next to the kit.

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

Pass the lanes top to bottom and the tasks in the order they happen. Each
task names the lane it sits in; by default it follows the task listed
before it.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::handoff_swimlanes::{
    HandoffSwimlanes, LaneKind, SwimLane, SwimTask, TaskKind, TaskStatus,
};

fn translation_run() -> impl IntoElement {
    let lanes = [
        SwimLane::new("me", "You").kind(LaneKind::Person),
        SwimLane::new("writer", "Translator").role("Drafts the copy"),
        SwimLane::new("check", "Glossary").kind(LaneKind::Tool),
    ];
    let tasks = [
        SwimTask::new("go", "me", "Request").kind(TaskKind::Start),
        SwimTask::new("draft", "writer", "Draft German page").status(TaskStatus::Done),
        SwimTask::new("terms", "check", "Check terms").status(TaskStatus::Active),
        SwimTask::new("end", "me", "Published").kind(TaskKind::End),
    ];
    HandoffSwimlanes::new("translation", lanes, tasks).title("Translation handoffs")
}
```

## Examples

### Parallel work

`after` lists the tasks whose work feeds into this task. Two tasks after the
same step run side by side, and a task after both joins them again.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::handoff_swimlanes::{HandoffSwimlanes, SwimLane, SwimTask, TaskStatus};

fn fan_out() -> impl IntoElement {
    let lanes = [
        SwimLane::new("lead", "Planner"),
        SwimLane::new("ui", "Front end"),
        SwimLane::new("api", "Back end"),
    ];
    let tasks = [
        SwimTask::new("plan", "lead", "Split the work").status(TaskStatus::Done),
        SwimTask::new("form", "ui", "Build the form")
            .after(["plan"])
            .status(TaskStatus::Active),
        SwimTask::new("route", "api", "Add the route")
            .after(["plan"])
            .status(TaskStatus::Done),
        SwimTask::new("merge", "lead", "Merge both").after(["form", "route"]),
    ];
    HandoffSwimlanes::new("parallel", lanes, tasks)
}
```

### Approve right in the diagram

A `Gate` task is an approval diamond. While it is `Waiting`, its card shows
Approve, and Reject too when `on_reject` is set.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::handoff_swimlanes::{
    HandoffSwimlanes, LaneKind, SwimLane, SwimTask, TaskKind, TaskStatus,
};

fn with_gate(
    approve: impl Fn(&SharedString) + 'static,
    reject: impl Fn(&SharedString) + 'static,
) -> impl IntoElement {
    let lanes = [
        SwimLane::new("bot", "Release helper"),
        SwimLane::new("owner", "You").kind(LaneKind::Person),
    ];
    let tasks = [
        SwimTask::new("notes", "bot", "Write release notes").status(TaskStatus::Done),
        SwimTask::new("ok", "owner", "Ship 3.4?")
            .kind(TaskKind::Gate)
            .status(TaskStatus::Waiting)
            .detail("Notes are ready; tests passed overnight."),
    ];
    HandoffSwimlanes::new("release", lanes, tasks)
        .on_approve(move |id, _window, _cx| approve(id))
        .on_reject(move |id, _window, _cx| reject(id))
}
```

### Follow what's opened

`on_select` reports the task whose card was opened, or `None` when it
closed, so a side panel can show more about it.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::handoff_swimlanes::{HandoffSwimlanes, SwimLane, SwimTask};

struct RunView {
    lanes: Vec<SwimLane>,
    tasks: Vec<SwimTask>,
    open: Option<SharedString>,
}

impl Render for RunView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let me = cx.entity().downgrade();
        HandoffSwimlanes::new("run", self.lanes.clone(), self.tasks.clone()).on_select(
            move |task, _window, cx| {
                let task = task.cloned();
                let _ = me.update(cx, |this, cx| {
                    this.open = task;
                    cx.notify();
                });
            },
        )
    }
}
```

## API reference

### HandoffSwimlanes

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `HandoffSwimlanes::new` | `(id, impl IntoIterator<Item = SwimLane>, impl IntoIterator<Item = SwimTask>)` | none | The lanes top to bottom and every task. |
| `title` | `impl Into<SharedString>` | `"Handoffs"` | The heading, also the diagram's accessible name. |
| `lane_height` | `f32` | `60.` | The height of a lane in pixels, 48 at least. |
| `on_select` | `Fn(Option<&SharedString>, &mut Window, &mut App)` | none | A task's card opened, or `None` when it closed. |
| `on_approve` | `Fn(&SharedString, &mut Window, &mut App)` | none | Shows Approve in the card of a waiting gate. |
| `on_reject` | `Fn(&SharedString, &mut Window, &mut App)` | none | Shows Reject beside Approve. |

### SwimLane

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `SwimLane::new` | `(id, name)` | none | One participant. |
| `kind` | `LaneKind` | `Agent` | `Person`, `Agent` or `Tool`; sets the mark beside the name. |
| `role` | `impl Into<SharedString>` | none | A short line under the name. |
| `color` | `impl Into<Hsla>` | theme | The lane's colour for its running work and handoffs. |
| `description` | `impl Into<SharedString>` | none | More about the participant, shown in the lane's card. |

### SwimTask

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `SwimTask::new` | `(id, lane, title)` | none | One step, placed in the lane named `lane`. |
| `status` | `TaskStatus` | `Queued` | `Queued`, `Active`, `Waiting`, `Done`, `Failed` or `Skipped`. |
| `kind` | `TaskKind` | `Task` | A box, an approval `Gate`, or a round `Start` / `End` marker for the run. |
| `after` | `impl IntoIterator<Item = impl Into<SharedString>>` | the previous task | Ids of the tasks feeding into this task; an empty list starts a new branch. |
| `duration` | `impl Into<SharedString>` | none | How long it took, as written. |
| `detail` | `impl Into<SharedString>` | none | More about the step, shown in its card. |

## Accessibility

- Every lane and every task is a button; pressing it opens its card
- A task is announced by its title, its lane and its status
- `Escape` closes an open card
- The run's state (not started, running, waiting for you, done or failed)
  is a status that is announced when it changes
- Lines and lights are decoration; each card says where its work came from
  and where it goes next

## Motion

- A short light travels along every handoff happening now, in the
  receiving lane's colour, or amber towards an approval
- The running task shimmers, and a waiting approval swells softly
- With reduced motion turned on, none of this moves; the states simply
  change

## Responsive behavior

- The diagram fills its container's width and spreads spare room across
  the columns
- Under 520 pixels wide, each lane keeps just its mark and its name
  moves into the card for that lane
- Long titles and long lane names are cut short with an ellipsis; the
  card holds their full text
- Tasks in a lane that does not exist and handoffs from unknown ids are
  left out
- Lanes with no tasks read "Nothing to hand over yet"
- Colours come from the active theme, so light and dark follow the
  application

## Implementation notes

- Task titles should be short; longer explanation belongs in `detail`
- Give every participant its own lane
- Use `after` only for parallel work and joins; a straight sequence needs
  none
- Make every step a person must approve a `Gate`, and set `on_approve` so
  it can be approved in place

## Related

- [Sequence diagram](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/sequence_diagram.rs):
  one run as lifelines with calls and replies
- [Agent run tree](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/agent_run_tree.rs):
  who started whom, as a tree
- [Handoff relay](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/handoff_relay.rs):
  a task passed along from one assistant to the next
- [Approval stack](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/approval_stack.rs):
  waiting requests as a deck of cards
