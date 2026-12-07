# Voice session

A live spoken conversation between a person and an assistant, or several
speakers. Each speaker has a row of level bars that rise with their voice
and settle back to dots in silence, and the transcript writes itself a word
at a time as speech arrives. When someone talks over the other speaker, the
session shows it: a notice, their row marked as talking over, and the other
turn cut where it stopped. Mute and End sit at the foot.

## When to use

- A live call with an assistant: a support line, a phone agent or a voice
  mode inside your app
- Showing who is talking, and what is being said, word by word
- Calls where it matters that someone interrupted, so the cut-off turn and
  the interruption stay visible

## When not to use

- A text conversation: use the streamed answer for the reply and the prompt
  composer for the input
- Tuning how fast the assistant answers: the voice call monitor measures
  the pause before each reply and where its time went

## Installation

The session lives in the `isonomic-ui-extra` crate, next to the kit.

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

`VoiceSession` is an element built on every render. Add yourself as the
first speaker, then the others, and the turns so far, oldest first. A turn
points at its speaker by position.

```rust
use std::time::Duration;

use isonomic_ui::*;
use isonomic_ui_extra::voice_session::{VoiceSession, VoiceSpeaker, VoiceTurn};

fn pharmacy_call() -> impl IntoElement {
    VoiceSession::new("pharmacy", "Prescription refill")
        .subtitle("Talking with the pharmacy line")
        .speaker(VoiceSpeaker::new("You"))
        .speaker(
            VoiceSpeaker::new("Pharmacy")
                .levels([0.2, 0.5, 0.7, 0.6, 0.4, 0.3])
                .speaking(true),
        )
        .turn(VoiceTurn::new(0, "Is my refill ready to collect?"))
        .turn(VoiceTurn::new(1, "Yes, it is waiting at the front counter for you.").arrived(6))
        .elapsed(Duration::from_secs(48))
}
```

## Examples

### A turn while it is spoken

Keep the levels and the number of words heard so far in your view, and
rebuild the session as they change. `arrived` shows only the first words of
a turn; leave it off once the turn is final.

```rust
use std::time::Duration;

use isonomic_ui::*;
use isonomic_ui_extra::voice_session::{VoiceSession, VoiceSpeaker, VoiceStatus, VoiceTurn};

struct Call {
    agent_levels: Vec<f32>,
    words_heard: usize,
    seconds: u64,
    muted: bool,
}

impl Render for Call {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let me = cx.entity().downgrade();
        let reply = "Your new card ships today and should arrive by Thursday.";
        VoiceSession::new("card-call", "Lost card")
            .speaker(VoiceSpeaker::new("You"))
            .speaker(
                VoiceSpeaker::new("Assistant")
                    .levels(self.agent_levels.clone())
                    .speaking(true),
            )
            .turn(VoiceTurn::new(0, "I lost my card yesterday."))
            .turn(VoiceTurn::new(1, reply).arrived(self.words_heard))
            .status(VoiceStatus::Live)
            .elapsed(Duration::from_secs(self.seconds))
            .muted(self.muted)
            .on_mute(move |muted, _window, cx| {
                let _ = me.update(cx, |this, cx| {
                    this.muted = muted;
                    cx.notify();
                });
            })
            .on_end(|_window, _cx| println!("hang up"))
    }
}
```

### Cut off by the person

When the person talks over the assistant, mark the assistant's turn with
`cut` where its words stopped, start the person's new turn, and set
`interrupted(true)` while they are still talking over.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::voice_session::{VoiceSession, VoiceSpeaker, VoiceTurn};

fn barge_in() -> impl IntoElement {
    VoiceSession::new("barge", "Delivery change")
        .speaker(VoiceSpeaker::new("You").levels([0.4, 0.8, 0.9, 0.7]))
        .speaker(VoiceSpeaker::new("Courier desk"))
        .turn(
            VoiceTurn::new(
                1,
                "Your parcel is booked for Monday morning between eight and",
            )
            .arrived(7)
            .cut(),
        )
        .turn(VoiceTurn::new(0, "Can it come on Tuesday instead").arrived(4))
        .interrupted(true)
}
```

### Your microphone as the first speaker

Hand the session a `SpeechState` with `listen`: while it captures, your bars
show its waveform and what it has recognised so far appears as your turn.

```rust
use isonomic_ui::component::speech::SpeechState;
use isonomic_ui::*;
use isonomic_ui_extra::voice_session::{VoiceSession, VoiceSpeaker};

struct Dictation {
    speech: Entity<SpeechState>,
}

impl Dictation {
    fn new(cx: &mut Context<Self>) -> Self {
        let speech = cx.new(|cx| SpeechState::new(cx));
        Self { speech }
    }
}

