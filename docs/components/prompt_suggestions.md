# Prompt suggestions

Ready-made prompts a person can send with a single click: a few cards to get
an empty conversation going, or a row of short follow-up chips under an
answer the assistant has just given.

## Overview

One component with two layouts. Cards carry an icon in a tinted square, a
title and a quieter hint, in one or two columns. Chips wrap in a row and can
end with a button that asks for a fresh set. Each suggestion rises into place
shortly after the one before it.

## Installation

Prompt suggestions live in the `isonomic-ui-extra` crate, next to the kit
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

Hand the component your own suggestions and send the text it reports from
`on_select`. The first function opens a blank conversation with cards; the
second view shows follow-ups under an answer and fetches a new set when the
refresh button is pressed.

```rust
use isonomic_ui::component::IconName;
use isonomic_ui::*;
use isonomic_ui_extra::prompt_suggestions::{PromptSuggestions, Suggestion};

fn empty_conversation() -> impl IntoElement {
    let starters = vec![
        Suggestion::new("trip", "Plan a weekend in Lisbon")
            .hint("Two days, on foot")
            .icon(IconName::Map)
            .prompt("Plan a two-day walking weekend in Lisbon with a food stop each afternoon"),
        Suggestion::new("budget", "Sort out my monthly budget")
            .hint("Rent, groceries, savings")
            .icon(IconName::ChartPie),
    ];
    PromptSuggestions::new("starters", starters)
        .heading("Where shall we begin?")
        .columns(2)
        .on_select(|id, text, _window, _cx| println!("{id}: {text}"))
}

struct FollowUps {
    titles: Vec<SharedString>,
    loading: bool,
}

impl Render for FollowUps {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let chips = self
            .titles
            .iter()
            .enumerate()
            .map(|(ix, title)| Suggestion::new(format!("next-{ix}"), title.clone()))
            .collect();
        let view = cx.entity();
        PromptSuggestions::new("follow-ups", chips)
            .chips()
            .refreshing(self.loading)
            .on_select(|_id, text, _window, _cx| println!("send {text}"))
            .on_refresh(move |_window, cx| {
                view.update(cx, |this, cx| {
                    this.loading = true;
                    cx.notify();
                })
            })
    }
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `PromptSuggestions::new` | `(impl Into<ElementId>, Vec<Suggestion>)` | cards, one column | An id and the suggestions, in the order they are shown. |
| `chips` | none | cards | Switches to wrapping chips for follow-ups under an answer. |
| `columns` | `usize` | `1` | Cards per row, one or two; two reads well from about 450px of width. |
| `heading` | `impl Into<SharedString>` | none | A line over the suggestions that also names the list for screen readers. |
| `refreshing` | `bool` | `false` | Turns the chips off and spins the refresh icon while a new set loads. |
| `on_select` | `Fn(&SharedString, &SharedString, &mut Window, &mut App)` | none | Called with the suggestion's id and the text to send. |
| `on_refresh` | `Fn(&mut Window, &mut App)` | none | Adds a button after the chips that asks for more suggestions. |

The component also implements `Styled`, so width and margins work as on any
element.

`Suggestion` describes one prompt:

```rust
use isonomic_ui::component::IconName;
use isonomic_ui_extra::prompt_suggestions::Suggestion;

fn report() -> Suggestion {
    // The hint and the icon only show on cards; chips show the title alone.
    Suggestion::new("report", "Summarise last quarter")
        .hint("Sales and churn")
        .icon(IconName::FileText)
        .prompt("Summarise last quarter's sales and churn in five bullet points")
}
```

- `prompt` sets the text that is sent when it should say more than the
  title; without it the title itself is sent, and `text_to_send` returns
  whichever applies
- A suggestion rises in the first time its id is drawn, so give each new
  set fresh ids; when the system asks for reduced motion they simply appear

Source: [`prompt_suggestions.rs`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/prompt_suggestions.rs)
