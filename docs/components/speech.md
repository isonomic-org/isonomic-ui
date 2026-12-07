# Speech

Voice dictation for text fields. A `SpeechState` entity owns one
listening session at a time: sound arrives through an `AudioInput`, a
`SpeechRecognizer` turns it into words, and the state holds the running
transcript and reports progress as `SpeechEvent`s. Two small elements sit
on top of it: `SpeechButton`, which begins and ends listening, and
`SpeechWaveform`, a live level meter.

Inserting the words is your job. Nothing is typed into a field behind your
back; listen for the final event and put its text wherever it should go.

Each half is swappable. By default the state listens on the default
microphone and recognizes with the speech engine that ships with macOS or
Windows. Bring a hosted or on-device engine by implementing
`SpeechRecognizer`, and a different sound source by implementing
`AudioInput`.

## Enable the feature

Microphone capture and the operating system's engine are compiled only
with the `speech` feature:

```toml
[dependencies]
isonomic-ui = { git = "https://github.com/isonomic-org/isonomic-ui-kit", features = ["speech"] }
```

```sh
cargo add isonomic-ui --git https://github.com/isonomic-org/isonomic-ui-kit --features speech
```

That feature pulls in an audio capture crate, which on Linux links against
ALSA: install its headers first (`libasound2-dev` on Debian-based
systems).

When the feature is off, or in a browser build, the types still compile,
yet neither a microphone nor a built-in engine exists. Dictation then
works only if your application supplies both pieces.

## Import

```rust
use isonomic_ui::component::speech::{
    SpeechButton, SpeechEvent, SpeechState, SpeechStatus, SpeechWaveform,
};
```

## Usage

### Dictating into a field

Make the speech state alongside the input state, subscribe once, and place
the button (plus a waveform while listening) in the field's suffix:

```rust
use isonomic_ui::component::input::{Input, InputState};
use isonomic_ui::component::notification::Notification;
use isonomic_ui::component::speech::{SpeechButton, SpeechEvent, SpeechState, SpeechWaveform};
use isonomic_ui::component::{Sizable as _, WindowExt as _, h_flex};
use isonomic_ui::prelude::FluentBuilder as _;
use isonomic_ui::*;

struct Composer {
    message: Entity<InputState>,
    speech: Entity<SpeechState>,
    _subscriptions: Vec<Subscription>,
}

impl Composer {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let message = cx.new(|cx| InputState::new(window, cx));
        let speech = cx.new(SpeechState::new);
        let field = message.clone();
        let heard = cx.subscribe_in(
            &speech,
            window,
            move |_, _, event, window, cx| match event {
                SpeechEvent::Final(text) if !text.is_empty() => {
                    field.update(cx, |field, cx| field.insert(text.clone(), window, cx));
                }
                SpeechEvent::Error(error) => {
                    window.push_notification(Notification::error(error.to_string()), cx);
                }
                _ => {}
            },
        );
        Self {
            message,
            speech,
            _subscriptions: vec![heard],
        }
    }
}

impl Render for Composer {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let listening = self.speech.read(cx).status().is_capturing();
        Input::new(&self.message).suffix(
            h_flex()
                .gap_2()
                .when(listening, |row| {
                    row.child(SpeechWaveform::new(&self.speech).w(px(40.)).xsmall())
                })
                .child(SpeechButton::new(&self.speech).xsmall()),
        )
    }
}
```

As above, keep the returned subscription alive in the view holding the input.

For a waveform that runs the full width of a row, for instance beneath a
message box, `.liquid()` paints the level as rippling water instead of
bars. Speech disturbs the centre and ripples spread sideways; quiet lets it
go still, and reduced motion freezes one gentle ripple. Bars suit the
compact meter next to the button better, since ripples need distance.

```rust
use isonomic_ui::component::Sizable as _;
use isonomic_ui::component::speech::{SpeechState, SpeechWaveform};
use isonomic_ui::component::v_flex;
use isonomic_ui::prelude::FluentBuilder as _;
use isonomic_ui::*;

fn under_composer(speech: &Entity<SpeechState>, field: AnyElement, cx: &App) -> impl IntoElement {
    let listening = speech.read(cx).status().is_capturing();
    v_flex().child(field).when(listening, |column| {
        column.child(SpeechWaveform::new(speech).liquid().w_full().large())
    })
}
```

