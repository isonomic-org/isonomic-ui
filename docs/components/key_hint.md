# Key hint

The keys of a shortcut, drawn the way the platform writes them: symbols on
macOS, words joined by `+` on Windows and Linux.

## Usage

```rust
use isonomic_ui::Keystroke;
use isonomic_ui::component::key_hint::KeyHint;

KeyHint::new(Keystroke::parse("cmd-shift-p").unwrap())
```

To show the shortcut an action is bound to, look it up instead of writing it
out, so the hint follows the user's key bindings:

```rust
KeyHint::binding_for_action(&OpenFile, None, window)
```

## Options

| Method | What it does |
|---|---|
| `KeyHint::new` | A hint for one keystroke. |
| `KeyHint::text` | A hint with its own text and the words read out for it. |
| `platform` | Draws the keys for a given platform instead of the current one. |
| `outline` | An outlined frame instead of a filled one. |
| `appearance` | `false` draws the keys without a frame. |
