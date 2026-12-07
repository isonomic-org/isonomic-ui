# Bubble

`Bubble` is the building block for one turn of a conversation. The bubble
itself decides where the turn sits in the row, how wide it may grow and
where an optional strip of reactions hangs; its `BubbleContent` draws the
visible surface. Because the two are separate, an application can swap the
layout inside the surface without redoing how messages line up.

A bubble only draws. It keeps no message record, no folded state, no
reaction counts and no press handler of its own: those come from your view,
and from controls you place inside it, like a `Popover`, a `Tooltip`, a
`Collapsible`, a `Link` or a `Button`.

## Import

```rust
use isonomic_ui::component::bubble::{
    Bubble, BubbleContent, BubbleGroup, BubbleReactionSide, BubbleReactions, BubbleVariant,
};
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::component::message::MessageAlignment;
use isonomic_ui::component::{ActiveTheme as _, Sizable as _};
```

## Anatomy and basic usage

Children added straight to a bubble land in its content surface, which is
enough for most text:

```rust
use isonomic_ui::component::bubble::Bubble;
use isonomic_ui::component::message::MessageAlignment;
use isonomic_ui::*;

fn question() -> impl IntoElement {
    Bubble::new()
        .alignment(MessageAlignment::Start)
        .child("Is the quarterly report ready to send?")
}
```

Pass a `BubbleContent` of your own if the surface calls for a layout of
its own, or for styles aimed at the surface rather than the row:

```rust
use isonomic_ui::component::bubble::{Bubble, BubbleContent};
use isonomic_ui::component::message::MessageAlignment;
use isonomic_ui::component::{Icon, IconName, h_flex};
use isonomic_ui::*;

fn with_icon() -> impl IntoElement {
    Bubble::new().alignment(MessageAlignment::End).content(
        BubbleContent::new().child(
            h_flex()
                .gap_2()
                .child(Icon::new(IconName::File))
                .child("Attached the signed contract."),
        ),
    )
}
```

A bubble never forces its own minimum width. Except for `Ghost`, which can
take the whole row, it grows to at most 80% of its parent. Text wraps inside
the surface as long as the child allows it. For another measure, refine the
bubble with `w` or `max_w`, or lay out the child differently.

Without any settings a bubble starts like this:

| Property | Default | Meaning |
| --- | --- | --- |
| Alignment | unset | A parent such as `Message` may place it; on its own it is not pushed to either edge. |
| Variant | `Filled` | The main surface in the primary colour. |
| Reactions | none | No reaction strip is drawn. |
| Maximum width | 80% of the parent | For every variant except `Ghost`. |
| Surface radius | `cx.theme().radius_2xl()` | Set by the current theme. |
| Content padding | `px_3()` and `py_2()` | Added by `BubbleContent`, except for `Ghost`. |

## Alignment

`MessageAlignment::Start` and `MessageAlignment::End` are the same values
`Message` uses. In a right-to-left layout `Start` sits on the right.

```rust
use isonomic_ui::component::bubble::{Bubble, BubbleVariant};
use isonomic_ui::component::message::MessageAlignment;
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

fn exchange() -> impl IntoElement {
    v_flex()
        .gap_2()
        .child(
            Bubble::new()
                .alignment(MessageAlignment::Start)
                .with_variant(BubbleVariant::Secondary)
                .child("Your parcel left the depot."),
        )
        .child(
            Bubble::new()
                .alignment(MessageAlignment::End)
                .child("Great, thanks for the update."),
        )
}
```

Inside `MessageContent::bubble`, the message passes its own alignment down
to the surface. Leave the bubble's alignment unset there, so the message is
the only thing deciding horizontal placement, and set it only for a bubble
that stands on its own or a parent that deliberately overrides the row.

```rust
use isonomic_ui::component::bubble::Bubble;
use isonomic_ui::component::message::{Message, MessageAlignment, MessageContent};
use isonomic_ui::*;

fn sent(text: SharedString) -> impl IntoElement {
    Message::new()
        .alignment(MessageAlignment::End)
        .content(MessageContent::new().bubble(Bubble::new().child(text)))
}
```

## Variants

`BubbleVariant` picks the colours and the treatment of the surface; what goes
inside stays the same.

