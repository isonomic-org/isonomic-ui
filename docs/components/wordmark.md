# Wordmark

The name Isonomic, alone or followed by a product's name, set the one way the
brand allows: the name in regular weight, the product in light.

## Usage

```rust
use isonomic_ui::*;
use isonomic_ui_extra::wordmark::Wordmark;

fn chat_wordmark() -> impl IntoElement {
    Wordmark::product("Chat").size(px(24.))
}
```

`Wordmark::new()` writes the name alone. Both words share one size and one
colour, and the text does not wrap.

## Options

| Method | What it does |
|---|---|
| `Wordmark::new` | The name alone. |
| `Wordmark::product` | The name followed by a product's name, such as "Chat". |
| `size` | The text size; 16 px by default. |
| `color` | The colour; the theme's text colour by default. |
| `text` | The wordmark as plain text, such as "Isonomic Chat", for a window title. |

## Accessibility

It is drawn as ordinary text, so a screen reader reads the full name, product
included.
