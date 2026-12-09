# NumberInput

A field made for numbers. It has its own plus and minus buttons, keeps the
value between an optional lowest and highest value, steps by any amount you
choose and can group digits with a thousands separator while people type.

## Import

```rust
use isonomic_ui::component::input::{
    InputState, MaskPattern, NumberInput, NumberInputEvent, NumberStep, StepAction,
};
```

## Usage

The text and the number rules live in an `InputState` entity that the view
owns; `NumberInput` is the element that draws it. Each example below keeps
the state on a view and renders it.

### Basic number input

```rust
use isonomic_ui::component::input::{InputState, NumberInput};
use isonomic_ui::*;

struct Guests {
    count: Entity<InputState>,
}

impl Guests {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let count = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Number of guests")
                .default_value("2")
        });
        Self { count }
    }
}

impl Render for Guests {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        NumberInput::new(&self.count).w(px(200.))
    }
}
```

### Input restriction and normalization

Out of the box the field only takes something shaped like a number: an
optional `+` or `-` sign, digits and at most one decimal point, such as
`-0.75`. Anything else is refused, whether typed or pasted.

Wide digits from East Asian input methods are turned into plain ones as you
type:

- `４２` becomes `42`
- `＋` and `－` become `+` and `-`
- `．` and `。` become `.`

A value that starts with the decimal point, like `.25`, is accepted and read
as `0.25`, so clearing the whole-number part of `3.25` leaves `.25` in place.

Call `set_mask_pattern(MaskPattern::None, window, cx)` on the state to lift
the default rule. For a stricter rule, hand the state a check of your own,
here whole numbers without a sign:

```rust
use isonomic_ui::component::input::{InputState, NumberInput};
use isonomic_ui::*;

struct Seats {
    seats: Entity<InputState>,
}

impl Seats {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let seats = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Seats")
                .validate(|text, _cx| text.chars().all(|c| c.is_ascii_digit()))
        });
        Self { seats }
    }
}

impl Render for Seats {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        NumberInput::new(&self.seats)
    }
}
```

`pattern` takes a regular expression for the same purpose.

### With min, max and step

Unless told otherwise the state steps by 1: the Up and Down keys and the two
buttons change the value and emit `InputEvent::Change`. `min` and `max`
bound the range, and `step` sets another amount.

If you would rather handle every step yourself, call
`state.set_step(None, window, cx)`; the state then only emits
`NumberInputEvent::Step`.

While someone is typing, a value outside the range stays as typed; it is
pulled back inside when the field loses focus. A step that cannot move the
value the requested way does nothing, and its button stays greyed out
until either the value or the bounds move. When there is a lower bound, Down on an empty
field leaves it empty while Up puts a value inside the range.

```rust
use isonomic_ui::component::input::{InputState, NumberInput};
use isonomic_ui::*;

struct Volume {
    level: Entity<InputState>,
}

impl Volume {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let level = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value("30")
                .step(10.)
                .min(0.)
                .max(120.)
        });
        Self { level }
    }
}

impl Render for Volume {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        NumberInput::new(&self.level).w(px(160.))
    }
}
```

### Dynamic step

`step_by` works the step out from the current value and the direction, for
instance a step that grows with the value. Because the right amount can
differ on each side of a threshold, the closure is told which way the step
goes, and it also gets `&mut App` to read other entities. Here stepping is
by 1 below 10 and by 5 from there on:

```rust
use isonomic_ui::component::input::{InputState, NumberInput, StepAction};
use isonomic_ui::*;

struct Timeout {
    seconds: Entity<InputState>,
}

impl Timeout {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let seconds = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value("8")
                .min(1.)
                .step_by(|value, direction, _cx| {
                    let small = match direction {
                        StepAction::Increment => value < 10.,
                        StepAction::Decrement => value <= 10.,
                    };
                    if small { 1. } else { 5. }
                })
        });
        Self { seconds }
    }
}

impl Render for Timeout {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        NumberInput::new(&self.seconds)
    }
}
```

`set_step` swaps the strategy later:

