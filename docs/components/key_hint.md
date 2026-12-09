# Key hint

A key cap that shows a keyboard shortcut. It writes the keys the way the
platform does: symbols run together on a Mac, words joined by plus signs
on Windows and Linux, and it gives screen readers the keys in words.

## Import

```rust
use isonomic_ui::Keystroke;
use isonomic_ui::component::key_hint::KeyHint;
```

The former name `kbd::Kbd` still builds as a deprecated alias of `key_hint::KeyHint`, and goes in a later release; the `kbd` module also re-exports `KeyPlatform`, `spoken_keystroke` and `spoken_keystroke_for`, which kept their names and do not warn.

## Usage

### A keystroke

Parse a keystroke and hand it to `KeyHint::new`, or convert it with `into`.

```rust
use isonomic_ui::component::key_hint::KeyHint;
use isonomic_ui::*;

fn open_file() -> KeyHint {
    KeyHint::new(Keystroke::parse("cmd-o").unwrap())
}

fn close_hint() -> KeyHint {
    Keystroke::parse("escape").unwrap().into()
}
```

### Everyday shortcuts

```rust
use isonomic_ui::component::h_flex;
use isonomic_ui::component::key_hint::KeyHint;
use isonomic_ui::*;

fn key(text: &'static str) -> KeyHint {
    KeyHint::new(Keystroke::parse(text).unwrap())
}

fn everyday() -> impl IntoElement {
    h_flex()
        .gap_2()
        .child(key("cmd-k"))
        .child(key("cmd-w"))
        .child(key("cmd-="))
        .child(key("tab"))
        .child(key("delete"))
}
```

### Several modifiers

Modifiers are always written in the platform's order, whatever order the
keystroke string uses.

```rust
use isonomic_ui::component::key_hint::KeyHint;
use isonomic_ui::*;

fn screenshot_area() -> KeyHint {
    KeyHint::new(Keystroke::parse("shift-cmd-4").unwrap())
}

fn hard_reload() -> KeyHint {
    KeyHint::new(Keystroke::parse("ctrl-shift-alt-r").unwrap())
}
```

### Arrows, function keys and paging

```rust
use isonomic_ui::component::h_flex;
use isonomic_ui::component::key_hint::KeyHint;
use isonomic_ui::*;

fn navigation() -> impl IntoElement {
    h_flex().gap_1().children(
        ["up", "down", "f5", "shift-f5", "pageup", "home"]
            .map(|text| KeyHint::new(Keystroke::parse(text).unwrap())),
    )
}
```

### Without the cap

`appearance(false)` leaves only the text, with no chip around it.

```rust
use isonomic_ui::component::key_hint::KeyHint;
use isonomic_ui::*;

fn plain() -> KeyHint {
    KeyHint::new(Keystroke::parse("cmd-p").unwrap()).appearance(false)
}
```

### Text on a key cap

For a hint that is not a single keystroke, such as a range of keys or a
key named in words, `KeyHint::text` shows the text as given. The second
argument is what a screen reader says.

```rust
use isonomic_ui::component::key_hint::KeyHint;

fn tab_range() -> KeyHint {
    KeyHint::text("⌘1–8", "Command 1 to 8")
}

fn either_key() -> KeyHint {
    KeyHint::text("Tab / Enter", "Tab or Enter")
}
```

The text is not parsed and not rewritten for the platform.

### From an action's binding

`binding_for_action` looks up the first key bound to an action, optionally
in a key context; `binding_for_action_in` uses a focus handle, and
`global_binding_for_action` only bindings without a context.

```rust
use isonomic_ui::component::key_hint::KeyHint;
use isonomic_ui::*;

actions!(notes, [Archive]);

fn archive_hint(window: &Window) -> Option<KeyHint> {
    KeyHint::binding_for_action(&Archive, Some("NoteList"), window)
}

fn archive_hint_here(focus: &FocusHandle, window: &Window) -> Option<KeyHint> {
    KeyHint::binding_for_action_in(&Archive, focus, window)
}
```

## Platform Differences

### Mac

