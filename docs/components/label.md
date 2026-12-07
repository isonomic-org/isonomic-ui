# Label

A text element for form labels, captions and any short text, with an
optional muted second part, highlighting of matched text, masking of
sensitive values and every `Styled` text method.

## Import

```rust
use isonomic_ui::component::label::{HighlightsMatch, Label};
```

## Usage

### Basic Label

```rust
use isonomic_ui::component::label::Label;
use isonomic_ui::*;

fn plain() -> impl IntoElement {
    Label::new("Delivery address")
}
```

### Label with Secondary Text

`secondary` adds text after the label in the muted colour, which suits
marks such as "optional" or "required".

```rust
use isonomic_ui::component::label::Label;
use isonomic_ui::*;

fn optional_field() -> impl IntoElement {
    Label::new("Middle name").secondary("(optional)")
}

fn required_field() -> impl IntoElement {
    Label::new("Card number").secondary("(required)")
}
```

### Text Alignment

Text starts at the leading edge. Use the `Styled` alignment methods to
centre it or push it to the trailing edge.

```rust
use isonomic_ui::component::label::Label;
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

fn aligned() -> impl IntoElement {
    v_flex()
        .w(px(240.))
        .child(Label::new("Starts at the left"))
        .child(Label::new("Sits in the middle").text_center())
        .child(Label::new("Ends at the right").text_right())
}
```

### Text Highlighting

`highlights` marks matching text. Passing a string marks every
occurrence; `HighlightsMatch::Prefix` marks it only at the start. The
secondary text can be highlighted too.

```rust
use isonomic_ui::component::label::{HighlightsMatch, Label};
use isonomic_ui::*;

fn every_match() -> impl IntoElement {
    Label::new("tea, green tea, iced tea").highlights("tea")
}

fn leading_match() -> impl IntoElement {
    Label::new("Settings and more settings").highlights(HighlightsMatch::Prefix("Set".into()))
}

fn with_secondary() -> impl IntoElement {
    Label::new("Billing email")
        .secondary("(used for invoices)")
        .highlights("invoices")
}
```

### Color and Styling

```rust
use isonomic_ui::component::label::Label;
use isonomic_ui::component::{ActiveTheme as _, StyledExt as _};
use isonomic_ui::*;

fn tinted(cx: &App) -> impl IntoElement {
    Label::new("Synced").text_color(cx.theme().success)
}

fn heading() -> impl IntoElement {
    Label::new("Quarterly report")
        .text_size(px(22.))
        .font_semibold()
        .line_height(rems(1.6))
}
```

### Masked Labels

`masked(true)` draws the text as bullets, for balances, keys and other
values that should not be read over a shoulder.

```rust
use isonomic_ui::component::label::Label;
use isonomic_ui::*;

fn hidden_balance() -> impl IntoElement {
    Label::new("4,310.25 EUR").text_2xl().masked(true)
}

fn balance(masked: bool) -> impl IntoElement {
    Label::new("88.00 EUR").text_xl().masked(masked)
}
```

### Multi-line Text

Labels wrap within their parent's width.

```rust
use isonomic_ui::component::label::Label;
use isonomic_ui::*;

fn wrapping() -> impl IntoElement {
    div().w(px(220.)).child(
        Label::new(
            "Long captions break onto further lines once they run out of room in their column.",
        )
        .line_height(rems(1.7)),
    )
}
```

### Different Sizes

```rust
use isonomic_ui::component::label::Label;
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

fn sizes() -> impl IntoElement {
    v_flex()
        .child(Label::new("Twice extra large").text_2xl())
        .child(Label::new("Extra large").text_xl())
        .child(Label::new("Base, the default").text_base())
        .child(Label::new("Small").text_sm())
        .child(Label::new("Extra small").text_xs())
}
```

### Accessibility

To assistive technology each label is a node with the `Label` role, and
it reads the main and the secondary text together. A masked label, or an
empty one, has no node at
all, so hidden values never reach the accessibility tree.

A label's id comes from the line that calls `Label::new`, combined with
its text. Labels built on one line in a loop therefore stay distinct as
long as their text differs. When siblings may share the same text, or the
label is masked, give each one an id of its own:

