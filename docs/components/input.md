# Input

A one-line text field with a placeholder, a clear button, leading and
trailing elements, masked values, validation and input masks. For several
lines use `Textarea`, and for source code the `Editor`. To join a field
with buttons or text in one frame, see the input group.

## Import

```rust
use isonomic_ui::component::input::{Input, InputState};
```

## Usage

The text lives in an `InputState` entity that your view creates once and
keeps; `Input` draws it on every render.

### Basic input

```rust
use isonomic_ui::component::input::{Input, InputState};
use isonomic_ui::*;

struct Profile {
    city: Entity<InputState>,
}

impl Profile {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let city = cx.new(|cx| InputState::new(window, cx));
        Self { city }
    }
}

impl Render for Profile {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        Input::new(&self.city)
    }
}
```

### Placeholder and starting value

`placeholder` shows grey text while the field is empty; `default_value`
fills it when it is created.

```rust
use isonomic_ui::component::input::InputState;
use isonomic_ui::*;

fn title_field(window: &mut Window, cx: &mut App) -> Entity<InputState> {
    cx.new(|cx| {
        InputState::new(window, cx)
            .placeholder("Untitled report")
            .default_value("Quarterly review")
    })
}
```

### Clear button

```rust
use isonomic_ui::component::input::{Input, InputState};
use isonomic_ui::*;

fn clearable(state: &Entity<InputState>) -> impl IntoElement {
    Input::new(state).cleanable(true)
}
```

### Prefix and suffix

Any element can sit before or after the text, such as an icon or a small
button.

```rust
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::component::input::{Input, InputState};
use isonomic_ui::component::{Icon, IconName, Sizable as _};
use isonomic_ui::*;

fn with_ends(state: &Entity<InputState>) -> impl IntoElement {
    Input::new(state)
        .prefix(Icon::new(IconName::Globe).small())
        .suffix(Button::new("help").ghost().xsmall().icon(IconName::Info))
}
```

### Password

Mask the state, mark the content type for password managers, and add the
eye button with `mask_toggle`.

```rust
use isonomic_ui::component::input::{Input, InputContentType, InputState};
use isonomic_ui::*;

fn secret(window: &mut Window, cx: &mut App) -> Entity<InputState> {
    cx.new(|cx| InputState::new(window, cx).masked(true))
}

fn password_field(state: &Entity<InputState>) -> impl IntoElement {
    Input::new(state)
        .content_type(InputContentType::Password)
        .mask_toggle()
}
```

While masked, Copy and Cut do nothing, deleting by word clears everything
up to the caret, and double-clicking picks the whole value. Paste and
Select All still work; revealing the value brings the rest back.

### Sizes

```rust
use isonomic_ui::component::Sizable as _;
use isonomic_ui::component::input::{Input, InputState};
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

fn sizes(state: &Entity<InputState>) -> impl IntoElement {
    v_flex()
        .gap_2()
        .child(Input::new(state).small())
        .child(Input::new(state))
        .child(Input::new(state).large())
}
```

### Disabled and read-only

A disabled field is dimmed and ignores everything. A read-only one looks
normal and can still be focused, selected and copied; it only refuses
edits.

```rust
use isonomic_ui::component::input::{Input, InputState};
use isonomic_ui::*;

fn locked(state: &Entity<InputState>) -> impl IntoElement {
    Input::new(state).disabled(true)
}

fn api_key(state: &Entity<InputState>) -> impl IntoElement {
    Input::new(state).readonly(true)
}
```

### Clearing with Escape

```rust
use isonomic_ui::component::input::InputState;
use isonomic_ui::*;

fn filter_state(window: &mut Window, cx: &mut App) -> Entity<InputState> {
    cx.new(|cx| InputState::new(window, cx).clean_on_escape())
}
```

### Validation

`validate` rejects any edit for which the closure returns `false`.
`pattern` does the same with a `regex::Regex`.

```rust
use isonomic_ui::component::input::InputState;
use isonomic_ui::*;

fn whole_number(window: &mut Window, cx: &mut App) -> Entity<InputState> {
    cx.new(|cx| InputState::new(window, cx).validate(|text, _| text.parse::<u32>().is_ok()))
}
```

### Input masks

A mask string formats the value as it is typed: `9` stands for a digit,
`A` for a letter, `#` for either and `*` for any character. `MaskPattern::Number` groups
thousands and caps the decimals.

