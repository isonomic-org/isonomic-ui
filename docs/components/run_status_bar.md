# Run status bar

A bar that sits above the composer and says what the current run is doing,
or how it ended, with the buttons that fit that moment. While a run works it
can name the step, turn through short details, count its own time and offer
Stop.

## Overview

Two forms. `RunStatusBar` covers seven states: working, stopped by the
person, cut short and able to continue, failed, reconnecting, closed and
done. Only a failure is drawn in red; the others share one quiet look.
`AgentStatusLine` is the compact live line for one agent at work: its last
few finished steps, pulsing dots that turn into a mark once it ends, the
current step rolling into place, a detail line, the elapsed time and Stop.

## Installation

The run status bar lives in the `isonomic-ui-extra` crate, next to the kit
itself.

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

Fill the line from your run and hand Stop to your agent runtime. With
`since` the line keeps its own clock, ticking every second while it works.

```rust
use std::time::{Duration, Instant};

use isonomic_ui::*;
use isonomic_ui_extra::run_status_bar::{
    AgentLineState, AgentStatusLine, FinishedStep, RunStatus, RunStatusBar, RunStatusButton,
};

struct Step {
    id: SharedString,
    title: SharedString,
    took: Duration,
}

fn live_line(current: &str, command: &str, started: Instant, done: &[Step]) -> AgentStatusLine {
    let finished = done
        .iter()
        .map(|step| FinishedStep::new(step.id.clone(), step.title.clone()).took(step.took))
        .collect();
    AgentStatusLine::new("build-agent", SharedString::from(current.to_string()))
        .detail(SharedString::from(command.to_string()))
        .steps(finished)
        .max_steps(2)
        .since(started)
        .on_stop(|_click, _window, _cx| println!("abort the build"))
}

fn ended_line() -> AgentStatusLine {
    AgentStatusLine::new("build-agent-done", "Packaging the release")
        .state(AgentLineState::Done)
        .elapsed(Duration::from_secs(95))
}

fn bar_above_composer(started: Instant) -> RunStatusBar {
    RunStatusBar::new("run-bar", RunStatus::Running)
        .step(2, Some(5))
        .message("Compiling the workspace")
        .rotating_details(["Resolving crates", "Building the library", "Linking"])
        .since(started)
        .button(
            RunStatusButton::new("Steer")
                .on_click(|_click, _window, _cx| println!("open the steering box")),
        )
        .on_stop(|_click, _window, _cx| println!("stop the run"))
}

fn failed_bar() -> RunStatusBar {
    RunStatusBar::new("run-bar-failed", RunStatus::Failed)
        .detail("The build server stopped answering.")
        .on_action(|status, _window, _cx| println!("{status:?}: try again"))
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `RunStatusBar::new` | `(impl Into<ElementId>, RunStatus)` | none | An id and the state the bar shows. |
| `message` | `impl Into<SharedString>` | the state's own words | Replaces the main line, such as the step's name. |
| `detail` | `impl Into<SharedString>` | none | A quieter second line, such as why the run failed. |
| `step` | `(usize, Option<usize>)` | none | The step the run is on, from 1, shown as `"2/5"`, or `"Step 2"` with no total. |
| `rotating_details` | `impl IntoIterator<Item = impl Into<SharedString>>` | none | While working, details shown in turn on the second line, each fading in. |
| `detail_every` | `Duration` | 2.4 s | How long each rotating detail stays. |
| `since` | `Instant` | none | Start of the run; the bar counts the time by itself while working. |
| `elapsed` | `Duration` | none | The time so far, when your view keeps the clock instead. |
| `on_stop` | `Fn(&ClickEvent, &mut Window, &mut App)` | none | Adds Stop at the end of the bar while working. |
| `button` / `buttons` | `RunStatusButton` | none | Buttons at the end of the bar, in the order added. |
| `on_action` | `Fn(&RunStatus, &mut Window, &mut App)` | none | One button for the state: Continue when cut short, Try again when failed. |
| `action_label` / `action_busy` | `impl Into<SharedString>` / `bool` | the state's label, `false` | Renames that button, or shows it as working. |
| `AgentStatusLine::new` | `(impl Into<ElementId>, impl Into<SharedString>)` | working | An id and the current step. |
| `state` | `AgentLineState` | `Working` | `Working`, `Done`, `Stopped` or `Failed`; an ended line puts that word before the step. |
| `detail` | `impl Into<SharedString>` | none | A second line, such as the command at hand; shown only while working. |
| `steps` | `Vec<FinishedStep>` | empty | Finished steps, oldest first; `FinishedStep::new(id, label).took(duration)`. |
| `max_steps` | `usize` | `3` | Finished steps listed over the current one; `0` keeps a single line. |
| `since` / `elapsed` | `Instant` / `Duration` | none | Its own ticking clock, or the time your view passes on each draw. |
| `on_stop` | `Fn(&ClickEvent, &mut Window, &mut App)` | none | Shows Stop while the agent is working. |

`RunStatusButton::new(label)` makes a secondary button; `.primary()` gives
it the ink colour for the one button that carries on, `.busy(true)` shows it
working, and `.on_click` hears the press. Both forms implement `Styled`.

- A screen reader hears the bar as a status, with its message and detail
  read together; each button is an ordinary button
- When the system asks for reduced motion, details and steps change in
  place instead of fading or rolling in
- `RunStatus::default_message` and `default_action` return the words a
  state uses when you give none, and `elapsed_words` writes a time as
  `"0:14"`

Source: [`run_status_bar.rs`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/run_status_bar.rs)
