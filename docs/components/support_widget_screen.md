# Support widget screen

A help panel that floats over a website or an app: a launcher button with a
count of unread replies, a greeting with suggested questions, a
conversation with an assistant, a handover to a person when the assistant
cannot help, and a star rating once the chat is over.

The screen is not one type. It is a layout you build in your own view from
`ChatThread`, `PromptSuggestions`, `PromptComposer`, `IdentityAvatar`,
`IdentityStack`, `StatusBadge` and `ScoreRating`, all from the
`isonomic-ui-extra` crate, inside a panel you place over your page.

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

Keep the composer as an entity and listen for its `Submit` event; build
everything else from your own chat state on each render. Suggested
questions show while the chat is new, a handover note joins the thread when
a person takes over, and the rating replaces the composer once the chat has
ended. The host page stays usable while the panel is open.

```rust
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::component::{
    ActiveTheme as _, IconName, Sizable as _, StyledExt as _, h_flex, v_flex,
};
use isonomic_ui::prelude::FluentBuilder as _;
use isonomic_ui::*;
use isonomic_ui_extra::chat_thread::{ChatThread, Density, Speaker, ThreadMessage};
use isonomic_ui_extra::common::Tone;
use isonomic_ui_extra::identity_avatar::{Identity, IdentityAvatar, IdentityStack, Presence};
use isonomic_ui_extra::prompt_composer::{PromptComposer, PromptComposerEvent};
use isonomic_ui_extra::prompt_suggestions::{PromptSuggestions, Suggestion};
use isonomic_ui_extra::score_rating::ScoreRating;
use isonomic_ui_extra::status_badge::StatusBadge;

struct Turn {
    id: SharedString,
    speaker: Speaker,
    author: Option<SharedString>,
    text: SharedString,
    at: i64,
}

struct SupportWidget {
    open: bool,
    unread: u32,
    turns: Vec<Turn>,
    human: Option<SharedString>,
    ended: bool,
    stars: f32,
    now: i64,
    composer: Entity<PromptComposer>,
    _send: Subscription,
}

impl SupportWidget {
    fn new(now: i64, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let composer = cx.new(|cx| PromptComposer::new("Ask a question…", window, cx));
        composer.update(cx, |composer, cx| composer.set_dictation(false, cx));
        let _send = cx.subscribe(&composer, |this, _, event, cx| {
            if let PromptComposerEvent::Submit { text, .. } = event {
                this.send(text.clone(), cx);
            }
        });
        Self {
            open: false,
            unread: 1,
            turns: Vec::new(),
            human: None,
            ended: false,
            stars: 0.,
            now,
            composer,
            _send,
        }
    }

    fn send(&mut self, text: SharedString, cx: &mut Context<Self>) {
        let id = SharedString::from(format!("turn-{}", self.turns.len()));
        self.turns.push(Turn {
            id,
            speaker: Speaker::Person,
            author: None,
            text,
            at: self.now,
        });
        cx.notify();
    }

    fn header(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let quiet = cx.theme().muted_foreground;
        let view = cx.entity();
        let who = match &self.human {
            Some(name) => IdentityAvatar::new("support-who", Identity::person(name.clone()))
                .size(32.)
                .into_any_element(),
            None => IdentityStack::new(
                "support-team",
                vec![
                    Identity::agent("Help assistant").presence(Presence::Online),
                    Identity::person("Support team").presence(Presence::Online),
                ],
            )
            .size(28.)
            .into_any_element(),
        };
        h_flex()
            .gap_3()
            .px_4()
            .py_3()
            .border_b_1()
            .border_color(cx.theme().border)
            .child(who)
            .child(
                v_flex()
                    .flex_1()
                    .child(div().text_sm().font_medium().child("Help"))
                    .child(
                        div()
                            .text_xs()
                            .text_color(quiet)
                            .child("Replies in a few minutes"),
                    ),
            )
            .child(
                Button::new("support-minimise")
                    .ghost()
                    .xsmall()
                    .icon(IconName::Minus)
                    .tooltip("Minimise")
                    .on_click(move |_, _, cx| {
                        view.update(cx, |this, cx| {
                            this.open = false;
                            cx.notify();
                        })
                    }),
            )
    }

    fn body(&self, cx: &mut Context<Self>) -> AnyElement {
        if self.turns.is_empty() {
            let view = cx.entity();
            return PromptSuggestions::new(
                "support-starters",
                vec![
                    Suggestion::new("order", "Where is my order?").hint("Tracking and delivery"),
                    Suggestion::new("refund", "I want a refund").hint("Within 30 days"),
                ],
            )
            .columns(1)
            .on_select(move |_, text, _, cx| {
                let text = text.clone();
                view.update(cx, |this, cx| this.send(text, cx))
            })
            .into_any_element();
        }
        let mut messages: Vec<ThreadMessage> = self
            .turns
            .iter()
            .map(|turn| {
                let message =
                    ThreadMessage::new(turn.id.clone(), turn.speaker, turn.text.clone(), turn.at);
                match &turn.author {
                    Some(author) => message.author(author.clone()),
                    None => message,
                }
            })
            .collect();
        if let Some(name) = &self.human {
            let note = h_flex().gap_2().child(format!("{name} is joining")).child(
                StatusBadge::new("support-queue", "In line")
                    .tone(Tone::Info)
                    .live(true),
            );
            messages.push(
                ThreadMessage::new("handover", Speaker::Assistant, "Handing over", self.now)
                    .content(note),
            );
        }
        ChatThread::new("support-thread", messages)
            .bare()
            .density(Density::Dense)
            .now(self.now, 0)
            .into_any_element()
    }

    fn footer(&self, cx: &mut Context<Self>) -> AnyElement {
        if !self.ended {
            return self.composer.clone().into_any_element();
        }
        let view = cx.entity();
        v_flex()
            .items_center()
            .gap_2()
            .child("How did we do?")
            .child(
                ScoreRating::new("support-rating", self.stars)
                    .large()
                    .on_change(move |stars, _, cx| {
                        view.update(cx, |this, cx| {
                            this.stars = stars;
                            cx.notify();
                        })
                    }),
            )
            .into_any_element()
    }
}

impl Render for SupportWidget {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let launcher = h_flex()
            .gap_1()
            .child(
                Button::new("support-launcher")
                    .primary()
                    .rounded(px(999.))
                    .icon(IconName::Bot)
                    .accessibility_label("Open help")
                    .on_click(move |_, _, cx| {
                        view.update(cx, |this, cx| {
                            this.open = !this.open;
                            this.unread = 0;
                            cx.notify();
                        })
                    }),
            )
            .when(self.unread > 0 && !self.open, |this| {
                this.child(StatusBadge::new("support-unread", "Unread").count(self.unread, 9))
            });
        let panel = self.open.then(|| {
            v_flex()
                .w(px(360.))
                .h(px(600.))
                .overflow_hidden()
                .rounded(cx.theme().radius_lg)
                .border_1()
                .border_color(cx.theme().border)
                .bg(cx.theme().background)
                .shadow_lg()
                .child(self.header(cx))
                .child(div().flex_1().min_h_0().p_4().child(self.body(cx)))
                .child(div().p_3().child(self.footer(cx)))
        });
        v_flex()
            .absolute()
            .right_4()
            .bottom_4()
            .items_end()
            .gap_3()
            .children(panel)
            .child(launcher)
    }
}
```

