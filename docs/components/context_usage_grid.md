# Context usage grid

A card that shows what is taking up a model's context budget, drawn as a
field of small coloured cells, one colour per part. Pointing at a part
lights its cells and puts its size in the headline; attached files can be
dropped one at a time, and a long part such as the conversation can be
compacted.

## When to use

- Chat and agent apps where people should see what the model is holding
  right now, and why replies grow slow, costly or forgetful
- Beside a composer or in a session panel, so people can tidy up before
  the budget runs out: drop a file, compact the conversation
- Debugging and admin screens that break a request down into instructions,
  tools, files and earlier turns

## When not to use

- Spending against a plan over weeks: use
  [`UsageMeter`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/usage_meter.rs)
- A single "72% used" figure: a plain
  [`Progress`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/progress/progress.rs)
  bar says it with less
- More than about six parts: fold the small ones together, since the cells
  need colours people can tell apart

## Installation

Add the kit and its extra components to your application. The grid lives in
the `isonomic-ui-extra` crate.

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

Create the grid with an id and the size of the budget in tokens, then add
the parts in the order they should fill the field. A part with items takes
its size from them; give it `0` tokens of its own.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::context_usage_grid::{BudgetItem, BudgetPart, ContextUsageGrid};

fn research_context() -> impl IntoElement {
    let sources = BudgetPart::new("sources", "Sources", 0)
        .item(BudgetItem::new("survey", "field-survey.pdf", 22_400))
        .item(BudgetItem::new("notes", "interview-notes.md", 7_300));

    ContextUsageGrid::new("research-context", 128_000)
        .title("Context")
        .model("reader-mid")
        .part(BudgetPart::new("brief", "Instructions", 2_600).locked(true))
        .part(BudgetPart::new("tools", "Tools", 5_100).detail("6 tools"))
        .part(sources)
        .part(BudgetPart::new("talk", "Conversation", 40_800).detail("18 turns"))
}
```

## Examples

### Wired to your session

The card never changes the budget on its own. `on_remove_item` and
`on_compact` say what was asked for; update your session and pass the
parts again at their new sizes, marking a compacted part with `compacted`.
`action` adds a button to the last row.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::context_usage_grid::{BudgetItem, BudgetPart, ContextUsageGrid};

struct Session {
    files: Vec<(SharedString, SharedString, u64)>,
    history: u64,
    compacted: bool,
}

impl Render for Session {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (remove, compact, reset) = (cx.entity(), cx.entity(), cx.entity());
        let files = self.files.iter().fold(
            BudgetPart::new("files", "Files", 0),
            |part, (id, name, tokens)| {
                part.item(BudgetItem::new(id.clone(), name.clone(), *tokens))
            },
        );

        ContextUsageGrid::new("session-context", 200_000)
            .part(BudgetPart::new("rules", "Instructions", 3_900).locked(true))
            .part(files)
            .part(
                BudgetPart::new("history", "Conversation", self.history)
                    .compactable(true)
                    .compacted(self.compacted),
            )
            .on_remove_item(move |_part, item, _, cx| {
                let item = item.clone();
                remove.update(cx, |this, cx| {
                    this.files.retain(|(id, _, _)| *id != item);
                    cx.notify();
                })
            })
            .on_compact(move |_part, _, cx| {
                compact.update(cx, |this, cx| {
                    this.history /= 5;
                    this.compacted = true;
                    cx.notify();
                })
            })
            .action("New chat", move |_, cx| {
                reset.update(cx, |this, cx| {
                    this.history = 0;
                    this.compacted = false;
                    cx.notify();
                })
            })
    }
}
```

### Warn earlier, coarser field

`warn_at` moves the point where the card starts warning, and `cells` sets
how many cells the field has and how many sit in a row.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::context_usage_grid::{BudgetPart, ContextUsageGrid};

fn early_warning() -> impl IntoElement {
    ContextUsageGrid::new("small-model", 32_000)
        .warn_at(0.6)
        .cells(48, 12)
        .part(BudgetPart::new("system", "Instructions", 1_800))
        .part(BudgetPart::new("chat", "Conversation", 19_500))
}
```

## API reference

### ContextUsageGrid

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `ContextUsageGrid::new` | `(impl Into<ElementId>, u64)` | none | A card for a budget of this many tokens. |
| `part` | `BudgetPart` | none | Adds a part; parts fill the field in the order added. |
| `title` | `impl Into<SharedString>` | `"Context"` | The card's heading and accessible name. |
| `model` | `impl Into<SharedString>` | none | A small tag in the head, such as the model's name. |
| `warn_at` | `f32` | `0.8` | Share of the budget from which the card warns; from 0.95 it counts as full. |
| `cells` | `(usize, usize)` | `(100, 20)` | How many cells the field has, and how many make a row. |
| `display` | `ContextDisplay` | `Cells` | A field of cells, a slim meter, or one inline row. |
| `on_remove_item` | `Fn(&SharedString, &SharedString, &mut Window, &mut App)` | none | Called with the part's and the item's ids when Remove is pressed. |
| `on_compact` | `Fn(&SharedString, &mut Window, &mut App)` | none | Called with the part's id when its Compact is pressed. |
| `on_compact_all` | `Fn(&mut Window, &mut App)` | none | Offers a Compact button for the whole context. |
| `compacting` | `bool` | `false` | Shows the whole-context Compact as working. |
| `frees` | `u64` | none | About how many tokens compacting would free, for the warning. |
| `action` | `(impl Into<SharedString>, Fn(&mut Window, &mut App))` | none | A button in the card's last row, such as New chat. |

## More API reference

### BudgetPart

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `BudgetPart::new` | `(id, label, u64)` | none | A part with a stable id, a label and its size in tokens. |
| `item` | `BudgetItem` | none | Adds an item; the part's size becomes the items' sum. |
| `detail` | `impl Into<SharedString>` | none | A quieter line under the label, such as "12 tools". |
| `locked` | `bool` | `false` | Shows a lock; its items cannot be removed. |
| `compactable` | `bool` | `false` | Offers a Compact button for this part. |
| `compacted` | `bool` | `false` | Replaces Compact with a "Compacted" check. |
| `color` | `impl Into<Hsla>` | theme hues in order | The colour of its cells and swatch. |
| `BudgetItem::new` | `(id, label, u64)` | none | One thing inside a part, such as a file, with its size. |

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Tab` | Moves through the parts that hold items, the Compact buttons, each item's Remove and the action |
| `Enter` or `Space` | Activates the focused control: unfolds or folds a part, compacts, or drops the item |

