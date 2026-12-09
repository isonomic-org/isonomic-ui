# Radio

Radio buttons let someone pick exactly one option out of a set that
excludes each other. Reach for them when every choice should be visible at
once and only one can be active.

The component never changes its own value. `on_change` reports the value
that was asked for; your view stores it and calls `cx.notify()`. `on_click`
is kept as an older name for the same handler, and whichever of the two you
call last is the one that stays.

## Import

```rust
use isonomic_ui::component::radio::{Radio, RadioGroup};
```

## Usage

### Basic radio button

```rust
use isonomic_ui::component::radio::Radio;
use isonomic_ui::*;

fn express() -> impl IntoElement {
    Radio::new("express")
        .label("Express delivery")
        .checked(false)
        .on_change(|checked, _window, _cx| {
            println!("asked to become {checked}");
        })
}
```

### Controlled radio button

Keep the checked flag in your view and write it back when a change is
requested.

```rust
use isonomic_ui::component::radio::Radio;
use isonomic_ui::*;

struct Newsletter {
    subscribed: bool,
}

impl Render for Newsletter {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Radio::new("newsletter")
            .label("Send me the monthly newsletter")
            .checked(self.subscribed)
            .on_change(cx.listener(|this, checked: &bool, _window, cx| {
                this.subscribed = *checked;
                cx.notify();
            }))
    }
}
```

### Radio group (recommended)

A `RadioGroup` takes care of exclusivity, the Tab order and the arrow keys.
It reports the index of the requested option.

```rust
use isonomic_ui::component::radio::RadioGroup;
use isonomic_ui::*;

struct Plan {
    tier: Option<usize>,
}

impl Render for Plan {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        RadioGroup::horizontal("tier")
            .children(["Free", "Team", "Business"])
            .selected_index(self.tier)
            .on_change(cx.listener(|this, ix: &usize, _window, cx| {
                this.tier = Some(*ix);
                cx.notify();
            }))
    }
}
```

### Sizes

`Radio` takes the kit's shared sizes through the `Sizable` trait.

```rust
use isonomic_ui::component::Sizable as _;
use isonomic_ui::component::radio::Radio;
use isonomic_ui::*;

fn tiny() -> impl IntoElement {
    Radio::new("tiny").label("Tiny").xsmall()
}

fn regular() -> impl IntoElement {
    Radio::new("regular").label("Regular")
}

fn big() -> impl IntoElement {
    Radio::new("big").label("Big").large()
}
```

### Disabled

A disabled radio is dimmed and ignores presses, whether or not it is
checked.

```rust
use isonomic_ui::component::radio::Radio;
use isonomic_ui::*;

fn sold_out() -> impl IntoElement {
    Radio::new("sold-out")
        .label("Large (sold out)")
        .disabled(true)
}

fn locked_choice() -> impl IntoElement {
    Radio::new("locked")
        .label("Billing set by your admin")
        .checked(true)
        .disabled(true)
}
```

### Label with extra content

Children go under the label, which suits a line of explanation.

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::radio::Radio;
use isonomic_ui::*;

fn with_hint(cx: &App) -> impl IntoElement {
    Radio::new("archive")
        .label("Archive old projects")
        .child(
            div()
                .text_color(cx.theme().muted_foreground)
                .child("Projects untouched for a year move to the archive."),
        )
        .w(px(320.))
}
```

### Custom tab order

A radio on its own can take a place in the Tab order, or be left out of it.

```rust
use isonomic_ui::component::radio::Radio;
use isonomic_ui::*;

fn third_in_line() -> impl IntoElement {
    Radio::new("third")
        .label("Reached third with Tab")
        .tab_index(3)
        .tab_stop(true)
}
```

## Radio Group Usage

### Horizontal layout

`horizontal` lays the options out in a row that wraps when it runs out of
room.

```rust
use isonomic_ui::component::radio::RadioGroup;
use isonomic_ui::*;

struct Rating {
    stars: Option<usize>,
}

