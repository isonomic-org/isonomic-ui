# Welcome panel

The gallery's first panel, "Introduction". It holds no component of its own:
it shows the project README as a scrollable, selectable text page, using the
Markdown view from the text module.

## Usage

```rust
use isonomic_ui::component::text::markdown;
use isonomic_ui::*;

fn intro() -> impl IntoElement {
    markdown("# Isonomic UI\n\nThe components and theme of Isonomic's desktop apps.")
        .px_4()
        .scrollable(true)
        .selectable(true)
}
```

`markdown` takes the source text and returns a view that can be styled like
any other element.

## Options

| Method | What it does |
|---|---|
| `markdown` | A view that draws Markdown source. |
| `scrollable` | Lets the page scroll when it is taller than its space. |
| `selectable` | Lets the reader select and copy its text. |
| `style` | Changes how headings, code and other parts are drawn. |
