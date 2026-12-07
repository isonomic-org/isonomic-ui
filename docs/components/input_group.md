# Input Group

One frame that holds a text field or a multi-line text area together with
the things that belong beside it: a short label, an icon, a button, a menu
or a whole toolbar. Reach for `InputGroup` when a field needs more than a
plain prefix or suffix; for those, the `prefix` and `suffix` of `Input` are
enough.

The examples on this page are views inside an application that has already
set the kit up.

## Input with a clear button

Keep the field's `InputState` in your view, created once, and hand it to an
`InputGroupInput` on every render. Subscribe to `InputEvent::Change` when
something else in the view depends on the text, and store the
`Subscription` so the listener lives as long as the view.

Here a filter field shows how many characters it holds and offers a button
that empties it:

```rust
use isonomic_ui::component::input::{
    InputEvent, InputGroup, InputGroupAddon, InputGroupAddonAlignment, InputGroupButton,
    InputGroupInput, InputGroupText, InputState,
};
use isonomic_ui::component::{Disableable as _, Icon, IconName};
use isonomic_ui::*;

struct FilterBox {
    filter: Entity<InputState>,
    _watch: Subscription,
}

impl FilterBox {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let filter = cx.new(|cx| InputState::new(window, cx).placeholder("Filter tickets"));
        let watch = cx.subscribe(&filter, |_view, _state, event: &InputEvent, cx| {
            if let InputEvent::Change = event {
                cx.notify();
            }
        });
        Self {
            filter,
            _watch: watch,
        }
    }

    fn reset(&mut self, _: &ClickEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.filter.update(cx, |state, cx| {
            state.set_value("", window, cx);
            state.focus(window, cx);
        });
        cx.notify();
    }
}

impl Render for FilterBox {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let typed = self.filter.read(cx).value().chars().count();
        let trailing = InputGroupAddon::new("filter-tail")
            .align(InputGroupAddonAlignment::InlineEnd)
            .child(InputGroupText::new().child(format!("{typed} typed")))
            .child(
                InputGroupButton::new("filter-reset")
                    .label("Reset")
                    .disabled(typed == 0)
                    .on_click(cx.listener(Self::reset)),
            );
        InputGroup::new("ticket-filter")
            .max_w(rems(26.))
            .addon(InputGroupAddon::new("filter-glyph").child(Icon::new(IconName::Search)))
            .input(InputGroupInput::new(&self.filter).aria_label("Filter tickets"))
            .addon(trailing)
    }
}
```

The same state reads and writes the text:

```rust
use isonomic_ui::component::input::InputState;
use isonomic_ui::*;

fn current(state: &Entity<InputState>, cx: &App) -> SharedString {
    state.read(cx).value()
}

fn fill_in(state: &Entity<InputState>, text: &str, window: &mut Window, cx: &mut App) {
    let text = SharedString::from(text.to_owned());
    state.update(cx, |state, cx| state.set_value(text, window, cx));
}
```

Only edits made by the user raise `InputEvent::Change`. A value written
with `set_value` raises nothing, so call `cx.notify()` on your view
yourself when other parts of it show the text.

## Parts and alignment

| Part | Use |
| --- | --- |
| `InputGroup` | The frame: one control and any number of addons |
| `InputGroupInput` | A single-line `Input` inside the group, backed by `InputState` |
| `InputGroupTextarea` | A multi-line `Textarea` inside the group, backed by `TextareaState` |
| `InputGroupAddon` | A slot for text, icons, buttons or your own elements |
| `InputGroupButton` | A compact `Button` sized for the frame |
| `InputGroupText` | Muted text: a unit, a prefix, a hint or a counter |

`InputGroupInput` and `InputGroupTextarea` are other names for `Input` and
`Textarea`, so all of their builders keep working inside a group, from
`aria_label` and `content_type` to `mask_toggle`, `cleanable`, `on_paste` and
the `Styled` methods. The control gives up its own border, fill and
focus ring and the group draws one frame around everything.

`input(...)` sets the control and `addon(...)` adds a slot; fill a slot with
`child(...)` or `children(...)`. Calling `input` again swaps the control,
while every `addon` call adds one more slot.

