# Action button

The kit's button, extended with the states an action passes through. Idle,
it is a plain button. Working, it shows a spinner and its working words and
ignores clicks. Done, it shows a tick and its done words for as long as you
keep it there. Failed, it turns to the danger color with its failure words
and can be pressed again to retry. A destructive action asks for a second
press first and says what will happen.

## Overview

`ActionButton` comes in four emphases (primary, secondary, ghost and
danger), two sizes (small by default, and medium) and an icon-only form
that keeps its words for the tooltip and for screen readers. Your code owns
the state: the button reports which state a press asks for, and you set it.

## When to use

- Anything a person starts with a press: saving a form, sending a message,
  running a job.
- Actions that take a moment: the button says what it is doing and what
  came of it, without a separate notice.
- Actions that destroy something, where a second press guards against a
  slip.

## When not to use

- Going to another page or view: use a `Link`, which reads as navigation.
- Switching between modes: tabs or a segmented control show which one is
  current.

## Installation

Add the kit and its extra crate. `ActionButton` lives in
`isonomic-ui-extra`, which builds on `isonomic-ui`.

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

A quiet action beside the main one:

```rust
use isonomic_ui::component::h_flex;
use isonomic_ui::*;
use isonomic_ui_extra::action_button::{ActionButton, ActionEmphasis};

fn dialog_footer() -> impl IntoElement {
    h_flex()
        .gap_2()
        .child(ActionButton::new("discard", "Discard").emphasis(ActionEmphasis::Ghost))
        .child(ActionButton::new("keep", "Keep draft"))
}
```

## Examples

### Destructive

`destructive` makes the first press ask for confirmation in the danger
color, with the words you pass. The second press asks for `Working`.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::action_button::{ActionButton, ActionState};

struct Cleanup {
    state: ActionState,
}

impl Render for Cleanup {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        ActionButton::new("purge", "Purge cache")
            .destructive("Press again to purge")
            .words("Purging\u{2026}", "Purged", "Purge failed, retry")
            .state(self.state)
            .on_click(move |next, _window, cx| {
                view.update(cx, |this, cx| {
                    this.state = next;
                    cx.notify();
                });
            })
    }
}
```

### Working

Set `ActionState::Working` while the task runs. The button keeps its look,
shows a spinner and ignores further presses.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::action_button::{ActionButton, ActionState};

fn request_review(pending: bool) -> impl IntoElement {
    let state = if pending {
        ActionState::Working
    } else {
        ActionState::Idle
    };
    ActionButton::new("ask-review", "Ask for review")
        .secondary()
        .words("Asking\u{2026}", "Asked", "Could not ask, retry")
        .state(state)
}
```

### With icons

An icon leads the label while the button is idle. With `icon_only` the
label becomes the tooltip and the spoken name.

```rust
use isonomic_ui::component::{IconName, h_flex};
use isonomic_ui::*;
use isonomic_ui_extra::action_button::{ActionButton, ActionEmphasis};

fn composer_actions() -> impl IntoElement {
    h_flex()
        .gap_2()
        .child(ActionButton::new("post", "Post").icon(IconName::ArrowUp))
        .child(
            ActionButton::new("attach", "Attach a file")
                .icon(IconName::Plus)
                .icon_only()
                .emphasis(ActionEmphasis::Ghost),
        )
}
```

## API reference

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `ActionButton::new` | `impl Into<ElementId>`, `impl Into<SharedString>` | none | An id and the label shown while idle. |
| `ActionButton::emphasis` | `ActionEmphasis` | `Primary` | Primary, secondary, ghost or danger. Confirming and failing always paint as danger. |
| `ActionButton::secondary` | none | off | Shorthand for the outlined secondary emphasis. |
| `ActionButton::medium` | none | small, 24 px | The medium size, 28 px tall. |
| `ActionButton::state` | `ActionState` | `Idle` | Idle, confirming, working, done or failed. |
| `ActionButton::words` | three `impl Into<SharedString>` | "Working…", "Done", "Failed, try again" | The words for working, done and failed. |
| `ActionButton::destructive` | `impl Into<SharedString>` | off | Asks for a second press, showing these words. |
| `ActionButton::icon` | `impl Into<Icon>` | none | An icon before the label while idle. |
| `ActionButton::icon_only` | none | off | Shows only the icon; the words move to the tooltip. |
| `ActionButton::on_click` | `Fn(ActionState, &mut Window, &mut App)` | none | Called with the state a press asks for. |

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Enter` / `Space` | Presses the focused button |

## Accessibility

- It is the kit's `Button`, so it takes focus and responds to the keyboard
  like every other button.
- While idle the spoken name is the label. In any other state it is the
  label followed by the state's words, such as "Purge cache: Purging…".
- Working buttons announce that they are busy.
- An icon-only button is named by its label, which is also its tooltip.

## Motion

- Working puts the kit's spinner where the icon sits.
- Done shows a tick in the success color until you set the state back.
- With reduced motion on, the spinner still turns, since it is the only
  sign that the work goes on.

## Responsive behavior

- The label stays on one line; keep it to a few words.
- Colors follow the active theme, light or dark.

## Related

- [Button](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/button/button.rs):
  the kit button this one is built on.
- [Action button source](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/action_button.rs)

## Usage with your data

Run the real task when the press asks for `Working`, then report how it
went. Done is held for a moment before the button goes back to idle.

```rust
use std::time::Duration;

use isonomic_ui::*;
use isonomic_ui_extra::action_button::{ActionButton, ActionState};

struct Approve {
    state: ActionState,
}

impl Approve {
    fn finish(&mut self, ok: bool, cx: &mut Context<Self>) {
        self.state = if ok {
            ActionState::Done
        } else {
            ActionState::Failed
        };
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(2)).await;
            this.update(cx, |this, cx| {
                if this.state == ActionState::Done {
                    this.state = ActionState::Idle;
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }
}

impl Render for Approve {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        ActionButton::new("approve", "Approve 3 changes")
            .words("Approving\u{2026}", "Approved", "Not approved, retry")
            .state(self.state)
            .on_click(move |next, _window, cx| {
                view.update(cx, |this, cx| {
                    this.state = next;
                    if next == ActionState::Working {
                        // Your own work goes here; report the outcome when it ends.
                        this.finish(true, cx);
                    }
                    cx.notify();
                });
            })
    }
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `emphasis` | `ActionEmphasis` | `Primary` | `Primary` is the solid main action; keep one per view. |
| `medium` | none | small | 28 px tall instead of 24 px. |
| `icon` | `impl Into<Icon>` | none | A leading icon from `IconName` or the full icon catalog. |
| `state(ActionState::Working)` | `ActionState` | `Idle` | Puts a spinner in the icon's place and ignores presses. |
| `icon_only` | none | off | Only the icon shows; the label names the button and fills its tooltip. |
