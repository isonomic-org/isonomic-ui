# Option tree

`OptionTree` lays out a decision an agent should not make alone. The
question sits on the left, each option branches to the right, and what an
option leads to branches on from it. Every card says what would happen,
risky branches carry a flag with a short note, the agent's recommended
path is traced in the accent colour, and a person picks the way forward.

## When to use

- An agent reaches a fork it should not take by itself, and asks how to go
  on while showing what each way would change
- Back-office actions with little to look at, such as data clean-ups,
  refunds, rollouts or escalations, where the consequences are the content
- The agent leans one way yet the call is a person's: the recommended
  path is traced and every other option stays one press away

## When not to use

- Going through finished work one item after another, such as a diff, a
  draft mail or a refund: use the review queue workspace
- A single action to allow or refuse: use the approval card
- Several quick questions with two answers each: use the quick decision
  list
- An agent requesting permission for a tool or scope: use the permission
  prompt

## Installation

Add both crates to your application. The tree lives in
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

Give the tree an id, the question and its options as `Branch` values. Add
consequences to an option with `child`. Only the top-level options get a
"Pick this" button; `on_pick` receives the id of the option chosen.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::option_tree::{Branch, BranchRisk, OptionTree};

fn duplicate_customers() -> impl IntoElement {
    let options = vec![
        Branch::new(
            "merge",
            "Merge the 38 pairs",
            "One record per customer from tonight.",
        )
        .recommended()
        .child(
            Branch::new(
                "merge-history",
                "Order history is combined",
                "Nothing is lost.",
            )
            .recommended(),
        ),
        Branch::new(
            "flag",
            "Only tag them",
            "Support sees a hint on both records.",
        )
        .child(Branch::new(
            "flag-mail",
            "Mail still goes out twice",
            "Until someone acts.",
        )),
        Branch::new("delete", "Delete the newer copy", "The older record stays.").risk(
            BranchRisk::High,
            "Notes on the newer copy are gone for good",
        ),
    ];
    OptionTree::new(
        "dedupe",
        "38 customers appear twice. How should the clean-up handle them?",
        options,
    )
    .on_pick(|option, _window, _cx| println!("go with {option}"))
}
```

## Examples

### Only the options you list

The tree shows exactly the options you pass, with no free-text branch.
Keep it to two to four options so the cards stay readable side by side.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::option_tree::{Branch, OptionTree};

fn rollout() -> impl IntoElement {
    OptionTree::new(
        "rollout",
        "Error rate rose to 2% after the 10% rollout. Continue?",
        vec![
            Branch::new(
                "pause",
                "Pause at 10%",
                "Keep the current users on it, add no more.",
            )
            .recommended(),
            Branch::new(
                "revert",
                "Roll back",
                "Everyone returns to the previous build.",
            ),
        ],
    )
}
```

### Consequences several levels deep

A consequence can have consequences of its own, and risks rise into the
summary under the question: it counts how many options hold a high risk
anywhere below them. `Branch::worst_risk` gives you the same answer.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::option_tree::{Branch, BranchRisk, OptionTree};

fn refund() -> impl IntoElement {
    let full = Branch::new(
        "full",
        "Refund in full",
        "The customer gets 147 back today.",
    )
    .child(
        Branch::new(
            "full-stock",
            "Stock is written off",
            "The parcel was opened.",
        )
        .risk(BranchRisk::Some, "Lowers this month's margin")
        .child(
            Branch::new(
                "full-audit",
                "Audit sample grows",
                "Large write-offs are checked.",
            )
            .risk(BranchRisk::High, "Adds a manual review for finance"),
        ),
    );
    let credit = Branch::new("credit", "Store credit", "147 to spend within a year.").recommended();
    OptionTree::new(
        "refund",
        "Damaged parcel, opened. How should we refund?",
        vec![full, credit],
    )
}
```

### Drive it from outside

Keep the chosen option in your own view and pass it back with `chosen`: its
card gets a strong accent border and its button reads "Picked". Clearing it
with `None` lets the person choose again.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::option_tree::{Branch, OptionTree};

struct Escalation {
    chosen: Option<SharedString>,
}

impl Render for Escalation {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        OptionTree::new(
            "escalate",
            "The supplier missed two deadlines. Who should follow up?",
            vec![
                Branch::new("buyer", "The buyer", "A call today, notes in the ticket.")
                    .recommended(),
                Branch::new("legal", "Legal", "A formal letter by Friday."),
            ],
        )
        .chosen(self.chosen.clone())
        .on_pick(move |id, _window, cx| {
            view.update(cx, |this, cx| {
                this.chosen = Some(id.clone());
                cx.notify();
            })
        })
    }
}
```

## API reference

### OptionTree

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `new` | `(id, question, Vec<Branch>)` | none | A tree for one decision and its options. |
| `chosen` | `Option<SharedString>` | `None` | The id of the option picked; its card and button change to show it. |
| `on_pick` | `Fn(&SharedString, &mut Window, &mut App)` | none | Runs with the option's id when its "Pick this" button is pressed. |
| `Styled` methods | `StyleRefinement` | none | Size and place the card like any other element. |

## More props

### Branch

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `new` | `(id, label, detail)` | none | An option or a consequence: what it is, and what it leads to in a sentence. |
| `risk` | `(BranchRisk, impl Into<SharedString>)` | `None`, no note | Flags the branch, with the risk in a few words. |
| `recommended` | `()` | `false` | Puts the branch on the agent's recommended path, with a star and an accent line. |
| `child` | `Branch` | none | Adds what follows from it; call once per consequence. |
| `worst_risk` | `fn(&self) -> BranchRisk` | none | The highest risk anywhere in this branch. |

`BranchRisk` is `None`, `Some` for something worth knowing, shown in the
warning colour, or `High` for something that needs a second look, shown in
the danger colour.

[`OptionTree`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/option_tree.rs

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Tab` | Moves through the "Pick this" buttons in order |
| `Enter` / `Space` | Picks the focused option |

## Accessibility

- Every card is a group named by its label, its detail, its risk note and
  whether it is recommended
- Each pick button is named "Pick" followed by the option, and the chosen
  card is marked as selected
- Risks show a warning icon and words as well as a colour
- The connecting lines are borders with nothing to announce

## Motion

- The tree has no animation: picking an option changes its border and its
  button at once

## Responsive behavior

- The tree runs left to right: question, options, consequences, each card
  210 pixels wide
- When the branches are wider than the container, the tree scrolls sideways
  inside its card
- Colors come from the active theme, so light and dark themes work without
  extra setup

## Implementation notes

- Put a genuine question in one sentence and give between two and four
  options; each label names the action and each detail names the change
- Write details as plain consequences with numbers, and flag only what
  truly worries the agent, with a short note
- Mark at most one path as recommended, and its consequences along with it
  when they belong to the same route
- Not every option needs consequences; one without children ends there

## Related

- [Review queue workspace](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/review_queue_workspace.rs):
  what agents want to do, one item at a time, with approve and reject on
  single keys
- [Approval card](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/approval_card.rs):
  an agent asks before one action, with a risk badge and a countdown
- [Quick decision list](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/quick_decision_list.rs):
  open questions with two fast answers each
- [Agent run tree](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/agent_run_tree.rs):
  the lead agent and the helpers it started, updated live

## Guides

- Before an agent takes a step it cannot undo, show what each way would
  touch and how risky it is, and let a person choose
- Keep the decision in one place: when several are waiting, show one tree
  at a time and move to the next once it is answered