- Modifier symbols: ⌃ ⌥ ⇧ ⌘, run together with no separator.
- Written in the order Control, Option, Shift, Command.
- Named keys as symbols: ⏎ for Enter, ⎋ for Escape, ⌫ for Backspace and
  arrows for the arrow keys.

### Windows and Linux

- Modifier words: Ctrl, Alt and Shift, joined with "+".
- The platform key is written "Win" on Windows and "Super" on Linux.
- Named keys as words: Enter, Esc, Backspace, Left, Up, Page Down.

### Side by side

| Keystroke | Mac | Windows | Linux |
| --- | --- | --- | --- |
| `cmd-k` | ⌘K | Win+K | Super+K |
| `shift-tab` | ⇧Tab | Shift+Tab | Shift+Tab |
| `ctrl-alt-delete` | ⌃⌥⌫ | Ctrl+Alt+Delete | Ctrl+Alt+Delete |
| `cmd-enter` | ⌘⏎ | Win+Enter | Super+Enter |
| `pagedown` | Page Down | Page Down | Page Down |

## Examples

### A shortcut sheet

```rust
use isonomic_ui::component::key_hint::KeyHint;
use isonomic_ui::component::{h_flex, v_flex};
use isonomic_ui::*;

fn row(action: &'static str, keys: &'static str) -> impl IntoElement {
    h_flex()
        .justify_between()
        .child(action)
        .child(KeyHint::new(Keystroke::parse(keys).unwrap()))
}

fn sheet() -> impl IntoElement {
    v_flex()
        .gap_2()
        .w(px(280.))
        .child(row("Go to file", "cmd-p"))
        .child(row("Toggle sidebar", "cmd-b"))
        .child(row("Rename symbol", "f2"))
}
```

### Beside a menu entry

```rust
use isonomic_ui::component::h_flex;
use isonomic_ui::component::key_hint::KeyHint;
use isonomic_ui::*;

fn duplicate_entry() -> impl IntoElement {
    h_flex()
        .justify_between()
        .gap_4()
        .child("Duplicate")
        .child(KeyHint::new(Keystroke::parse("cmd-d").unwrap()))
}
```

### In a sentence

```rust
use isonomic_ui::component::h_flex;
use isonomic_ui::component::key_hint::KeyHint;
use isonomic_ui::*;

fn instructions() -> impl IntoElement {
    h_flex()
        .gap_1()
        .child("Hold")
        .child(KeyHint::new(Keystroke::parse("shift").unwrap()))
        .child("while dragging to keep the proportions.")
}
```

### Your own colours

The cap takes `Styled` methods; take the colours from the theme.

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::key_hint::KeyHint;
use isonomic_ui::*;

fn highlighted(cx: &App) -> KeyHint {
    KeyHint::new(Keystroke::parse("cmd-j").unwrap())
        .text_color(cx.theme().primary)
        .bg(cx.theme().primary.opacity(0.12))
}
```

### Only the text

`KeyHint::format` returns the string for this platform; `KeyHint::format_for`
writes it for a platform you name.

```rust
use isonomic_ui::component::key_hint::{KeyHint, KeyPlatform};
use isonomic_ui::*;

fn tooltip_text() -> String {
    let stroke = Keystroke::parse("cmd-shift-l").unwrap();
    format!("Lock the screen ({})", KeyHint::format(&stroke))
}

fn mac_text() -> String {
    KeyHint::format_for(&Keystroke::parse("alt-left").unwrap(), KeyPlatform::Mac)
}
```

## Styling

By default a key cap is drawn as:

- a faint wash with a thin inner edge, or a background-coloured chip with a
  firmer edge after `outline()`;
- muted text, centred;
- 20 px tall and at least 20 px wide, with 5 px of padding on the sides;
- corners of 5 px, square when the theme's radius is zero;
- never shrinking inside a row.

Every one of these can be changed with `Styled` methods.

## Overview

A key cap for shortcuts: one key or a whole combination in a single chip,
written for the platform from one keystroke and spoken in words to screen
readers.

## When to use

- The shortcut beside a menu entry or a command, such as Search ⌘K.
- A help sheet or a settings page listing the shortcuts.
- A key named inside running text: press Esc to go back.
- Inside a tooltip, or on a button, to show its shortcut.

## When not to use

- A status or a count: use a badge.
- Code, a command line or a path: inline code fits better.
- A control people press or remove: use a button or a tag.
- Screens used only by touch, where nobody has a keyboard: leave the hint
  out.

## Usage with your data

Show the key that is really bound, and fall back to nothing when the
person has removed the binding.

```rust
use isonomic_ui::component::h_flex;
use isonomic_ui::component::key_hint::KeyHint;
use isonomic_ui::*;