```rust
use isonomic_ui::component::input::{InputState, NumberStep};
use isonomic_ui::*;

fn fine_steps(state: &Entity<InputState>, window: &mut Window, cx: &mut App) {
    state.update(cx, |state, cx| {
        state.set_step(NumberStep::Fixed(0.25), window, cx);
    });
}

fn coarse_above_hundred(state: &Entity<InputState>, window: &mut Window, cx: &mut App) {
    let rule = NumberStep::by_value(|value, _, _| if value >= 100. { 50. } else { 10. });
    state.update(cx, |state, cx| state.set_step(rule, window, cx));
}

fn steps_by_hand(state: &Entity<InputState>, window: &mut Window, cx: &mut App) {
    state.update(cx, |state, cx| state.set_step(None, window, cx));
}
```

### With number formatting

`MaskPattern::Number` groups the digits and fixes the number of decimals:

```rust
use isonomic_ui::component::input::{InputState, MaskPattern, NumberInput};
use isonomic_ui::*;

struct Budget {
    budget: Entity<InputState>,
}

impl Budget {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let budget = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Budget")
                .mask_pattern(MaskPattern::Number {
                    separator: Some(' '),
                    fraction: Some(2),
                })
                .default_value("15000")
        });
        Self { budget }
    }
}

impl Render for Budget {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        NumberInput::new(&self.budget)
    }
}
```

### Different sizes

```rust
use isonomic_ui::component::Sizable as _;
use isonomic_ui::component::input::{InputState, NumberInput};
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

fn three_sizes(state: &Entity<InputState>) -> impl IntoElement {
    v_flex()
        .gap_2()
        .child(NumberInput::new(state).small())
        .child(NumberInput::new(state))
        .child(NumberInput::new(state).large())
}
```

### Stepper buttons

The plus and minus buttons show by default. `stepper(false)` hides them,
and the arrow keys still step the value:

```rust
use isonomic_ui::component::input::{InputState, NumberInput};
use isonomic_ui::*;

fn keys_only(state: &Entity<InputState>) -> impl IntoElement {
    NumberInput::new(state).stepper(false)
}
```

### With prefix and suffix

```rust
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::component::input::{InputState, NumberInput};
use isonomic_ui::component::{IconName, Sizable as _};
use isonomic_ui::*;

fn in_euros(state: &Entity<InputState>) -> impl IntoElement {
    NumberInput::new(state).prefix(div().child("€"))
}

fn with_help(state: &Entity<InputState>) -> impl IntoElement {
    NumberInput::new(state).suffix(
        Button::new("rate-help")
            .ghost()
            .xsmall()
            .icon(IconName::Info),
    )
}
```

### Disabled state

```rust
use isonomic_ui::component::Disableable as _;
use isonomic_ui::component::input::{InputState, NumberInput};
use isonomic_ui::*;

fn locked(state: &Entity<InputState>) -> impl IntoElement {
    NumberInput::new(state).disabled(true)
}
```

### Invalid state

`invalid(true)` paints the ring and fill in the danger colour. Put the
explanation next to the field.

```rust
use isonomic_ui::component::input::{InputState, NumberInput};
use isonomic_ui::*;

fn out_of_stock(state: &Entity<InputState>, too_many: bool) -> impl IntoElement {
    NumberInput::new(state).invalid(too_many)
}
```

### Accessible name

The field shows no text of its own, so a screen reader cannot tell it from
the next one. Give it a name with `accessibility_label`, usually the words of
the label shown beside it; nothing visible changes:

```rust
use isonomic_ui::component::input::{InputState, NumberInput};
use isonomic_ui::*;

fn named(state: &Entity<InputState>) -> impl IntoElement {
    NumberInput::new(state).accessibility_label("Line height")
}
```

Inside a form field with a text label, the field's label is the default name.
The step buttons are named after the field, as "Decrease Line height" and
"Increase Line height"; a field with no name keeps "Decrement" and
"Increment". Both are translated with the rest of the library's text.

### Without default styling

`appearance(false)` drops the border and background, so a surrounding
container can draw its own:

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::input::{InputState, NumberInput};
use isonomic_ui::*;