```rust
use isonomic_ui::component::bubble::{Bubble, BubbleVariant};
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

fn every_variant() -> impl IntoElement {
    let sample = |variant: BubbleVariant, text: &'static str| {
        Bubble::new().with_variant(variant).child(text)
    };
    v_flex()
        .gap_3()
        .child(sample(BubbleVariant::Filled, "The main reply"))
        .child(sample(BubbleVariant::Secondary, "A neutral incoming turn"))
        .child(sample(BubbleVariant::Muted, "Background context"))
        .child(sample(BubbleVariant::Tinted, "A highlighted reply"))
        .child(sample(
            BubbleVariant::Outline,
            "A reply with a visible edge",
        ))
        .child(sample(
            BubbleVariant::Ghost,
            "A reply with no surface at all",
        ))
        .child(sample(
            BubbleVariant::Destructive,
            "Upload failed. Check the file size and try again.",
        ))
}
```

`Filled` is the default. `Ghost` drops the padding, border and rounding,
may span the whole row and does not clip what it holds, so shadows and
controls that stick out of rich content stay visible. `Destructive` tints a
translucent surface with the theme's destructive colour; say what went wrong
in words too, since colour alone does not carry it. The remaining variants
keep the regular surface and are coloured by the current theme.

## Rich content and long messages

Anything GPUI can draw can go in a bubble: text, code, file cards, buttons
or your own layouts. There is no special content type to fill in.

```rust
use isonomic_ui::component::bubble::{Bubble, BubbleContent};
use isonomic_ui::component::{Icon, IconName, h_flex, v_flex};
use isonomic_ui::*;

fn file_card() -> impl IntoElement {
    Bubble::new().content(
        BubbleContent::new().child(
            h_flex()
                .gap_3()
                .items_center()
                .child(Icon::new(IconName::FileText))
                .child(
                    v_flex()
                        .min_w_0()
                        .child("floor-plan-v3.png")
                        .child(div().text_xs().child("Image, 1.1 MB")),
                ),
        ),
    )
}
```

A `TextView` placed inside follows the variant's text colour, links, code
and tables included, even on the primary fill of `Filled`, so rendered
Markdown needs no extra styling per variant.

For a long reply, keep the child at `min_w_0()` and decide at the content's
edge whether it wraps or is cut short; the bubble never truncates what it
holds. To fold a long reply, put a `Collapsible` inside and keep the open
flag in your view.

```rust
use isonomic_ui::component::bubble::{Bubble, BubbleContent, BubbleVariant};
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::component::collapsible::Collapsible;
use isonomic_ui::*;

struct Answer {
    expanded: bool,
}

impl Render for Answer {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let label = if self.expanded {
            "Show less"
        } else {
            "Show more"
        };
        Bubble::new().with_variant(BubbleVariant::Muted).content(
            BubbleContent::new().child(
                Collapsible::new()
                    .open(self.expanded)
                    .child("The migration finished with three warnings.")
                    .content("Two tables had unused indexes and one column was renamed.")
                    .child(
                        Button::new("answer-more")
                            .ghost()
                            .label(label)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.expanded = !this.expanded;
                                cx.notify();
                            })),
                    ),
            ),
        )
    }
}
```

## Groups

`BubbleGroup` stacks bubbles vertically and can be styled. It does not work
out who sent what or hide repeated headers; your view decides which
consecutive bubbles belong together.

```rust
use isonomic_ui::component::bubble::{Bubble, BubbleGroup, BubbleVariant};
use isonomic_ui::component::message::MessageAlignment;
use isonomic_ui::*;

fn burst() -> impl IntoElement {
    let line = |text: &'static str| {
        Bubble::new()
            .alignment(MessageAlignment::Start)
            .with_variant(BubbleVariant::Secondary)
            .child(text)
    };
    BubbleGroup::new()
        .child(line("Landed a few minutes ago."))
        .child(line("Heading to the hotel now."))
}
```

Reach for `MessageGroup` when the repeated unit is a whole message with
avatar, header, body and footer, and for `BubbleGroup` when only the
surfaces repeat.

## Reactions and interactive content

`BubbleReactions` hangs a small strip over the top or bottom edge of the
bubble. Add real controls to it; `action` takes a `Button` that should look
like part of the strip.