impl Render for Dictation {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        VoiceSession::new("dictation", "Voice notes")
            .speaker(VoiceSpeaker::new("You"))
            .speaker(VoiceSpeaker::new("Notes assistant"))
            .listen(&self.speech)
    }
}
```

## API reference

### VoiceSession

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `VoiceSession::new` | `(impl Into<ElementId>, impl Into<SharedString>)` | none | Id and title. |
| `subtitle` | `impl Into<SharedString>` | none | What the call is about, under the title. |
| `speaker` | `VoiceSpeaker` | none | Adds a speaker; the first one is you. |
| `turn` / `turns` | `VoiceTurn` / `impl IntoIterator<Item = VoiceTurn>` | none | Turns of the conversation, oldest first. |
| `listen` | `&Entity<SpeechState>` | none | Takes your meter and live words from a speech input. |
| `status` | `VoiceStatus` | `Live` | `Connecting`, `Live` or `Ended`. |
| `elapsed` | `Duration` | none | How long the call has run, shown in the foot. |
| `muted` / `on_mute` | `bool` / `Fn(bool, &mut Window, &mut App)` | `false` | Whether your microphone is muted, and the callback with the new state. |
| `interrupted` | `bool` | `false` | You are talking over another speaker. |
| `on_end` | `Fn(&mut Window, &mut App)` | none | Runs when End is pressed. |
| `Styled` | GPUI style methods | none | Size and place the session like any element. |

### VoiceSpeaker and VoiceTurn

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `VoiceSpeaker::new` | `impl Into<SharedString>` | none | A speaker, silent until given levels. |
| `VoiceSpeaker::levels` | `impl IntoIterator<Item = f32>` | none | Recent loudness from 0 to 1, oldest first. |
| `VoiceSpeaker::speaking` | `bool` | `false` | Whether they are talking now. |
| `VoiceSpeaker::color` | `impl Into<Hsla>` | ink for you, data colours for others | The colour of their bars. |
| `VoiceTurn::new` | `(usize, impl Into<SharedString>)` | none | What the speaker at that position said. |
| `VoiceTurn::arrived` | `usize` | all words | How many words have arrived so far. |
| `VoiceTurn::cut` | none | not cut | The turn was cut off where its words stop. |

Source: [`VoiceSession`].

[`VoiceSession`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/voice_session.rs

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Tab` | Moves to Mute and End. |
| `Enter` / `Space` | Presses the focused button. |

## Accessibility

- The session is a labelled region that sums up the call, and its status
  is a live status
- Each speaker's row reads their name and whether they are speaking, muted
  or talking over
- The transcript is a log; each turn reads its speaker and the words so far,
  and says when it was cut off
- Mute and End are ordinary buttons with text labels

## Motion

- Level bars rise and fall with each speaker's voice and fall back to dots
  in silence
- Each new word of a turn fades in as it arrives
- With reduced motion requested, words appear without the fade

## Responsive behavior

- The transcript scrolls inside the session, so the card keeps its height
  as the call goes on
- Colours come from the active theme, so light and dark follow the
  application

## Related

- [Streamed answer](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/streamed_answer.rs):
  a written reply that streams in with its sources
- [Thinking indicator](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/thinking_indicator.rs):
  shows that an assistant is working
- [Prompt composer](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/prompt_composer.rs):
  the field where a person writes to an assistant
- [Voice call monitor](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/voice_call_monitor.rs):
  one call's turns and where each answer's time went

## Overview

The voice mode of a chat: level bars that follow whoever is talking, a
transcript filled in word by word, marks where someone talked over the
other, and controls to mute and end the call. The kit shows a live call fed
by the microphone and a support call caught mid-interruption.

## Usage with your data

Map your voice client's transcript onto turns. Lines still being heard pass
their word count to `arrived`, and lines the person talked over are `cut`.

```rust
use std::time::Duration;

use isonomic_ui::*;
use isonomic_ui_extra::voice_session::{VoiceSession, VoiceSpeaker, VoiceStatus, VoiceTurn};

struct Line {
    from_agent: bool,
    text: SharedString,
    heard: Option<usize>,
    talked_over: bool,
}

fn from_client(lines: &[Line], started: Duration, ended: bool) -> impl IntoElement {
    let turns = lines.iter().map(|line| {
        let turn = VoiceTurn::new(usize::from(line.from_agent), line.text.clone());
        let turn = match line.heard {
            Some(words) => turn.arrived(words),
            None => turn,
        };
        if line.talked_over { turn.cut() } else { turn }
    });
    VoiceSession::new("client-call", "Billing call")
        .speaker(VoiceSpeaker::new("You"))
        .speaker(VoiceSpeaker::new("Wren"))
        .turns(turns)
        .status(if ended {
            VoiceStatus::Ended
        } else {
            VoiceStatus::Live
        })
        .elapsed(started)
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `status` | `VoiceStatus` | `Live` | Where the call is; `Ended` once it is hung up. |
| `VoiceSpeaker::speaking` | `bool` | `false` | Who has the floor right now. |
| `VoiceSpeaker::levels` | `impl IntoIterator<Item = f32>` | silent | Loudness readings for their bars. |
| `VoiceTurn::arrived` | `usize` | all words | A live line fills in as the count grows. |
| `VoiceTurn::cut` | none | not cut | Marks a line someone talked over. |
| `elapsed` | `Duration` | none | The call timer. |
| `muted` / `on_mute` | `bool` / `Fn(bool, &mut Window, &mut App)` | `false` | Mute, with the callback the Mute button calls. |
| `on_end` | `Fn(&mut Window, &mut App)` | none | Called by the End button. |