### Events

| Event | Meaning |
| --- | --- |
| `Started` | Listening has begun. |
| `Partial(text)` | New words were heard; the text is the whole transcript so far. |
| `Final(text)` | Listening finished cleanly. Expect an empty string if nothing was said. |
| `Cancelled` | Listening was abandoned and nothing is kept. |
| `Error(error)` | Something broke and listening stopped. |

Both `Partial` and `Final` hold everything heard in the session, settled
phrases plus the engine's latest guess, so each one supersedes the last.
Show partial text as a preview; insert only the final text. While
rendering, `transcript()` returns that same string:

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::speech::SpeechState;
use isonomic_ui::component::v_flex;
use isonomic_ui::prelude::FluentBuilder as _;
use isonomic_ui::*;

fn live_preview(speech: &Entity<SpeechState>, cx: &App) -> impl IntoElement {
    let speech = speech.read(cx);
    v_flex().when(speech.status().is_active(), |column| {
        column.child(
            div()
                .text_sm()
                .text_color(cx.theme().muted_foreground)
                .child(speech.transcript()),
        )
    })
}
```

### Controlling the session

The button flips listening on and off. Shortcuts, menu actions or your own
controls can drive the state directly:

```rust
use isonomic_ui::component::speech::SpeechState;
use isonomic_ui::*;

fn begin(speech: &Entity<SpeechState>, cx: &mut App) {
    // Ignored while a session is already running.
    speech.update(cx, |speech, cx| speech.start(cx));
}

fn done(speech: &Entity<SpeechState>, cx: &mut App) {
    // Emits `Final` once the recognizer has answered.
    speech.update(cx, |speech, cx| speech.stop(cx));
}

fn discard(speech: &Entity<SpeechState>, cx: &mut App) {
    // Emits `Cancelled` straight away.
    speech.update(cx, |speech, cx| speech.cancel(cx));
}

fn flip(speech: &Entity<SpeechState>, cx: &mut App) {
    // Starts when idle, stops otherwise.
    speech.update(cx, |speech, cx| speech.toggle(cx));
}
```

`status()` reports the phase:

| `SpeechStatus` | Meaning |
| --- | --- |
| `Idle` | Not listening. |
| `Connecting` | Recording already, while the engine gets ready. |
| `Recording` | Recording and recognizing. |
| `Stopping` | The microphone is off; the last words are still being worked out. |

`is_active()` is true in every phase but `Idle`, and `is_capturing()` only
in `Connecting` and `Recording`. During `Stopping` the button spins and
cannot be pressed. Should the engine take too long, the state gives up
after the stop timeout (three seconds by default) and finishes with
whatever it already has:

```rust
use std::time::Duration;

use isonomic_ui::component::speech::SpeechState;
use isonomic_ui::*;

fn patient(cx: &mut App) -> Entity<SpeechState> {
    cx.new(|cx| SpeechState::new(cx).stop_timeout(Duration::from_secs(6)))
}
```

### Button states

The button is a borderless icon button with its own tooltip and screen
reader name. Idle, it shows a microphone. Listening, it looks pressed and
its bars bounce with the voice; hovering it or focusing it from the
keyboard swaps the bars for a stop square, so the next press is clear.
Silence flattens the bars into dots, and reduced motion keeps them still.

- On a platform without an engine or an input, `has_recognizer()` returns
  `false` and the button renders as nothing, so it is safe to place in
  every layout. Pass `.show_when_unsupported(true)` to render a disabled
  button instead.
- If the engine reports that it cannot run now, `is_available(cx)` turns
  `false` and the button is disabled, its tooltip explaining why.
- `.disabled(true)` switches it off for reasons of your own, say a locked
  field.

```rust
use isonomic_ui::component::speech::{SpeechButton, SpeechState};
use isonomic_ui::component::{Disableable as _, Sizable as _};
use isonomic_ui::*;