```rust
use isonomic_ui::component::Sizable as _;
use isonomic_ui::component::bubble::{Bubble, BubbleReactionSide, BubbleReactions, BubbleVariant};
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::component::message::MessageAlignment;
use isonomic_ui::*;

fn rated() -> impl IntoElement {
    Bubble::new()
        .alignment(MessageAlignment::Start)
        .with_variant(BubbleVariant::Outline)
        .child("Here is the summary you asked for.")
        .reactions(
            BubbleReactions::new()
                .side(BubbleReactionSide::Bottom)
                .alignment(MessageAlignment::End)
                .action(
                    Button::new("summary-helpful")
                        .ghost()
                        .small()
                        .label("Helpful · 5"),
                )
                .action(Button::new("summary-share").ghost().small().label("Share")),
        )
}
```

Out of the box the strip sits at the `Bottom` edge, aligned to the `End`. To
hang it from the top at the leading edge:

```rust
use isonomic_ui::component::Sizable as _;
use isonomic_ui::component::bubble::{BubbleReactionSide, BubbleReactions};
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::component::message::MessageAlignment;

fn top_strip() -> BubbleReactions {
    BubbleReactions::new()
        .side(BubbleReactionSide::Top)
        .alignment(MessageAlignment::Start)
        .action(Button::new("strip-pin").ghost().xsmall().label("Pin"))
}
```

A button added through `action` is marked as an action. Once a strip holds
any such action, it drops its own padding and gives each action button the
theme's full pill radius, so the buttons and the strip read as one group.
Everything else about the button is kept: its variant, size, icon,
`on_click` and `tooltip`. The pill radius belongs to the action; use the
generic route below when a button needs other corners. Call `action` as many
times as you need.

`child` is for emoji, text, custom elements or overlays that are not a plain
`Button`. Such children keep their own look, but if the same strip also has
an `action`, the whole strip still takes the compact layout:

```rust
use isonomic_ui::component::Sizable as _;
use isonomic_ui::component::bubble::BubbleReactions;
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::*;

fn mixed_strip() -> BubbleReactions {
    BubbleReactions::new()
        .child("🎉 4")
        .action(Button::new("strip-answer").ghost().xsmall().label("Answer"))
}
```

Wrappers such as `Popover` go through `child`, since `action` only accepts a
`Button` directly. When such a trigger should match the strip, remove the
strip's padding with `p_0()` and round the trigger with the theme's full
radius yourself. The same approach gives any button its own corners or
surface.

```rust
use isonomic_ui::component::bubble::BubbleReactions;
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::component::popover::Popover;
use isonomic_ui::component::{ActiveTheme as _, IconName, Sizable as _};
use isonomic_ui::*;

fn details_strip(cx: &App) -> BubbleReactions {
    BubbleReactions::new().p_0().child(
        Popover::new("failure-details")
            .trigger(
                Button::new("failure-details-trigger")
                    .ghost()
                    .xsmall()
                    .icon(IconName::Info)
                    .rounded(cx.theme().radius_full())
                    .tooltip("Why this failed"),
            )
            .child("The server closed the connection after 30 seconds."),
    )
}
```

The strip brings its own spacing, a rounded muted surface and a border in
the background colour that separates it from the bubble. Your `Styled`
calls are applied after those defaults, so the strip and its buttons can be
adjusted freely. There is no separate action component or reaction data
type: counts, chosen states and what a press does all live in your view.
Focus, disabled state and keyboard presses are handled by `Button`, whose
accessible name comes from its visible label; a tooltip only adds to it.
Use `Link` for a web address inside a bubble and `Button` for a command in
the application.

## Custom styling and theme tokens

`Bubble`, `BubbleContent`, `BubbleGroup` and `BubbleReactions` all implement
`Styled`, and your refinements win over the defaults. Style each part where
the change belongs: the row on the bubble, the surface on the content.

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::bubble::{Bubble, BubbleContent};
use isonomic_ui::*;

