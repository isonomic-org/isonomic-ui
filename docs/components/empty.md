# Empty

`Empty` is what a view shows when it has nothing to show: no content yet, a
search with no hits, a first visit. It gives named slots for a picture, a
title, a line of explanation and the next step, and lays them out with a
clear hierarchy. Your application decides when it appears and owns the
state and the actions of everything inside it.

The component keeps no state of its own and draws with the theme and the
kit's ordinary controls.

## Import

```rust
use isonomic_ui::component::empty::{
    Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyMediaVariant, EmptyTitle,
};
```

Take it from `isonomic_ui::component::empty`. The `Empty` that GPUI exports
at `isonomic_ui::Empty` is a different element that draws nothing at all.

## Basic usage

A header holds the picture, title and description; the content holds the
actions. Extra children of the root go after both.

```rust
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::component::empty::{
    Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyMediaVariant, EmptyTitle,
};
use isonomic_ui::component::link::Link;
use isonomic_ui::component::{Icon, IconName};
use isonomic_ui::*;

fn no_invoices() -> impl IntoElement {
    Empty::new()
        .header(
            EmptyHeader::new()
                .media(
                    EmptyMedia::new()
                        .with_variant(EmptyMediaVariant::Icon)
                        .child(Icon::new(IconName::Inbox)),
                )
                .title(EmptyTitle::new().child("No invoices this month"))
                .description(EmptyDescription::new().child("Invoices you send appear here.")),
        )
        .content(
            EmptyContent::new()
                .flex_row()
                .flex_wrap()
                .justify_center()
                .gap_2()
                .child(Button::new("new-invoice").label("New invoice"))
                .child(
                    Button::new("import-invoices")
                        .outline()
                        .label("Import from file"),
                ),
        )
        .child(
            Link::new("billing-guide")
                .href("https://isonomic.com")
                .child("Billing guide"),
        )
}
```

Give the buttons their usual `on_click` handlers for your own actions. The
root's extra child is drawn below the content, so a help link stays apart
from the main group of actions.

## Anatomy

| Part | Built from | What it is for |
| --- | --- | --- |
| `Empty` | `.child(...)` plus `.header(EmptyHeader)` and `.content(EmptyContent)` | Alignment and spacing of the whole |
| `EmptyHeader` | `.media(EmptyMedia)`, `.title(EmptyTitle)`, `.description(EmptyDescription)` | The picture and the words |
| `EmptyMedia` | `.with_variant(...)`, `.child(...)` | An icon, image, avatar or anything else |
| `EmptyTitle` | `.child(...)` | The heading, as text or any element |
| `EmptyDescription` | `.child(...)` | Muted text that wraps, or richer content |
| `EmptyContent` | `.child(...)` | Buttons, inputs and other controls |

Every part has `new()` and `Default`, and implements `Styled`; all but
`EmptyHeader` also implement `ParentElement`.

Each named slot is optional, and setting it again replaces it. The order of
the builder calls does not matter: the header always comes before the
content, and inside it the media before the title before the description.
Children added straight to the root follow both slots in the order they
were added; they never go into the content slot. Replacing one slot leaves
the others, and the extra children, untouched.

## Outline

Out of the box the root has no fill and no visible edge. Add an edge with
`Styled`; it is already set to a dashed line.

```rust
use isonomic_ui::component::empty::{Empty, EmptyDescription, EmptyHeader, EmptyTitle};
use isonomic_ui::*;

fn empty_drop_area() -> impl IntoElement {
    Empty::new().border_1().header(
        EmptyHeader::new()
            .title(EmptyTitle::new().child("Nothing uploaded"))
            .description(EmptyDescription::new().child("Drag photos here to add them.")),
    )
}
```

`border_color` picks another colour for the edge.

## Background

Put a theme colour behind it with `bg`; no special variant is needed.

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::empty::{Empty, EmptyDescription, EmptyHeader, EmptyTitle};
use isonomic_ui::*;