fn note_button(speech: &Entity<SpeechState>, read_only: bool) -> impl IntoElement {
    SpeechButton::new(speech)
        .small()
        .show_when_unsupported(true)
        .disabled(read_only)
}
```

Building a stop control yourself? Put a `SpeechIndicator` inside a button
with no padding, as its only child, sized like an icon, and name the
button for what it does.

```rust
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::component::speech::{SpeechIndicator, SpeechState};
use isonomic_ui::component::{Selectable as _, Sizable as _};
use isonomic_ui::*;

fn stop_listening(speech: &Entity<SpeechState>) -> impl IntoElement {
    Button::new("stop-listening")
        .ghost()
        .with_size(px(28.))
        .p_0()
        .selected(true)
        .accessibility_label("Stop listening")
        .child(SpeechIndicator::new(speech))
}
```

## Choose a recognizer

How the state finds its engine:

1. an engine passed to `.recognizer(...)` wins;
2. failing that, the built-in `SystemRecognizer`, unless you opted out
   with `.system_fallback(false)`;
3. failing both, there is none and `has_recognizer()` reports `false`.

When the `speech` feature is on, `SystemRecognizer::new()` uses the
language the system is set to, and `.locale("pt-BR")` asks for another by
its BCP 47 tag. Asking for a language the machine lacks leaves the engine
unavailable.

```rust
use isonomic_ui::component::speech::{SpeechRecognizer, SpeechState};
use isonomic_ui::*;

fn with_service(recognizer: impl SpeechRecognizer, cx: &mut App) -> Entity<SpeechState> {
    cx.new(|cx| SpeechState::new(cx).recognizer(recognizer))
}

fn never_system(cx: &mut App) -> Entity<SpeechState> {
    // Without a recognizer of its own, the button then draws nothing.
    cx.new(|cx| SpeechState::new(cx).system_fallback(false))
}
```

## Implement a recognizer

Any engine fits behind `SpeechRecognizer`. Its `start` method returns a
`RecognitionSession` and gets a `SpeechSink` for reporting results:

```rust
use isonomic_ui::component::speech::{
    RecognitionSession, SpeechError, SpeechRecognizer, SpeechSink,
};
use isonomic_ui::*;

/// Counts loud samples, standing in for a real service.
struct LoudnessCounter;

impl SpeechRecognizer for LoudnessCounter {
    fn start(
        &self,
        sink: SpeechSink,
        cx: &mut App,
    ) -> Result<Box<dyn RecognitionSession>, SpeechError> {
        sink.ready(cx);
        Ok(Box::new(Counting { sink, loud: 0 }))
    }
}

struct Counting {
    sink: SpeechSink,
    loud: usize,
}

impl RecognitionSession for Counting {
    fn push_audio(&mut self, samples: &[i16], cx: &mut App) {
        self.loud += samples.iter().filter(|s| s.unsigned_abs() > 8_000).count();
        self.sink
            .hypothesis(format!("{} loud samples", self.loud), cx);
    }

    fn finish(&mut self, cx: &mut App) {
        self.sink.phrase(format!("{} loud samples", self.loud), cx);
        self.sink.finish(cx);
    }
}
```

The life of a session:

1. **`start`**: may need time to connect, so return immediately, buffer
   incoming sound, and call `sink.ready(cx)` when the engine accepts input.
   That moves the status on to `Recording`.
2. **`push_audio`**: receives interleaved signed 16-bit samples in the
   engine's `audio_format()`, which defaults to 16 kHz with one channel.
   `sink.hypothesis(...)` updates the guess for the words in progress;
   `sink.phrase(...)` locks a phrase in.
3. **`finish`**: the speaker is done. Flush, await the engine's last word,
   then call `sink.finish(cx)`, which produces `Final`.
4. **Drop**: a dropped session counts as cancelled. Hang up and stay
   silent afterwards.

On failure, call `sink.error(SpeechError::recognizer(error), cx)`, which
ends the session with `SpeechEvent::Error`.

- Clones of the sink are cheap; hand one to a task that reads the engine's
  replies. After its session is over or replaced, anything it reports is
  dropped.
- Reports take effect once the current update finishes, and may come from
  any code on the main thread.
- Phrases are concatenated exactly as given, so include whatever spacing
  the language uses.
- Return `false` from `is_available` while the engine is unusable, such as
  before the person signs in. Rendering calls it constantly, so make it
  fast.

## Provide audio

Sound enters through `AudioInput`. The bundled `Microphone` records from
the default device, resampled to what the engine wants. A custom input can
feed anything, for example a fixed recording during tests:

```rust
use std::time::Duration;

