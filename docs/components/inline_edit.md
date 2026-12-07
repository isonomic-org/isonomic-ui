# Inline edit

Text that turns into a field where it stands, for a title or a list row that
is renamed in place. Enter saves it and Escape puts the old text back.

## Usage

Create it as an entity and listen for its events.

```rust
use isonomic_ui::component::inline_edit::{InlineEdit, InlineEditEvent};
use isonomic_ui::*;

struct Document {
    title: SharedString,
    title_edit: Entity<InlineEdit>,
}

impl Document {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let title_edit = cx.new(|cx| {
            InlineEdit::new("doc-title", "Q3 launch plan", "Document title", window, cx)
                .placeholder("Untitled")
        });
        cx.subscribe(&title_edit, |this, _, event: &InlineEditEvent, _cx| match event {
            InlineEditEvent::Commit(value) => this.title = value.clone(),
            InlineEditEvent::Cancel => {}
        })
        .detach();
        Self {
            title: "Q3 launch plan".into(),
            title_edit,
        }
    }
}
```

Pressing the text, or Enter or Space while it has focus, opens the field with
the text selected. Moving focus away saves it too. An empty value is refused
and the old one comes back, unless `allow_empty` is set.

## Options

| Method | What it does |
|---|---|
| `InlineEdit::new` | The id, the starting text and the name read out for it. |
| `placeholder` | Text shown while the value is empty. |
| `allow_empty` | Accepts an empty value; off by default. |
| `value` | The current text. |
| `is_editing` | Whether the field is open. |
| `set_value` | Replaces the text from outside; an open field closes silently. |
| `start_editing` | Opens the field. |
| `commit` | Closes the field and reports the new text. |
| `cancel` | Closes the field and keeps the old text. |

## Accessibility

The name given to `new` is what screen readers announce, so make it say what
the text is, such as "Document title".