impl Render for Rating {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        RadioGroup::horizontal("stars")
            .children(["One", "Two", "Three", "Four", "Five"])
            .selected_index(self.stars)
            .on_change(cx.listener(|this, ix: &usize, _window, cx| {
                this.stars = Some(*ix);
                cx.notify();
            }))
    }
}
```

### Vertical layout

`vertical`, like `new`, stacks the options. Pass `Radio` values when they
need their own ids or settings.

```rust
use isonomic_ui::component::radio::{Radio, RadioGroup};
use isonomic_ui::*;

fn region() -> impl IntoElement {
    RadioGroup::vertical("region")
        .child(Radio::new("eu").label("Europe"))
        .child(Radio::new("us").label("North America"))
        .child(Radio::new("ap").label("Asia Pacific"))
        .selected_index(Some(0))
}
```

### Styled radio group

The group implements `Styled`, so it can carry its own frame.

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::radio::RadioGroup;
use isonomic_ui::*;

fn framed(cx: &App) -> impl IntoElement {
    RadioGroup::vertical("paper")
        .w(px(240.))
        .p_3()
        .border_1()
        .border_color(cx.theme().border)
        .rounded(cx.theme().radius)
        .children(["A4", "Letter", "Legal"])
        .selected_index(Some(1))
}
```

### Disabled radio group

`disabled(true)` on the group disables every radio in it.

```rust
use isonomic_ui::component::radio::RadioGroup;
use isonomic_ui::*;

fn frozen() -> impl IntoElement {
    RadioGroup::vertical("frozen")
        .children(["Daily", "Weekly", "Monthly"])
        .selected_index(Some(2))
        .disabled(true)
}
```

## Keyboard

Tab treats a whole `RadioGroup` as a single stop. Focus arrives on the
checked radio (on the first enabled radio if none is checked yet), and
pressing Tab again leaves the group.

Within the group:

| Key | Action |
| --- | --- |
| `Down` / `Right` | Focuses and checks the next enabled radio. |
| `Up` / `Left` | Focuses and checks the previous enabled radio. |
| `Home` / `End` | Focuses and checks the first or last enabled radio. |
| `Space` | Checks the focused radio. |

The arrows step over disabled radios and wrap from one end to the other,
whatever the group's direction. Right-to-left layouts swap the meaning of
the Left and Right keys.

Each arrow press reports the newly chosen index through `on_change`, so a
group stays under your control: store the index and call `cx.notify()` just as for a click.

Inside a group the group sets the Tab order, which makes `tab_index` and
`tab_stop` meaningless for its members. On a radio by itself they still apply.

## API Reference

### Radio

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `new` | `impl Into<ElementId>` | none | A radio with its id. |
| `label` | `impl Into<Text>` | none | The text beside the circle. |
| `accessibility_label` | `impl Into<SharedString>` | the label | The name read out when the label is not plain text. |
| `checked` | `bool` | `false` | Whether it is checked. |
| `disabled` | `bool` | `false` | Dims it and ignores presses. |
| `on_change` | `Fn(&bool, &mut Window, &mut App)` | none | Receives the checked value that was asked for. |
| `tooltip` | `impl Into<SharedString>` | none | A tooltip on hover. |
| `tab_stop` | `bool` | `true` | Whether Tab stops on it. |
| `tab_index` | `isize` | `0` | Its place in the Tab order. |

### RadioGroup

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `new` / `vertical` | `impl Into<ElementId>` | none | A stacked group with nothing selected. |
| `horizontal` | `impl Into<ElementId>` | none | A group laid out in a row. |
| `layout` | `Axis` | `Axis::Vertical` | Chooses the direction from a setting. |
| `child` | `impl Into<Radio>` | none | Adds one option; text converts on its own. |
| `children` | `impl IntoIterator<Item = impl Into<Radio>>` | none | Adds several options. |
| `selected_index` | `Option<usize>` | `None` | The checked option. |
| `disabled` | `bool` | `false` | Disables every option. |
| `accessibility_label` | `impl Into<SharedString>` | the form field's label | The name of the group, such as "Delivery speed". |
| `on_change` | `Fn(&usize, &mut Window, &mut App)` | none | Receives the index that was asked for. |

