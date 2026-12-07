# Reasoning summary

A small card that explains how an agent spent its time on a single answer:
a bar split into one segment per step, the total time for each kind of
work, the models involved and the sources it looked at.

## When to use

- Showing how long an agent worked on one answer and where that time
  went: searching, analysing, writing code, testing
- Listing the models behind an answer with the effort, the work and the
  price of each
- A compact card beside an answer that explains how it was reached, with
  its steps and the material it read one click away

## When not to use

- A live working line while the answer is still streaming: use
  [`ThinkingIndicator`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/thinking_indicator.rs)
- Every span of a run, nested, on a time axis: use
  [`TraceTimeline`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/trace_timeline.rs)
- How a run's spending adds up, step by step: use
  [`CostBreakdownWaterfall`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/cost_breakdown_waterfall.rs)

## Installation

Add the kit and its extra components to your application. The card lives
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

Pass an id and the steps in order. Each step has an id, a kind and how
long it took; the built-in kinds are `search`, `analyze`, `code`, `test`,
`write` and `plan`.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::reasoning_summary::{ReasonStep, ReasoningSummary};

fn answer_card() -> impl IntoElement {
    ReasoningSummary::new(
        "refund-answer",
        [
            ReasonStep::new("plan", "plan")
                .label("Planned the lookup")
                .ms(700.),
            ReasonStep::new("orders", "search")
                .label("Looked up the order history")
                .ms(2_100.),
            ReasonStep::new("policy", "analyze")
                .label("Checked the refund policy")
                .ms(1_400.),
            ReasonStep::new("reply", "write")
                .label("Drafted the reply")
                .ms(1_300.),
        ],
    )
    .max_w(px(440.))
}
```

## Examples

### While it reasons

Set `running` on the card and on the step under way. Leave out the time of
that step and it counts up by itself; `estimate` draws a grey track for the
time likely left.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::reasoning_summary::{ReasonStep, ReasoningSummary};

fn still_working() -> impl IntoElement {
    ReasoningSummary::new(
        "migration-answer",
        [
            ReasonStep::new("read", "search")
                .label("Read the schema")
                .ms(1_600.),
            ReasonStep::new("write", "code")
                .label("Writing the migration")
                .running(true),
        ],
    )
    .running(true)
    .estimate(8_000.)
    .agent("migrator", None)
}
```

### Model details

Add the models that took part, and tie each step to one with `model`. A
model row shows its effort as four small bars, its role and its time;
pressing it opens its maker, tokens, cost and a note.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::reasoning_summary::{Effort, ReasonModel, ReasonStep, ReasoningSummary};

fn with_models() -> impl IntoElement {
    let models = [
        ReasonModel::new("planner", "Planner XL")
            .effort(Effort::High)
            .role("Planned and wrote")
            .provider("In-house")
            .tokens(18_400., 2_300.)
            .cost(0.042)
            .note("Picked for long context"),
        ReasonModel::new("runner", "Runner Mini")
            .effort(Effort::Low)
            .role("Ran the tests")
            .tokens(3_100., 400.)
            .cost(0.002),
    ];
    ReasoningSummary::new(
        "fix-answer",
        [
            ReasonStep::new("p", "plan").model("planner").ms(1_100.),
            ReasonStep::new("c", "code").model("planner").ms(2_700.),
            ReasonStep::new("t", "test").model("runner").ms(1_900.),
        ],
    )
    .models(models)
}
```

### Sources

`sources` takes the sources to list and, when there were more than you
pass, the full count.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::reasoning_summary::{ReasonSource, ReasonStep, ReasoningSummary};

fn with_sources() -> impl IntoElement {
    let sources = [
        ReasonSource::new("Handbook")
            .detail("Travel policy, section 4")
            .href("https://intranet.example/handbook"),
        ReasonSource::new("Expenses sheet").detail("March tab"),
    ];
    ReasoningSummary::new(
        "trip-answer",
        [ReasonStep::new("look", "search")
            .label("Searched travel rules")
            .ms(2_400.)],
    )
    .sources(sources, Some(37))
}
```

### Kinds of your own

`kind` names a kind of your own, or renames a built-in one, with an
optional colour and icon. A kind the card does not know is drawn in the
muted colour, named by its id.

```rust
use isonomic_ui::assets::IconName;
use isonomic_ui::*;
use isonomic_ui_extra::reasoning_summary::{ReasonStep, ReasoningSummary};

fn custom_kinds() -> impl IntoElement {
    ReasoningSummary::new(
        "tax-answer",
        [
            ReasonStep::new("sum", "calc")
                .label("Added up the receipts")
                .ms(900.),
            ReasonStep::new("cite", "read")
                .label("Read the tax guide")
                .ms(2_000.),
        ],
    )
    .kind(
        "calc",
        "Calculating",
        Some(hsla(0.08, 0.8, 0.55, 1.)),
        Some(IconName::Calculator),
    )
    .kind("read", "Reading", None, Some(IconName::Book))
}
```

