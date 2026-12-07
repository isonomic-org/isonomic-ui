# Booking assistant screen

An assistant that does the booking for the person: it talks the choice
through in a conversation, asks a question when it needs one, lets the
person pick a day and a time, and shows the booking for a last look before
anything is committed.

The screen is not one type. It is a layout you build in your own view from
`ChatThread`, `QuestionCard`, `PromptComposer`, `DueDatePicker`,
`TimeSlotPicker` and `ConfirmationCard`, all from the `isonomic-ui-extra`
crate.

## Installation

Add the kit and its extra components to your application.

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

Keep the composer and the question card as entities in your view and listen
to their events. The thread, the pickers and the confirmation card are
rebuilt from your own state on every render: a turn's `content` can hold
any element, so the question card goes straight into the assistant's turn.
A side column shows what has been decided so far; show or hide it with a
flag of your own.

```rust
use isonomic_ui::component::{ActiveTheme as _, h_flex, v_flex};
use isonomic_ui::*;
use isonomic_ui_extra::chat_thread::{ChatThread, Speaker, ThreadMessage};
use isonomic_ui_extra::confirmation_card::{
    ConfirmationCard, ConfirmationItem, ConfirmationStatus,
};
use isonomic_ui_extra::due_date_picker::{Day, DueDatePicker};
use isonomic_ui_extra::prompt_composer::{PromptComposer, PromptComposerEvent};
use isonomic_ui_extra::question_card::{
    Question, QuestionAnswer, QuestionCard, QuestionCardEvent, QuestionOption,
};
use isonomic_ui_extra::time_slot_picker::TimeSlotPicker;

const NOW: i64 = 1_800_000_000;

struct BookingScreen {
    today: Day,
    composer: Entity<PromptComposer>,
    question: Entity<QuestionCard>,
    room: SharedString,
    day: Option<Day>,
    start: Option<u32>,
    status: ConfirmationStatus,
    side_open: bool,
    _events: Vec<Subscription>,
}

impl BookingScreen {
    fn new(today: Day, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let composer = cx.new(|cx| PromptComposer::new("Reply to the assistant", window, cx));
        let size = Question::new("size", "How many people are coming?")
            .option(QuestionOption::new("small", "Up to four").summary("The quiet room"))
            .option(QuestionOption::new("large", "Five to ten").summary("The long table"));
        let question = cx.new(|cx| QuestionCard::new(window, cx).questions([size]));
        let events = vec![
            cx.subscribe(&composer, |_, _, event, _| {
                if let PromptComposerEvent::Submit { text, .. } = event {
                    println!("send to the assistant: {text}");
                }
            }),
            cx.subscribe(&question, |this, _, event, cx| {
                if let QuestionCardEvent::Answered {
                    answer: QuestionAnswer::Option(id),
                    ..
                } = event
                {
                    this.room = if id.as_ref() == "large" {
                        "Long table".into()
                    } else {
                        "Quiet room".into()
                    };
                    cx.notify();
                }
            }),
        ];
        Self {
            today,
            composer,
            question,
            room: "Not decided yet".into(),
            day: None,
            start: None,
            status: ConfirmationStatus::Review,
            side_open: true,
            _events: events,
        }
    }

    fn side(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let (pick_day, pick_time, confirm) = (cx.entity(), cx.entity(), cx.entity());
        let when = match self.day {
            Some(day) => day.words(),
            None => "Pick a day".to_string(),
        };
        v_flex()
            .w(px(340.))
            .gap_3()
            .p_4()
            .child(
                DueDatePicker::new("table-day", self.today)
                    .picked(self.day)
                    .earliest(self.today)
                    .on_pick(move |day, _, cx| {
                        pick_day.update(cx, |this, cx| {
                            this.day = Some(day);
                            cx.notify();
                        })
                    }),
            )
            .child(
                TimeSlotPicker::new("table-time", self.start)
                    .hours(18 * 60, 21 * 60, 30)
                    .length(90)
                    .twenty_four_hour()
                    .on_pick(move |start, _, cx| {
                        pick_time.update(cx, |this, cx| {
                            this.start = Some(start);
                            cx.notify();
                        })
                    }),
            )
            .child(
                ConfirmationCard::new("table-confirm", "Reserve a table")
                    .subtitle(when)
                    .items(vec![ConfirmationItem::new("room", self.room.clone(), 0.)])
                    .currency("\u{20ac}")
                    .status(self.status)
                    .on_confirm(move |_, cx| {
                        confirm.update(cx, |this, cx| {
                            this.status = ConfirmationStatus::Done;
                            cx.notify();
                        })
                    }),
            )
    }
}

impl Render for BookingScreen {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let line = cx.theme().border;
        let turns = vec![
            ThreadMessage::new(
                "ask",
                Speaker::Person,
                "A table for Friday evening?",
                NOW - 120,
            ),
            ThreadMessage::new("size", Speaker::Assistant, "Happy to.", NOW - 60)
                .content(self.question.clone()),
        ];
        let chat = v_flex()
            .flex_1()
            .min_w_0()
            .h_full()
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .child(ChatThread::new("booking", turns).bare().now(NOW, 0)),
            )
            .child(div().px_4().pb_4().child(self.composer.clone()));
        let side = self.side_open.then(|| {
            div()
                .id("booking-side")
                .h_full()
                .overflow_y_scroll()
                .border_l_1()
                .border_color(line)
                .child(self.side(cx))
        });
        h_flex().size_full().child(chat).children(side)
    }
}
```

