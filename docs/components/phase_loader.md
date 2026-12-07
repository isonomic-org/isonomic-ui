# Phase loader

`PhaseLoader` is a compact working indicator for an assistant's reply: a
ray spinner beside a shimmering label that steps through named phases and,
when the work ends, turns into a check with a closing line.

## When to use

- The gap after a prompt goes out and before any words stream back, where a
  single line can say what the model is busy with
- Agent or pipeline work with real stage names: searching, reading, calling
  a tool, drafting
- Inside a chat bubble or beside a button, where a whole panel would be too
  heavy

## When not to use

- When people need to see each step and its sources: use the reasoning
  steps panel
- Loading a page or a list with no stages to name: a skeleton or a plain
  spinner is calmer
- Waits shorter than half a second, where the loader would only blink

## Installation

Add both crates to your application. The loader lives in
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

Give the loader an id and the phases to walk through. It advances on its
own timer and holds the last phase until you pass `done(true)`; the label
then reads how long it ran, such as "Done in 12s".

```rust
use std::time::Duration;

use isonomic_ui::*;
use isonomic_ui_extra::phase_loader::PhaseLoader;

fn pending_reply(answered: bool) -> impl IntoElement {
    PhaseLoader::new("reply-loader")
        .phases([
            "Reading your files",
            "Comparing versions",
            "Drafting a summary",
        ])
        .interval(Duration::from_millis(1800))
        .done(answered)
}
```

## Examples

### Phases driven by your own events

When you know what the agent is doing, pass the phase index yourself. The
timer stops and the loader shows exactly that phase: for instance 0 on
send, 1 when a tool call starts, 2 when its results come back.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::phase_loader::PhaseLoader;

const STAGES: [&str; 3] = ["Planning", "Querying the warehouse", "Writing the report"];

fn tracked_loader(stage: usize, finished: bool) -> impl IntoElement {
    PhaseLoader::new("report-loader")
        .phases(STAGES)
        .phase(stage)
        .done(finished)
        .done_label_with(|took| format!("Report ready after {}s", took.as_secs()).into())
}
```

### Plain and small, inside a message

The plain variant drops the capsule and keeps only the spinner and label;
`small()` gives the compact size.

```rust
use isonomic_ui::component::Sizable as _;
use isonomic_ui::*;
use isonomic_ui_extra::phase_loader::{PhaseLoader, PhaseLoaderVariant};

fn inline_loader(finished: bool) -> impl IntoElement {
    PhaseLoader::new("inline-loader")
        .variant(PhaseLoaderVariant::Plain)
        .small()
        .phases(["Looking it up"])
        .done_label("Found it")
        .done(finished)
}
```

## API Reference

### PhaseLoader

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `new` | `impl Into<ElementId>` | none | Creates the loader; the id keys its timer and elapsed time. |
| `phases` | `impl IntoIterator<Item = impl Into<SharedString>>` | `["Working"]` | Labels shown one after another. |
| `interval` | `Duration` | 2.2 s | Time on each phase when the loader advances by itself; at least 200 ms. |
| `phase` | `usize` | none | Shows this phase and stops the timer. |
| `looping` | `bool` | `false` | After the final phase, begin again rather than stay put. |
| `done` | `bool` | `false` | Swaps the spinner for a check and the label for the done label; `false` again starts over. |
| `done_label` | `impl Into<SharedString>` | none | A fixed label once done. |
| `done_label_with` | `Fn(Duration) -> SharedString` | "Done in …" | Builds the done label from how long the loader ran. |
| `variant` | `PhaseLoaderVariant` | `Pill` | `Pill` for a capsule with a soft shadow, `Plain` for spinner and label only. |
| `Sizable` | `small()`, `medium()`, ... | medium | `Small` and below give a 26 px loader, the rest 32 px. |

## More props

`format_elapsed` turns a duration into the short form the default done
label uses: `42s`, `1m 15s`, `2h 05m`, `3d 4h`. Use it to write your own
closing line in the same style.

```rust
use std::time::Duration;

use isonomic_ui::*;
use isonomic_ui_extra::phase_loader::{PhaseLoader, format_elapsed};

fn thought_for() -> impl IntoElement {
    PhaseLoader::new("thought-loader")
        .done(true)
        .done_label_with(|took: Duration| format!("Thought for {}", format_elapsed(took)).into())
}
```

## Accessibility

- The loader has the status role and its accessible name is the label in
  view, so each new phase and the closing line are announced once
- The label rolling out and the spinner are not read separately

## Motion

- The spinner's rays fade in turn, so it seems to spin without rotating
- While the work goes on, a band of light sweeps across the label
- When the phase changes, the previous label slides upward and fades while the next one
  rolls in from below
- When done, the check fades in and the shimmer stops
- With reduced motion, labels switch at once and the shimmer stands still

## More motion

- The roll between labels takes 360 ms with an ease-out curve
- The arriving label sets the width, so the capsule follows its length

## Responsive behavior

- The loader sizes to its label and keeps it on one line; keep phases to
  two to four words
- Colors come from the active theme, so light and dark themes work without
  extra setup

## Implementation notes

- Tie phases to real events (a tool call, retrieval, the first token)
  through `phase` whenever you have them; the timer is only a fallback
- Set `done(true)` when the first token arrives, then replace the loader
  with the streamed message shortly after

## Related

- [Reasoning steps panel](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/reasoning_steps_panel.rs):
  a working panel with a timer, the sources searched and steps that appear
  one by one
- [Streamed answer](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/streamed_answer.rs):
  an answer that streams in with its sources and actions
- [Prompt composer](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/prompt_composer.rs):
  the message box with modes, context and attachments

## Guides

- Give a chat screen the pieces it needs: a composer, a streaming answer, a
  working state, tool calls and message actions
- Keep a streaming reply from jumping: reserve its space, show a clear
  working state, and bring actions in where they will stay
- Show what an agent is doing: the step it is on, its plan, its tool calls
  and where the time went