## API reference

### ReasoningSummary

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `ReasoningSummary::new` | `(impl Into<ElementId>, impl IntoIterator<Item = ReasonStep>)` | none | The id that keeps the card's open lists, and every step in order; each becomes a bar segment sized by the time it took. |
| `ReasonStep::new` / `label` | `(id, kind)` / text | none | A step: its kind gives the colour and icon, and the label says what it did in the Steps list. |
| `ReasonStep::ms` / `running` | `f64` / `bool` | none | How long it took; a running step without a time counts up by itself. |
| `ReasonStep::model` | `impl Into<SharedString>` | none | Which model handled the step, by id, for highlighting and details. |
| `models` | `impl IntoIterator<Item = ReasonModel>` | none | One row each with mark, name, effort, role and time; pressing one opens its details. |
| `ReasonModel::effort` | `Effort` | `Medium` | `Low`, `Medium`, `High` or `Max`, shown as four small bars. |
| `ReasonModel::provider` / `tokens` / `cost` / `note` | text / `(f64, f64)` / `f64` / text | none | Its details: who makes it, tokens read and written, cost in dollars and why it was chosen. |
| `sources` | `(impl IntoIterator<Item = ReasonSource>, Option<usize>)` | none | The Sources list (name, detail, link) and the full count when there were more. |
| `running` | `bool` | `false` | Still reasoning: the header reads "Reasoning" and the mark twinkles. |
| `estimate` | `f64` | none | Likely total time in ms; the grey track shows what is probably left. |
| `kind` | `(id, label, Option<Hsla>, Option<IconName>)` | built-in kinds | A kind of your own, or a change to a built-in one. |
| `agent` | `(impl Into<SharedString>, Option<Hsla>)` | `"agent"` | The agent behind it: its id picks the pixel mark, the colour tints it. |
| `default_open` | `bool` | `false` | Opens the Steps list from the start. |
| Styled methods | `Styled` | none | Width and margins of the card. |

The helpers `format_ms`, `format_count` and `per_kind` are exported too, so
nearby text can show the same figures.

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Tab` | Moves between the kinds, the models, Sources and Steps |
| Arrow keys | Walk the kinds or the models, lighting up what belongs with the focused one |
| `Home` or `End` | Goes straight to the top or bottom entry of the kinds or models |
| `Enter` or `Space` | Toggles whatever the focused button controls: model details, sources or steps |
| `Escape` | Closes whatever is open |

## Accessibility

- The bar is exposed as an image whose name lists each kind's time, and every
  segment shows its step and time in a tooltip
- The kinds and the models are lists; each model, Sources and Steps is a
  button that reports whether it is expanded
- A status region says, for example, "Reasoned for 11s, 6 steps" once the
  reasoning is done
- Every kind has a name and an icon, and effort is part of each model's
  name, so colour never carries meaning by itself

## Motion

- The running segment grows as time passes, with a light sheen passing
  along it
- While it reasons, the agent's mark twinkles and the header gently pulses
- Pointing at a kind, a model or a segment fades the rest back
- With reduced motion on, nothing moves: things just appear

## Responsive behavior

- The card fills the width of its container; the kinds stay in two
  columns, and names end in an ellipsis before the times do
- Any long text in a row is cut short with an ellipsis, while the time
  next to it is never dropped
- Large figures are shortened to stay readable, as in "48K" tokens or
  "1h 05m"
- Broken data is handled: a time that is not a number counts as zero, and
  an unknown kind is drawn in the muted colour under its own id
- Colours come from the active theme and follow it between light and dark

## Notes

- Give every step and every model an id that stays the same between
  renders, so the running step keeps counting from where it was
- Write brief labels saying what was done, such as "Checked the refund
  policy", and word the step under way as happening now
- Give finished steps their `ms`; mark the one under way with `running`
  and no time
- Set `model` on each step so the highlighting and model details add up
- List only a few sources and give the total as the count

## Related

- [`ThinkingIndicator`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/thinking_indicator.rs):
  a working line with a timer while an answer is being prepared
- [`TraceTimeline`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/trace_timeline.rs):
  where the time of a run goes, span by span
- [`CostBreakdownWaterfall`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/cost_breakdown_waterfall.rs):
  the cost of a run as a waterfall of steps
- [`ModelPicker`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/model_picker.rs):
  the model menu of a chat
