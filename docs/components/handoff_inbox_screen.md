# Handoff inbox screen

The screen where people pick up conversations an assistant has passed to
them: a queue ordered by urgency and wait, the chosen conversation with
everything the assistant already did, a reply box, and the customer's
details with buttons to take over or send the conversation back.

## Overview

This is a full screen built from library parts rather than one component:
`MediaListRow` and `StatusBadge` for the queue, `ChatThread` for the
transcript, `PromptComposer` for replies, and `IdentityAvatar`,
`DescriptionList` and `Button` for the customer pane. Copy the layout and
replace the data with your own.

## Installation

The parts come from both crates; add them side by side.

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

Hold the queue, the chosen conversation and the reply box in one view.
Subscribe to the composer to receive the operator's replies, and connect
the buttons to your own take-over and hand-back calls.

```rust
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::component::description_list::DescriptionList;
use isonomic_ui::component::{Disableable as _, IconName, Sizable as _, h_flex, v_flex};
use isonomic_ui::*;
use isonomic_ui_extra::chat_thread::{ChatThread, Density, Speaker, ThreadMessage};
use isonomic_ui_extra::common::Tone;
use isonomic_ui_extra::media_list_row::{MediaListRow, RowMedia};
use isonomic_ui_extra::prompt_composer::{PromptComposer, PromptComposerEvent};
use isonomic_ui_extra::status_badge::StatusBadge;

struct Handover {
    customer: SharedString,
    reason: SharedString,
    waited_min: u32,
    urgent: bool,
    plan: SharedString,
    turns: Vec<(Speaker, SharedString, i64)>,
}

struct SupportDesk {
    queue: Vec<Handover>,
    open: usize,
    mine: bool,
    reply: Entity<PromptComposer>,
    _reply: Subscription,
}

impl SupportDesk {
    fn new(queue: Vec<Handover>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let reply = cx.new(|cx| PromptComposer::new("Write to the customer", window, cx));
        let watch = cx.subscribe(&reply, |this: &mut Self, _, event, cx| {
            if let PromptComposerEvent::Submit { text, .. } = event {
                let at = this.queue[this.open].turns.last().map_or(0, |turn| turn.2 + 60);
                this.queue[this.open]
                    .turns
                    .push((Speaker::Assistant, text.clone(), at));
                cx.notify();
            }
        });
        Self {
            queue,
            open: 0,
            mine: false,
            reply,
            _reply: watch,
        }
    }
}

impl Render for SupportDesk {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rows = self.queue.iter().enumerate().map(|(ix, item)| {
            let desk = cx.entity();
            let badge = if item.urgent {
                StatusBadge::new(("urgency", ix), "Urgent").tone(Tone::Danger)
            } else {
                StatusBadge::new(("urgency", ix), "Waiting").tone(Tone::Warning)
            };
            MediaListRow::new(("handover", ix), item.customer.clone())
                .media(RowMedia::Icon(IconName::User))
                .secondary(format!("{} · {} min", item.reason, item.waited_min))
                .trailing(badge)
                .picked(ix == self.open)
                .on_click(move |_, _, cx| {
                    desk.update(cx, |this, cx| {
                        this.open = ix;
                        this.mine = false;
                        cx.notify();
                    })
                })
        });
        let item = &self.queue[self.open];
        let turns = item
            .turns
            .iter()
            .enumerate()
            .map(|(ix, (who, text, at))| {
                ThreadMessage::new(format!("t{ix}"), *who, text.clone(), *at)
            })
            .collect();
        let take = cx.listener(|this, _, _, cx| {
            this.mine = true;
            cx.notify();
        });
        let give_back = cx.listener(|this, _, _, cx| {
            this.mine = false;
            cx.notify();
        });
        h_flex()
            .size_full()
            .child(v_flex().w(px(280.)).gap_1().p_2().children(rows))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .child(
                        ChatThread::new(("transcript", self.open), turns)
                            .bare()
                            .density(Density::Dense)
                            .person_name(item.customer.clone()),
                    )
                    .child(div().p_4().child(self.reply.clone())),
            )
            .child(
                v_flex()
                    .w(px(260.))
                    .gap_3()
                    .p_4()
                    .child(
                        DescriptionList::vertical()
                            .item("Plan", item.plan.clone(), 1)
                            .item("Waited", format!("{} min", item.waited_min), 1),
                    )
                    .child(
                        Button::new("take-over")
                            .primary()
                            .small()
                            .label("Take over")
                            .disabled(self.mine)
                            .on_click(take),
                    )
                    .child(
                        Button::new("hand-back")
                            .ghost()
                            .small()
                            .label("Send back to the assistant")
                            .on_click(give_back),
                    ),
            )
    }
}
```

## Props

The screen has no props of its own; these are the calls on its parts that
carry the screen's state.

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `MediaListRow::picked` | `bool` | `false` | Marks the conversation open in the transcript. |
| `MediaListRow::on_click` | `Fn(&ClickEvent, &mut Window, &mut App)` | none | A conversation was chosen, by pointer, `Enter` or `Space`. |
| `MediaListRow::secondary` / `trailing` | text / element | none | Why it was handed over and how long it has waited; the urgency badge. |
| `StatusBadge::tone` / `live` / `count` | `Tone` / `bool` / `(u32, u32)` | neutral | Urgency colors, a pulsing dot for what needs action now, and counts in the header. |
| `ChatThread::new` | `(id, Vec<ThreadMessage>)` | none | The transcript of the open conversation, with assistant and customer turns. |
| `ChatThread::footer` | `impl IntoElement` | none | A line under the turns, such as a note that the assistant has stepped back. |
| `ChatThread::now` / `twenty_four_hour` | `(i64, i32)` / `bool` | none | The present time and offset for day labels, and the clock style. |
| `PromptComposer::new` | `(placeholder, &mut Window, &mut Context<_>)` | none | The reply box; it emits `PromptComposerEvent::Submit` with the text and clears itself. |
| `Button::on_click` | `Fn(&ClickEvent, &mut Window, &mut App)` | none | Take over, hand back, or any action on the customer, such as a refund. |

Each queued conversation and its transcript come from your own records;
a shape like this one is enough to drive the screen:

```rust
use isonomic_ui::*;
use isonomic_ui_extra::chat_thread::Speaker;

/// Who holds the conversation now.
enum Holder {
    Assistant,
    Operator(SharedString),
    ReturnedToAssistant,
}

/// One conversation handed over by the assistant.
struct QueuedHandover {
    id: SharedString,
    customer: SharedString,
    /// The last thing the customer said.
    last_words: SharedString,
    /// Why the assistant passed it on.
    reason: SharedString,
    urgent: bool,
    /// Minutes the customer has waited for a person.
    waiting_min: u32,
    holder: Holder,
    /// Each turn: who spoke, what they said, and when (seconds since the epoch, UTC).
    turns: Vec<(Speaker, SharedString, i64)>,
}
```
