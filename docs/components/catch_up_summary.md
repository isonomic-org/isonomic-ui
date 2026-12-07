# Catch-up summary

A catch-up card for a conversation you stepped out of. It says how long you
were gone, counts what finished, what waits on you and what failed, and
lists the moments worth knowing, each with a button that jumps to it.
Folded, it shrinks to a thin divider that still carries the essentials.

## When to use

- When a person comes back to a conversation whose assistant carried on
  without them; place the card in the thread where they stopped.
- For a short catch-up: what waits on you first, then what failed, then
  what finished, each with one way to act.
- When the thread should stay a thread: folded, the card takes a single
  line.

## When not to use

- For a long overnight report with a chart and a board of open work: use
  the activity recap.
- For every message and request across many agents: use the task inbox
  board.
- To sign off a single step with all its details: use an approval card.

## Installation

The card lives in the `isonomic-ui-extra` crate, next to the kit itself.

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

Pass an id, how long the person was away in words, and the items. Items
can come in any order: the card puts what needs you first, then failures,
then the rest.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::catch_up_summary::{CatchUpItem, CatchUpKind, CatchUpSummary};

fn back_from_standup() -> impl IntoElement {
    let items = vec![
        CatchUpItem::new("tests", CatchUpKind::Done, "All 412 unit tests passed on main")
            .when("10:05"),
        CatchUpItem::new("deps", CatchUpKind::NeedsYou, "Two dependency bumps need sign-off")
            .when("10:18")
            .action("Review"),
        CatchUpItem::new("bench", CatchUpKind::Note, "Benchmarks are 3% faster than yesterday"),
    ];
    CatchUpSummary::new("standup", "45 min", items)
        .summary("The build is green; two upgrades are waiting for you.")
}
```

## Examples

### Jumping to an item

`on_open` runs with the item's id when its button is pressed. Use it to
scroll the thread to that moment or open the related page. When an item
is settled, change its kind and text: the row stays where it is.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::catch_up_summary::{CatchUpItem, CatchUpKind, CatchUpSummary};

struct Thread {
    retried: bool,
}

impl Render for Thread {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let upload = if self.retried {
            CatchUpItem::new("upload", CatchUpKind::Done, "Uploaded the report on second try")
        } else {
            CatchUpItem::new("upload", CatchUpKind::Failed, "Report upload timed out")
                .action("Retry")
        };
        let thread = cx.entity();
        CatchUpSummary::new("afternoon", "1 h 30 min", vec![upload]).on_open(
            move |id, _, cx| {
                if id.as_ref() == "upload" {
                    thread.update(cx, |this, cx| {
                        this.retried = true;
                        cx.notify();
                    });
                }
            },
        )
    }
}
```

### Folded at first

The fold is yours to keep: pass it with `folded` and flip it in `on_fold`,
which runs when the header or the divider is clicked.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::catch_up_summary::{CatchUpItem, CatchUpKind, CatchUpSummary};

struct Morning {
    folded: bool,
}

impl Morning {
    fn new() -> Self {
        Self { folded: true }
    }
}

impl Render for Morning {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let items = vec![
            CatchUpItem::new("sync", CatchUpKind::Done, "Calendar synced"),
            CatchUpItem::new("invite", CatchUpKind::NeedsYou, "Accept the design review?")
                .action("Decide"),
        ];
        let toggle = cx.entity();
        CatchUpSummary::new("overnight", "9 hours", items)
            .folded(self.folded)
            .on_fold(move |_, cx| {
                toggle.update(cx, |this, cx| {
                    this.folded = !this.folded;
                    cx.notify();
                })
            })
    }
}
```

## API reference

### CatchUpSummary

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `CatchUpSummary::new` | `(impl Into<ElementId>, impl Into<SharedString>, Vec<CatchUpItem>)` | none | Creates the card from its id, the time away in words (such as "3 hours") and the items. |
| `summary` | `impl Into<SharedString>` | empty | A sentence under the header that sums things up. |
| `folded` | `bool` | `false` | Shows the card as a one-line divider. |
| `on_fold` | `Fn(&mut Window, &mut App)` | none | Runs when the header or the divider is clicked; flip your fold state here. |
| `on_open` | `Fn(&SharedString, &mut Window, &mut App)` | none | Runs with the item's id when its button is pressed. |
| `CatchUpItem::new` | `(id, CatchUpKind, text)` | none | One moment, in a sentence. |
| `CatchUpItem::when` | `impl Into<SharedString>` | empty | When it happened, as you want it written. |
| `CatchUpItem::action` | `impl Into<SharedString>` | no button | Gives the row a button with this label. |
| `CatchUpKind` | `Done`, `NeedsYou`, `Failed`, `Note` | none | Sets the row's mark and where it sorts. |

The card implements `Styled`. The module also exports `count_kind` and
`reading_order`, which give the counts and the order the card uses.

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Tab` | Moves to the header, then through the row buttons in reading order. |
| `Enter` or `Space` | On the header: folds the card. On the divider: opens it again. On a row: runs its button. |

## Accessibility

- The card is a labelled region whose name includes the time away.
- The header and the divider are buttons that report whether the card is
  open.
- Every row button names its task as well as its label, such as "Review:
  Two dependency bumps need sign-off".
- Each row says its state with a mark and words, not colour alone.

## Motion

- The card has no idle animation, so nothing pulls the eye while reading.
- Rows swap in place when an item changes, so nothing below them jumps.

## Responsive behavior

- The card fills the width of the thread.
- Long text wraps inside its row; the button keeps its own room on the
  end.
- Colours come from the active theme, so light and dark modes follow the
  rest of the app.

## Implementation notes

A short list of what matters when wiring the card up.

- Put the card right after the last message the person saw, and leave
  it there: it marks where they stopped reading.
- Keep each item to one line of what happened, such as "Opened pull
  request 482" or "Waiting on: which queue?".
- Once the person replies to a waiting item, switch that item to
  `Done` and put the reply in its text.
- For a full overnight report, use the activity recap; this card is the
  small inline version.

## Related

- [Activity recap](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/activity_recap.rs):
  a longer report of what agents did while you were away.
- [Task inbox board](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/task_inbox_board.rs):
  every background task in one list.
- [Approval card](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/approval_card.rs):
  decide on one request in detail.
- [Quick decision list](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/quick_decision_list.rs):
  open questions with two quick answers each.
- [Source of the card](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/catch_up_summary.rs).