fn quiet_inbox(cx: &App) -> impl IntoElement {
    Empty::new().bg(cx.theme().muted.opacity(0.4)).header(
        EmptyHeader::new()
            .title(EmptyTitle::new().child("Inbox zero"))
            .description(EmptyDescription::new().child("Replies will land here.")),
    )
}
```

## Avatar

The default media variant adds no frame, fill or fixed size, so an
`Avatar` keeps its own picture, initials and size.

```rust
use isonomic_ui::component::avatar::Avatar;
use isonomic_ui::component::empty::{EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle};
use isonomic_ui::*;

fn away_header() -> EmptyHeader {
    EmptyHeader::new()
        .media(EmptyMedia::new().child(Avatar::new().name("Noor Haddad")))
        .title(EmptyTitle::new().child("Noor is on leave"))
        .description(EmptyDescription::new().child("Messages wait until Monday."))
}
```

## Avatar group

Several faces go in the same media slot. The `AvatarGroup` handles their
overlap and size; `Empty` leaves its children as they are.

```rust
use isonomic_ui::component::avatar::{Avatar, AvatarGroup};
use isonomic_ui::component::empty::{EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle};
use isonomic_ui::*;

fn empty_channel() -> EmptyHeader {
    let faces = AvatarGroup::new()
        .child(Avatar::new().name("Ines Ruiz"))
        .child(Avatar::new().name("Kofi Mensah"))
        .child(Avatar::new().name("Mei Tan"));
    EmptyHeader::new()
        .media(EmptyMedia::new().child(faces))
        .title(EmptyTitle::new().child("Quiet channel"))
        .description(EmptyDescription::new().child("Start the conversation."))
}
```

## Inputs and custom content

Keep an `Entity<InputState>` in the view that owns the screen and put the
kit's `Input` in the content slot.

```rust
use isonomic_ui::component::empty::{EmptyContent, EmptyDescription};
use isonomic_ui::component::input::{Input, InputState};
use isonomic_ui::component::{Icon, IconName};
use isonomic_ui::*;

fn search_again(query: &Entity<InputState>) -> EmptyContent {
    EmptyContent::new()
        .child(
            Input::new(query)
                .prefix(Icon::new(IconName::Search))
                .cleanable(true),
        )
        .child(EmptyDescription::new().child("Try a shorter word, or check the spelling."))
}
```

Your view listens to the input and swaps between results and `Empty`. Each
input keeps its own state entity and focus; `Empty` adds no input state,
validation, submitting or loading of its own.

## Constrained layouts

Style the root and the slots together for a narrow empty state aligned to
the leading edge.

```rust
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::component::empty::{
    Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyTitle,
};
use isonomic_ui::*;

fn sidebar_empty() -> impl IntoElement {
    Empty::new()
        .max_w(rems(18.))
        .p_4()
        .items_start()
        .text_left()
        .header(
            EmptyHeader::new()
                .items_start()
                .title(EmptyTitle::new().child("No saved views"))
                .description(EmptyDescription::new().child("Save a filter to reuse it later.")),
        )
        .content(
            EmptyContent::new()
                .items_start()
                .child(Button::new("save-view").outline().label("Save this view")),
        )
}
```

The root takes the full width and grows inside a flex layout. Header and
content stop at 24 rem. Text wraps on its own; `Empty` neither clips its
children nor scrolls, so the parent provides the space and any scrolling.
Custom media should fit its slot, and a row of actions can `flex_wrap` when
room is short.

## Styling defaults

| Part | Default |
| --- | --- |
| Root | Centred column, `p_6()`, `gap_4()`, the theme's extra large radius, dashed edge colour |
| Header | `gap_2()`, centred items, at most 24 rem wide |
| Media | Centred column as big as what it holds, `mb_2()`, never squeezed |
| Icon media | `size_8()`, a soft tile in the theme's wash, icon ink, the theme's large radius |
| Title | Label text style |
| Description | Body text style in a subtle colour, wrapping |
| Content | Centred column, `gap_2p5()`, body text style, at most 24 rem wide |

Styles you set win over these and over the media variant. Icon media sets a
one rem text size that an `Icon` without its own size takes on; an icon
with an explicit size keeps it, and images keep their own sizing. Text
follows the application's font and rem scale.

`Empty` adds no focus stop and does not announce itself. Buttons and inputs
inside it keep their usual focus and keys. Use a `Button` for something the
application does and a `Link` for a page elsewhere.

## Overview

The same parts serve a list, table or panel that has nothing yet: a soft
icon tile, a heading, a sentence and one button to get going, with or
without an outline.

## When to use

- A list, table or board with no items yet: explain what will show up
  there and give a button to begin
- No results for the current search or filters, with a button to reset them
- A side panel or page where nothing is selected, without an outline

## When not to use

- While data is still on its way: show a
  [`Skeleton`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/skeleton.rs)
  first, and the empty state only if nothing arrives
- A failed load: say what went wrong with a retry, for instance with
  [`EmptyStatePanel`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/empty_state_panel.rs)
  and its "couldn't load" reason
- A first run with several steps: use
  [`OnboardingChecklist`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/onboarding_checklist.rs)

## Installation

Add the kit to your application. Everything on this page lives in the
`isonomic-ui` crate.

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

Show the empty state only when your list is empty, and give it one small
secondary button for the first step.

```rust
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::component::empty::{
    Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyMediaVariant, EmptyTitle,
};
use isonomic_ui::component::{Icon, IconName, Sizable as _, v_flex};
use isonomic_ui::*;

