# Change ledger

A running record of what an agent changed across the systems it works in,
one row per change, each with its own Undo. Undo tells the truth about
what it touches: pointing at it marks the later changes that rest on this
one and go with it, and flags those that have already left and cannot be
reverted.

## When to use

- An agent acts on live systems such as billing, documents, a customer
  list or mail, and people need to see each change and be able to revert it
- A trail of changes beside a run, showing the old and the new value of
  each one
- Any place where undo must be candid about its effects: what else goes
  with it, and what stays because it cannot come back

## When not to use

- Asking for a go-ahead before the agent acts: use
  [`ApprovalCard`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/approval_card.rs)
- Showing where the time of a run went: use
  [`CriticalPath`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/critical_path.rs)
- A single choice the agent should not make alone: use
  [`ConfirmationCard`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/confirmation_card.rs)

## Installation

Add the kit and its extra components to your application. The ledger lives
in the `isonomic-ui-extra` crate.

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

Build a `ChangeLedger` with an id and add one `LedgerEntry` per change. An
entry names what was done, the system it happened in and the moment it
happened; the ledger sorts the rows newest first whatever order you pass
them in. `builds_on` links a change to the one it depends on, and
`irreversible` marks something that cannot be taken back.

```rust
use std::time::{Duration, Instant};

use isonomic_ui::*;
use isonomic_ui_extra::change_ledger::{ChangeLedger, LedgerEntry};

fn stock_ledger() -> impl IntoElement {
    let now = Instant::now();
    let minutes_ago = |m: u64| now.checked_sub(Duration::from_secs(m * 60)).unwrap_or(now);

    ChangeLedger::new("stock-ledger")
        .title("Inventory changes")
        .agent("Restock agent")
        .entry(
            LedgerEntry::new(
                "reorder",
                "Raised reorder point",
                "Warehouse",
                minutes_ago(14),
            )
            .target("Oat milk, 1 l")
            .change("40 cartons", "65 cartons"),
        )
        .entry(
            LedgerEntry::new("po", "Placed purchase order", "Suppliers", minutes_ago(6))
                .target("PO 3317")
                .detail("120 cartons from the north depot")
                .builds_on("reorder"),
        )
        .entry(
            LedgerEntry::new("notice", "Messaged the supplier", "Mail", minutes_ago(2))
                .detail("Order confirmation sent")
                .builds_on("po")
                .irreversible(),
        )
}
```

On its own, the ledger remembers which rows are undone. `on_undo` and
`on_redo` tell you which ids were reverted or reapplied, so you can do the
real work in the systems behind them.

## Examples

### Undo kept in your state

Pass `undone` to hold the list of undone ids yourself. The ledger then
shows exactly what you give it, and your handlers decide what changes.

```rust
use std::time::{Duration, Instant};

use isonomic_ui::*;
use isonomic_ui_extra::change_ledger::{ChangeLedger, LedgerEntry};

struct RosterLedger {
    started: Instant,
    undone: Vec<SharedString>,
}

impl Render for RosterLedger {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let at = |secs: u64| {
            self.started
                .checked_sub(Duration::from_secs(secs))
                .unwrap_or(self.started)
        };
        let (on_undo, on_redo) = (cx.entity(), cx.entity());

        ChangeLedger::new("roster-ledger")
            .title("Rota changes")
            .entry(
                LedgerEntry::new("shift", "Moved a shift", "Rota", at(300))
                    .target("Saturday late")
                    .change("Priya", "Tom"),
            )
            .entry(
                LedgerEntry::new("hours", "Updated hours", "Payroll", at(120))
                    .target("Tom")
                    .change("32 h", "40 h")
                    .builds_on("shift"),
            )
            .undone(self.undone.clone())
            .on_undo(move |ids, _, cx| {
                on_undo.update(cx, |this, cx| {
                    this.undone.extend(ids.iter().cloned());
                    cx.notify();
                })
            })
            .on_redo(move |ids, _, cx| {
                on_redo.update(cx, |this, cx| {
                    this.undone.retain(|id| !ids.contains(id));
                    cx.notify();
                })
            })
    }
}
```

### Logos for the systems

Each row starts with a small mark for its system. Pick one from the kit's
`IconName` set with `icon`; rows without one show a settings mark.

