# Writing assistant card

`WritingAssistantCard` is a small helper for drafting and rewriting text.
It opens on a welcome line with suggestion chips over a faint glow.
Sending a chip or a typed message turns it into a short chat: the message
appears on the right, a "Writing…" line holds the place, and then the
reply appears one word at a time. The mic dictates into the field and sends
the sentence once it is finished.

## When to use

- A compact helper inside an editor, a customer record or a side panel,
  for rewriting, shortening, translating or drafting
- A demo of an assistant that people can try for themselves, voice input
  included

## When not to use

- Extended chats that need attachments, tools or a choice of model: use
  the chat thread with the prompt composer
- When no speech recogniser is available to you: leave the simulated
  dictation on, or feed the mic yourself with `hear`

## Installation

Add both crates to your application. The card lives in
`isonomic-ui-extra`, on top of the kit in `isonomic-ui`.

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

The card is an entity. Create it with `new`, name it, add suggestions and
give it your own `respond` function, which returns the reply for a
message. Subscribe to `WritingAssistantEvent` to follow what happens.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::writing_assistant_card::{WritingAssistantCard, WritingAssistantEvent};

fn answer(message: &str) -> String {
    if message.to_lowercase().contains("thank") {
        "Try: \"Thanks again for the quick turnaround, it saved our launch.\"".into()
    } else {
        format!("Here is a tighter version: \"{}\"", message.trim())
    }
}

struct Helper {
    card: Entity<WritingAssistantCard>,
    _events: Subscription,
}

impl Helper {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let card = cx.new(|cx| {
            WritingAssistantCard::new(window, cx)
                .name("Draft")
                .tagline("Short notes for your customers.")
                .greeting("What do you need to say?")
                .suggestion("Write a thank-you note")
                .suggestion("Shorten my reply")
                .respond(answer)
        });
        let events = cx.subscribe(&card, |_this: &mut Self, _, event, _cx| match event {
            WritingAssistantEvent::Sent(text) => println!("asked: {text}"),
            WritingAssistantEvent::Replied(text) => println!("answered: {text}"),
            WritingAssistantEvent::NewChat => println!("cleared"),
            WritingAssistantEvent::Listening(on) => println!("mic on: {on}"),
        });
        Self {
            card,
            _events: events,
        }
    }
}

impl Render for Helper {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().child(self.card.clone())
    }
}
```

## API reference

### WritingAssistantCard

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `new` | `(&mut Window, &mut Context<Self>)` | none | Creates the card with an empty chat. |
| `name` | `impl Into<SharedString>` | `"Writer"` | The assistant's name at the top. |
| `tagline` | `impl Into<SharedString>` | `"Helps you write."` | The line under the name. |
| `greeting` | `impl Into<SharedString>` | `"What should we write?"` | The welcome line. |
| `suggestion` | `impl Into<SharedString>` | none | Adds a chip that sends itself as a message. |
| `respond` | `Fn(&str) -> String` | a sample writer | Your reply for a message. |
| `dictation` | `Option<SharedString>` | a sample sentence | The sentence the mic types out when it simulates dictation; `None` to feed it through `hear`. |
| `hear` | `(&str, finished: bool, window, cx)` | none | Shows what your recogniser heard; when `finished`, listening stops and the sentence is sent. |
| `send` | `(impl Into<SharedString>, cx)` | none | Sends a message as if it had been typed. |
| `new_chat` | `(window, cx)` | none | Clears the chat and returns to the welcome. |
| `set_text` | `(impl Into<SharedString>, window, cx)` | none | Puts text in the field. |

### WritingAssistantEvent

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `Sent` | `SharedString` | none | A message was typed, picked or dictated and sent. |
| `Replied` | `SharedString` | none | A reply finished streaming in. |
| `NewChat` | none | none | The chat was cleared. |
| `Listening` | `bool` | none | The mic started or stopped; start your own recogniser here. |

[`WritingAssistantCard`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/writing_assistant_card.rs

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Enter` | Sends what is in the field, or asks for a rewrite in tone rewrite |
| `Shift+Enter` | Breaks the line; the field gets taller up to four lines, then scrolls |
| `Tab` | Visits each chip, then the field, the mic button, Send and New chat |

