# Autosave notes

A multi-line notes field that grows with its text and saves itself. A
moment after typing stops it asks its owner to save, then shows in its
footer whether the text is saved, beside a word count and, with a limit, how
many characters are left. Command or Control and S saves at once.

## When to use

- Free text that belongs to a record and should never be lost: notes on a
  customer, a project brief, context for an assistant
- Settings panels where there is no Save button and each change should
  persist on its own

## When not to use

- A single line such as a name or an address: use the kit's text input
- Writing a message to send, with attachments or a model to pick: use the
  prompt composer
- A form that is submitted as a whole: use a plain `Textarea` and your own
  submit button

## Installation

The notes field lives in the `isonomic-ui-extra` crate, next to the kit.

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

`AutosaveNotes` is a view: create it with `cx.new`, subscribe to its
`NotesEvent::Save`, store the text, then tell it how that went with `saved`
or `save_failed`.

```rust
use std::time::Duration;

use isonomic_ui::*;
use isonomic_ui_extra::autosave_notes::{AutosaveNotes, NotesEvent};

struct ProjectBrief {
    notes: Entity<AutosaveNotes>,
    _save: Subscription,
}

impl ProjectBrief {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let notes = cx.new(|cx| {
            AutosaveNotes::new("Project brief", "Launch in two phases.", window, cx)
                .limit(2000)
                .pause(Duration::from_millis(1200))
        });
        let save = cx.subscribe(&notes, |_this, notes, event: &NotesEvent, cx| {
            let NotesEvent::Save(text) = event;
            let stored = !text.is_empty();
            notes.update(cx, |notes, cx| {
                if stored {
                    notes.saved(cx);
                } else {
                    notes.save_failed("the brief cannot be empty", cx);
                }
            });
        });
        Self { notes, _save: save }
    }
}

impl Render for ProjectBrief {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().w(px(480.)).child(self.notes.clone())
    }
}
```

## API reference

### AutosaveNotes

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `AutosaveNotes::new` | `(label, text, &mut Window, &mut Context<Self>)` | none | Creates the field holding `text`; `label` is its name for screen readers. |
| `limit` | `usize` | none | Warns past this many characters and does not ask to save beyond it. |
| `pause` | `Duration` | 900 ms | How long typing must stop before a save is asked for. |
| `text` | `fn(&self, &App) -> SharedString` | | The text in the field now. |
| `status` | `fn(&self) -> &SaveStatus` | | Where the notes stand. |
| `saved` | `fn(&mut self, &mut Context<Self>)` | | The owner stored the text; the footer reads "Saved". |
| `save_failed` | `fn(&mut self, impl Into<SharedString>, &mut Context<Self>)` | | The owner could not store it, and why; typing again tries again. |
| `NotesEvent::Save` | `SharedString` | | Emitted once per pause, with the text to store. |

### SaveStatus

| Variant | Footer |
| --- | --- |
| `Saved` | Saved |
| `Unsaved` | Unsaved changes |
| `Saving` | Saving... |
| `Failed(why)` | Not saved: why |

The helpers `status_label`, `word_count` and `count_label` return the same
words the footer uses, for showing the state elsewhere:

```rust
use isonomic_ui_extra::autosave_notes::{SaveStatus, count_label, status_label};

fn summary(text: &str) -> String {
    format!(
        "{} ({})",
        status_label(&SaveStatus::Unsaved),
        count_label(text, Some(500))
    )
}
```

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Enter` | Starts a new line. |
| `Cmd` + `S` / `Ctrl` + `S` | Asks to save straight away, without waiting for the pause. |
| `Tab` | Moves focus into the field and out again. |

## Accessibility

- The field carries the label you pass to `new` as its accessible name, so
  it is announced by name even with no visible label
- Save state is spelled out in words in the footer, never shown by colour
  alone
- The character count says how many are left or how many over, so the
  limit is clear without seeing a colour change

## Motion

- The field grows a line at a time as the text gets longer, without
  animation, so it never lags behind the caret
- Past twelve lines it stops growing and scrolls inside
- The footer's words change in place; nothing around the field moves

## Responsive behavior

- The field fills the width of its container; give the parent a width to
  size it
- Text wraps again when the width changes, and the height follows
- Colours come from the active theme, so light and dark follow the
  application

## Related

- [Text input](https://github.com/isonomic-org/isonomic-ui-kit/tree/main/crates/component/src/input):
  the kit's single-line and multi-line fields
- [Prompt composer](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/prompt_composer.rs):
  writing to an assistant, with a send button
- [Button](https://github.com/isonomic-org/isonomic-ui-kit/tree/main/crates/component/src/button):
  for forms that save on request
- [Step form wizard](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/step_form_wizard.rs):
  a form split over several steps
