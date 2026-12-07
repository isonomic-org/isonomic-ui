# Copy button

A small button that copies a value to the clipboard. After a press its icon
turns into a check for a moment, so the reader knows the copy worked.

## Usage

```rust
use isonomic_ui::component::copy_button::CopyButton;

CopyButton::new("copy-key")
    .value("sk-live-1234")
    .tooltip("Copy key")
    .on_copied(|value, _window, _cx| {
        println!("copied {value}");
    })
```

Give it the value with `value`, or with `value_fn` when the value is worked
out at the moment of the press.

## Options

| Method | What it does |
|---|---|
| `value` | The text to copy. |
| `value_fn` | Works out the text when the button is pressed. |
| `label` | Text beside the icon. |
| `tooltip` | The hint shown on hover. |
| `tooltip_show_delay` | How long the pointer rests before the hint shows. |
| `icon_size` | The size of the icon. |
| `accessibility_label` | The name a screen reader reads out. |
| `on_copied` | Runs after the copy with the text that was copied. |

## Accessibility

A button that shows only its icon needs a name: set `accessibility_label`, or
a `label` or `tooltip`, which it then uses.