## Accessibility

- The card is a group named by its title
- The budget is a meter whose label says the tokens used out of the limit,
  then each part in turn, so the cells themselves need no reading
- Parts with items are buttons that report whether they are open; each
  Remove button is named after its item

## Motion

- Each cell eases to its new colour over a fifth of a second whenever a
  part grows, shrinks, empties or dims
- Pointing at a part, in the list or in the field, dims the other parts'
  cells and rolls the headline to that part's size
- A compacted part shows a green check with "Compacted" in place of its
  button

## Responsive behavior

- The card fills its container up to 448 pixels; once it is at least 384
  pixels wide the list of parts takes two columns
- Long labels and file names are cut short rather than wrapping
- Colours come from the active theme, so light and dark follow the app

## Implementation notes

- A part with items takes its size from the items; give it `0` tokens
- Each cell stands for limit divided by cells tokens; a part that holds
  anything is always drawn with one cell or more
- The card counts nothing itself: pass the numbers your model provider or
  tokenizer reports

## Related

- [`ContextUsageGrid`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/context_usage_grid.rs):
  the source of this component
- [`UsageMeter`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/usage_meter.rs):
  plan usage and credits over time
- [`ToolCallCard`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/tool_call_card.rs):
  one tool call, folded open to its input and result

## Guides

- Chat interfaces: a composer, streamed answers, tool calls and message
  actions each need a part of the screen; keep the inline row of this grid
  in the composer's footer.
- Agent dashboards: show what runs, what waits for a person and what it
  costs; this card explains the cost of a single request.
- Costs and tokens: show the spend per run and per step, and the context
  budget alongside it, so people can tell why a request grew expensive.
- Context budgets: show what takes the room, how full it is, what can go
  and when to compact.

## Overview

The same budget in three forms through `ContextDisplay`: the field of
cells with its list of parts, a slim meter split by part with a tick where
the warning starts, and a single inline row of twenty cells for a composer
footer that offers Compact once the budget is in the warning zone.

## Usage with your data

Feed the parts from your own counts and wire compacting to your runtime.
Pass `compacting` while the work runs, then the parts at their new sizes.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::context_usage_grid::{BudgetPart, ContextDisplay, ContextUsageGrid};

struct Usage {
    rules: u64,
    tools: u64,
    files: u64,
    history: u64,
}

struct ComposerFooter {
    usage: Usage,
    compacting: bool,
}

impl Render for ComposerFooter {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let footer = cx.entity();
        ContextUsageGrid::new("composer-context", 200_000)
            .display(ContextDisplay::Inline)
            .warn_at(0.8)
            .part(BudgetPart::new("rules", "Instructions", self.usage.rules).locked(true))
            .part(BudgetPart::new("tools", "Tools", self.usage.tools).locked(true))
            .part(BudgetPart::new(
                "files",
                "Workspace files",
                self.usage.files,
            ))
            .part(BudgetPart::new(
                "history",
                "Conversation",
                self.usage.history,
            ))
            .compacting(self.compacting)
            .on_compact_all(move |_, cx| {
                footer.update(cx, |this, cx| {
                    // Start summarising older turns here; clear the flag when done.
                    this.compacting = true;
                    cx.notify();
                })
            })
    }
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `ContextUsageGrid::new` | `(id, u64)` | none | The budget's limit in tokens. |
| `part` | `BudgetPart` | none | Token counts per part, in fill order. |
| `model` | `impl Into<SharedString>` | none | The model, written in a small tag in the head. |
| `warn_at` | `f32` | `0.8` | From this share of the limit the empty cells are tinted as a warning. |
| `on_compact_all` | `Fn(&mut Window, &mut App)` | none | Adds Compact for everything: always in the card, and in the inline row once the warning share is passed. |
| `compacting` | `bool` | `false` | Puts that Compact button in its working state. |
| `display` | `ContextDisplay` | `Cells` | `Cells`, `Meter` or `Inline`. |
| `Styled` methods | GPUI styles | none | Width, margins and other layout from the `Styled` trait. |

Each part carries its own details:

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::*;
use isonomic_ui_extra::context_usage_grid::BudgetPart;

fn open_tabs(cx: &App) -> BudgetPart {
    BudgetPart::new("tabs", "Open tabs", 9_400)
        .detail("5 open")
        .locked(true)
        .color(cx.theme().blue)
}
```