```rust
use isonomic_ui::component::label::Label;
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

fn amounts(values: &[SharedString]) -> impl IntoElement {
    v_flex().children(
        values
            .iter()
            .enumerate()
            .map(|(row, value)| Label::new(value.clone()).masked(true).id(("amount", row))),
    )
}
```

Inside a parent with an id of its own, for example a list row, no extra
id is needed.

## API Reference

### Label

| Method | Description |
| --- | --- |
| `new(text)` | A label with this text. |
| `id(id)` | Sets the element id, for labels that would otherwise share one. |
| `secondary(text)` | Muted text after the label, such as an optional or required mark. |
| `masked(bool)` | Draws the text as bullets. |
| `highlights(match)` | Marks text that matches. |

### HighlightsMatch

| Variant | Description |
| --- | --- |
| `Full(text)` | Marks every occurrence. A plain string converts to this. |
| `Prefix(text)` | Marks the text only when the label starts with it. |

| Method | Description |
| --- | --- |
| `as_str()` | The text being matched. |
| `is_prefix()` | Whether this is a prefix match. |

### Styling Methods (from `Styled` and `StyledExt`)

| Method | Description |
| --- | --- |
| `text_color(color)` | Text colour. |
| `text_size(size)` | Font size. |
| `text_center()` / `text_right()` | Centres the text or aligns it to the right. |
| `font_semibold()` / `font_bold()` | Heavier weights, from the kit's `StyledExt`. |
| `line_height(height)` | Line height. |
| `text_xs()` / `text_sm()` / `text_base()` | Extra small, small and the default size. |
| `text_lg()` / `text_xl()` / `text_2xl()` | Large, extra large and twice extra large. |

Source: [`label.rs`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/label.rs)

## Examples

### Form Labels

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::label::Label;
use isonomic_ui::*;

fn must_fill(cx: &App) -> impl IntoElement {
    Label::new("Account holder")
        .secondary("*")
        .text_color(cx.theme().danger)
}

fn may_skip() -> impl IntoElement {
    Label::new("Company").secondary("(optional)")
}

fn with_hint() -> impl IntoElement {
    Label::new("Passphrase").secondary("(at least twelve characters)")
}
```

### Search Highlighting

Feed the label whatever the person typed in a search field.

```rust
use isonomic_ui::component::label::Label;
use isonomic_ui::*;

fn result_row(title: SharedString, typed: SharedString) -> impl IntoElement {
    Label::new(title).highlights(typed)
}
```

### Sensitive Information

Keep the masked flag in your view and flip it from a button.

```rust
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::component::label::Label;
use isonomic_ui::component::{IconName, h_flex};
use isonomic_ui::*;

struct Balance {
    hidden: bool,
}

impl Render for Balance {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        h_flex()
            .gap_2()
            .child(Label::new("12,640.00 EUR").text_2xl().masked(self.hidden))
            .child(
                Button::new("show-balance")
                    .ghost()
                    .icon(if self.hidden {
                        IconName::Eye
                    } else {
                        IconName::EyeOff
                    })
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.hidden = !this.hidden;
                        cx.notify();
                    })),
            )
    }
}
```

### Multi-language Support

Any Unicode text works, as long as the font has the characters.

```rust
use isonomic_ui::component::label::Label;
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

fn languages() -> impl IntoElement {
    v_flex()
        .child(Label::new("Добро пожаловать"))
        .child(Label::new("مرحبا بك"))
        .child(Label::new("환영합니다"))
}
```

### Status Indicators

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::label::Label;
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

fn statuses(cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    v_flex()
        .child(Label::new("Payment received").text_color(theme.success))
        .child(Label::new("Awaiting signature").text_color(theme.warning))
        .child(Label::new("Upload rejected").text_color(theme.danger))
}
```

### Custom Layouts

```rust
use isonomic_ui::component::label::Label;
use isonomic_ui::component::{StyledExt as _, h_flex, v_flex};
use isonomic_ui::*;

fn summary_row() -> impl IntoElement {
    h_flex()
        .justify_between()
        .child(Label::new("Subtotal"))
        .child(Label::new("318.40 EUR").font_semibold())
}

fn contact_card() -> impl IntoElement {
    v_flex()
        .gap_1()
        .child(Label::new("Owner").font_semibold())
        .child(Label::new("Priya Natarajan"))
        .child(Label::new("Phone").font_semibold())
        .child(Label::new("+44 20 7946 0018"))
}
```