## Accessibility

- The mic is a button whose name says what pressing it does: "Dictate", or
  "Stop dictating" while it listens
- Send and New chat are icon buttons with tooltips that name them
- Everything can be done from the keyboard; dictation is optional

## Motion

- A faint coloured glow drifts behind the welcome line and quietens once
  the chat begins
- While the mic listens it shows calm bars and a ring that breathes
  outwards, and the words appear in the field as they are heard
- After a message, the "Writing…" line holds the place and the reply then
  arrives one word at a time

## Responsive behavior

- The card fills its container up to 380 pixels wide, with the field, the
  mic and Send along its bottom edge
- Colors come from the active theme, so light and dark themes work without
  extra setup

## Overview

Tone rewrite turns the same card into a rewriter for selected text. The
field holds the text, and above it sit a model switch, a length switch and
a two-axis tone pad, casual to formal across and direct to warm up the
side. Rewrite sends the request; the result streams in like a reply, and
Use this carries it back into the field for another pass.

## Usage with your data

Turn tone rewrite on with the models to offer, set where the pad and the
length start, and answer requests with `rewrite_with`. Load the selection
into the field with `set_text`, and read the current request at any time
with `tone_request`.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::writing_assistant_card::{
    RewriteLength, Tone, ToneRequest, WritingAssistantCard, WritingAssistantEvent, tone_words,
};

fn my_rewrite(request: &ToneRequest) -> String {
    format!(
        "[{} / {} / {}] {}",
        request.model,
        request.length.words(),
        tone_words(request.tone),
        request.text
    )
}

struct Rewriter {
    card: Entity<WritingAssistantCard>,
    _done: Subscription,
}

impl Rewriter {
    fn new(selection: SharedString, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let card = cx.new(|cx| {
            let mut card = WritingAssistantCard::new(window, cx)
                .name("Tone")
                .greeting("Pick a voice, then rewrite.")
                .tone_rewrite(["Fast", "Thorough"], window, cx)
                .tone(Tone::new(0.25, 0.5))
                .length(RewriteLength::Shorter)
                .rewrite_with(my_rewrite);
            card.set_text(selection, window, cx);
            card
        });
        let done = cx.subscribe(&card, |_this: &mut Self, _, event, _cx| {
            if let WritingAssistantEvent::Replied(text) = event {
                println!("replace the selection with: {text}");
            }
        });
        Self { card, _done: done }
    }
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `tone_rewrite` | `(impl IntoIterator<Item = impl Into<SharedString>>, window, cx)` | off | Turns tone rewrite on with these models in the switch; an empty list becomes "Default". |
| `rewrite_with` | `Fn(&ToneRequest) -> String` | a sample rewriter | Your rewrite for a request; call it after `tone_rewrite`. |
| `tone` | `Tone` | `Tone::default()`, neutral | Where the pad's handle starts. |
| `length` | `RewriteLength` | `Same` | The length the first rewrite asks for: `Shorter`, `Same` or `Longer`. |
| `tone_request` | `fn(&self, &App) -> Option<ToneRequest>` | none | The request for what is in the field, while tone rewrite is on. |
| `Tone::new` | `(formality: f32, warmth: f32)` | none | A point on the pad, each axis from -1 to 1: casual to formal, direct to warm. |
| `ToneRequest` | `{ text, model, length, tone }` | none | What a rewrite is asked for. |
| `tone_words` | `fn(Tone) -> String` | none | The tone in words: "neutral", "slightly casual", "formal and warm". |
| `request_words` | `fn(&ToneRequest) -> String` | none | The line that stands for a request in the chat. |
| `tone_step` / `tone_at` | helpers | none | Where a key or a point on the pad moves the tone. |

On the pad, the arrow keys move the handle a quarter of the way, `Shift`
with an arrow a tenth, and `Home` returns it to the centre. A screen
reader hears the pad as a slider that reads its tone in words. The result
offers Use this, which puts it back into the field for another round.