```rust
use std::time::Instant;

use isonomic_ui::component::IconName;
use isonomic_ui::*;
use isonomic_ui_extra::change_ledger::{ChangeLedger, LedgerEntry};

fn marked_ledger() -> impl IntoElement {
    let now = Instant::now();
    ChangeLedger::new("marked-ledger")
        .entry(
            LedgerEntry::new("page", "Edited the help page", "Docs", now)
                .icon(IconName::FileText)
                .target("Returns policy")
                .change("14 days", "30 days"),
        )
        .entry(
            LedgerEntry::new("contact", "Merged two contacts", "Customers", now)
                .icon(IconName::User)
                .detail("Kept the newer phone number"),
        )
}
```

## API reference

### ChangeLedger

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `ChangeLedger::new` | `impl Into<ElementId>` | none | Creates an empty ledger; the id also keys its own undo and hover state. |
| `entry` | `LedgerEntry` | none | Adds a change. Any order; the newest shows first. |
| `title` | `impl Into<SharedString>` | `"Ledger"` | The heading above the rows. |
| `agent` | `impl Into<SharedString>` | none | Who made the changes, shown beside the heading. |
| `undone` | `IntoIterator<Item = impl Into<SharedString>>` | kept by the ledger | The ids that are undone. Once set, the ledger only shows this list. |
| `on_undo` | `Fn(&[SharedString], &mut Window, &mut App)` | none | Called with the change and the reversible changes built on it. Reverting them is up to you. |
| `on_redo` | `Fn(&[SharedString], &mut Window, &mut App)` | none | Called with the undone changes this one builds on, then the change itself. |
| `Styled` methods | GPUI styles | none | Width, margins and other layout from the `Styled` trait. |

### LedgerEntry

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `LedgerEntry::new` | `(id, action, system, Instant)` | none | One change: a stable id, what was done, where, and when. |
| `target` | `impl Into<SharedString>` | none | What it was done to, after the action. |
| `icon` | `IconName` | settings mark | The system's mark at the start of the row. |
| `change` | `(before, after)` | none | The old value, struck through, then the new one. |
| `detail` | `impl Into<SharedString>` | none | One line instead of a before and after. |
| `builds_on` | `impl Into<SharedString>` | none | An id this change depends on; call once per dependency. |
| `irreversible` | none | reversible | Offers no Undo button; the row is flagged "Can't undo" when a change it rests on is reverted. |

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Tab` | Moves to each row, which brings up its Undo or Redo, then on to that button |
| `Enter` or `Space` | Undoes or redoes the change of the focused button |

## Accessibility

- The ledger is a list named with its title and the number of changes; the
  rows are list items, newest first
- Each row reads as one phrase: the action, its target, "from" the old value
  "to" the new one, how long ago, the system, and "undone" or "can't be
  undone" when that applies
- Undo and Redo are plain kit buttons with their words on them

## Motion

- Pointing at Undo tints the change and everything built on it; those rows
  read "Also undone" in blue, and rows that will stay read "Can't undo" in
  amber
- Undone rows dim and their action is struck through
- Every row is the same height: the time, the button and the flags share
  one place at the right, so nothing jumps
- The "2m ago" times refresh every few seconds

## Responsive behavior

- The ledger fills its container up to 640 pixels wide; a long target is
  cut short with an ellipsis rather than wrapping
- Colours come from the active theme, so light and dark follow the app

## Implementation notes

- Pass every change on every render; stable ids keep each row and its
  undone state in place
- `at` is an `Instant`; the ledger works out "2m ago" from the clock
- `on_undo` hands over the ids to revert; reverting them in the real
  systems is up to you
- Mark changes that cannot come back with `irreversible`: being honest
  about them is the point of the ledger
- Colours come from the theme (`blue` for what goes along, `warning` for
  what stays), so restyle through the theme rather than the component

## Related

- [`ChangeLedger`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/change_ledger.rs):
  the source of this component
- [`ApprovalCard`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/approval_card.rs):
  an agent asks before it acts
- [`CriticalPath`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/critical_path.rs):
  where the time of a run went

## Guides

- Approving agent actions: ask first with an approval card for risky
  steps, then keep this ledger beside the run so anything approved can
  still be reverted later.