fn on_a_tile(state: &Entity<InputState>, cx: &App) -> impl IntoElement {
    div()
        .p_1()
        .bg(cx.theme().muted)
        .rounded(cx.theme().radius)
        .child(NumberInput::new(state).appearance(false))
}
```

### Handle number input events

Subscribe to `InputEvent::Change` to read every new value. After
`set_step(None, ...)`, subscribe to `NumberInputEvent::Step` as well and
write the new value back yourself:

```rust
use isonomic_ui::component::input::{InputEvent, InputState, NumberInputEvent, StepAction};
use isonomic_ui::*;

struct Score {
    field: Entity<InputState>,
    score: i32,
    _subscriptions: Vec<Subscription>,
}

impl Score {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let field = cx.new(|cx| InputState::new(window, cx).default_value("0"));
        field.update(cx, |state, cx| state.set_step(None, window, cx));
        let typed = cx.subscribe_in(&field, window, |this, field, event: &InputEvent, _, cx| {
            if let InputEvent::Change = event
                && let Ok(score) = field.read(cx).value().parse::<i32>()
            {
                this.score = score;
            }
        });
        let stepped = cx.subscribe_in(
            &field,
            window,
            |this, field, event: &NumberInputEvent, window, cx| {
                let NumberInputEvent::Step(direction) = event;
                this.score += match direction {
                    StepAction::Increment => 3,
                    StepAction::Decrement => -3,
                };
                let text = this.score.to_string();
                field.update(cx, |state, cx| state.set_value(text, window, cx));
            },
        );
        Self {
            field,
            score: 0,
            _subscriptions: vec![typed, stepped],
        }
    }
}
```

## API Reference

### NumberInput

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `new` | `&Entity<InputState>` | none | Creates the field for a state the view owns. |
| `placeholder` | `impl Into<SharedString>` | `""` | Text shown while the field is empty. |
| `small` / `large` / `with_size` | `Sizable` | medium | The field's size. |
| `prefix` | `impl IntoElement` | none | Content before the number, such as a currency sign. |
| `suffix` | `impl IntoElement` | none | Content after the number, such as a unit or a button. |
| `stepper` | `bool` | `true` | Shows or hides the plus and minus buttons. |
| `appearance` | `bool` | `true` | `false` removes the border and background. |
| `invalid` | `bool` | `false` | Draws the field in the danger colour. |
| `accessibility_label` | `impl Into<SharedString>` | none | The name screen readers announce. |
| `disabled` | `bool` | `false` | Refuses input and stepping. |

### NumberInputEvent

| Event | Description |
| --- | --- |
| `Step(StepAction)` | A button or arrow key asked for a step. Sent only when the state has no step, after `set_step(None, ...)`. |

### StepAction

| Variant | Description |
| --- | --- |
| `Increment` | The value should go up |
| `Decrement` | The value should go down |

### InputState, number methods

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `step` | `impl Into<NumberStep>` | `1.0` | Fixed amount for each built-in step. |
| `step_by` | `Fn(f64, StepAction, &mut App) -> f64` | none | Works out each step from the value and the direction. |
| `min` / `max` | `f64` | none | Bounds used when stepping and when the field loses focus. |
| `set_step` | `impl Into<Option<NumberStep>>` | none | Changes the strategy later; `None` hands stepping to you. |
| `set_min` / `set_max` | `Option<f64>` | none | Change the bounds later. |
| `validate` | `Fn(&str, &mut App) -> bool` | none | Refuses edits that fail your check. |
| `pattern` | `regex::Regex` | none | Refuses edits that do not match the expression. |
| `mask_pattern` | `impl Into<MaskPattern>` | number | Grouping and decimals, through `MaskPattern::Number`. |
| `value` | `-> SharedString` | none | The text as shown, separators included. |
| `unmask_value` | `-> SharedString` | none | The bare number without separators. |

### MaskPattern::Number

| Field | Description | Type |
| --- | --- | --- |
| `separator` | Character placed between groups of three digits | `Option<char>` |
| `fraction` | How many digits follow the decimal point | `Option<usize>` |

## Keyboard Navigation

| Key | Action |
| --- | --- |
| `↑` | Step the value up |
| `↓` | Step the value down |
| `Tab` | Move to the next control |
| `Shift+Tab` | Move to the previous control |
| `Enter` | Emits `InputEvent::PressEnter`, for example to confirm a form |

## Examples

### Point counter

A counter that changes by one and lets the view keep the number as an
integer:

```rust
use isonomic_ui::component::input::{InputState, NumberInput, NumberInputEvent, StepAction};
use isonomic_ui::*;