fn boxed_note(cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    Bubble::new().w_full().content(
        BubbleContent::new()
            .rounded(theme.radius_lg)
            .bg(theme.group_box)
            .text_color(theme.group_box_foreground)
            .border_1()
            .border_color(theme.border)
            .px_4()
            .py_3()
            .child("Pinned note from the team lead"),
    )
}
```

Prefer the theme's roles, such as `primary`, `muted`, `group_box`, `border`
and `destructive` with their foreground colours, over raw palette values.
Corner radii come from the theme too, so a custom theme can square off or
round every conversation surface at once. Spacing and type follow the
kit's shared scale; a product with a scale of its own should apply it in
its own layer of builders.

The group and the strip can be styled on their own when a layout needs
another rhythm:

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::Sizable as _;
use isonomic_ui::component::bubble::{Bubble, BubbleGroup, BubbleReactions};
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::*;

fn loose_group() -> impl IntoElement {
    BubbleGroup::new()
        .gap_4()
        .child(Bubble::new().child("Morning"))
        .child(Bubble::new().child("Coffee first"))
}

fn ringed_strip(cx: &App) -> BubbleReactions {
    BubbleReactions::new()
        .px_2()
        .bg(cx.theme().background)
        .border_color(cx.theme().ring)
        .action(Button::new("strip-heart").ghost().xsmall().label("❤"))
}
```

## Accessibility and state guidance

- Say what a reaction or action means with visible text, an icon that has a
  label, or a `Button` label. A colour or a variant on its own announces
  nothing.
- Keep anything a keyboard should reach inside a proper control: a
  `Popover`, `Tooltip`, `Collapsible`, `Link` or `Button`. `Bubble` and `BubbleReactions` only
  lay things out and never take focus themselves.
- When you replace a surface colour, keep the text readable: pair the
  background with its matching foreground role, or a theme role you have
  checked.
- For content that is still loading or being generated, show a real text
  label and animate it with `ShimmerText` or a `Marker`. The shimmer draws
  plain text when the system asks for reduced motion.
- A failed bubble should state the error and the next step, not just turn
  red.

## When to use another component

Use `Message` when the sender, details or a footer belong with the turn.
Pick `Marker` for a short status or a boundary in a timeline. Use `GroupBox`
or your own surface for content that is not part of a conversation. Use a
plain `div()` or `h_flex()` when the row shares nothing with a bubble; adding
one only for its padding makes the structure harder to follow.

## API reference

### `Bubble`

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `new` | `fn() -> Bubble` | filled, unaligned, no reactions | Creates a bubble. |
| `alignment` | `MessageAlignment` | unset | Pins the bubble to the start or end of the row. |
| `with_variant` | `BubbleVariant` | `Filled` | Chooses the surface treatment. |
| `content` | `BubbleContent` | an empty surface | Replaces the surface; children added earlier move into it, in front. |
| `reactions` | `BubbleReactions` | none | Hangs a reaction strip from the bubble. |
| `child` / `children` | `impl IntoElement` | none | Adds elements to the surface. |
| `Styled` | GPUI style methods | none | Refines the row: width, margins and the like. |

### `BubbleContent`

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `new` | `fn() -> BubbleContent` | empty | Creates the visible surface. |
| `child` / `children` | `impl IntoElement` | none | Adds any GPUI elements. |
| `Styled` | GPUI style methods | the variant's surface | Refines padding, radius, colours, type and layout. |

The bubble hands its variant and alignment down to its content, so a
`BubbleContent` used on its own looks like `Filled`.

### `BubbleGroup`

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `new` | `fn() -> BubbleGroup` | an empty column | Creates a group. |
| `child` / `children` | `impl IntoElement` | none | Adds consecutive bubbles. |
| `Styled` | GPUI style methods | `gap_2()` | Refines the spacing and layout of the group. |

### `BubbleReactions`

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `new` | `fn() -> BubbleReactions` | bottom edge, end aligned | Creates a reaction strip. |
| `side` | `BubbleReactionSide` | `Bottom` | Hangs it from the top or the bottom edge. |
| `alignment` | `MessageAlignment` | `End` | Which end of the edge it sits at. |
| `action` | `Button` | none | Adds a button that shares the strip's surface and pill radius. |
| `child` / `children` | `impl IntoElement` | none | Adds emoji, text or any element. |
| `Styled` | GPUI style methods | the themed strip | Adjusts the strip's spacing and colours. |

### Related types

- `MessageAlignment`: `Start` or `End`, shared with `Message`
- `BubbleReactionSide`: `Top` or `Bottom`
- `BubbleVariant`: `Filled` by default, otherwise `Secondary`, `Muted`,
  `Tinted`, `Outline`, `Ghost` or `Destructive`

Source: [`Bubble`] and [`MessageAlignment`].

[`Bubble`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/bubble.rs
[`MessageAlignment`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/message.rs
