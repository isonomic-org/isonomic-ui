# Run control composer

The message field for an assistant that is working, with the controls a
run needs in one place: pause, stop, resume and retry, a way to cut in
with a note right now, and a queue for what should happen after the
current step. A status line says what the run is doing, and the buttons
change with it.

## When to use

- Chat and assistant products where an answer takes a while, and people
  want to halt it, redirect it or line up the next request
- Long runs that may pause or fail part way, where the person should be
  able to resume or retry from the composer they are already typing in

## When not to use

- Showing the conversation itself: the composer holds only the text being
  written, so pair it with your own message list or chat thread
- Steering a plan with many steps, where people need to see where a note
  lands: use the run steering panel

## Installation

The composer lives in the `isonomic-ui-extra` crate, next to the kit.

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

The composer is an entity. Your view tells it the phase of the run and the
queued messages, and reacts to the `RunControlEvent`s it emits.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::run_control_composer::{RunControlComposer, RunControlEvent, RunPhase};

struct Session {
    composer: Entity<RunControlComposer>,
    queue: Vec<(SharedString, SharedString)>,
    next_id: usize,
    _events: Subscription,
}

impl Session {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let composer = cx.new(|cx| RunControlComposer::new(window, cx));
        let _events = cx.subscribe(&composer, |this, composer, event, cx| {
            match event {
                RunControlEvent::Queue(text) => {
                    this.next_id += 1;
                    this.queue
                        .push((this.next_id.to_string().into(), text.clone()));
                }
                RunControlEvent::Unqueue(id) => this.queue.retain(|(queued, _)| queued != id),
                RunControlEvent::Steer(text) => println!("interrupt with: {text}"),
                RunControlEvent::Pause => println!("pause the run"),
                RunControlEvent::Resume => println!("resume the run"),
                RunControlEvent::Stop => println!("stop the run"),
                RunControlEvent::Retry => println!("try the step again"),
            }
            let queue = this.queue.clone();
            composer.update(cx, |composer, cx| composer.set_queued(queue, cx));
        });
        composer.update(cx, |composer, cx| {
            composer.set_phase(RunPhase::Running, "Reading the attached report", cx)
        });
        Self {
            composer,
            queue: Vec::new(),
            next_id: 0,
            _events,
        }
    }
}

impl Render for Session {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().w(px(520.)).child(self.composer.clone())
    }
}
```

## Examples

### Lost connection

When a run stops with a problem, set `RunPhase::Failed` with a line that
explains it. The composer then offers Retry, and `RunControlEvent::Retry`
tells you to run the step again.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::run_control_composer::{RunControlComposer, RunPhase};

fn connection_dropped(composer: &Entity<RunControlComposer>, cx: &mut App) {
    composer.update(cx, |composer, cx| {
        composer.set_phase(RunPhase::Failed, "Connection lost while writing", cx)
    });
}

fn back_online(composer: &Entity<RunControlComposer>, cx: &mut App) {
    composer.update(cx, |composer, cx| {
        composer.set_phase(RunPhase::Running, "Picking up where it stopped", cx)
    });
}
```

### Which controls each phase shows

`controls_for` returns the run buttons a phase offers, in order, which is
handy for tests or for mirroring them in a menu.

```rust
use isonomic_ui_extra::run_control_composer::{RunControlEvent, RunPhase, controls_for};

fn can_pause(phase: RunPhase) -> bool {
    controls_for(phase).contains(&RunControlEvent::Pause)
}
```

## API reference

### RunControlComposer

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `RunControlComposer::new` | `(&mut Window, &mut Context<Self>)` | idle, empty | A composer with a field that grows from one to six lines. |
| `set_phase` | `(RunPhase, impl Into<SharedString>, &mut Context<Self>)` | `Idle`, no status | Where the run is and a line about what it is doing. |
| `set_queued` | `(Vec<(SharedString, SharedString)>, &mut Context<Self>)` | empty | The waiting messages, each as an id and its text. |
| `focus_handle` | `FocusHandle` | none | Focuses the text field, through `Focusable`. |

### RunPhase

| Variant | Buttons | Description |
| --- | --- | --- |
| `Idle` | none | Nothing is running; Enter sends. |
| `Running` | Pause, Stop | Working; Enter queues and "Steer now" cuts in. |
| `Paused` | Resume, Stop | Held; messages still queue or steer. |
| `Failed` | Retry | Stopped with a problem. |
| `Done` | none | Finished; Enter sends the next request. |

### RunControlEvent

| Variant | Carries | Description |
| --- | --- | --- |
| `Steer` | `SharedString` | Send this now; while idle or done, this is a plain send. |
| `Queue` | `SharedString` | Send this after the current step. |
| `Unqueue` | `SharedString` | Take back the queued message with this id. |
| `Stop` / `Pause` / `Resume` / `Retry` | none | The run buttons. |

Source: [`RunControlComposer`].

[`RunControlComposer`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/run_control_composer.rs

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Enter` | Sends when nothing runs; queues the message while a run is going. |
| `Shift+Enter` | Starts a new line. |

## Accessibility

- The text field is named "Note for the run"
- A hint under the field says what Enter will do right now
- Each queued message has a button named "Take back" with its text, so it
  makes sense on its own
- Stop is drawn as a danger button, and every run button has a text label

## Motion

- While the run works, the status line shows a small spinner
- Queued messages and run buttons appear and disappear as the phase
  changes

## Responsive behavior

- The field grows with its text up to six lines, then scrolls inside
- Queued messages sit above the field as a numbered list
- Colours come from the active theme, so light and dark follow the
  application

## Related

- [Run steering panel](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/run_steering_panel.rs):
  corrects an agent while it works, step by step
- [Prompt composer](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/prompt_composer.rs):
  the field where a person writes a request to an assistant
- [Thinking indicator](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/thinking_indicator.rs):
  shows that an assistant is working
- [Context usage grid](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/context_usage_grid.rs):
  what fills the model's context window