use isonomic_ui::component::speech::{AudioFormat, AudioInput, AudioSink, SpeechError};
use isonomic_ui::*;

/// Sends a quiet tone every 50 ms.
struct Hum;

impl AudioInput for Hum {
    fn start(
        &self,
        format: AudioFormat,
        sink: AudioSink,
        cx: &mut App,
    ) -> Result<Subscription, SpeechError> {
        let len = format.sample_rate() as usize / 20 * format.channels() as usize;
        let task = cx.spawn(async move |cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(50))
                    .await;
                cx.update(|cx| sink.push(vec![120; len], cx));
            }
        });
        // Capture lasts until the state drops this subscription.
        Ok(Subscription::new(move || drop(task)))
    }
}
```

Hand it over with `.input(Hum)`. For a meter of your own, `levels()`
yields recent loudness values between 0.0 and 1.0, oldest first, each
covering 80 ms. A rise shows immediately, a fall eases off, and room noise
counts as 0.0.

## Platform support

| Platform | `SystemRecognizer` | `Microphone` |
| --- | --- | --- |
| macOS | The system speech framework, on the device only | Core Audio |
| Windows | The system speech recognition, through its online service | WASAPI |
| Linux | None; supply a recognizer | ALSA |
| Web | None | None; supply an input |

### macOS

Two usage strings must be present in the bundle's `Info.plist`:

```text
NSMicrophoneUsageDescription        Dictate notes into the editor.
NSSpeechRecognitionUsageDescription Turn what you say into text.
```

Missing the microphone string, the system silently denies recording.
Missing the recognition string, the built-in engine marks itself
unavailable, since prompting without it would crash the app. A bare binary
launched by `cargo run` carries neither string. On macOS recognition never
leaves the computer, so only languages installed for offline use work.

### Windows

The language needs its speech pack, and online speech recognition must be
allowed in the privacy settings. Because Windows sends the sound to its
online service, apps that must keep recordings local should opt out with
`.system_fallback(false)` and bring their own engine. The Windows engine
opens the default microphone by itself; the state's input then only feeds
the waveform.

### Linux

No engine ships with Linux, so supply one; until you do, `SpeechButton`
renders nothing. Recording goes through ALSA, whose development package
(`libasound2-dev`) the build requires.

## API Reference

- [`SpeechState`]: the session. Builders `recognizer`, `input`,
  `system_fallback` and `stop_timeout`; controls `start`, `stop`, `cancel`
  and `toggle`; queries `status`, `has_recognizer`, `is_available`,
  `transcript` and `levels`.
- [`SpeechEvent`] and [`SpeechStatus`]: what the session reports and where
  it stands.
- [`SpeechButton`]: takes `show_when_unsupported`, and the `Sizable` and
  `Disableable` traits.
- [`SpeechWaveform`]: the level meter. New bars enter at the trailing side
  every 80 ms and older ones scroll away once the meter is full; `liquid`
  switches to the water look, `Sizable` sets the height and `Styled` the
  width.
- [`SpeechIndicator`]: just the bouncing bars, for custom buttons.
- [`SpeechRecognizer`], `RecognitionSession`, `SpeechSink`: the engine
  side.
- `AudioInput`, `AudioSink`, `AudioFormat`: the sound side.
- `SpeechError`; plus `SystemRecognizer` and `Microphone` when the
  `speech` feature is on.

[`SpeechState`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/speech/state.rs
[`SpeechEvent`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/speech/state.rs
[`SpeechStatus`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/speech/state.rs
[`SpeechButton`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/speech/button.rs
[`SpeechWaveform`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/speech/waveform.rs
[`SpeechIndicator`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/speech/indicator.rs
[`SpeechRecognizer`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/speech/recognizer.rs
