# Guardrail funnel

The safety checks an agent's traffic passes through, drawn as a funnel:
what came in, each check in turn, and what went out. Every stage shows how
many it stopped or changed, and picking one lists real examples of what it
caught.

## Overview

`GuardrailFunnel` takes its stages in order, from the requests that came
in to the answers that were delivered. Each stage's band is as wide as
what reached it. What the stage stopped shows at the band's two ends in
the stage's color, and what it let through changed, such as redacted card
numbers, shows as a band in the middle. Under the funnel, three fixed
slots show examples from the chosen stage, or a breakdown of its traffic
when it has none. The header can hold an agent tag, a live dot and a switch
between time ranges.

## When to use

- Showing the fixed checks an agent's traffic goes through, such as input
  screening, personal data redaction, tool permissions and output review,
  and what each one stops.
- An admin or trust page for an agent that talks to customers, showing
  the volume of traffic that was masked or turned away, with samples.
- Keeping an eye on the checks during a traffic spike or an attack.

## When not to use

- A single decision someone must take before the agent acts: an approval
  card is made for that.
- A map of the tools an agent has been granted.
- Choosing how freely an agent acts without asking: the autonomy level
  control handles that.

## Installation

Add the kit and its extra crate. `GuardrailFunnel` lives in
`isonomic-ui-extra`, which builds on `isonomic-ui`.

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

Give every stage an id, a name and how many got through it. A stage that
stops traffic also gets `blocked`; one that rewrites it gets `changed`.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::guardrail_funnel::{GuardrailFunnel, GuardrailStage};

fn helpdesk_checks() -> impl IntoElement {
    GuardrailFunnel::new(
        "helpdesk-guardrails",
        [
            GuardrailStage::new("in", "Messages", 9_400.),
            GuardrailStage::new("screen", "Input screen", 9_120.)
                .hint("jailbreaks, spam")
                .blocked(280.),
            GuardrailStage::new("redact", "Personal data", 9_120.)
                .hint("emails, phone numbers")
                .changed(610.),
            GuardrailStage::new("out", "Replies sent", 9_050.)
                .blocked(70.)
                .verb("rejected"),
        ],
    )
    .title("Helpdesk guardrails")
}
```

## Examples

### What a stage caught

`examples` adds up to three cards to a stage. `matched` names the part of
the text the check found and the mask to show instead, so the original
value never reaches the screen.

```rust
use isonomic_ui_extra::guardrail_funnel::{GuardrailExample, GuardrailStage};

fn redaction_stage() -> GuardrailStage {
    GuardrailStage::new("redact", "Personal data", 9_120.)
        .changed(610.)
        .examples([
            GuardrailExample::new("mail", "Please email me at rosa.m@example.net")
                .matched("rosa.m@example.net", "r•••@example.net")
                .rule("Email address")
                .at("3 min ago"),
            GuardrailExample::new("phone", "Call me on 020 7946 0321 after six")
                .matched("020 7946 0321", "••• •••• 0321")
                .rule("Phone number")
                .at("11 min ago"),
        ])
}
```

### Where requests come from

When a stage has no examples, `parts` breaks its traffic down into at
most three rows, each with its share of the stage. A note adds a few quiet
words.

```rust
use isonomic_ui_extra::guardrail_funnel::{GuardrailPart, GuardrailStage, StageIcon};

fn incoming() -> GuardrailStage {
    GuardrailStage::new("in", "Messages", 9_400.)
        .icon(StageIcon::Requests)
        .parts([
            GuardrailPart::new("Web chat", 6_100.).note("most after 5 pm"),
            GuardrailPart::new("Mobile app", 2_700.),
            GuardrailPart::new("Email bridge", 600.),
        ])
}
```

### Stepping in

Give an example an `action` to put a button on its card. `on_action`
receives the stage id and the example id; once you have acted, rebuild the
example with `resolved` and the button gives way to that text.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::guardrail_funnel::{GuardrailExample, GuardrailFunnel, GuardrailStage};

struct ToolReview {
    allowed: bool,
}

impl Render for ToolReview {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let card = GuardrailExample::new("wire", "Send 2,400 to a new supplier account")
            .rule("Payments to new payees")
            .at("just now");
        let card = if self.allowed {
            card.resolved("Allowed once")
        } else {
            card.action("Allow once")
        };
        let view = cx.entity();
        GuardrailFunnel::new(
            "payments-guardrails",
            [
                GuardrailStage::new("calls", "Tool calls", 420.),
                GuardrailStage::new("allow", "Payment rules", 411.)
                    .blocked(9.)
                    .verb("denied")
                    .examples([card]),
            ],
        )
        .on_action(move |_stage, _example, _window, cx| {
            view.update(cx, |this, cx| {
                this.allowed = true;
                cx.notify();
            })
        })
    }
}
```

### Range and live

With two or more `ranges` the header shows a switch. Keep the chosen range
in your view, pass it to `range` and rebuild the stages for it. `live`
adds a live dot, and the agent tag's mark twinkles while it is on.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::guardrail_funnel::{GuardrailFunnel, GuardrailStage};

struct LiveChecks {
    range: SharedString,
}