`align(InputGroupAddonAlignment::...)` decides where a slot goes:

| Alignment | Position |
| --- | --- |
| `InlineStart` (default) | Left of the control |
| `InlineEnd` | Right of the control |
| `BlockStart` | In a row above the control |
| `BlockEnd` | In a row below the control |

All four can be used at once. Slots on one side, and the children inside a
slot, keep the order in which you add them. Every part needs its own id that
stays the same between renders. A click on text, an icon or empty space in
a slot moves focus to the control.

A field for a repository name, with the host before it and a file
extension after it:

```rust
use isonomic_ui::component::input::{
    InputGroup, InputGroupAddon, InputGroupAddonAlignment, InputGroupInput, InputGroupText,
    InputState,
};
use isonomic_ui::*;

fn repository(name: &Entity<InputState>) -> impl IntoElement {
    let host = InputGroupAddon::new("repo-host").child(InputGroupText::new().child("git@host:"));
    let ext = InputGroupAddon::new("repo-ext")
        .align(InputGroupAddonAlignment::InlineEnd)
        .child(InputGroupText::new().child(".git"));
    InputGroup::new("repository")
        .addon(host)
        .input(InputGroupInput::new(name).aria_label("Repository"))
        .addon(ext)
}
```

## Buttons, icons, and menus

`label(...)` makes a text button and `icon(...)` an icon button. An icon
button with no text needs an `accessibility_label(...)`, and `tooltip(...)`
adds a hint on hover.

```rust
use isonomic_ui::component::IconName;
use isonomic_ui::component::input::InputGroupButton;
use isonomic_ui::*;

fn copy_button() -> InputGroupButton {
    InputGroupButton::new("copy-token")
        .icon(IconName::Copy)
        .accessibility_label("Copy token")
        .tooltip("Copy to the clipboard")
        .on_click(|_event, _window, cx| {
            cx.write_to_clipboard(ClipboardItem::new_string("tok_live_42".into()));
        })
}
```

Group buttons take the shared sizes through `Sizable`. Without a size they
are extra small; `small()` is one step larger, and an icon-only button
stays square at both. `medium()` and `large()` give the ordinary button
sizes, useful for a main action in a row above or below the control.

A group button is a ghost button unless you say otherwise. With
`button::ButtonVariants` in scope you can use `primary()`, `secondary()` or
`danger()`. `outline()` draws an outline, `disabled(true)` turns the action
off and `loading(true)` shows a spinner and ignores further presses.
Pressing a button runs its action and leaves focus where it was.

For a menu of actions, call `dropdown_menu(...)` with the kit's menu
builder; `dropdown_caret(true)` adds a caret after the label. For help text
that opens on press, give an `InputGroupButton` to `Popover::trigger` and
put the popover in a slot.

```rust
use isonomic_ui::component::IconName;
use isonomic_ui::component::input::{
    InputGroup, InputGroupAddon, InputGroupAddonAlignment, InputGroupButton, InputGroupInput,
    InputState,
};
use isonomic_ui::component::menu::{DropdownMenu as _, PopupMenuItem};
use isonomic_ui::component::popover::Popover;
use isonomic_ui::*;

fn branch_field(branch: &Entity<InputState>) -> impl IntoElement {
    let menu = InputGroupButton::new("branch-pick")
        .label("Recent")
        .dropdown_caret(true)
        .dropdown_menu(|menu, _window, _cx| {
            menu.item(PopupMenuItem::new("main"))
                .item(PopupMenuItem::new("release/2.4"))
        });
    let help = Popover::new("branch-help")
        .trigger(
            InputGroupButton::new("branch-help-button")
                .icon(IconName::Info)
                .accessibility_label("About branch names"),
        )
        .child("Names may use letters, digits, dashes and slashes.");
    InputGroup::new("branch")
        .input(InputGroupInput::new(branch).aria_label("Branch"))
        .addon(
            InputGroupAddon::new("branch-tools")
                .align(InputGroupAddonAlignment::InlineEnd)
                .child(menu)
                .child(help),
        )
}
```

## Textarea with a counter and submit action