```rust
use isonomic_ui::component::input::{InputState, MaskPattern};
use isonomic_ui::*;

fn postcode(window: &mut Window, cx: &mut App) -> Entity<InputState> {
    cx.new(|cx| InputState::new(window, cx).mask_pattern("AA## #AA"))
}

fn weight(window: &mut Window, cx: &mut App) -> Entity<InputState> {
    cx.new(|cx| {
        InputState::new(window, cx).mask_pattern(MaskPattern::Number {
            separator: Some(' '),
            fraction: Some(1),
        })
    })
}
```

### Listening for changes

The state emits an `InputEvent` on every change, on Enter, and when it
gains or loses focus.

```rust
use isonomic_ui::component::input::{InputEvent, InputState};
use isonomic_ui::*;

struct Search {
    query: Entity<InputState>,
    _changes: Subscription,
}

impl Search {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let query = cx.new(|cx| InputState::new(window, cx));
        let changes = cx.subscribe_in(
            &query,
            window,
            |_this, state, event, _window, cx| match event {
                InputEvent::Change => println!("now: {}", state.read(cx).value()),
                InputEvent::PressEnter { .. } => println!("run the search"),
                InputEvent::Focus | InputEvent::Blur => {}
            },
        );
        Self {
            query,
            _changes: changes,
        }
    }
}
```

### Your own frame

`appearance(false)` drops the border and background so the field can sit
inside a container you style yourself.

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::input::{Input, InputState};
use isonomic_ui::*;

fn underlined(state: &Entity<InputState>, cx: &App) -> impl IntoElement {
    div()
        .px_4()
        .py_2()
        .border_b_1()
        .border_color(cx.theme().border)
        .child(Input::new(state).appearance(false))
}
```

### Context menu

Turn the right-click menu off on the state with `context_menu(false)`, or
replace it on the `Input`. The built-in editing actions can be reused as
items.

```rust
use isonomic_ui::component::input::{self, Input, InputState};
use isonomic_ui::*;

fn own_menu(state: &Entity<InputState>) -> impl IntoElement {
    Input::new(state).context_menu(|menu, _window, _cx| {
        menu.menu("Select everything", Box::new(input::SelectAll))
            .separator()
            .menu("Copy", Box::new(input::Copy))
            .menu("Paste", Box::new(input::Paste))
    })
}
```

Right-clicking away from the selection puts the caret where you clicked;
inside it, the selection stays. `context_menu_offset()` on the state gives the byte offset
under the pointer, for a menu that acts on the word clicked.

### Touch selection

On touch screens, pressing and holding picks the word beneath the finger,
and the pick grows as the finger moves. Lifting the finger shows an edit menu with
the commands that apply and a handle at each end of the selection; drag a
handle to move that end. A
read-only field offers only Copy and Select All.

### Paste hook

`on_paste` sees the clipboard before the text is inserted. Return `true`
to take the paste, for example to keep pasted images beside the field, and
`false` to let the text go in as usual.

```rust
use isonomic_ui::component::input::{Input, InputState};
use isonomic_ui::*;

fn images_only(state: &Entity<InputState>) -> impl IntoElement {
    Input::new(state).on_paste(|item, _window, _cx| {
        let images = item
            .entries()
            .iter()
            .filter(|entry| matches!(entry, ClipboardEntry::Image(_)))
            .count();
        images > 0
    })
}
```

### Cursor blinking

A focused caret blinks every 500 ms. `Theme::cursor_blink` changes that for
every field in the application.

```rust
use std::time::Duration;

use isonomic_ui::component::Theme;
use isonomic_ui::component::input::CursorBlink;
use isonomic_ui::*;

fn slow_blink(cx: &mut App) {
    Theme::update(cx, |theme| {
        theme.cursor_blink = CursorBlink::blinking(Duration::from_millis(700))
            .with_idle_timeout(Duration::from_secs(10));
    });
}

fn no_blink(cx: &mut App) {
    Theme::update(cx, |theme| theme.cursor_blink = CursorBlink::steady());
}
```

## Examples

### Search field

`search(true)` adds the search icon, a clear button and Escape to clear.

```rust
use isonomic_ui::component::input::{Input, InputState};
use isonomic_ui::*;

fn find_field(state: &Entity<InputState>) -> impl IntoElement {
    Input::new(state).search(true)
}
```

### Amount with two decimals

```rust
use isonomic_ui::component::input::{Input, InputState};
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

fn amount(state: &Entity<InputState>, cx: &App) -> impl IntoElement {
    v_flex()
        .gap_1()
        .child(Input::new(state).prefix("EUR"))
        .child(format!("Stored as {}", state.read(cx).value()))
}
```

### A form

```rust
use isonomic_ui::component::input::{Input, InputState};
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

struct Signup {
    email: Entity<InputState>,
    company: Entity<InputState>,
}

