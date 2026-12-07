# Sent message

The person's own message in a conversation: its text, any files that went
with it, a quiet delivery line, and actions to copy it, change it in place
and send it again, or retry it when it did not go out.

## Installation

Add the kit and its extra components to your application. The sent message
lives in the `isonomic-ui-extra` crate.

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

[`SentMessage`] is an entity: create it with the data you hold for the message,
then subscribe to its events and pass them on to whatever sends messages in
your app. When delivery changes, hand the new state back with `set_status`
or `set_data`.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::sent_message::{
    Delivery, SentAttachment, SentMessage, SentMessageData, SentMessageEvent,
};

struct Thread {
    message: Entity<SentMessage>,
    _events: Subscription,
}

impl Thread {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let data = SentMessageData::new("Here are the receipts for March.")
            .attachments(vec![
                SentAttachment::file("march", "receipts-march.pdf").size(184_320),
                SentAttachment::image("till", "till-roll.png").size(52_000),
            ])
            .sent_at("09:41")
            .status(Delivery::Sent);
        let message = cx.new(|cx| SentMessage::new("receipts", data, window, cx));
        let events = cx.subscribe(&message, |_, message, event, cx| match event {
            SentMessageEvent::Edited(text) => {
                // Send `text` again, then show it as on its way.
                println!("resend: {text}");
                message.update(cx, |message, cx| message.set_status(Delivery::Sending, cx));
            }
            SentMessageEvent::Retry => {
                message.update(cx, |message, cx| message.set_status(Delivery::Sending, cx));
            }
            SentMessageEvent::Copied(text) => println!("copied {} chars", text.len()),
        });
        Self {
            message,
            _events: events,
        }
    }
}

impl Render for Thread {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().max_w(px(560.)).child(self.message.clone())
    }
}
```

In the field that opens for editing, Enter saves and sends again, Shift+Enter
starts a new line and Escape puts the bubble back. Saving text that has not
changed simply closes the field.

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `SentMessage::new` | `(id, SentMessageData, &mut Window, &mut Context<SentMessage>)` | required | Creates the message from its text, files, time and delivery state. |
| `SentMessage::editable` | `bool` | `true` | Whether the edit action is offered. |
| `SentMessage::retryable` | `bool` | `true` | Whether a failed message shows Retry. |
| `SentMessage::set_data` | `SentMessageData` | none | Replaces everything the message shows. |
| `SentMessage::set_status` | `Delivery` | none | Moves the message to `Sending`, `Sent` or `Failed`. |
| `SentMessageEvent::Edited` | `SharedString` | none | Emitted when the field is saved with new text; send it again. |
| `SentMessageEvent::Retry` | none | none | Emitted when Retry is pressed on a failed message. |
| `SentMessageEvent::Copied` | `SharedString` | none | Emitted after the text is put on the clipboard. |

The data the message is built from:

```rust
use isonomic_ui::*;
use isonomic_ui_extra::sent_message::{AttachmentKind, Delivery, SentAttachment, SentMessageData};

fn shape() -> SentMessageData {
    let sketch = SentAttachment {
        id: "sketch".into(),
        name: "floor-sketch.jpg".into(),
        kind: AttachmentKind::Image,
        size: Some(640_000),
    };
    SentMessageData {
        content: SharedString::from("Does this layout work for the kitchen?"),
        attachments: vec![sketch],
        sent_at: Some("18:05".into()),
        status: Delivery::Failed,
        edited: false,
    }
}
```

[`SentMessage`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/sent_message.rs
