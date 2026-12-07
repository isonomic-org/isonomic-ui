# Agent issue stack

A compact card deck of the work your agents have picked up, showing one
issue at a time. Each card names the kind of work with a tinted tile, the
pull request or branch it lives on, when it last moved, a short note, its
priority, how many people or lines it touches and the agent assigned to it.
The deck moves on to the next issue by itself, or it can sit between two
slim neighbour strips in a cycling look.

## When to use

- A small corner of a screen that answers "what are the agents doing right
  now" with a single card that changes every few seconds
- Dashboards, side panels or a welcome page where a full table of issues
  would take too much room
- Mixed work shown together, such as bug fixes, features, upgrades and
  documentation, each with its branch or pull request, its priority and its
  agent

## When not to use

- Reading through every issue, or sorting and filtering them: use a list
  or the task inbox board
- Requests that need a person to say yes or no: use the approval stack
- Following what one agent did, step by step: use the sequence diagram or
  the trace timeline

## Installation

The stack lives in the `isonomic-ui-extra` crate, next to the kit.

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

The stack is an entity: create it once with its issues and keep it in your
view. It runs its own timer, so it needs a `Context` when it is made.

```rust
use isonomic_ui::assets::IconName;
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::*;
use isonomic_ui_extra::agent_issue_stack::{
    AgentIssueStack, IssueOwner, IssuePriority, StackIssue,
};

struct Overview {
    issues: Entity<AgentIssueStack>,
}

fn open_issues(cx: &App) -> Vec<StackIssue> {
    let theme = cx.theme();
    vec![
        StackIssue::new("timeouts", "Checkout calls time out under load")
            .text("Payments wait on a slow address lookup. The agent is caching the lookup.")
            .icon(IconName::Debug)
            .tint(theme.chart_1)
            .pull("#88")
            .time("6 min ago")
            .priority(IssuePriority::High)
            .users(1_240)
            .owner(IssueOwner::new("Patch").color(theme.chart_1).working(true)),
        StackIssue::new("guide", "Write the import guide")
            .text("Explain how to bring contacts in from a spreadsheet.")
            .icon(IconName::Document)
            .tint(theme.success)
            .branch("docs/import")
            .time("1 h ago")
            .priority(IssuePriority::Low)
            .owner(IssueOwner::new("Scribe")),
    ]
}

impl Overview {
    fn new(cx: &mut Context<Self>) -> Self {
        let issues = cx.new(|cx| AgentIssueStack::new(open_issues(cx), cx));
        Self { issues }
    }
}

impl Render for Overview {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().w(px(360.)).child(self.issues.clone())
    }
}
```

## Examples

### Cycle

`IssueStackVariant::Cycle` opens one card between a strip for the issue
before and one for the issue after. `set_variant` switches the look of a
stack that already exists.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::agent_issue_stack::{AgentIssueStack, IssueStackVariant, StackIssue};

fn cycling(issues: Vec<StackIssue>, cx: &mut App) -> Entity<AgentIssueStack> {
    cx.new(|cx| AgentIssueStack::new(issues, cx).variant(IssueStackVariant::Cycle))
}

fn back_to_deck(stack: &Entity<AgentIssueStack>, cx: &mut App) {
    stack.update(cx, |stack, cx| {
        stack.set_variant(IssueStackVariant::Stack, cx)
    });
}
```

### Slower, or only by hand

`autoplay` sets how long each issue stays in front. Anything under
`MIN_INTERVAL` (1.2 seconds) is raised to it, and `None` turns the timer off
so the issues only move with the pager buttons or the arrow keys.

```rust
use std::time::Duration;

use isonomic_ui::*;
use isonomic_ui_extra::agent_issue_stack::{AgentIssueStack, StackIssue};

fn unhurried(issues: Vec<StackIssue>, cx: &mut App) -> Entity<AgentIssueStack> {
    cx.new(|cx| AgentIssueStack::new(issues, cx).autoplay(Some(Duration::from_secs(6))))
}

fn manual(issues: Vec<StackIssue>, cx: &mut App) -> Entity<AgentIssueStack> {
    cx.new(|cx| {
        AgentIssueStack::new(issues, cx)
            .autoplay(None)
            .label("Open work")
    })
}
```

### Where the work lives

Each issue can point at an open pull request, a merged one or a branch,
drawn with a matching icon beside the tile. Show either how many people the
issue reaches with `users`, or the size of the change with `diff`.

```rust
use isonomic_ui_extra::agent_issue_stack::StackIssue;

fn review_ready() -> StackIssue {
    StackIssue::new("search", "Faster search on the orders page")
        .pull("#131")
        .diff(342, 57)
}

fn shipped() -> StackIssue {
    StackIssue::new("banner", "Drop the holiday banner").merged("#129")
}