struct Reminders {
    items: Vec<SharedString>,
}

impl Render for Reminders {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.items.is_empty() {
            return v_flex().children(self.items.clone()).into_any_element();
        }
        let add = cx.listener(|this, _, _, cx| {
            this.items.push("New reminder".into());
            cx.notify();
        });
        Empty::new()
            .header(
                EmptyHeader::new()
                    .media(
                        EmptyMedia::new()
                            .with_variant(EmptyMediaVariant::Icon)
                            .child(Icon::new(IconName::Calendar)),
                    )
                    .title(EmptyTitle::new().child("No reminders yet"))
                    .description(
                        EmptyDescription::new().child("Anything you set to repeat shows here."),
                    ),
            )
            .content(
                EmptyContent::new().child(
                    Button::new("add-reminder")
                        .outline()
                        .small()
                        .icon(IconName::Plus)
                        .label("Add reminder")
                        .on_click(add),
                ),
            )
            .into_any_element()
    }
}
```

## Examples

### Bare, filling a panel

Without an edge, and with a fixed height on its parent, the empty state
centres itself in the panel.

```rust
use isonomic_ui::component::empty::{Empty, EmptyDescription, EmptyHeader, EmptyTitle};
use isonomic_ui::*;

fn nothing_selected() -> impl IntoElement {
    div().h(px(240.)).flex().child(
        Empty::new().header(
            EmptyHeader::new()
                .title(EmptyTitle::new().child("Nothing selected"))
                .description(EmptyDescription::new().child("Choose an order to see its items.")),
        ),
    )
}
```

## API reference

### Empty

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `Empty::new` | none | no edge, no fill | A centred column that fills the width and grows in a flex parent. |
| `header` | `EmptyHeader` | none | The picture, title and description. |
| `content` | `EmptyContent` | none | The actions and controls below the header. |
| `child` / `children` | `impl IntoElement` | none | Extra elements after both slots. |
| `EmptyMedia::with_variant` | `EmptyMediaVariant` | `Default` | `Icon` puts the icon on a soft rounded tile; `Default` adds no frame. |
| `Styled` methods | GPUI styles | see the defaults | Edge, fill, width, padding and alignment on any part. |

## Accessibility

- Everything inside is plain text and the controls you pass, so screen
  readers read it as it stands
- If it takes the place of a list because a query found nothing, let
  screen reader users know, for instance by moving focus or with a status
  message
- The empty state takes no focus; its buttons keep their own focus ring

## Responsive behavior

- Centred and as wide as its parent; the header and content stop at 24 rem
  and wrap
- Long titles and words wrap instead of overflowing
- Colours come from the active theme, so light and dark follow the app

## Related

- [`Button`](https://github.com/isonomic-org/isonomic-ui-kit/tree/main/crates/component/src/button):
  the first step in the content slot
- [`EmptyStatePanel`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/empty_state_panel.rs):
  ready wording for "nothing yet", "nothing matches", "couldn't load" and
  "not allowed"
- [`OnboardingChecklist`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/onboarding_checklist.rs):
  a first run with several steps
- [`Skeleton`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/skeleton.rs):
  placeholders while content loads