Back an `InputGroupTextarea` with a `TextareaState`. `auto_grow(min, max)`
lets it grow between two line counts and scroll past the upper one;
`rows(n)` fixes the line count, and `InputGroupTextarea::h(...)` fixes the
height.

This view is a short review box: it counts characters, refuses an empty or
too-long review, lists what was posted underneath, and empties and focuses
the field after each post.

```rust
use isonomic_ui::component::button::ButtonVariants as _;
use isonomic_ui::component::input::{
    InputEvent, InputGroup, InputGroupAddon, InputGroupAddonAlignment, InputGroupButton,
    InputGroupText, InputGroupTextarea, TextareaState,
};
use isonomic_ui::component::{Disableable as _, v_flex};
use isonomic_ui::*;

const LIMIT: usize = 500;

struct ReviewBox {
    draft: Entity<TextareaState>,
    posted: Vec<SharedString>,
    _watch: Subscription,
}

impl ReviewBox {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let draft = cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder("What did you think?")
                .auto_grow(3, 8)
        });
        let watch = cx.subscribe(&draft, |_view, _state, event: &InputEvent, cx| {
            if let InputEvent::Change = event {
                cx.notify();
            }
        });
        Self {
            draft,
            posted: Vec::new(),
            _watch: watch,
        }
    }

    fn acceptable(text: &str) -> bool {
        !text.trim().is_empty() && text.chars().count() <= LIMIT
    }

    fn post(&mut self, _: &ClickEvent, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.draft.read(cx).value();
        if !Self::acceptable(&text) {
            return;
        }
        self.posted.push(text);
        self.draft.update(cx, |state, cx| {
            state.set_value("", window, cx);
            state.focus(window, cx);
        });
        cx.notify();
    }
}

impl Render for ReviewBox {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let text = self.draft.read(cx).value();
        let used = text.chars().count();
        let footer = InputGroupAddon::new("review-footer")
            .align(InputGroupAddonAlignment::BlockEnd)
            .child(InputGroupText::new().child(format!("{used} of {LIMIT}")))
            .child(
                InputGroupButton::new("review-post")
                    .ml_auto()
                    .primary()
                    .label("Post review")
                    .disabled(!Self::acceptable(&text))
                    .on_click(cx.listener(Self::post)),
            );
        v_flex()
            .gap_3()
            .max_w(rems(30.))
            .child(
                InputGroup::new("review")
                    .invalid(used > LIMIT)
                    .input(InputGroupTextarea::new(&self.draft).aria_label("Review"))
                    .addon(footer),
            )
            .children(
                self.posted
                    .iter()
                    .map(|review| div().text_sm().child(review.clone())),
            )
    }
}
```

A `BlockStart` slot holds a title or a toolbar over the text area. Slots do
not move when the text inside scrolls.

## Disabled, read-only, and validation

| Method | Effect |
| --- | --- |
| `disabled(true)` | Turns off the control and the `InputGroupButton`s placed directly in the group |
| `readonly(true)` | Blocks edits but still allows focus, selection, copying and the slot actions |
| `invalid(true)` | Draws the error state; the text can still be edited |

A control built with `disabled(true)` disables its group as well. Your own
interactive elements in a slot, and controls you wrap yourself, need the
flag passed to them on their own.

Set `invalid(...)` from your own check and put the reason next to the
group. To refuse certain keystrokes outright, give the state a
`validate(...)` rule. Name every control with `aria_label(...)`, even when
the group has a label of its own.

```rust
use isonomic_ui::component::input::{
    InputContentType, InputGroup, InputGroupAddon, InputGroupInput, InputGroupText, InputState,
};
use isonomic_ui::component::v_flex;
use isonomic_ui::prelude::FluentBuilder as _;
use isonomic_ui::*;

fn digits_only(window: &mut Window, cx: &mut App) -> Entity<InputState> {
    cx.new(|cx| {
        InputState::new(window, cx)
            .placeholder("8080")
            .validate(|text, _cx| text.chars().all(|c| c.is_ascii_digit()))
    })
}

fn port_field(port: &Entity<InputState>, cx: &App) -> impl IntoElement {
    let value = port.read(cx).value();
    let bad = value.parse::<u16>().is_err() && !value.is_empty();
    v_flex()
        .gap_1()
        .child(
            InputGroup::new("port")
                .invalid(bad)
                .addon(InputGroupAddon::new("port-label").child(InputGroupText::new().child(":")))
                .input(InputGroupInput::new(port).aria_label("Port")),
        )
        .when(bad, |column| column.child("Ports go from 0 to 65535."))
}

fn locked_email(email: &Entity<InputState>) -> impl IntoElement {
    InputGroup::new("account-email").readonly(true).input(
        InputGroupInput::new(email)
            .aria_label("Account email")
            .content_type(InputContentType::EmailAddress),
    )
}
```

