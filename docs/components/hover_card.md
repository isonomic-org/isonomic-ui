# HoverCard

A floating card that appears when the pointer rests on a trigger and shows
richer detail about it: who a name belongs to, where a link goes, what a file
holds. Separate waits before opening and before closing keep it from
flickering when the pointer only passes by.

It behaves much like the `Popover`, except that hovering opens it rather than
a press, and the timing is tuned for a calm feel. On iOS and Android a tap on
the trigger opens or closes the card, a tap outside closes it, a tap inside
leaves it open, and the delays play no part.

## Import

```rust
use isonomic_ui::component::hover_card::HoverCard;
```

## Usage

### Basic HoverCard

Give the card an id, a trigger, and the content to show. The card brings its
own padding, border and shadow.

```rust
use isonomic_ui::component::hover_card::HoverCard;
use isonomic_ui::component::{ActiveTheme as _, StyledExt as _, v_flex};
use isonomic_ui::*;

fn basic(cx: &App) -> impl IntoElement {
    HoverCard::new("release-note")
        .trigger(
            div()
                .child("Release 4.2")
                .text_sm()
                .cursor_pointer()
                .text_color(cx.theme().primary),
        )
        .child(
            v_flex()
                .gap_1()
                .w(px(280.))
                .child(div().text_sm().font_semibold().child("Shipped on Monday"))
                .child(
                    div()
                        .text_sm()
                        .text_color(cx.theme().muted_foreground)
                        .child("Faster search and a new export dialog."),
                ),
        )
}
```

### Profile preview

Mentions are the classic case: hover a handle in running text to see the
person behind it.

```rust
use isonomic_ui::component::avatar::Avatar;
use isonomic_ui::component::hover_card::HoverCard;
use isonomic_ui::component::link::Link;
use isonomic_ui::component::{ActiveTheme as _, StyledExt as _, h_flex, v_flex};
use isonomic_ui::*;

fn mention() -> impl IntoElement {
    h_flex()
        .text_sm()
        .child("Reviewed by ")
        .child(
            HoverCard::new("reviewer")
                .trigger(Link::new("reviewer-link").child("@mira"))
                .content(|_state, _window, cx| {
                    h_flex()
                        .w(px(300.))
                        .gap_3()
                        .items_start()
                        .child(Avatar::new().name("Mira Okafor"))
                        .child(
                            v_flex()
                                .gap_1()
                                .child(div().font_semibold().child("Mira Okafor"))
                                .child(
                                    div()
                                        .text_color(cx.theme().muted_foreground)
                                        .child("Platform team, Lisbon"),
                                ),
                        )
                }),
        )
        .child(" yesterday")
}
```

### Custom timing

`open_delay` and `close_delay` change how long the pointer must rest before
the card appears and how long it lingers once the pointer leaves.

```rust
use std::time::Duration;

use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::component::h_flex;
use isonomic_ui::component::hover_card::HoverCard;
use isonomic_ui::*;

fn timings() -> impl IntoElement {
    h_flex()
        .gap_3()
        .child(
            HoverCard::new("quick")
                .open_delay(Duration::from_millis(250))
                .close_delay(Duration::from_millis(120))
                .trigger(Button::new("quick-trigger").label("Quick").outline())
                .child("Appears after a quarter of a second."),
        )
        .child(
            HoverCard::new("patient")
                .open_delay(Duration::from_millis(1200))
                .close_delay(Duration::from_millis(600))
                .trigger(Button::new("patient-trigger").label("Patient").outline())
                .child("Waits over a second before showing."),
        )
}
```

### Positioning

`anchor` takes an `Anchor` and decides where the card hangs from its
trigger. Think of the anchor as the spot on the trigger where the card's
pointer would touch it:

- `TopLeft`, `TopCenter`, `TopRight`: the card opens below the trigger,
  lined up with its left edge, its middle or its right edge
- `BottomLeft`, `BottomCenter`, `BottomRight`: the card opens above it, with
  the same three alignments

So `Anchor::TopRight` puts the card under the trigger, flush with its right
edge:

```text
        [ Trigger ]
   ┌──────────────┐
   │  Hover card  │
   └──────────────┘
```

```rust
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::component::hover_card::HoverCard;
use isonomic_ui::*;

fn above_the_trigger() -> impl IntoElement {
    HoverCard::new("footer-help")
        .anchor(Anchor::BottomCenter)
        .trigger(Button::new("footer-help-trigger").label("Status").ghost())
        .child("All systems running.")
}
```