fn in_progress() -> StackIssue {
    StackIssue::new("locale", "Dates in the customer's language")
        .branch("feat/locale-dates")
        .users(530)
}
```

### Follow the issue in front

Whenever a new issue comes to the front, by the timer or by the reader, the
stack emits `IssueStackEvent::Show` with its id. Subscribe to it to keep
another part of the screen in step, and read `current` or `index` at any
time.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::agent_issue_stack::{AgentIssueStack, IssueStackEvent, StackIssue};

struct Spotlight {
    stack: Entity<AgentIssueStack>,
    showing: SharedString,
    _show: Subscription,
}

impl Spotlight {
    fn new(issues: Vec<StackIssue>, cx: &mut Context<Self>) -> Self {
        let stack = cx.new(|cx| AgentIssueStack::new(issues, cx));
        let _show = cx.subscribe(&stack, |this, _stack, event: &IssueStackEvent, cx| {
            let IssueStackEvent::Show(id) = event;
            this.showing = id.clone();
            cx.notify();
        });
        Self {
            stack,
            showing: SharedString::default(),
            _show,
        }
    }

    fn refresh(&mut self, issues: Vec<StackIssue>, cx: &mut Context<Self>) {
        // Keeps the card in front if it is still in the new list.
        self.stack
            .update(cx, |stack, cx| stack.set_issues(issues, cx));
    }
}

impl Render for Spotlight {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .child(self.stack.clone())
            .child(format!("Now showing {}", self.showing))
    }
}
```

## API reference

### AgentIssueStack

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `AgentIssueStack::new` | `(Vec<StackIssue>, &mut Context<Self>)` | none | The issues in the order they come up. |
| `variant` | `IssueStackVariant` | `Stack` | `Stack` lets the cards behind peek out above; `Cycle` puts strips above and below the open card. |
| `autoplay` | `Option<Duration>` | `Some(DEFAULT_INTERVAL)`, 3.2 s | Time each issue stays in front, never below 1.2 s; `None` moves only by hand. |
| `label` | `impl Into<SharedString>` | `"Issues"` | The name the region is announced with. |
| `set_variant` | `(IssueStackVariant, &mut Context<Self>)` | none | Changes the look later. |
| `set_issues` | `(Vec<StackIssue>, &mut Context<Self>)` | none | Replaces the issues, keeping the front one when it is still there. |
| `index` / `current` | `usize` / `Option<&StackIssue>` | none | The position and the issue in front. |
| `IssueStackEvent::Show` | `SharedString` | none | Emitted with the id of the issue that came to the front. |

### StackIssue

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `StackIssue::new` | `(impl Into<SharedString>, impl Into<SharedString>)` | none | Id and title. |
| `text` | `impl Into<SharedString>` | none | A note under the title, cut after two lines. |
| `icon` / `tint` | `IconName` / `Hsla` | none | The glyph in the tile and the tile's colour. |
| `pull` / `merged` / `branch` | `impl Into<SharedString>` | none | Where the work lives, each with its own icon. |
| `time` | `impl Into<SharedString>` | none | When the issue last moved, as written. |
| `priority` | `IssuePriority` | none | `Urgent`, `High`, `Medium` or `Low`, drawn as signal bars with the word. |
| `users` | `u32` | none | How many people the issue touches. |
| `diff` | `(u32, u32)` | none | Lines added and removed; shown when `users` is not set. |
| `owner` | `IssueOwner` | none | The agent on it. |

`IssueOwner::new(name)` takes `color(Hsla)` for its pixel mark and
`working(true)` to make the mark twinkle and read "Name is on it". The mark's
pattern comes from the name, so keep agent names stable.

Source: [`AgentIssueStack`].

[`AgentIssueStack`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/agent_issue_stack.rs

## Accessibility

- The stack is a single tab stop that reads as a region with its label and
  the issue in front, such as "Issues, 2 of 6: Add CSV export"
- Each card is announced by its place and title in the same form
- Left or Up shows the previous issue, Right or Down the next, Home and End
  the first and last
- Hovering or focusing the stack holds it still, so a card never changes
  while someone reads it
- The pager buttons are named "Previous issue" and "Next issue", and the
  focus ring appears around the stack while it has keyboard focus
- Priority is written as a word next to its bars, never shown by the bars
  alone

## Motion

- In the deck, the front card slides down and fades out, then returns at
  the back while the next one comes forward; cards further back sit higher,
  narrower and fainter
- In the cycle look, the strip below grows into the open card while the one
  that was open folds into a strip
- The pixel mark of a working agent twinkles
- With reduced motion requested, cards change without sliding and the timer
  holds the stack still

## Responsive behavior

- The stack grows to 360 pixels wide at most and shrinks with a narrower
  container
- Open cards and strips have fixed heights, so the layout does not jump
  between short and long issues
- Long titles end in an ellipsis and the note stops after two lines
- Colours come from the active theme, so light and dark follow the
  application

## Implementation notes

- Create one issue per piece of work and order them with the newest or the
  most pressing first
- Keep each title to one line, and the note to a pair of brief sentences:
  the problem first, then the agent's response
- Use `users` for issues that affect people and `diff` for code changes;
  omit what you do not know
- Set `working(true)` only while the agent is actually busy with the issue

## Related

- [Task inbox board](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/task_inbox_board.rs):
  every background task in one list, with filters
- [Approval stack](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/approval_stack.rs):
  requests that wait for a person to decide
- [Agent message stream](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/agent_message_stream.rs):
  what agents say to each other while they work
- [Sequence diagram](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/sequence_diagram.rs):
  one run drawn as calls and replies between lifelines
