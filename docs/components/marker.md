# Marker

A slim row for a status line, a boundary in a timeline, an unread label or a
system notice. `Marker` takes any children you give it rather than a fixed
list of statuses. Two optional typed slots, `MarkerIcon` and
`MarkerContent`, cover the common icon-plus-label shape, and plain children stay available when
the row needs a layout of its own.

The marker only lays things out and shows a loading effect. It keeps no
notification record, no unread count, no click action and no live status.
Bring those from your application state and combine the marker with `Badge`,
`Button`, `Link` or your navigation.

## Import

```rust
use isonomic_ui::component::marker::{
    Marker, MarkerAlignment, MarkerContent, MarkerIcon, MarkerLoadingStyle, MarkerVariant,
};
use isonomic_ui::component::shimmer::{ShimmerStyle, ShimmerText};
use isonomic_ui::component::{ActiveTheme as _, Icon, IconName, Sizable as _};
use isonomic_ui::{ParentElement as _, StyleRefinement, Styled as _};
use std::time::Duration;
```

## Anatomy and basic usage

With the typed slots, the icon and the label each keep their own style:

```rust
use isonomic_ui::component::marker::{Marker, MarkerContent, MarkerIcon};
use isonomic_ui::component::{Icon, IconName};
use isonomic_ui::*;

fn connected() -> impl IntoElement {
    Marker::new()
        .icon(MarkerIcon::new().child(Icon::new(IconName::CircleCheck)))
        .content(MarkerContent::new().text("Connected"))
}
```

Plain children suit a row whose layout is specific to your screen:

```rust
use isonomic_ui::component::marker::Marker;
use isonomic_ui::component::{Icon, IconName};
use isonomic_ui::*;

fn moved_to_trash() -> impl IntoElement {
    Marker::new()
        .child(Icon::new(IconName::Info))
        .child("Thread moved to the trash")
}
```

A new marker starts out like this:

| Setting | Starts as | Effect |
| --- | --- | --- |
| Variant | `Plain` | A row as wide as its parent, without a divider. |
| Alignment | unset | A `Separator` centres its label; the other variants start at the leading edge. |
| Loading | `false` | No loading effect. |
| Loading style | `Spinner` | The effect used once loading is turned on. |
| Icon slot | none | A spinner is added only for spinner loading when no icon was given. |
| Content | none | Add text or any element. |
| Minimum row height | `rems(1.)` | Tracks the shared type scale. |
| Gap | `gap_2()` | The kit's compact spacing. |

Add text through `MarkerContent::text` when it should take part in the
shimmer. Use `child` for any other element, or for text that should draw
exactly as given.

## Variants

### Plain

`Plain` is the default: a compact status row.

```rust
use isonomic_ui::component::marker::{Marker, MarkerContent, MarkerIcon};
use isonomic_ui::component::{ActiveTheme as _, Icon, IconName};
use isonomic_ui::*;

fn backed_up(cx: &App) -> impl IntoElement {
    let tick = Icon::new(IconName::CircleCheck);
    Marker::new()
        .icon(MarkerIcon::new().child(tick))
        .content(MarkerContent::new().text("Backed up"))
        .text_color(cx.theme().success)
}
```

There are no built-in values such as "online" or "read". Your application
picks the words, the icon and the colour, so one row type serves every
domain.

### Separator

`Separator` draws a flexible line on either side of the label:

```rust
use isonomic_ui::component::marker::{Marker, MarkerContent, MarkerVariant};
use isonomic_ui::*;

fn day_break() -> impl IntoElement {
    Marker::new()
        .with_variant(MarkerVariant::Separator)
        .content(MarkerContent::new().text("Monday"))
}
```

The lines are one pixel high and purely decorative; the label carries the
meaning. `separator_style` restyles both lines without rebuilding the row:

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::marker::{Marker, MarkerContent, MarkerVariant};
use isonomic_ui::*;