### Building the content lazily

`content` takes a closure that only runs while the card is open, so costly
content is not built for every trigger on the screen. It receives the card's
`HoverCardState`.

```rust
use isonomic_ui::component::button::Button;
use isonomic_ui::component::hover_card::HoverCard;
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

fn lazy() -> impl IntoElement {
    HoverCard::new("build-log")
        .trigger(Button::new("build-log-trigger").label("Last build"))
        .content(|state, _window, _cx| {
            v_flex()
                .gap_1()
                .child("Built in 3 min 12 s")
                .child(format!("Card open: {}", state.is_open()))
        })
}
```

### Styling

The card implements `Styled`, so size, spacing and text style go straight
on it:

```rust
use isonomic_ui::component::button::Button;
use isonomic_ui::component::hover_card::HoverCard;
use isonomic_ui::*;

fn sized() -> impl IntoElement {
    HoverCard::new("wide")
        .trigger(Button::new("wide-trigger").label("Wide card"))
        .w(px(420.))
        .max_h(px(360.))
        .gap_2()
        .text_xs()
        .child("Room for a longer description.")
}
```

Pass `false` to `appearance` to drop the default card look and draw your own
with the theme:

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::button::Button;
use isonomic_ui::component::hover_card::HoverCard;
use isonomic_ui::*;

fn own_look(cx: &App) -> impl IntoElement {
    HoverCard::new("framed")
        .appearance(false)
        .trigger(Button::new("framed-trigger").label("Framed"))
        .p_3()
        .rounded(px(10.))
        .border_2()
        .border_color(cx.theme().primary)
        .bg(cx.theme().background)
        .child("A card in your own frame.")
}
```

## API Reference

### [`HoverCard`] methods

- `new(id: impl Into<ElementId>)`: a card with its own id; the id keys its
  open state
- `trigger(trigger: impl IntoElement)`: the element that opens the card
- `trigger_style(style: StyleRefinement)`: styles the box around the
  trigger, which is what the parent lays out; put `w_full` or `flex_1` here
  to let the trigger fill its slot
- `content(f)`: a builder called with `(&mut HoverCardState, &mut Window,
  &mut Context<HoverCardState>)` while the card is open
- `open_delay(duration: Duration)`: the wait before opening, 600 ms by
  default
- `close_delay(duration: Duration)`: the wait before closing, 300 ms by
  default
- `anchor(anchor: impl Into<Anchor>)`: where the card hangs, `TopCenter` by
  default
- `on_open_change(f)`: called with `(&bool, &mut Window, &mut App)` each
  time the card opens or closes
- `appearance(appearance: bool)`: keeps or drops the default card look,
  `true` by default

### HoverCardState methods

- `is_open() -> bool`: whether the card is showing right now

[`HoverCard`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/hover_card.rs

## Behavior Details

### Hover timing

The card waits on purpose, in three ways:

1. **Opening wait (600 ms)**: a pointer that only sweeps across the trigger
   opens nothing
2. **Closing wait (300 ms)**: leaves time to travel from the trigger to the
   card before it disappears
3. **Content you can use**: while the pointer is on either the trigger or
   the card, the card stays, so its links and buttons can be reached

### Edge cases

- **A quick pass**: the opening wait is cancelled when the pointer leaves
  before it ends
- **From trigger to card**: moving into the card cancels the pending close
- **Restless hovering**: each new hover starts a fresh timer and the stale
  ones are ignored, so bursts of events settle on the last one
- **Many cards**: every card keeps its own state under its id, so several
  can live on one screen without disturbing each other

## Best Practices

1. **Pick delays for the job**:
   - Ordinary previews: 600 ms to open, 300 ms to close
   - Quick peeks: 500 ms to open, 200 ms to close
   - Hint-like cards: 300 ms to open, 100 ms to close
2. **Keep it short**: the card previews something; the full detail belongs
   on the page the trigger leads to
3. **Show that the trigger reacts**: a link color, an underline or a pointer
   cursor tells people there is something to hover
4. **Mind the keyboard**: the card only opens for a pointer, so anything
   keyboard users need should live in a `Popover` or on the page itself
5. **Do not nest cards**: a card that opens another card is hard to follow

## Differences from Popover

| Feature | HoverCard | Popover |
| --- | --- | --- |
| Opens on | Pointer rest | Press or right press |
| Keyboard use | No | Yes, with focus |
| Closes on a press outside | No | Yes, and configurable |
| Open and close delays | Yes | No |
| Made for | Previews | Actions and forms |

## Overview

A peek at whatever a name or link points to, opened by resting the pointer
on it and kept open while the pointer moves into the card.

## When to use

- Peeking at whatever a mention stands for while staying where you are:
  a teammate, an assistant, a document, a run, a change under review
- Names listed in activity streams, logs or tables, when opening the full
  record is possible but a quick glance is usually enough

## When not to use

- The label of an icon button, or a brief hint: a `Tooltip` fits that
- Controls to use or fields to fill in: a `Popover`, opened by pressing,
  suits those
- Details that exist only in the card: touch never hovers, so keep them on
  the page the trigger leads to
- Actions on the item under the pointer: use a context menu

## Installation

Add the kit to your application. The hover card lives in the `isonomic-ui`
crate.

Cargo.toml

```toml
[dependencies]
isonomic-ui = { git = "https://github.com/isonomic-org/isonomic-ui-kit" }
```

cargo add

```sh
cargo add isonomic-ui --git https://github.com/isonomic-org/isonomic-ui-kit
```

## Usage with your data

Wrap each name in your list in a card built from your own records. Give
every card an id of its own so each keeps its own timers.

```rust
use isonomic_ui::component::hover_card::HoverCard;
use isonomic_ui::component::link::Link;
use isonomic_ui::component::{ActiveTheme as _, StyledExt as _, v_flex};
use isonomic_ui::*;