impl Render for Signup {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .gap_3()
            .child(Input::new(&self.email))
            .child(Input::new(&self.company))
    }
}
```

## List

`ListInput` shows a list of suggestions under the field while the person
types, and the field still takes any text. Use it when known values help,
such as host names; if only listed values are allowed, use a combobox. The list's delegate searches in `perform_search` and writes the
picked item into the field in `confirm`.

```rust
use isonomic_ui::component::IndexPath;
use isonomic_ui::component::input::{Input, InputState, ListInput};
use isonomic_ui::component::list::{ListDelegate, ListItem, ListState};
use isonomic_ui::*;

const QUEUES: [&str; 4] = ["billing", "backups", "builds", "bulk-email"];

struct Queues {
    field: Entity<InputState>,
    shown: Vec<&'static str>,
    picked: Option<usize>,
}

impl ListDelegate for Queues {
    type Item = ListItem;

    fn perform_search(
        &mut self,
        query: &str,
        _: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> Task<()> {
        self.shown = QUEUES
            .into_iter()
            .filter(|q| q.starts_with(query))
            .collect();
        cx.notify();
        Task::ready(())
    }

    fn items_count(&self, _: usize, _: &App) -> usize {
        self.shown.len()
    }

    fn render_item(
        &mut self,
        ix: IndexPath,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) -> Option<ListItem> {
        Some(ListItem::new(ix).child(*self.shown.get(ix.row)?))
    }

    fn set_selected_index(
        &mut self,
        ix: Option<IndexPath>,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) {
        self.picked = ix.map(|ix| ix.row);
    }

    fn confirm(&mut self, _: bool, window: &mut Window, cx: &mut Context<ListState<Self>>) {
        if let Some(name) = self.picked.and_then(|row| self.shown.get(row).copied()) {
            self.field
                .update(cx, |field, cx| field.set_value(name, window, cx));
        }
    }
}

fn queue_field(field: &Entity<InputState>, list: &Entity<ListState<Queues>>) -> impl IntoElement {
    ListInput::new("queue", Input::new(field), field, list)
}
```

Give each field its own `ListState`, created without a search box of its
own. Down opens or moves through the list, Up returns towards the typed
text, Enter picks and Escape closes.

## Atomic inline tokens

Tokens show mentions, file references or commands that are selected and
deleted as one piece, while `value()` and Copy return their text.

### Insert a reference

`replace_with_token` puts the token in place of the selection, or at the
caret when nothing is selected, and adds no space. `replace_range_with_token` replaces a byte range,
such as a typed `@ma` query.

```rust
use isonomic_ui::component::input::{InlineToken, InputState};
use isonomic_ui::*;

fn mention(state: &Entity<InputState>, window: &mut Window, cx: &mut App) {
    state.update(cx, |state, cx| {
        let token = InlineToken::new("user-42", "@maya").with_label("Maya");
        state.replace_with_token(token, window, cx).ok();
    });
}
```

The id names the resource, the text is what is copied and submitted, and
the label is what shows. Undo and Redo keep the reference.

### Appearance and opening a reference

`token` draws each token, by default as an `InputToken`; `on_token_click`
runs after a click selects one.

```rust
use isonomic_ui::component::IconName;
use isonomic_ui::component::input::{Input, InputState, InputToken};
use isonomic_ui::*;

fn file_refs(state: &Entity<InputState>) -> impl IntoElement {
    Input::new(state)
        .token(|token, _, _| InputToken::new(token).icon(IconName::File))
        .on_token_click(|event, _, _| println!("open {}", event.token().id()))
}
```

### A preview on hover

`on_token_hover` reports when the pointer enters and leaves a token, and
never edits anything.

```rust
use isonomic_ui::component::input::{Input, InputState};
use isonomic_ui::*;

fn previews(state: &Entity<InputState>) -> impl IntoElement {
    Input::new(state).on_token_hover(|event, _, _| {
        let id = event.token().id();
        match event.is_hovered() {
            true => println!("show the card for {id}"),
            false => println!("hide the card for {id}"),
        }
    })
}
```

### Save and restore

`content()` keeps the text and its tokens together; `set_value` takes it
back. `InputContent::new(text).with_token(range, token)` builds one from
your own storage.

```rust
use isonomic_ui::component::input::{InputContent, InputState};
use isonomic_ui::*;

fn round_trip(state: &Entity<InputState>, window: &mut Window, cx: &mut App) {
    let draft: InputContent = state.read(cx).content();
    state.update(cx, |state, cx| state.set_value(draft, window, cx));
}
```

`set_value` clears the undo history and emits no `Change`; plain text
removes every token.

### Tokens from the text

`set_tokens` turns part of the current text into tokens without touching
the text, the selection or the undo history. It fails with `TextMismatch`
or `SplitsSelection` and then changes nothing.

### Where tokens work

Tokens work in `Input` and `Textarea`, not in the editor, number fields,
masks or passwords. Ids must not be blank, text and labels must be single
lines, and ranges must not overlap or split a character.

## Overview

One field for every form: placeholder, prefix and suffix, clear and
show-password buttons, a red ring for a wrong value and a description for
screen readers.

## When to use

- Every one-line field of a form: names, emails, links, amounts, search,
  passwords and keys.
- Settings, sign-up and onboarding screens, so every field looks and
  behaves the same.

## When not to use

- Text over several lines: use `Textarea`.
- Picking from a fixed list: use a combobox or a select.
- Short verification codes: use the OTP input.

## Installation

Add the kit to your application. Everything on this page lives in the
`isonomic-ui` crate.

Cargo.toml

```toml
[dependencies]
isonomic-ui = { git = "https://github.com/isonomic-org/isonomic-ui-kit" }
```

cargo add

```sh
cargo add isonomic-ui --git https://github.com/isonomic-org/isonomic-ui-kit
```

## Usage with your data

Check the value yourself, mark the field `invalid` and say why through
`description`, which screen readers read after the field's name.

```rust
use isonomic_ui::component::input::{Input, InputState};
use isonomic_ui::*;

fn slug_field(state: &Entity<InputState>, cx: &App) -> impl IntoElement {
    let slug = state.read(cx).value();
    let ok = slug
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    Input::new(state)
        .prefix("team/")
        .invalid(!ok)
        .description(if ok {
            "Shown in links"
        } else {
            "Lowercase, digits and dashes"
        })
}
```

## More API reference

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `InputState::placeholder` | `impl Into<SharedString>` | none | Grey text while empty. |
| `InputState::default_value` | `impl Into<SharedString>` | empty | The starting text. |
| `InputState::masked` | `bool` | `false` | Hides the characters. |
| `InputState::validate` / `pattern` | `Fn(&str, &mut App) -> bool` / `Regex` | none | Rejects edits that fail. |
| `InputState::mask_pattern` | `impl Into<MaskPattern>` | none | Formats the value as it is typed. |
| `InputState::clean_on_escape` | none | off | Escape empties the field. |
| `InputState::value` / `set_value` | `SharedString` / `impl Into<InputContent>` | | Reads or replaces the text. |
| `Input::cleanable` | `bool` | `false` | A clear button while there is text. |
| `Input::search` | `bool` | `false` | Search icon, clear button and Escape to clear. |
| `Input::prefix` / `suffix` | `impl IntoElement` | none | Elements before and after the text. |
| `Input::mask_toggle` | none | off | A show and hide button. |
| `Input::content_type` | `InputContentType` | none | Hint for autofill and password managers. |
| `Input::invalid` / `description` | `bool` / `impl Into<SharedString>` | | A danger ring, and words read after the name. |
| `Input::aria_label` | `impl Into<SharedString>` | none | The name when there is no visible label. |
| `Input::disabled` / `readonly` | `bool` | `false` | Off entirely, or no edits. |
| `Input::appearance` / `bordered` | `bool` | `true` | Drops the frame, or only the border. |
| `small` / `large` | `Sizable` | medium | Height and text size. |

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Tab` | Focuses the field, and next its buttons. |
| `Escape` | Empties a search field or one built with `clean_on_escape`. |
| `Enter` | Emits `InputEvent::PressEnter`. |
| `Enter` or `Space` | On the eye button: shows or hides the password. |

## Accessibility

- The field has a text role, or a search or password role from `search`
  and the content type; `aria_label` names it when no label is shown.
- `description` gives the hint or the error to screen readers, and
  `invalid` marks the value wrong.
- The clear and show-password buttons are labelled buttons.

## Motion

- Focus brings up the ring around the field; it turns to the danger colour
  while the value is invalid.
- The caret blinks while focused, as set by `Theme::cursor_blink`.

## Responsive behavior

- The field fills its container; long values scroll inside it, and the
  prefix and suffix keep their size.
- Colours come from the active theme, so light and dark themes need no
  extra setup.

## Related

- [Combobox](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/combobox.rs):
  pick one or many from a searchable list.
- [OTP input](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/input/otp_input.rs):
  a field for short verification codes.
- [Button](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/button/button.rs):
  buttons in every variant, with icons and sizes.
- [Source of the input](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/input/input.rs).