## Props

The screen's pieces and the calls that wire them:

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `ChatThread::new` | `(id, Vec<ThreadMessage>)` | none | The conversation, turn by turn. |
| `ThreadMessage::content` | `impl IntoElement` | the text | Any element in place of the plain text, such as a question card. |
| `ChatThread::assistant_name` / `person_name` | `impl Into<SharedString>` | none | The names shown on each side. |
| `ChatThread::now` | `(i64, i32)` | none | The present moment and the reader's UTC offset in minutes, for message times. |
| `ChatThread::twenty_four_hour` | `bool` | `false` | Writes message times on a 24-hour clock. |
| `QuestionCard::questions` | `impl IntoIterator<Item = Question>` | none | The questions the assistant is waiting on. |
| `QuestionCardEvent::Answered` | `{ question, answer }` | | A question was answered; read the choice from `answer`. |
| `PromptComposer::new` | `(placeholder, &mut Window, &mut Context)` | none | The reply field under the conversation. |
| `PromptComposerEvent::Submit` / `Stop` | `{ text, attachments }` / none | | A reply to send, or Stop while the assistant is answering. |
| `PromptComposer::set_busy` | `bool` | `false` | Turns Send into Stop while an answer runs; the field still takes the next message. |
| `DueDatePicker::new` | `(id, today: Day)` | none | The day picker, with `picked`, `earliest`, `latest`, `weekends` and `on_pick`. |
| `TimeSlotPicker::new` | `(id, Option<u32>)` | none | The time picker; times are minutes after midnight. Set the range with `hours` and taken times with `booked`. |
| `ConfirmationCard::new` | `(id, title)` | none | The booking to confirm, with `items`, `fee`, `warning` and `status`. |
| `ConfirmationCard::on_confirm` / `on_undo` | `Fn(&mut Window, &mut App)` | none | Commits the booking, or takes it back while the undo window is open. |

A row of the side column with no value yet reads as not decided. The data
behind a screen like this usually takes a shape such as:

```rust
use isonomic_ui::component::IconName;
use isonomic_ui::*;
use isonomic_ui_extra::chat_thread::Speaker;

struct BookingTurn {
    id: SharedString,
    speaker: Speaker,
    text: SharedString,
    at: i64,
}

struct SummaryRow {
    id: SharedString,
    label: SharedString,
    value: Option<SharedString>,
    icon: Option<IconName>,
}

struct BookingData {
    title: SharedString,
    person: SharedString,
    turns: Vec<BookingTurn>,
    summary: Vec<SummaryRow>,
    estimate: Option<SharedString>,
}
```

The screen fills whatever box you give it, so give its parent a height. The
side column has a fixed width; drop it from your layout when the window is
narrow.

Sources: [`chat_thread.rs`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/chat_thread.rs),
[`question_card.rs`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/question_card.rs),
[`prompt_composer.rs`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/prompt_composer.rs),
[`due_date_picker.rs`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/due_date_picker.rs),
[`time_slot_picker.rs`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/time_slot_picker.rs),
[`confirmation_card.rs`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/confirmation_card.rs)