fn accented_break(cx: &App) -> impl IntoElement {
    let line = StyleRefinement::default().bg(cx.theme().ring);
    Marker::new()
        .content(MarkerContent::new().text("Last week"))
        .with_variant(MarkerVariant::Separator)
        .separator_style(line)
}
```

### Border

`Border` puts a rule along the bottom of the row with a little padding above
it:

```rust
use isonomic_ui::component::marker::{Marker, MarkerContent, MarkerIcon, MarkerVariant};
use isonomic_ui::component::{Icon, IconName};
use isonomic_ui::*;

fn unread_boundary() -> impl IntoElement {
    Marker::new()
        .with_variant(MarkerVariant::Border)
        .icon(MarkerIcon::new().child(Icon::new(IconName::Bell)))
        .content(MarkerContent::new().text("5 new replies"))
}
```

The rule is only a visual edge. Keep the count and what it means in the text,
so nobody has to rely on a colour or a line.

## Alignment

A marker always spans its row. `alignment` chooses where the children sit in
it and how wrapped lines of text line up:

```rust
use isonomic_ui::component::marker::{Marker, MarkerAlignment, MarkerContent, MarkerIcon};
use isonomic_ui::component::{Icon, IconName};
use isonomic_ui::*;

fn centred_notice() -> impl IntoElement {
    let info = MarkerIcon::new().child(Icon::new(IconName::Info));
    Marker::new()
        .icon(info)
        .content(MarkerContent::new().text("This chat is only visible to you"))
        .alignment(MarkerAlignment::Center)
}

fn read_receipt() -> impl IntoElement {
    Marker::new()
        .alignment(MarkerAlignment::End)
        .content(MarkerContent::new().text("Seen"))
}
```

Left unset, a `Separator` centres its label between its lines, while `Plain`
and `Border` rows begin at the leading edge. You may set an alignment on any
variant. A separator then draws only the line on the open side of its label:
with `Start` the line follows the label, with `End` it comes before it. Centred rows are
the usual form for system notices in a transcript, such as an answer that
was stopped or a send that failed with a retry button; an `End` row follows
an outgoing message with its delivery state.

## Loading styles

Turn on `loading(true)` and the marker keeps its variant and layout:

```rust
use isonomic_ui::component::marker::{Marker, MarkerContent, MarkerLoadingStyle};
use isonomic_ui::*;

fn fetching() -> impl IntoElement {
    Marker::new()
        .loading(true)
        .with_loading_style(MarkerLoadingStyle::Spinner)
        .content(MarkerContent::new().text("Fetching history…"))
}

fn pondering() -> impl IntoElement {
    Marker::new()
        .loading(true)
        .with_loading_style(MarkerLoadingStyle::Shimmer)
        .content(MarkerContent::new().text("Working it out…"))
}
```

The spinner follows a few simple rules:

- `Spinner` is the default loading style.
- With spinner loading and no `MarkerIcon`, a small spinner is put in front
  of the content for you.
- When you give a `MarkerIcon`, your icon is shown and no spinner is added.
- A `Separator` marker keeps its lines while it loads.
- A `Border` marker keeps its bottom rule while it loads.

The shimmer sweeps across text that was added with `text`:

```rust
use isonomic_ui::component::marker::{Marker, MarkerContent, MarkerLoadingStyle};
use isonomic_ui::*;

fn drafting() -> impl IntoElement {
    Marker::new()
        .loading(true)
        .with_loading_style(MarkerLoadingStyle::Shimmer)
        .content(MarkerContent::new().text("Drafting a summary…"))
}
```

Content made of other elements still works: with no typed text in the slot,
the content gently pulses in opacity instead. Icons and separator lines never
animate. With reduced motion turned on, the text is drawn still and stays
fully readable.

## Shimmer configuration

One `ShimmerStyle` sets up the text effect of a marker:

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::marker::{Marker, MarkerContent, MarkerLoadingStyle};
use isonomic_ui::component::shimmer::ShimmerStyle;
use isonomic_ui::*;
use std::time::Duration;

fn slow_sweep(cx: &App) -> impl IntoElement {
    let sweep = ShimmerStyle::new()
        .highlight_color(cx.theme().primary)
        .duration(Duration::from_millis(2500))
        .reverse(true)
        .spread(0.6)
        .once(false);
    Marker::new()
        .content(MarkerContent::new().text("Indexing the archive…"))
        .with_shimmer_style(sweep)
        .with_loading_style(MarkerLoadingStyle::Shimmer)
        .loading(true)
}
```

