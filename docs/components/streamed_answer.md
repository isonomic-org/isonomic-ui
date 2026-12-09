# Streamed answer

An assistant's reply together with the sources it relied on. The question
sits on top, a row of source cards follows, and the answer streams in word
by word underneath. Numbered citations in the text become small chips that
preview their sources, and once the reply is complete, follow-up questions
and actions to copy, regenerate and rate it appear below. In a chat thread
it can take its answer as Markdown, drawn by the text view, and leave out
the question.

## When to use

- Replies from an assistant that looked things up in your documents, on the
  web or in connected tools, and should show what backs each statement
- Research, support or help-centre products where readers want to check a
  source before acting on the answer

## When not to use

- Light chat with no sources behind it: a plain bubble is simpler
- Long documents or code in the short markup: the layout suits a handful
  of paragraphs and bullet points; turn on `markdown` for headings, tables
  and code blocks

## Usage

The answer is an entity. Build it with the question, its sources and the
text, then call `start` to stream it in. Citations count sources from 1.

```rust
use isonomic_ui::component::IconName;
use isonomic_ui::*;
use isonomic_ui_extra::streamed_answer::{AnswerSource, StreamedAnswer};

const REPLY: &str = "Refunds go back to the original card within five working days [1].\n\n\
- Store credit is instant [2]\n\
- Gift cards cannot be refunded [1,2]";

fn refund_answer(cx: &mut App) -> Entity<StreamedAnswer> {
    cx.new(|cx| {
        let mut answer = StreamedAnswer::new("How long does a refund take?", cx)
            .source(
                AnswerSource::new("Refund policy, section 4", "Policy")
                    .domain("help.example")
                    .icon(IconName::FileText)
                    .snippet("Card refunds are processed within five working days."),
            )
            .source(AnswerSource::new("Store credit FAQ", "FAQ").domain("help.example"))
            .answer(REPLY)
            .follow_up("Can I change my refund to store credit?");
        answer.start(cx);
        answer
    })
}
```

## API reference

### StreamedAnswer

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `StreamedAnswer::new` | `(impl Into<SharedString>, &mut Context<Self>)` | none | The question, shown as the title above the sources. |
| `source` | `AnswerSource` | none | Adds a source; citations count them from 1. |
| `answer` | `impl Into<SharedString>` | empty | The text, in short markup: an empty line starts a paragraph, a leading "- " a bullet, `**bold**` is bold, and `[1]` or `[1,3]` cite sources. |
| `streaming` | `bool` | `false` | More text is still on its way, so the cursor keeps going once it has caught up. |
| `animate` | `bool` | `true` | Streams the text in; with `false` the whole text appears immediately. |
| `speed` | `f32` | `38.` | Words per second while streaming in. |
| `follow_up` | `impl Into<SharedString>` | none | A related question offered under the finished answer. |
| `feedback_reasons` | `impl IntoIterator<Item = impl Into<SharedString>>` | four, from "Not accurate" to "Out of date" | The choices a reader can give with a thumbs down. |
| `framed` | `bool` | `false` | Puts the answer on a card of its own; without it, it takes on the surface it sits on. |
| `markdown` | `bool` | `false` | Takes the answer as Markdown and draws it with the text view (headings, lists, tables, code blocks, links). Pushed text fades in as it arrives rather than word by word, with no writing cursor, and only the new tail is handed on, so the text view re-reads the last block. Until text arrives the header reads the sources or thinks. Citations stay as written, and Copy copies the Markdown. |
| `show_question` | `bool` | `true` | `false` draws no question above the answer, as in a chat thread where the question is the message just above. |
| `reasoning` / `reasoning_took` | `impl Into<SharedString>` / `Duration` | none | The thinking behind the answer, and how long it took. |
| `start` | `&mut Context<Self>` | none | Streams the answer in from the top. |
| `set_answer` / `push_text` | text, `&mut Context<Self>` | none | Replace the text, or add the next tokens to its end. Text that carries on keeps streaming; a different text starts over. |
| `set_streaming` / `set_reasoning` | `bool` / text, `&mut Context<Self>` | none | Update the answer while it streams. |

### AnswerSource

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `AnswerSource::new` | `(impl Into<SharedString>, impl Into<SharedString>)` | none | The full title and the short name shown on citation chips. |
| `domain` | `impl Into<SharedString>` | none | Where it lives, in the preview. |
| `icon` | `IconName` | first letter | A mark for the source card. |
| `snippet` | `impl Into<SharedString>` | none | A quoted line in the preview. |

### StreamedAnswerEvent