### Styling

`Radio` and `RadioGroup` both implement `Styled` for layout and colour
changes.

`Radio` also implements `Sizable`:

- `xsmall()`: the smallest size
- `small()`: a compact size
- `medium()`: the default
- `large()`: a roomier size

Source: [`Radio`] and [`RadioGroup`].

[`Radio`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/radio.rs
[`RadioGroup`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/radio.rs

## Examples

### Preferences

Two groups side by side in a settings view, one stacked and one in a row.

```rust
use isonomic_ui::component::radio::{Radio, RadioGroup};
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

struct Display {
    density: Option<usize>,
    units: Option<usize>,
}

impl Render for Display {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let heading = |text: &'static str| {
            div()
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .child(text)
        };
        v_flex()
            .gap_5()
            .child(
                v_flex().gap_2().child(heading("Density")).child(
                    RadioGroup::vertical("density")
                        .child(Radio::new("compact").label("Compact"))
                        .child(Radio::new("cozy").label("Cozy"))
                        .selected_index(self.density)
                        .on_change(cx.listener(|this, ix: &usize, _window, cx| {
                            this.density = Some(*ix);
                            cx.notify();
                        })),
                ),
            )
            .child(
                v_flex().gap_2().child(heading("Units")).child(
                    RadioGroup::horizontal("units")
                        .children(["Metric", "Imperial"])
                        .selected_index(self.units)
                        .on_change(cx.listener(|this, ix: &usize, _window, cx| {
                            this.units = Some(*ix);
                            cx.notify();
                        })),
                ),
            )
    }
}
```

### A short survey

A scale from zero to ten fits a row of radios built from numbers.

```rust
use isonomic_ui::component::radio::RadioGroup;
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

struct Feedback {
    score: Option<usize>,
}

impl Render for Feedback {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .gap_3()
            .child("How likely are you to suggest this app to a friend?")
            .child(
                RadioGroup::horizontal("score")
                    .children((0..=10).map(|n| n.to_string()))
                    .selected_index(self.score)
                    .on_change(cx.listener(|this, ix: &usize, _window, cx| {
                        this.score = Some(*ix);
                        cx.notify();
                    })),
            )
    }
}
```

### Choosing a delivery option

Each option carries a second line that explains it.

```rust
use isonomic_ui::component::radio::{Radio, RadioGroup};
use isonomic_ui::component::{ActiveTheme as _, v_flex};
use isonomic_ui::*;

struct Delivery {
    choice: Option<usize>,
}

impl Render for Delivery {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let muted = cx.theme().muted_foreground;
        let option = |id: &'static str, title: &'static str, note: &'static str| {
            Radio::new(id)
                .label(title)
                .child(div().text_color(muted).child(note))
        };
        v_flex()
            .gap_4()
            .child(div().text_lg().child("How should we send it?"))
            .child(
                RadioGroup::vertical("delivery")
                    .child(option("standard", "Standard", "Three to five working days"))
                    .child(option("next-day", "Next day", "Order before 2 pm"))
                    .child(option("pickup", "Pick up", "Collect from the shop"))
                    .selected_index(self.choice)
                    .on_change(cx.listener(|this, ix: &usize, _window, cx| {
                        this.choice = Some(*ix);
                        cx.notify();
                    })),
            )
    }
}
```

## Best Practices

1. **Prefer a group**: use `RadioGroup` rather than loose `Radio`s whenever
   the choices exclude each other.
2. **Plain labels**: say exactly what each option means.
3. **A sensible default**: preselect an option, above all when an answer is
   required.
4. **A clear order**: sort by frequency, importance or the alphabet.
5. **Not too many**: two to seven options read well; beyond that, think of
   a select.
6. **Headings for several groups**: give each group a visible title.
7. **Direction**: rows suit a few short options, columns suit more or longer
   ones.