Out of the box a `ShimmerStyle` sweeps every two seconds, picks its highlight
from the theme, spreads over `0.3` of the width, runs from the leading edge
and repeats. `duration` never goes below one millisecond. `spread` takes a
fraction as `f32`, kept within `0.05..=1.0`, or a half-width in `Pixels`; a
value that is not finite is ignored. `reverse(true)` flips the direction and
`once(true)` stops after a single pass.

For a loading label outside any marker, use `ShimmerText` on its own:

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::shimmer::{ShimmerStyle, ShimmerText};
use isonomic_ui::*;

fn uploading(cx: &App) -> impl IntoElement {
    ShimmerText::new("Sending invoice-0412.pdf…")
        .with_shimmer_style(ShimmerStyle::new().spread(0.5))
        .text_sm()
        .text_color(cx.theme().muted_foreground)
}
```

`ShimmerText` takes its type and colour from `Styled`, keeps wrapping and
truncation, and builds its highlight from the theme's background and
foreground, so it reads well in light and dark themes.

## Icons, content, and interactive children

`MarkerIcon` is a small slot sized with `size_4()`. `MarkerContent` sets
`min_w_0()`, which lets a long label choose to wrap or to truncate:

```rust
use isonomic_ui::component::badge::Badge;
use isonomic_ui::component::marker::{Marker, MarkerContent, MarkerIcon};
use isonomic_ui::component::{Icon, IconName};
use isonomic_ui::*;

fn mentions() -> impl IntoElement {
    Marker::new()
        .icon(MarkerIcon::new().child(Icon::new(IconName::Bell)))
        .content(
            MarkerContent::new()
                .child("Mentions")
                .child(Badge::new().count(7)),
        )
}
```

Controls may sit inside a marker, but the row itself never becomes one:

```rust
use isonomic_ui::component::Sizable as _;
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::component::marker::{Marker, MarkerContent};
use isonomic_ui::*;

fn jump_to_latest() -> impl IntoElement {
    Marker::new().content(
        MarkerContent::new()
            .text("Newer replies below")
            .child(Button::new("jump-latest").ghost().xsmall().label("Jump")),
    )
}
```

Reach for `Button` for something the app does and `Link` for an address, and
leave focus and activation to them. When the whole row should respond to a
press, wrap its content in a real control in your own code; the marker
itself never takes a click handler.

## Custom styling and theme tokens

`Marker`, `MarkerIcon` and `MarkerContent` all implement `Styled`. What you
set is applied on top of the default layout and theme colours:

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::marker::{Marker, MarkerContent, MarkerIcon};
use isonomic_ui::component::{Icon, IconName};
use isonomic_ui::*;

fn highlighted(cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    Marker::new()
        .icon(MarkerIcon::new().child(Icon::new(IconName::Star)))
        .content(MarkerContent::new().text("Starred by you"))
        .rounded(theme.radius_lg)
        .bg(theme.accent)
        .text_color(theme.accent_foreground)
        .px_4()
        .py_1()
}
```

The separator lines take a `StyleRefinement` of their own, so you can change
their colour or thickness and leave the label and the row untouched:

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::marker::{Marker, MarkerContent, MarkerVariant};
use isonomic_ui::*;