Place the widget as the last child of your page's root with `relative()` on
the root, so it floats over the bottom right corner.

## Props

The screen's pieces and the calls that wire them:

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `ChatThread::new` | `(id, Vec<ThreadMessage>)` | none | The conversation, turn by turn. |
| `ThreadMessage::new` | `(id, Speaker, text, at: i64)` | none | One turn; `at` is seconds since the epoch, UTC. |
| `ThreadMessage::author` | `impl Into<SharedString>` | the side's name | The name on a turn, such as the person who took over. |
| `ThreadMessage::content` | `impl IntoElement` | the text | Any element in place of the text, such as an order card or the handover note. |
| `ChatThread::bare` / `density` | none / `Density` | framed / `Comfortable` | Drops the frame for use inside a panel; `Dense` drops avatars. |
| `ChatThread::now` | `(i64, i32)` | none | The present moment and the reader's UTC offset in minutes, for message times. |
| `PromptSuggestions::new` | `(id, Vec<Suggestion>)` | none | Quick replies while the chat is new; `on_select` gets the id and the text to send. |
| `PromptComposer::new` | `(placeholder, &mut Window, &mut Context)` | none | The message field; `Submit` carries the text. |
| `PromptComposer::set_busy` | `bool` | `false` | Shows Stop while the assistant is answering. |
| `IdentityAvatar::new` / `IdentityStack::new` | `(id, Identity)` / `(id, Vec<Identity>)` | none | Who is answering, in the header. |
| `StatusBadge::count` | `(u32, u32)` | none | The unread count on the launcher, capped at the second number. |
| `StatusBadge::live` | `bool` | `false` | A moving mark for a wait in line. |
| `ScoreRating::new` | `(id, f32)` | none | The end-of-chat rating; `on_change` gets the score. |

The data behind a widget like this usually takes a shape such as:

```rust
use isonomic_ui::*;
use isonomic_ui_extra::chat_thread::Speaker;

struct SupportPerson {
    name: SharedString,
    role: Option<SharedString>,
}

enum SupportMode {
    Assistant,
    Typing,
    Waiting { estimate: SharedString },
    Person,
}

struct SupportTurn {
    id: SharedString,
    speaker: Speaker,
    author: Option<SharedString>,
    text: SharedString,
    at: i64,
}

struct SupportChat {
    assistant: SupportPerson,
    person: Option<SupportPerson>,
    visitor: SharedString,
    turns: Vec<SupportTurn>,
    quick_replies: Vec<(SharedString, SharedString)>,
    mode: SupportMode,
    ask_rating: bool,
    unread: u32,
}
```