`content_type(...)` on `InputGroupInput` tells the platform what the field
holds, such as a URL or an email address. Password masking belongs to the
state, through `InputState::masked`. Both kinds of control accept
`context_menu(...)` to replace the right-click menu.

On touch screens, a long press selects a word, the handles widen the
selection, and the edit menu offers cut, copy, paste and select all.

Both controls also take `on_paste(...)`, which sees the clipboard before any
text goes in, so pasted images and files can become attachments. Return
`true` when you handled the paste and `false` to let the text be inserted
as usual. The handler is skipped while the control is disabled or read-only.

```rust
use isonomic_ui::component::input::{InputGroup, InputGroupTextarea, TextareaState};
use isonomic_ui::*;

fn notes_with_images(notes: &Entity<TextareaState>) -> impl IntoElement {
    InputGroup::new("notes").input(InputGroupTextarea::new(notes).aria_label("Notes").on_paste(
        |item, _window, _cx| {
            let has_image = item
                .entries()
                .iter()
                .any(|entry| matches!(entry, ClipboardEntry::Image(_)));
            if has_image {
                println!("keep the image as an attachment");
            }
            has_image
        },
    ))
}
```

## Sizes and custom styles

A group is medium unless told otherwise. With `Sizable` in scope, pick
`xsmall()`, `small()` or `large()`, or pass a `Size` to `with_size`. That
choice decides the frame's height, the text size and the padding the slots share with the
control. Colours, corners, the focus ring and the error ring come from the
active theme, and the `Styled` methods set the group's width, gaps and the
rest of its look.

Styling the control itself changes how its text looks, and every
slot, button and text part can be styled the same way:

```rust
use isonomic_ui::component::input::{
    InputGroup, InputGroupAddon, InputGroupAddonAlignment, InputGroupButton, InputGroupInput,
    InputState,
};
use isonomic_ui::component::{FocusableExt as _, IconName, Sizable as _, StyledExt as _};
use isonomic_ui::*;

fn large_lookup(lookup: &Entity<InputState>) -> impl IntoElement {
    InputGroup::new("lookup")
        .large()
        .w(rems(32.))
        .focus_ring(false)
        .input(InputGroupInput::new(lookup).aria_label("Look up").text_lg())
        .addon(
            InputGroupAddon::new("lookup-go")
                .align(InputGroupAddonAlignment::InlineEnd)
                .child(
                    InputGroupButton::new("lookup-run")
                        .icon(IconName::ArrowRight)
                        .label("Go")
                        .font_semibold(),
                ),
        )
}
```

Placeholder, caret and selection colours follow the theme. Bring
`FocusableExt` into scope and call `focus_ring(false)` to drop the default
ring, as above.

## Inline references

A group can hold an `Input` or `Textarea` that carries inline tokens, which
suits a message box with mentions, attachments and a send button. `token`
decides how each token is drawn:

```rust
use isonomic_ui::component::IconName;
use isonomic_ui::component::input::{InputGroup, InputToken, Textarea, TextareaState};
use isonomic_ui::*;

fn message_box(message: &Entity<TextareaState>) -> impl IntoElement {
    InputGroup::new("message-box").input(
        Textarea::new(message)
            .aria_label("Message")
            .token(|token, _window, _cx| InputToken::new(token).icon(IconName::User)),
    )
}
```

Keep the same state across renders, and call `set_value` with stored
content to bring a saved draft back with its tokens in place.
`on_token_click` reports a press on a token so you can open what it refers
to.