fn thick_break(cx: &App) -> impl IntoElement {
    Marker::new()
        .with_variant(MarkerVariant::Separator)
        .separator_style(StyleRefinement::default().h(px(2.)).bg(cx.theme().border))
        .content(MarkerContent::new().text("Archived"))
}
```

Prefer the theme's roles, such as `accent`, `ring`, `border` and
`muted_foreground` with the matching foreground roles, over fixed colours. Radius, spacing,
type and line geometry follow the kit's shared scale, and style refinements
let a marker fit a dense toolbar or a roomy empty state.

## Accessibility and motion guidance

- Say the status, the boundary or the count in words. Icons, rules, opacity
  and colour only support the text.
- A marker is presentational unless you say otherwise. Give a row that
  reports progress an `id` and `role(Role::Status)` so assistive technology
  reads its updates; the role only applies once the row has an id.
- Put anything interactive in a `Button` or a `Link`, which bring focus,
  activation and a disabled state. Give the button a visible `label` when the
  action needs a name; a tooltip only adds to it.
- Never use a marker as an icon with no words. Add a visible or accessible
  label whenever the icon means something.
- Text added with `MarkerContent::text` stays on screen when reduced motion
  is on; only the shimmer frames stop. Other children keep their static
  content too.
- Loading text should name the task, such as "Exporting…" or "Saving…",
  instead of leaving the animation to say it.
- Check contrast after restyling, in a light theme and in a dark one.

```rust
use isonomic_ui::component::marker::{Marker, MarkerContent, MarkerLoadingStyle};
use isonomic_ui::*;

fn announced_progress() -> impl IntoElement {
    Marker::new()
        .id("sync-progress")
        .role(Role::Status)
        .loading(true)
        .with_loading_style(MarkerLoadingStyle::Spinner)
        .content(MarkerContent::new().text("Syncing 12 of 40 files…"))
}
```

## When to use another component

- `Badge` when all you need is a count, a dot or a short category.
- `Separator::horizontal().label(...)` for a labelled divider that needs no
  loading effect or icon.
- `Tag` for a free-standing status label outside a conversation row.
- `h_flex()` when the row shares nothing with a marker.
- `Message` or `Bubble` for an actual message with a sender and a surface.

## API reference

### `Marker`

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `new` | `()` | `Plain`, not loading, spinner style | Creates a marker. |
| `with_variant` | `MarkerVariant` | `Plain` | Plain row, separator lines or bottom rule. |
| `alignment` | `MarkerAlignment` | unset: `Separator` centres, others start | Places the children at the start, the centre or the end of the row. |
| `loading` | `bool` | `false` | Turns the loading effect on or off. |
| `with_loading_style` | `MarkerLoadingStyle` | `Spinner` | Spinner or shimmer. |
| `with_shimmer_style` | `ShimmerStyle` | `ShimmerStyle::default()` | Sets up the shimmer on text. |
| `separator_style` | `StyleRefinement` | the theme's border colour | Restyles the separator lines. |
| `id` | `impl Into<ElementId>` | none | Identity used by the accessibility tree. |
| `role` | `impl Into<RoleOverride>` | presentational | Announces the row, for example `Role::Status`; needs `id`. |
| `icon` | `MarkerIcon` | none | Adds a typed icon slot. |
| `content` | `MarkerContent` | none | Adds a typed content slot. |
| `child` / `children` | `impl IntoElement` | none | Adds any element. |
| `Styled` methods | `StyleRefinement` | compact themed row | Adjusts layout, colour and type. |

### `MarkerIcon`

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `new` | `()` | empty `size_4()` slot | Creates an icon slot. |
| `child` | `impl IntoElement` | none | Adds an icon, badge, spinner or other element. |
| `Styled` methods | `StyleRefinement` | `size_4()` | Adjusts the slot's size and layout. |

### `MarkerContent`

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `new` | `()` | empty `min_w_0()` slot | Creates a content slot. |
| `text` | `impl Into<SharedString>` | static until loading | Adds text that the shimmer can sweep. |
| `child` | `impl IntoElement` | none | Adds any rich content. |
| `Styled` methods | `StyleRefinement` | inherited type, compact layout | Adjusts wrapping, colour, spacing and type. |

### Related types

- [`MarkerVariant`]: the three treatments, plain, bordered or separator.
- [`MarkerAlignment`]: where the children sit: start, centre or end.
- [`MarkerLoadingStyle`]: a spinner, or a shimmer over the text.
- [`ShimmerStyle`], [`ShimmerText`]: loading text you can reuse anywhere.

[`MarkerVariant`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/marker.rs
[`MarkerAlignment`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/marker.rs
[`MarkerLoadingStyle`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/marker.rs
[`ShimmerStyle`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/shimmer.rs
[`ShimmerText`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/shimmer.rs