struct Agent {
    id: SharedString,
    name: SharedString,
    role: SharedString,
    status: SharedString,
}

fn agent_name(agent: &Agent) -> impl IntoElement {
    let (name, role, status) = (agent.name.clone(), agent.role.clone(), agent.status.clone());
    HoverCard::new(ElementId::Name(format!("agent-card-{}", agent.id).into()))
        .w(px(288.))
        .trigger(Link::new(ElementId::Name(agent.id.clone())).child(agent.name.clone()))
        .content(move |_state, _window, cx| {
            v_flex()
                .gap_1()
                .child(div().font_semibold().child(name.clone()))
                .child(
                    div()
                        .text_sm()
                        .text_color(cx.theme().muted_foreground)
                        .child(format!("{role} · {status}")),
                )
        })
}
```

## More API reference

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `HoverCard::new` | `impl Into<ElementId>` | none | A card keyed by its id. |
| `trigger` | `impl IntoElement` | none | What opens the card. Without one, nothing is drawn. |
| `child` / `children` | `impl IntoElement` | none | Content built up front; the card adds padding, edge and shadow. |
| `content` | `Fn(&mut HoverCardState, &mut Window, &mut Context<HoverCardState>) -> impl IntoElement` | none | Content built only while open. |
| `anchor` | `impl Into<Anchor>` | `Anchor::TopCenter` | Which side and edge of the trigger the card lines up with. |
| `open_delay` | `Duration` | 600 ms | How long the pointer rests before the card opens. |
| `close_delay` | `Duration` | 300 ms | How long the card lingers once the pointer is off both the trigger and the card. |
| `on_open_change` | `Fn(&bool, &mut Window, &mut App)` | none | Told each time the card opens or closes. |
| `appearance` | `bool` | `true` | `false` drops the default card styling. |
| `trigger_style` | `StyleRefinement` | none | Styles the trigger's container. |
| `Styled` methods | `w`, `max_h`, `p_4`, ... | fits content | Size and style the card. |

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Tab` | Moves focus to the trigger and on, like any element; focus alone does not open the card |
| `Enter` | Does whatever the trigger does, such as following a link |

## Accessibility

- Wrapping a link or button in the card changes nothing about it: its name
  and what it does stay the same
- The card is a preview only: everything it shows should also be reachable
  on the page the trigger opens, since neither touch nor the keyboard
  hovers
- Give a trigger that is only an icon an accessible name of its own

## Motion

- The card appears and disappears at once, without a fade

## Responsive behavior

- The card stays open while the pointer is on the trigger or on the card, so
  its links can be reached
- It draws above the rest of the window, so no clipping parent cuts it, and
  it is kept inside the window's edge
- On iOS and Android a tap opens and closes it, and a tap elsewhere closes it
- Light and dark follow the active theme

## Related

- `Tooltip`: a small label for one control, shown on hover after a short
  wait
- `Popover`: a floating card opened by a press, which closes on a press
  outside or `Escape`
- `Avatar`: a picture or initials, the usual start of a profile card
- `ContextMenu`: the menu a right press opens at the pointer
