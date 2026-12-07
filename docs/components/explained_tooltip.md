# Explained tooltip

A hover note for one control that says more than its name: a title, an
optional line or two about what the control does, its keyboard shortcut as
key caps, and, when the control is turned off, the reason why. The note
appears when the pointer rests on the control and wraps long text at a
comfortable reading width.

## When to use

- Naming a control that shows only an icon, together with its shortcut:
  search, filter, pin, export
- A short explanation of what a control will do, under its title
- Telling people why a control is unavailable, so they can fix the cause
  instead of guessing

## When not to use

- Content people need to press, select or copy: a note closes as soon as
  the pointer leaves, so use a popover instead
- A list of actions: use a menu
- The only place a piece of information lives. Touch screens have no hover,
  so anything needed to finish a task belongs on the page itself
- Confirming something that just happened, such as "Saved": use a
  notification

## Installation

The explained tooltip lives in the `isonomic-ui-extra` crate, next to the
kit it is built on.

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

Wrap the control, give the wrapper an id and the note a title. The control
keeps its own click handler and accessible name.

```rust
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::component::{IconName, Sizable as _};
use isonomic_ui::*;
use isonomic_ui_extra::explained_tooltip::ExplainedTooltip;

fn find_tool() -> impl IntoElement {
    let find = Button::new("find")
        .small()
        .ghost()
        .icon(IconName::Search)
        .accessibility_label("Find in ledger")
        .on_click(|_, _window, _cx| println!("open the finder"));
    ExplainedTooltip::new("find-tip", find, "Find in ledger").shortcut("mod-f")
}
```

Shortcuts are written once in a neutral form, such as `"mod-shift-e"`, where
`mod` is Command on a Mac and Ctrl elsewhere. A space separates the steps of
a sequence, as in `"mod-k p"`.

## Examples

### A label that is cut off

A long name that is truncated in a narrow column can show in full in the
note.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::explained_tooltip::ExplainedTooltip;

fn file_name(name: SharedString) -> impl IntoElement {
    let label = div().w(px(140.)).truncate().child(name.clone());
    ExplainedTooltip::new("file-name-tip", label, name)
}
```

### A control that is turned off

Pass the reason to `off_because`. The note leads with it, marked with an
icon in the warning colour, and keeps the body under it.

```rust
use isonomic_ui::component::Disableable as _;
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::*;
use isonomic_ui_extra::explained_tooltip::ExplainedTooltip;

fn send_invoices(unpaid_drafts: usize) -> impl IntoElement {
    let send = Button::new("send-invoices")
        .primary()
        .label("Send invoices")
        .disabled(unpaid_drafts > 0);
    let tip = ExplainedTooltip::new("send-tip", send, "Send this month's invoices")
        .body("Emails every customer their invoice as a PDF.");
    if unpaid_drafts > 0 {
        tip.off_because(format!("{unpaid_drafts} drafts still need a due date."))
    } else {
        tip
    }
}
```

### A row of tools

Each control in a toolbar gets its own wrapper and id.

```rust
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::component::{IconName, Sizable as _, h_flex};
use isonomic_ui::*;
use isonomic_ui_extra::explained_tooltip::ExplainedTooltip;

fn tool(
    id: &'static str,
    icon: IconName,
    title: &'static str,
    keys: &'static str,
) -> impl IntoElement {
    let button = Button::new(id)
        .small()
        .ghost()
        .icon(icon)
        .accessibility_label(title);
    ExplainedTooltip::new(SharedString::from(format!("{id}-tip")), button, title).shortcut(keys)
}

fn toolbar() -> impl IntoElement {
    h_flex()
        .gap_1()
        .child(tool("copy", IconName::Copy, "Copy entry", "mod-c"))
        .child(tool(
            "refresh",
            IconName::RefreshCw,
            "Refresh balances",
            "mod-r",
        ))
        .child(tool(
            "settings",
            IconName::Settings,
            "Ledger settings",
            "mod-,",
        ))
}
```

## API reference

### ExplainedTooltip

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `new` | `(impl Into<ElementId>, impl IntoElement, impl Into<SharedString>)` | none | The wrapper's id, the control it wraps and the note's title. |
| `body` | `impl Into<SharedString>` | none | A quieter line under the title about what the control does. |
| `shortcut` | `impl Into<SharedString>` | none | A shortcut in the neutral form, shown as key caps beside the title. |
| `off_because` | `impl Into<SharedString>` | none | Why the control is off; shown above the body in the warning colour. |
| `Styled` methods | GPUI styles | none | Style the wrapper around the control, for example its margin. |

## More API reference

Two helpers behind the note are public, for tests or for a note of your own
that should match it.

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `note_width` | `fn(usize) -> Pixels` | none | The width for a note of that many characters: between 160 and 300 px. |
| `spoken_note` | `fn(&str, Option<&str>, Option<&str>) -> String` | none | The title, reason and body joined in reading order. |

## Keyboard interactions

| Key | What it does |
| --- | --- |
| `Tab` | Moves focus to the wrapped control as usual; the note is for the pointer. |
| `Enter` or `Space` | Activates the wrapped control, which keeps its own handlers. |

## Accessibility

- The wrapper is a group whose accessible label is the whole note read in
  order: the title, then "Unavailable:" and the reason, then the body
- The control keeps its own name: an icon-only button still needs its own
  `accessibility_label`
- Touch has no hover, so the note never shows on a tap: keep anything
  essential on the page as well
- Only one tooltip shows at a time

## Motion

- The note slides in a few pixels from its trigger as it appears
- Moving from one trigger to the next slides the note across to its new
  place instead of fading it again

## Responsive behavior

- The note floats above the page, so a parent's clipping never cuts it
- Its width follows the amount of text, from 160 px for a short note to
  300 px, and longer text wraps
- Colours come from the active theme, so light and dark themes need no extra
  work

## Related

- [Tooltip](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/tooltip.rs):
  the kit's plain one-line tooltip that this note is drawn with
- [Shortcut keys](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/shortcut_keys.rs):
  the key caps the note uses for its shortcut
- [Source](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/explained_tooltip.rs)
  of the explained tooltip