| Variant | Carries | Description |
| --- | --- | --- |
| `FollowUp` | `SharedString` | A follow-up question was picked. |
| `Regenerate` | none | Give a new text with `set_answer`, or call `start` to stream the same one again. |
| `Stop` | none | Stop was pressed while it was writing; cancel your request here. |
| `Feedback` | `up: bool`, `reason: Option<SharedString>` | The rating, and the reason picked when it was negative. |
| `Copied` | `String` | The answer as plain text, followed by a numbered source list. |
| `OpenSource` | `usize` | A source card was pressed; counted from 0. |

Source: [`StreamedAnswer`].

[`StreamedAnswer`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/streamed_answer.rs

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Tab` | Visits each source card, citation chip, follow-up and action in turn. |
| `Enter` / `Space` | Presses the focused card, chip, follow-up or action, including the reasoning toggle. |

## Accessibility

- Source cards, follow-ups and actions are buttons with text labels
- Citation chips are named after the sources they point to
- The reasoning toggle opens and closes from the keyboard like any button

## Motion

- While sources are read, the header says how many, such as "Reading 4
  sources"
- Words appear one after another at the chosen speed, with a pulsing mark
  where the text grows
- Pointing at a chip highlights the cards it cites, and pointing at a card
  highlights the chips that cite it
- With `animate(false)` the answer appears at once

## Responsive behavior

- The answer fills its container up to 640 pixels wide
- The row shows three source cards at most; any others fold into a "+N"
  tile that opens them all
- Colours come from the active theme, so light and dark follow the
  application

## Related

- [Thinking indicator](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/thinking_indicator.rs):
  shows that an assistant is working before the first words arrive
- [Prompt composer](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/prompt_composer.rs):
  the field where a person writes to an assistant
- [Comment thread](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/comment_thread.rs):
  a comment with its replies
- [Sourced answer](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/sourced_answer.rs):
  an answer whose sentences link to the passages behind them

## Guides

A chat screen built from the kit usually combines a composer, an indicator
while the assistant thinks, a streamed answer with its sources and the
actions under it. To keep the page from jumping while a reply streams, give
the answer a stable container, feed it tokens with `push_text` rather than
rebuilding it, and let its actions appear in place once it is done.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::streamed_answer::StreamedAnswer;

fn on_tokens(answer: &Entity<StreamedAnswer>, chunk: &str, finished: bool, cx: &mut App) {
    answer.update(cx, |answer, cx| {
        answer.push_text(chunk, cx);
        if finished {
            answer.set_streaming(false, cx);
        }
    });
}
```

## Overview

An assistant turn that streams in token by token, with its reasoning
folded under a toggle and its citations as chips, plus copy and retry
actions. The kit shows a sourced answer, one that thinks first, and one
that is already settled when it appears.

## Usage with your data

Start the answer as soon as the request goes out with `streaming(true)`,
append the text as it arrives and switch streaming off when the model
finishes. A stopped answer offers to try again through `Regenerate`.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::streamed_answer::{StreamedAnswer, StreamedAnswerEvent};

struct Turn {
    answer: Entity<StreamedAnswer>,
    _events: Subscription,
}

impl Turn {
    fn new(question: SharedString, cx: &mut Context<Self>) -> Self {
        let answer = cx.new(|cx| {
            let mut answer = StreamedAnswer::new(question, cx)
                .streaming(true)
                .reasoning("Checking the order history first.");
            answer.start(cx);
            answer
        });
        let _events = cx.subscribe(&answer, |_this, answer, event, cx| match event {
            StreamedAnswerEvent::Regenerate => answer.update(cx, |answer, cx| answer.start(cx)),
            StreamedAnswerEvent::Copied(text) => println!("copied {} characters", text.len()),
            StreamedAnswerEvent::Stop => println!("cancel the request"),
            _ => {}
        });
        Self { answer, _events }
    }
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `push_text` | `(&str, &mut Context<Self>)` | none | Adds the next piece of streamed text. |
| `set_streaming` | `(bool, &mut Context<Self>)` | none | `false` once the model has finished. |
| `reasoning` | `impl Into<SharedString>` | none | Streams in first under a "Thinking" toggle, then folds away once the answer starts. |
| `reasoning_took` | `Duration` | measured | How long the thinking took, for the toggle's label. |
| `set_reasoning` | `(impl Into<SharedString>, &mut Context<Self>)` | none | Replaces the reasoning; new words stream in after the ones shown. |
| `StreamedAnswerEvent::Copied` | `String` | none | Sent after the answer was copied to the clipboard. |
| `StreamedAnswerEvent::Regenerate` | none | none | Retry or regenerate was pressed. |