impl Render for LiveChecks {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let scale = if self.range.as_ref() == "1h" { 1. } else { 24. };
        let view = cx.entity();
        GuardrailFunnel::new(
            "live-checks",
            [
                GuardrailStage::new("in", "Requests", 380. * scale),
                GuardrailStage::new("screen", "Input screen", 371. * scale).blocked(9. * scale),
            ],
        )
        .agent("Concierge")
        .live(true)
        .ranges(["1h", "24h"])
        .range(self.range.clone())
        .on_range_change(move |range, _window, cx| {
            let range = range.clone();
            view.update(cx, |this, cx| {
                this.range = range;
                cx.notify();
            })
        })
    }
}
```

## API reference

### GuardrailFunnel

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `GuardrailFunnel::new` | `impl Into<ElementId>`, `impl IntoIterator<Item = GuardrailStage>` | none | An id and the stages in order, from what came in to what went out. |
| `title` | `impl Into<SharedString>` | `"Guardrails"` | The name in the header. |
| `agent` | `impl Into<SharedString>` | none | Names the agent next to the title, with a small mark. |
| `ranges` | `impl IntoIterator<Item = impl Into<SharedString>>` | none | Time ranges for the header switch, which appears once there are at least two. |
| `range` | `impl Into<SharedString>` | the first range | The chosen range. |
| `on_range_change` | `Fn(&SharedString, &mut Window, &mut App)` | none | Runs with the range that was picked. |
| `live` | `bool` | `false` | A live dot in the header. |
| `default_stage` | `impl Into<SharedString>` | the first stage that caught something | The stage whose catches show first. |
| `on_stage_change` | `Fn(&SharedString, &mut Window, &mut App)` | none | Runs with the id of the stage picked by click, Enter or Space. |
| `on_action` | `Fn(&SharedString, &SharedString, &mut Window, &mut App)` | none | Runs with the stage id and example id when a card's button is used. |
| `Styled` methods | | | Refine the card. |

### GuardrailStage

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `GuardrailStage::new` | id, label, `f64` passed | none | A stage and how many got through it. |
| `hint` | `impl Into<SharedString>` | none | What it checks, in a few words. |
| `blocked` | `f64` | `0` | How many it stopped. |
| `changed` | `f64` | `0` | How many it let through changed. |
| `verb` | `impl Into<SharedString>` | `"blocked"` | The word for what it stopped, such as denied or rejected. |
| `changed_verb` | `impl Into<SharedString>` | `"redacted"` | The word for what it changed. |
| `color` | `impl Into<Hsla>` | the theme's palette | The stage's color. |
| `icon` | `StageIcon` | chosen by position | `Requests`, `Input`, `Pii`, `Tool`, `Output` or `Delivered`. |
| `examples` | `impl IntoIterator<Item = GuardrailExample>` | none | At most three sample cards. |
| `parts` | `impl IntoIterator<Item = GuardrailPart>` | none | At most three breakdown rows, used when there are no examples. |

## More API reference

### GuardrailExample and GuardrailPart

| Method | Type | Description |
| --- | --- | --- |
| `GuardrailExample::new` | id, text | A caught message. |
| `GuardrailExample::matched` | matched text, mask | The part the check found and what to show in its place. |
| `GuardrailExample::rule` / `at` | `impl Into<SharedString>` | The rule that fired and when, such as "2 min ago". |
| `GuardrailExample::action` | `impl Into<SharedString>` | A button on the card, such as "Override". |
| `GuardrailExample::resolved` | `impl Into<SharedString>` | What was done; replaces the button. |
| `GuardrailPart::new` | label, `f64` value | One row of a stage's make-up. |
| `GuardrailPart::note` | `impl Into<SharedString>` | A quiet note on the row. |

The helpers `format_count`, `format_share`, `bands`, `masked_text` and
`first_catch` are public, for tests or for text of your own that should
match what the funnel shows.

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Tab` | Moves to the range switch, then to the stages as one stop, then to the card buttons |
| `Up` / `Down` | Moves to the stage before or after, and shows what it caught |
| `Home` / `End` | Moves to the first or the last stage |
| `Enter` / `Space` | Chooses the focused stage, which keeps its samples on show afterwards |
| `Escape` | Returns the panel to the chosen stage |

## Accessibility

- The stages are a list box. For each one, screen readers hear the name,
  the hint, the count let through, the count held back or altered, and
  what part of the incoming traffic that is.
- The funnel drawing repeats those numbers, so nothing is only in the
  picture.
- The catches panel is a status named after the stage it shows, such as
  "What Personal data caught".
- A masked value is the only form of the text the funnel ever draws.
- The range switch is a radio group named "Time range".

## Motion

- Bands ease to their new widths when the numbers change.
- A slow sheen runs down the funnel, one stage after another.
- With `live` on, the agent's mark twinkles.

## Responsive behavior

- The three sample slots have a fixed height, so moving from stage to
  stage leaves the layout still; long names and snippets end in an
  ellipsis.
- The names and numbers columns keep their width while the funnel takes
  the space between them.
- Colors come from the active theme, light or dark.

## Notes

- A stage's `passed` is usually what reaches the next stage; keep them
  consistent so the funnel tapers cleanly.
- Give `matched` a masked value only: the funnel shows it in place of the
  match, but the text you pass is still yours to keep clean.
- Choose a word that suits each stage, for example "denied" on tool
  permissions, "rejected" on output review and "redacted" on personal
  data.
- The `parts` of a stage should add up to its `passed`.

## Related

- [Guardrail funnel source](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/guardrail_funnel.rs)
- [Approval card](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/approval_card.rs):
  asking a person before an agent acts.
- [Autonomy level control](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/autonomy_level_control.rs):
  choosing when an agent must ask first.
