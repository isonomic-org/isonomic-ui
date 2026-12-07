# Text reveal

Text that arrives one piece at a time, a word or a letter at once. Every
piece fades in while it rises a short way into place, a moment after
the one before it, so a sentence reads itself out as it appears.

## When to use

- A headline or short introduction on a welcome or empty screen
- A sentence you want read in order, such as a greeting, a promise or a
  quote

## When not to use

- Long paragraphs, or text that must be readable immediately: waiting for
  words wears thin quickly
- Text that changes often, such as live figures: each change of id plays
  the whole reveal again
- An assistant's answer as it streams in: show the text as it arrives
  instead

## Installation

Text reveal lives in the `isonomic-ui-extra` crate, next to the kit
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

Give the reveal an id and its text. It starts the first time it is drawn,
and the id keeps it from starting again on later frames.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::text_reveal::TextReveal;

fn welcome() -> impl IntoElement {
    TextReveal::new("welcome", "Good to see you again.").text_2xl()
}
```

Letter by letter, slower, and after a short pause:

```rust
use std::time::Duration;

use isonomic_ui::*;
use isonomic_ui_extra::text_reveal::{RevealBy, TextReveal};

fn tagline() -> impl IntoElement {
    TextReveal::new("tagline", "Plans that keep up with you")
        .by(RevealBy::Char)
        .stagger(Duration::from_millis(25))
        .delay(Duration::from_millis(300))
        .duration(Duration::from_millis(900))
        .text_xl()
}
```

To play it again, for example when a new greeting comes in, draw it under
a new id:

```rust
use isonomic_ui::*;
use isonomic_ui_extra::text_reveal::TextReveal;

struct Greeting {
    round: usize,
    line: SharedString,
}

impl Render for Greeting {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        TextReveal::new(("greeting", self.round), self.line.clone())
    }
}
```

## API reference

### TextReveal

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `new` | `(impl Into<ElementId>, impl Into<SharedString>)` | none | An id that keeps the reveal from replaying, and the text to show. |
| `by` | `RevealBy` | `RevealBy::Word` | `Word` reveals word by word; `Char` reveals letter by letter. |
| `stagger` | `Duration` | 40 ms | Time between the start of one piece and the next. |
| `delay` | `Duration` | none | Wait before the first piece. |
| `duration` | `Duration` | 700 ms | Time each piece takes to arrive. |

The reveal implements `Styled`, so size, weight and colour are set on it
like on any text element. The module also exports `pieces`, which splits
text the way the reveal does, and `arrived`, how far one piece is along at
a given moment.

## Accessibility

- The reveal is a label whose name is the whole sentence, so a screen
  reader hears it at once instead of piece by piece
- Words never break in the middle, letters stay inside their word, and
  lines wrap between words like normal text

## Motion

- Each piece fades in as it rises about a third of the font size, easing
  out quickly and settling slowly, one after another
- With reduced motion turned on, the full text shows straight away

## Responsive behavior

- Takes its font, size and colour from the styles you set or from the text
  around it, so it fits a heading or a paragraph alike
- The gap between words follows the font size

## Related

- Rolling number: a figure that rolls to its new value
- Shimmer: a soft sweep over text that is still loading
