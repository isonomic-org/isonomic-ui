# Quick edit popover

A value shown in place that opens a small popover to change it, without
leaving the page. Pressing the value opens a card with a labelled field,
already filled and focused, and Cancel and Save buttons. While your code
saves, the buttons wait; if the save fails, the reason shows in the card and
the typed text stays for another try.

## When to use

- Renaming or correcting one value where it is shown: an invoice title, a
  reference, a project name
- Edits that should stay next to what they change, without opening a form
  or a dialog
- Values that are saved to a server, where people need to see that the save
  is under way and whether it worked

## When not to use

- Choosing from a list of options: use a select or a menu
- Several fields edited together: use a form, or a dialog when it needs
  people's full attention
- A change that needs a confirmation first: use a dialog
- Telling people that a change was saved elsewhere: use a notification

## Installation

The quick edit popover lives in the `isonomic-ui-extra` crate, next to the
kit it is built on.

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

The popover is an entity with its own state. Create it with an id, a label
for the field and the current value, render it as a child, and subscribe to
its `QuickEditEvent::Save`. When the save is done, call `saved` with the new
value; when it fails, call `save_failed` with the reason.

```rust
use isonomic_ui::component::h_flex;
use isonomic_ui::*;
use isonomic_ui_extra::quick_edit_popover::{QuickEditEvent, QuickEditPopover};

struct ProjectHeader {
    name: Entity<QuickEditPopover>,
    _saves: Subscription,
}

impl ProjectHeader {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let name = cx.new(|cx| {
            QuickEditPopover::new("project-name", "Project name", "Harbour survey", window, cx)
        });
        let _saves = cx.subscribe(&name, |_, name, event: &QuickEditEvent, cx| {
            let QuickEditEvent::Save(text) = event.clone();
            name.update(cx, |name, cx| {
                if text.len() > 40 {
                    name.save_failed("Keep the name under 40 characters.", cx);
                } else {
                    name.saved(text, cx);
                }
            });
        });
        Self { name, _saves }
    }
}

impl Render for ProjectHeader {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        h_flex().gap_2().child("Project").child(self.name.clone())
    }
}
```

The popover sends `Save` only for a real change: text that differs from the
current value once surrounding spaces are trimmed, and that is not blank.
Anything else closes the card without an event. Call `allow_blank()` on a
value that may be cleared.

## Examples

### Saving to a server

Do the work in a task and report back when it ends. Until then the field
and buttons are disabled and Save reads "Saving…".

```rust
use std::time::Duration;

use isonomic_ui::*;
use isonomic_ui_extra::quick_edit_popover::{QuickEditEvent, QuickEditPopover};

fn save_remotely(cx: &mut App, field: &Entity<QuickEditPopover>) -> Subscription {
    cx.subscribe(field, |field, event: &QuickEditEvent, cx| {
        let QuickEditEvent::Save(text) = event.clone();
        cx.spawn(async move |cx: &mut AsyncApp| {
            cx.background_executor()
                .timer(Duration::from_millis(400))
                .await;
            field.update(cx, |field, cx| {
                if text.starts_with('#') {
                    field.save_failed("A reference cannot start with #.", cx);
                } else {
                    field.saved(text, cx);
                }
            });
        })
        .detach();
    })
}
```

### A value that may be emptied

With `allow_blank`, saving an empty field is reported like any other change,
and the value shows as "Add…" until it is filled again.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::quick_edit_popover::QuickEditPopover;

fn purchase_order(window: &mut Window, cx: &mut App) -> Entity<QuickEditPopover> {
    cx.new(|cx| {
        QuickEditPopover::new("po-number", "Purchase order", "PO-1182", window, cx).allow_blank()
    })
}
```

## API reference

### QuickEditPopover

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `new` | `(impl Into<ElementId>, label, value, &mut Window, &mut Context<Self>)` | closed | The popover's id, the field's label and the current value. |
| `allow_blank` | none | off | Lets the value be saved empty. |
| `value` | returns `&SharedString` | the starting value | The current saved value. |
| `saved` | `(impl Into<SharedString>, cx)` | none | Your save worked: stores the value and closes the card. |
| `save_failed` | `(impl Into<SharedString>, cx)` | none | Your save failed: shows the reason and keeps the text. |
| `QuickEditEvent::Save` | `SharedString` | none | Sent with the trimmed new text when Save or Enter is pressed. |

`worth_saving(before, after, allow_blank)` is the rule the popover uses to
decide whether a change is reported, for tests or forms of your own.

## Keyboard interactions

| Key | What it does |
| --- | --- |
| `Enter` or `Space` | On the value: opens the card with the field focused. |
| `Enter` | In the field: saves, like the Save button. |
| `Tab` | Moves between the field, Cancel and Save. |
| `Esc` | Closes the card without saving. |

## Accessibility

- The value is a button whose name reads the label, the value and "Edit",
  such as "Project name: Harbour survey. Edit"
- The field is named by the label shown above it
- On open, focus moves into the field with the current value in it
- A failed save shows its reason next to an alert icon, in words

## Motion

- The card opens and closes with the kit's popover animation, which follows
  the system's reduced motion setting

## Responsive behavior

- The card floats above the page, so a parent that clips its content does
  not cut it
- The card is 280 px wide and the field fills it
- Colours come from the active theme, so light and dark themes need no extra
  work

## Related

- [Popover](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/popover.rs):
  the kit's floating card that this is built on, for any content of your own
- [Source](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/quick_edit_popover.rs)
  of the quick edit popover
