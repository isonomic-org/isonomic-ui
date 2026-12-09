# Call to action

A page's single main call to action, such as "Start new account" on a
welcome screen. It is a large pill:

- 44px high and fully rounded;
- its label at the title size, 15px medium;
- a soft glow under it, which deepens under the pointer.

It can end in an icon held in a ring, such as an arrow.

Underneath it is a `Button`, so it has the button's cursor, hover, pressed
and focus states and is announced as a button with its label as the name.
Use one to a page; ordinary actions take a `Button`.

## Import

```rust
use isonomic_ui::component::button::CallToAction;
```

## Usage

### With an arrow, at a fixed width

The width is the caller's. Set it with `w`, or leave it out and the pill
hugs its label.

```rust
use isonomic_ui::component::{IconName, button::CallToAction};
use isonomic_ui::*;

fn start_account() -> impl IntoElement {
    CallToAction::new("start", "Start new account")
        .trailing_icon(IconName::ArrowRight)
        .w(px(320.))
        .on_click(|_, _, _| {})
}
```

### Disabled and loading

A disabled call to action shows no glow and answers no presses. A loading
one shows a spinner and waits.

```rust
use isonomic_ui::component::{Disableable as _, button::CallToAction};
use isonomic_ui::*;

fn waiting(creating: bool, ready: bool) -> impl IntoElement {
    CallToAction::new("create", "Create account")
        .loading(creating)
        .disabled(!ready)
}
```

## Look

| Part | Value |
|---|---|
| Height | 44px, fully rounded |
| Label | 15px on 22px, medium (`text_title`) |
| Padding | 20px at each end; 8px beside a trailing ring, with as much room at the start so the label stays centred |
| Label room | The label is centred on the pill; a spinner sits 12px before it and the pair is centred together; the ring sits 12px after it; while loading, the spinner stands at the start in place of the room that matches the ring, and the start pads out the difference |
| Radius | Half the 44px height; a caller who sets another height sets `rounded` to half of it |
| Ring | 28px, a hairline edge, a small icon |
| Glow | `look::surface::call_to_action`, deepening to `call_to_action_hover` under the pointer; none when the theme turns shadows off, or when disabled |
