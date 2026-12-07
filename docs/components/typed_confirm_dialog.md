# Typed confirm dialog

A confirmation for actions that cannot be undone. It names the action,
says plainly that there is no way back, lists what will happen, and asks
the person to type a word, such as the invoice number or the project's
name, before the red action button turns on. Cancel or Escape backs out.
The dialog holds only the typed text; your view decides when it is shown.

## When to use

- Before something that cannot be reversed and costs a lot when done by
  mistake: voiding an invoice, deleting a workspace, revoking a key that
  services depend on.
- When the consequences need spelling out, so the person reads them
  before going on.

## When not to use

- An ordinary yes or no question: use the kit's
  [alert dialog](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/dialog/alert_dialog.rs).
- A task or form that needs the whole attention, such as editing a
  record: use the kit's
  [dialog](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/dialog/dialog.rs).
- Changing a couple of settings beside the control that opened them: use
  a
  [popover](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/popover.rs).
- A short note after an action, such as "Deleted, Undo": use a
  notification; an undo is often kinder than a confirmation.

## Installation

The typed confirm dialog is in the `isonomic-ui-extra` crate, which builds
on `isonomic-ui`. Add both.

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

Create the dialog as an entity with its title, the word to type and the
label of the action button, then list the consequences. Subscribe to
`ConfirmEvent`: `Confirm` when the word matches and the action is pressed
(or Enter is pressed in the field), `Cancel` from the Cancel button or
Escape. Hide it in both cases.

```rust
use isonomic_ui::prelude::FluentBuilder as _;
use isonomic_ui::*;
use isonomic_ui_extra::typed_confirm_dialog::{ConfirmEvent, TypedConfirmDialog};

struct WorkspaceSettings {
    confirm: Entity<TypedConfirmDialog>,
    asking: bool,
    _answers: Subscription,
}

impl WorkspaceSettings {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let confirm = cx.new(|cx| {
            let mut dialog = TypedConfirmDialog::new(
                "Delete the Northwind workspace?",
                "northwind",
                "Delete workspace",
                window,
                cx,
            );
            dialog.set_consequences(
                vec![
                    "All 38 projects and their files are removed.".into(),
                    "Seven members lose access straight away.".into(),
                    SharedString::from("The address northwind can be taken by others."),
                ],
                cx,
            );
            dialog
        });
        let answers = cx.subscribe(&confirm, |this, _, event: &ConfirmEvent, cx| {
            this.asking = false;
            if *event == ConfirmEvent::Confirm {
                // Delete the workspace here.
            }
            cx.notify();
        });
        Self {
            confirm,
            asking: true,
            _answers: answers,
        }
    }
}

impl Render for WorkspaceSettings {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().when(self.asking, |this| this.child(self.confirm.clone()))
    }
}
```

The match ignores letter case and spaces at either end; `typed_matches`
is the same check, for your own tests.

## Examples

### Confirm before deleting

Open it from a button. `reset` empties the field so the word has to be
typed again each time.

```rust
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::*;
use isonomic_ui_extra::typed_confirm_dialog::TypedConfirmDialog;

struct KeyRow {
    confirm: Entity<TypedConfirmDialog>,
    asking: bool,
}

impl Render for KeyRow {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.asking {
            return self.confirm.clone().into_any_element();
        }
        Button::new("revoke-key")
            .danger()
            .label("Revoke key")
            .on_click(cx.listener(|this, _, window, cx| {
                this.confirm
                    .update(cx, |dialog, cx| dialog.reset(window, cx));
                this.asking = true;
                cx.notify();
            }))
            .into_any_element()
    }
}
```

### Over the whole window

The dialog draws a raised card where you place it. To dim the app behind
it and hold the keyboard inside, put it in the kit's dialog layer with
`open_dialog`, and close that layer when an answer comes.

```rust
use isonomic_ui::component::WindowExt as _;
use isonomic_ui::*;
use isonomic_ui_extra::typed_confirm_dialog::TypedConfirmDialog;

fn ask_over_window(confirm: Entity<TypedConfirmDialog>, window: &mut Window, cx: &mut App) {
    window.open_dialog(cx, move |dialog, _window, _cx| {
        dialog
            .close_button(false)
            .overlay_closable(false)
            .child(confirm.clone())
    });
}
```

### Inside a part of the window

Placed in a panel, the card stays inside that panel and leaves the rest of
the app usable. Give the panel room for its 420 px width; it narrows to
fit a smaller panel.

```rust
use isonomic_ui::component::v_flex;
use isonomic_ui::*;
use isonomic_ui_extra::typed_confirm_dialog::TypedConfirmDialog;

fn panel(confirm: &Entity<TypedConfirmDialog>) -> impl IntoElement {
    v_flex()
        .size_full()
        .items_center()
        .justify_center()
        .p_6()
        .child(confirm.clone())
}
```

### Put the focus in the field

The dialog is `Focusable`, and its focus handle is the text field's. Focus
it when you show the dialog so the person can start typing, and so Escape
reaches it.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::typed_confirm_dialog::TypedConfirmDialog;

fn show_and_focus(confirm: &Entity<TypedConfirmDialog>, window: &mut Window, cx: &mut App) {
    confirm.update(cx, |dialog, cx| dialog.reset(window, cx));
    confirm.focus_handle(cx).focus(window, cx);
}
```

## API Reference

### TypedConfirmDialog

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `new` | `(title, word, action, &mut Window, &mut Context<Self>)` | none | The heading, the word to type and the action button's label. The field's placeholder reads "Type" and the word. |
| `set_consequences` | `Vec<SharedString>` | empty | What will happen, as a bulleted list under the heading. |
| `reset` | `(&mut Window, &mut Context<Self>)` | none | Empties the field, before showing the dialog again. |
| `ConfirmEvent::Confirm` | event | none | The word matched and the action was pressed, or Enter was pressed in the field. |
| `ConfirmEvent::Cancel` | event | none | Cancel or Escape was pressed. |
| `focus_handle` | `FocusHandle` | none | The text field's focus, from `Focusable`. |
| `typed_matches` | `(&str, &str) -> bool` | none | The check: the same word, ignoring case and spaces at the ends. |

The heading is followed by "This can't be undone." and, above the field,
"To confirm, type" and the word.

Source: [`typed_confirm_dialog.rs`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/typed_confirm_dialog.rs)

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Tab` | Moves between the field, Cancel and the action button |
| `Enter` | In the field, confirms once the word matches; on a button, presses it |
| `Esc` | Cancels |

## Accessibility

- The action button stays disabled until the typed word matches, so it
  cannot be pressed by accident.
- The danger is never colour alone: a warning icon, the words "This can't
  be undone." and the listed consequences say it.
- The field is a real text input with a placeholder naming the word.

## Motion

- The dialog adds no motion of its own. Inside the kit's dialog layer it
  enters and leaves with that layer's transition.

## Responsive behavior

- The card is 420 px wide and never wider than its parent.
- Long titles and consequences wrap.
- Colours come from the theme, so dark mode follows the app.

## Related

- [Alert dialog](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/dialog/alert_dialog.rs): a short confirmation with a safe and a dangerous button.
- [Dialog](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/dialog/dialog.rs): a window-level layer for forms and messages.
- [Popover](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/popover.rs): a small card attached to its trigger.
- [Button](https://github.com/isonomic-org/isonomic-ui-kit/tree/main/crates/component/src/button): the kit's buttons, including the danger style.