struct Points {
    field: Entity<InputState>,
    points: i64,
    _steps: Subscription,
}

impl Points {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let field = cx.new(|cx| InputState::new(window, cx).placeholder("Points"));
        field.update(cx, |state, cx| state.set_step(None, window, cx));
        let steps = cx.subscribe_in(&field, window, Self::on_step);
        Self {
            field,
            points: 0,
            _steps: steps,
        }
    }

    fn on_step(
        &mut self,
        field: &Entity<InputState>,
        event: &NumberInputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let NumberInputEvent::Step(direction) = event;
        self.points = match direction {
            StepAction::Increment => self.points.saturating_add(1),
            StepAction::Decrement => self.points.saturating_sub(1),
        };
        let shown = self.points.to_string();
        field.update(cx, |state, cx| state.set_value(shown, window, cx));
    }
}

impl Render for Points {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        NumberInput::new(&self.field)
    }
}
```

### Price field

A price with two decimals and grouped thousands, with the currency shown
inside the field:

```rust
use isonomic_ui::component::input::{InputState, MaskPattern, NumberInput};
use isonomic_ui::*;

struct Price {
    amount: Entity<InputState>,
}

impl Price {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let amount = cx.new(|cx| {
            InputState::new(window, cx)
                .min(0.)
                .placeholder("Price")
                .mask_pattern(MaskPattern::Number {
                    separator: Some(','),
                    fraction: Some(2),
                })
        });
        Self { amount }
    }

    fn cents(&self, cx: &App) -> Option<i64> {
        let bare = self.amount.read(cx).unmask_value();
        bare.parse::<f64>()
            .ok()
            .map(|value| (value * 100.).round() as i64)
    }
}

impl Render for Price {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        NumberInput::new(&self.amount).prefix(div().child("$"))
    }
}
```

### Limited quantity

With a range set, the state steps and clamps on its own; no events needed:

```rust
use isonomic_ui::component::Sizable as _;
use isonomic_ui::component::input::{InputState, NumberInput};
use isonomic_ui::*;

struct Tickets {
    tickets: Entity<InputState>,
}

impl Tickets {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let tickets = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value("1")
                .min(1.)
                .max(8.)
        });
        Self { tickets }
    }
}

impl Render for Tickets {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        NumberInput::new(&self.tickets).small()
    }
}
```

### Decimal steps

Stepping by a fraction keeps the decimals tidy: `1.4` goes to `1.5`, never
to a long run of digits from floating-point rounding.

```rust
use isonomic_ui::component::input::{InputState, NumberInput};
use isonomic_ui::*;

struct Ratio {
    ratio: Entity<InputState>,
}

impl Ratio {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let ratio = cx.new(|cx| InputState::new(window, cx).default_value("1.4").step(0.1));
        Self { ratio }
    }
}

impl Render for Ratio {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        NumberInput::new(&self.ratio)
    }
}
```

## Best Practices

1. **Check again on save**: the field only shapes what is typed; check the
   number again where it is stored
2. **Bound the range**: set `min` and `max` whenever some values make no sense
3. **Pick a natural step**: match `step` to how people think about the value
4. **Explain mistakes**: pair `invalid(true)` with a short message
5. **Format the same way everywhere**: use one `MaskPattern` for one kind of
   amount across the application
6. **Keep heavy work out of steps**: if each step triggers costly work, delay
   it until the stepping stops
7. **Name every field**: use a visible label or `accessibility_label`