actions!(player, [TogglePlay]);

fn play_label(window: &Window) -> impl IntoElement {
    h_flex()
        .gap_2()
        .child("Play or pause")
        .children(KeyHint::binding_for_action(&TogglePlay, None, window))
}
```

## More examples

### A single key

```rust
use isonomic_ui::component::key_hint::KeyHint;
use isonomic_ui::*;

fn space_key() -> KeyHint {
    KeyHint::new(Keystroke::parse("space").unwrap())
}
```

### Always as on a Mac

`platform` writes the keys for one platform whatever the build runs on,
for example to show each platform's shortcut on a settings page.

```rust
use isonomic_ui::component::key_hint::{KeyHint, KeyPlatform};
use isonomic_ui::*;

fn on_mac() -> KeyHint {
    KeyHint::new(Keystroke::parse("cmd-shift-s").unwrap()).platform(KeyPlatform::Mac)
}

fn on_linux() -> KeyHint {
    KeyHint::new(Keystroke::parse("cmd-shift-s").unwrap()).platform(KeyPlatform::Linux)
}
```

### Free text

```rust
use isonomic_ui::component::key_hint::KeyHint;

fn function_key() -> KeyHint {
    KeyHint::text("Fn", "Function")
}
```

## More API reference

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `KeyHint::new` | `Keystroke` | required | A cap for one keystroke. `From<Keystroke>` does the same. |
| `KeyHint::text` | `(impl Into<SharedString>, impl Into<SharedString>)` | | A cap with text as given, and what a screen reader says for it. |
| `platform` | `KeyPlatform` | this build's | `Mac`, `Windows` or `Linux`: whose way of writing keys to follow. |
| `appearance` | `bool` | `true` | `false` leaves only the text. |
| `outline` | none | off | A background-coloured cap with a firmer edge. |
| `binding_for_action` | `(&dyn Action, Option<&str>, &Window) -> Option<KeyHint>` | | The first key bound to an action, in an optional key context. |
| `binding_for_action_in` | `(&dyn Action, &FocusHandle, &Window) -> Option<KeyHint>` | | The first key bound to an action where a focus handle sits. |
| `KeyHint::format` / `format_for` | `&Keystroke` / `(&Keystroke, KeyPlatform)` | | The keystroke as a string. |
| `spoken_keystroke_for` | `(&Keystroke, KeyPlatform) -> String` | | The keystroke in words, such as "Command Shift P". |

## Accessibility

- The cap is read as the keys in words, such as "Control Period" or
  "Command Shift A", not as the symbols it draws.
- It cannot be focused or pressed; the shortcut itself is handled by your
  application.
- The muted text keeps readable contrast on the cap in both themes.

## Motion

- None: a key cap never moves.

## Responsive behavior

- A combination never wraps; it stays in one cap.
- The cap never shrinks inside a crowded row.
- Colours come from the active theme, so light and dark themes need no
  extra setup.

## Implementation notes

- Write `secondary` in keystrokes, such as `secondary-s`, for the key that
  is ⌘ on a Mac and Ctrl elsewhere; `cmd` means the platform key on every
  system.
- List modifiers before the key; the cap orders the modifiers itself.
- Show shortcuts where people look for them, in menus, tooltips and help
  sheets, rather than on every button.

## Related

- [Tooltip](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/tooltip.rs):
  a small label for one control, which can carry a shortcut.
- [Dropdown menu](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/menu/dropdown_menu.rs):
  actions behind a button, with their shortcuts.
- [Command palette](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/command_palette.rs):
  search and run anything from one field.
- [Badge](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/badge.rs):
  a small count or dot on another element.
- [Source of the key cap](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/key_hint.rs).
