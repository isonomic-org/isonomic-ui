# Copy button

A small button that copies text to the system clipboard. It shows a copy
icon that turns into a check mark for two seconds after a copy, can carry
a visible label, and copies either a fixed value or one worked out at the
moment it is pressed.

Without a visible label the button's accessible name is the localized word
"Copy". A visible label becomes the name instead, and
`accessibility_label` replaces either one. A tooltip is only a hint: it
never sets the name.

## Import

```rust
use isonomic_ui::component::copy_button::CopyButton;
```

The former name `clipboard::Clipboard` still builds as a deprecated alias of `copy_button::CopyButton`, and goes in a later release.

## Usage

### Basic copy button

Give the button an id and the text to copy. `on_copied` runs after the
copy with the text that went to the clipboard.

```rust
use isonomic_ui::component::WindowExt as _;
use isonomic_ui::component::copy_button::CopyButton;
use isonomic_ui::*;

fn copy_order_number() -> impl IntoElement {
    CopyButton::new("order-number")
        .value("ORD-55821")
        .on_copied(|copied, window, cx| {
            window.push_notification(format!("{copied} is on the clipboard"), cx)
        })
}
```

### With a label

```rust
use isonomic_ui::component::copy_button::CopyButton;
use isonomic_ui::*;

fn copy_invite_link() -> impl IntoElement {
    CopyButton::new("invite-link")
        .label("Copy invite link")
        .value("https://isonomic.example/join/k7p2")
}
```

### Using dynamic values

`value_fn` takes a closure that produces the text when the button is
pressed, rather than when it is drawn.

- Use it when the text depends on state that may change between draws.
- Use it when the text is costly to build, so the work is done only when
  someone actually copies.

```rust
use isonomic_ui::component::copy_button::CopyButton;
use isonomic_ui::*;

struct Selection {
    rows: Vec<String>,
}

fn copy_selection(selection: Entity<Selection>) -> impl IntoElement {
    CopyButton::new("copy-rows")
        .tooltip("Copy the selected rows")
        .value_fn(move |_window, cx| selection.read(cx).rows.join("\n").into())
}
```

### With custom content

The button sits beside any other element, such as a label and an icon of
your own.

```rust
use isonomic_ui::component::copy_button::CopyButton;
use isonomic_ui::component::label::Label;
use isonomic_ui::component::{Icon, IconName, h_flex};
use isonomic_ui::*;

fn share_row() -> impl IntoElement {
    h_flex()
        .gap_2()
        .items_center()
        .child(Icon::new(IconName::Globe))
        .child(Label::new("Public page"))
        .child(CopyButton::new("public-page").value("https://isonomic.example/p/atlas"))
}
```

### In input fields

A common place for the button is the end of a text field, copying what the
field holds right now.

```rust
use isonomic_ui::component::copy_button::CopyButton;
use isonomic_ui::component::input::{Input, InputState};
use isonomic_ui::*;

struct WebhookField {
    url: Entity<InputState>,
}

impl WebhookField {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let url = cx.new(|cx| {
            InputState::new(window, cx).default_value("https://hooks.isonomic.example/in/4410")
        });
        Self { url }
    }
}

impl Render for WebhookField {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let url = self.url.clone();
        Input::new(&self.url)
            .suffix(CopyButton::new("webhook-url").value_fn(move |_window, cx| url.read(cx).value()))
    }
}
```

## API Reference

- [CopyButton]: the copy button, with its value, label, tooltip and
  callback.

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `CopyButton::new` | `impl Into<ElementId>` | none | A button with this id; the id also keeps its copied state. |
| `value` | `impl Into<SharedString>` | `""` | The text to copy. |
| `value_fn` | `Fn(&mut Window, &mut App) -> SharedString` | none | Builds the text at the moment of the copy; wins over `value`. |
| `on_copied` | `Fn(SharedString, &mut Window, &mut App)` | none | Runs after a copy with the copied text. |
| `label` | `impl Into<SharedString>` | none | Visible text beside the icon. |
| `tooltip` | `impl Into<SharedString>` | none | A hint shown on hover. |
| `tooltip_show_delay` | `Duration` | the kit's tooltip delay | How long the pointer must rest before the tooltip shows. |
| `accessibility_label` | `impl Into<SharedString>` | `"Copy"` or the label | The name screen readers announce. |
| `icon_size` | `impl Into<Size>` | follows the button | An icon size apart from the button's, such as a 16 pixel icon in a 28 pixel button. |
| `xsmall` / `small` / `large` | `Sizable` | medium | The button's size. |

[CopyButton]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/copy_button.rs

## Examples

### Simple text copy

```rust
use isonomic_ui::component::copy_button::CopyButton;
use isonomic_ui::*;

fn copy_greeting() -> impl IntoElement {
    CopyButton::new("greeting").value("Thanks for your order!")
}
```

### With user feedback

Name the button after what it copies, and confirm the copy with a
notification.

```rust
use isonomic_ui::component::copy_button::CopyButton;
use isonomic_ui::component::label::Label;
use isonomic_ui::component::{WindowExt as _, h_flex};
use isonomic_ui::*;

fn recovery_code() -> impl IntoElement {
    h_flex()
        .gap_2()
        .items_center()
        .child(Label::new("Recovery code"))
        .child(Label::new("7QF4-K2LM-90XZ"))
        .child(
            CopyButton::new("recovery-code")
                .value("7QF4-K2LM-90XZ")
                .accessibility_label("Copy recovery code")
                .on_copied(|_, window, cx| window.push_notification("Recovery code copied", cx)),
        )
}
```

### Form field integration

A read-only field keeps its normal look and can still be selected, while
the button copies the same text.

```rust
use isonomic_ui::component::copy_button::CopyButton;
use isonomic_ui::component::input::{Input, InputState};
use isonomic_ui::component::label::Label;
use isonomic_ui::component::{WindowExt as _, h_flex};
use isonomic_ui::*;

const TOKEN: &str = "pat_3f9a1c77e2b04d58";

struct AccessToken {
    field: Entity<InputState>,
}

impl AccessToken {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let field = cx.new(|cx| InputState::new(window, cx).default_value(TOKEN));
        Self { field }
    }
}

impl Render for AccessToken {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        h_flex()
            .gap_2()
            .items_center()
            .child(Label::new("Access token"))
            .child(
                Input::new(&self.field).readonly(true).suffix(
                    CopyButton::new("token-copy")
                        .value(TOKEN)
                        .on_copied(|_, window, cx| window.push_notification("Token copied", cx)),
                ),
            )
    }
}
```

### Dynamic content copy

```rust
use isonomic_ui::component::WindowExt as _;
use isonomic_ui::component::copy_button::CopyButton;
use isonomic_ui::*;

struct Viewer {
    page: u32,
}

impl Render for Viewer {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let viewer = cx.entity();
        CopyButton::new("page-link")
            .label("Link to this page")
            .value_fn(move |_window, cx| {
                format!(
                    "https://docs.isonomic.example/guide?page={}",
                    viewer.read(cx).page
                )
                .into()
            })
            .on_copied(|link, window, cx| window.push_notification(format!("Copied {link}"), cx))
    }
}
```

## Data Types

The button copies text. It writes a string clipboard item, which covers:

- plain text strings,
- any UTF-8 content, including emoji and other scripts,
- the system clipboard on every platform the kit runs on.
