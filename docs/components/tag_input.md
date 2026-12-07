# Tag input

A text field that collects several short values and shows each one as a
chip. Pasting a list turns it into many chips at once, every value can be
checked before it is taken, a repeated value lights up the chip it repeats,
and the keyboard can walk and remove the chips.

## When to use

- A handful of short values in one field: addresses to share with, labels,
  keywords, host names, words to ignore.
- Lists that people copy from somewhere else: commas, line breaks or
  (optionally) spaces split them into chips straight away.

## When not to use

- Choosing from a known set of options: use the
  [combobox](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/combobox.rs),
  which suggests matches as you type.
- Only one value: use a plain text input.

## Installation

The tag input is in the `isonomic-ui-extra` crate, which builds on
`isonomic-ui`. Add both.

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

`TagInput` is a view: create it with `cx.new`, keep the entity on your own
view, and render it as a child. It emits `TagInputEvent::Change` with all
chips whenever one is added or removed.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::tag_input::{TagInput, TagInputEvent};

struct GuestList {
    guests: Entity<TagInput>,
    invited: Vec<SharedString>,
    _changes: Subscription,
}

fn plausible_address(value: &str) -> bool {
    value
        .split_once('@')
        .is_some_and(|(user, domain)| !user.is_empty() && domain.contains('.'))
}

impl GuestList {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let guests = cx.new(|cx| {
            TagInput::new(window, cx)
                .label("Guests")
                .hint("Separate addresses with commas or spaces.")
                .avatar(true)
                .split_on_space(true)
                .max(8)
                .normalize(|value| value.to_lowercase())
                .validate(|value| {
                    if plausible_address(value) {
                        Ok(())
                    } else {
                        Err(format!("\"{value}\" is not an address.").into())
                    }
                })
        });
        let changes = cx.subscribe(&guests, |this, _, event: &TagInputEvent, cx| {
            let TagInputEvent::Change(all) = event;
            this.invited = all.clone();
            cx.notify();
        });
        Self {
            guests,
            invited: Vec::new(),
            _changes: changes,
        }
    }
}

impl Render for GuestList {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .w(px(420.))
            .child(self.guests.clone())
            .child(format!("{} invited", self.invited.len()))
    }
}
```

### Starting chips and changes from outside

`with_tags` sets the first chips when the field is built. Later,
`set_tags` replaces them and `set_error` marks the field invalid with a
message of your own, for example after a server rejects a value.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::tag_input::TagInput;

fn topics(window: &mut Window, cx: &mut Context<TagInput>) -> TagInput {
    TagInput::new(window, cx)
        .label("Topics")
        .optional(true)
        .with_tags(["pricing", "onboarding"], window, cx)
}

fn reset(field: &Entity<TagInput>, window: &mut Window, cx: &mut App) {
    field.update(cx, |field, cx| {
        field.set_tags(["general"], window, cx);
        field.set_error(Some("Topics could not be saved.".into()), cx);
    });
}
```

## API Reference

### TagInput

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `new` | `(&mut Window, &mut Context<TagInput>)` | none | An empty field. |
| `with_tags` | `impl IntoIterator<Item = impl Into<SharedString>>` | none | The chips it starts with. |
| `tags` | `&[SharedString]` | empty | Reads the chips, in order. |
| `set_tags` | `impl IntoIterator<Item = impl Into<SharedString>>` | none | Replaces the chips from outside. |
| `TagInputEvent::Change` | `Vec<SharedString>` | none | Sent with all chips when one is added or removed. |
| `validate` | `Fn(&str) -> Result<(), SharedString>` | none | Runs on each value before it turns into a chip; an `Err` leaves the text in the field with the message below. |
| `normalize` | `Fn(&str) -> String` | trim only | Cleans a value after trimming, such as lowercasing an address. |
| `split_on_space` | `bool` | `false` | A space also ends a value: good for addresses and one-word tags, not for labels that contain spaces. |
| `max` | `usize` | none | Takes at most this many chips and shows the count, such as "3/8", under the field. |
| `avatar` | `bool` | `false` | Each chip leads with a round initial, for lists of people. |
| `label` | `impl Into<SharedString>` | none | Shown above the field. |
| `hint` | `impl Into<SharedString>` | none | Muted help text below the field, replaced by any message while one shows. |
| `set_error` | `Option<SharedString>` | none | Puts the field in its error state from your code, with the given text. |
| `optional` | `bool` | `false` | Writes "Optional" beside the label. |
| `disabled` | `bool` | `false` | Dims the field and ignores input. |

The field shows "Add…" while it is empty and "Add more…" once it holds a
chip.

Source: [`tag_input.rs`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/tag_input.rs)

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Enter` or `,` | Turns the typed text into a chip; `Tab` does too and then moves focus on |
| `Space` | Also adds a chip, with `split_on_space(true)` |
| `Backspace` | In an empty field, marks the last chip; pressed again, removes it |
| `←` / `→` | From an empty field, moves between the chips; `Backspace` or `Delete` removes the marked one |
| `Esc` | Clears the typed text and the marked chip |

## Accessibility

- The typing area is a real text input, with the chips placed before it.
  Each chip has its own remove button, named "Remove" followed by the
  value.
- A value that fails the check keeps its message under the field until it
  is fixed or cleared.
- The arrow keys reach the chips only from an empty field, so `Tab` still
  goes straight to the next control.

## Motion

- When a value repeats a chip that is already there, that chip lights up
  for a moment instead of a second copy appearing.
- The field's edge takes the accent colour while it has focus, and turns red
  while it shows a message. The chip marked from the keyboard gets the
  focus ring.

## Responsive behavior

- Chips wrap onto new lines as the field fills up.
- A long value is shortened with an ellipsis inside its chip.
- Colours come from the theme, so dark mode follows the app.

## Related

- [Combobox](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/combobox.rs): pick one or several options from a searchable list.
- [Select](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/select.rs): pick one option from a list.
- [Tag](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/tag.rs): a label that only displays a state or a kind.
- [Button](https://github.com/isonomic-org/isonomic-ui-kit/tree/main/crates/component/src/button): the kit's buttons.
