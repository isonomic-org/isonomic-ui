# Shimmer

`ShimmerText` draws ordinary, readable text with a band of light passing
over it, for short loading states and content that is still being produced.
`ShimmerStyle` holds the look and timing of that band as a value you can
reuse; `ShimmerText`, `Marker` and attachment titles all accept it.

The text stays in charge of layout: fonts, wrapping and truncation behave
exactly as they do for any GPUI text. Shimmer does not swap the words for a
placeholder block, does not track whether anything is loading, and does not
announce progress. Keep a label that means something, and let your own
state decide when the shimmer starts and stops.

## When to use

- A "Thinking" or "Writing" label while an assistant reply is on its way.
- The name of a file that is uploading or being processed.
- A light text placeholder for brief background work.

For placeholder shapes use `Skeleton`, for a turning indicator use
`Spinner`, and when nothing is happening, plain text.

## Import

```rust
use std::time::Duration;

use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::shimmer::{ShimmerSpread, ShimmerStyle, ShimmerText};
use isonomic_ui::{ParentElement as _, Styled as _};
```

## Basic usage

The defaults follow the theme, so a label needs nothing more than its text.

```rust
use isonomic_ui::component::shimmer::ShimmerText;
use isonomic_ui::*;

fn thinking() -> impl IntoElement {
    ShimmerText::new("Thinking")
}
```

`ShimmerText` implements `Styled`. It inherits the text style around it, and
you can refine it like any other element.

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::shimmer::ShimmerText;
use isonomic_ui::*;

struct Drafting;

impl Render for Drafting {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ShimmerText::new("Drafting a summary of the thread")
            .text_sm()
            .text_color(cx.theme().muted_foreground)
            .max_w_full()
    }
}
```

Out of the box the shimmer behaves like this:

| Property | Default | Meaning |
| --- | --- | --- |
| Duration | 2 s | Time for the band to cross the text once. |
| Highlight color | from the theme | Worked out from the text color, the background and light or dark mode. |
| Spread | `0.3` of the width | Half the band's width, as a share of the text width; a fixed `Pixels` value also works. |
| Direction | start to end | `reverse(false)`. |
| Repetition | loops | `once(false)`. |
| Reduced motion | still text | No frames are requested; the words stay. |

Because the band color comes from the theme rather than a fixed white, it
stays visible on dark and light backgrounds. Set a color yourself only when
the label belongs to an accent of your product.

## Configure `ShimmerStyle`

Build one style when several labels should move together, and hand it to
each of them.

```rust
use std::time::Duration;

use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::shimmer::{ShimmerStyle, ShimmerText};
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

struct SharedSweep;

impl Render for SharedSweep {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sweep = ShimmerStyle::new()
            .duration(Duration::from_millis(2600))
            .highlight_color(cx.theme().info)
            .spread(0.4)
            .reverse(true);
        v_flex()
            .child(ShimmerText::new("Reading the repository").with_shimmer_style(sweep))
            .child(ShimmerText::new("Planning the change").with_shimmer_style(sweep))
    }
}
```

Every setting also exists directly on `ShimmerText`:

```rust
use std::time::Duration;

use isonomic_ui::component::shimmer::ShimmerText;
use isonomic_ui::*;

fn sending() -> impl IntoElement {
    ShimmerText::new("Sending")
        .duration(Duration::from_secs(3))
        .spread(0.55)
        .reverse(true)
        .once(true)
}
```

Pass a whole style with `with_shimmer_style` if several labels share it or
it is picked at run time, and for the direct methods when one label needs a one-off tweak.

### Duration

`duration` sets how long one crossing takes. Anything under a millisecond
becomes one millisecond, so passing zero does not switch the effect off. For
a single pass use `once(true)`; when nothing is loading, render plain text.

```rust
use std::time::Duration;

use isonomic_ui::component::shimmer::ShimmerText;
use isonomic_ui::*;

fn quick() -> impl IntoElement {
    ShimmerText::new("Opening").duration(Duration::from_millis(1200))
}
```

### Highlight color

Leave `highlight_color` alone to keep the theme's choice. When the label
belongs to an accent, pass a semantic theme color.

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::shimmer::ShimmerText;
use isonomic_ui::*;

struct Accent;

impl Render for Accent {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ShimmerText::new("Backing up").highlight_color(cx.theme().primary)
    }
}
```

A color you choose is painted over the glyphs as is, so check its contrast
in both themes. Prefer theme fields such as `primary` or `muted_foreground`
over literal colors.

### Spread

`spread` sets half the width of the band. A plain `f32` is a share of the
text width, kept between `0.05` and `1.0`. A `Pixels` value is a fixed half
width of at least one pixel, so labels of different lengths get the same
band. A value that is not finite is ignored.

```rust
use isonomic_ui::component::shimmer::ShimmerText;
use isonomic_ui::*;

fn narrow_band() -> ShimmerText {
    ShimmerText::new("Counting tokens").spread(0.1)
}

fn wide_band() -> ShimmerText {
    ShimmerText::new("Summarising").spread(0.8)
}

fn fixed_band() -> ShimmerText {
    ShimmerText::new("Same band on every row").spread(px(40.))
}
```

Tight rows read best with a narrow band, a short label with a wide one. A
fixed width keeps stacked labels in step.

### Direction and playing once

`reverse(true)` runs the band from end to start. `once(true)` stops it after
one crossing.

```rust
use isonomic_ui::component::shimmer::ShimmerText;
use isonomic_ui::*;

fn wrapping_up() -> impl IntoElement {
    ShimmerText::new("Wrapping up").reverse(true).once(true)
}
```

There is no setting for an angle, a pause or a progress value. When you need
one of those, keep the label still or animate it yourself.

## Compose with Marker

A `Marker` uses a shimmer style only while it is loading with
`MarkerLoadingStyle::Shimmer`. Give it its words through
`MarkerContent::text` so they can carry the band.

```rust
use std::time::Duration;

use isonomic_ui::component::marker::{Marker, MarkerContent, MarkerLoadingStyle};
use isonomic_ui::component::shimmer::ShimmerStyle;
use isonomic_ui::*;

fn searching_notes() -> impl IntoElement {
    let sweep = ShimmerStyle::new()
        .duration(Duration::from_millis(2400))
        .spread(0.35);
    Marker::new()
        .loading(true)
        .with_loading_style(MarkerLoadingStyle::Shimmer)
        .with_shimmer_style(sweep)
        .content(MarkerContent::new().text("Looking through your notes"))
}
```

When the content holds only other elements, the marker fades it gently in
and out instead of painting a band over it. Icons and divider lines do not
move, and the spinner loading style never shimmers.

## Compose with Attachment

An attachment title shimmers on its own while its status, set on the title
or inherited from the attachment, is `Uploading` or `Processing`. You can
change the look of that shimmer without rebuilding the attachment.

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::attachment::{
    Attachment, AttachmentContent, AttachmentDescription, AttachmentStatus, AttachmentTitle,
};
use isonomic_ui::component::shimmer::ShimmerStyle;
use isonomic_ui::*;

struct Upload;

impl Render for Upload {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sweep = ShimmerStyle::new()
            .highlight_color(cx.theme().info)
            .spread(0.5);
        let title = AttachmentTitle::new("quarterly-figures.xlsx").with_shimmer_style(sweep);
        Attachment::new()
            .status(AttachmentStatus::Uploading)
            .content(
                AttachmentContent::new()
                    .title(title)
                    .description(AttachmentDescription::new("Uploading")),
            )
    }
}
```

A status set on the title wins over the attachment's. Plain children added
with `AttachmentContent::child` do not see the attachment's status; use the
typed title when the shimmer matters.

## Use with messages and bubbles

`ShimmerText` is an element like any other, so it fits wherever text does.

```rust
use isonomic_ui::component::bubble::{Bubble, BubbleContent, BubbleVariant};
use isonomic_ui::component::message::{Message, MessageContent};
use isonomic_ui::component::shimmer::ShimmerText;
use isonomic_ui::*;

fn pending_reply() -> impl IntoElement {
    let bubble = Bubble::new()
        .with_variant(BubbleVariant::Ghost)
        .content(BubbleContent::new().child(ShimmerText::new("Working on an answer")));
    Message::new().content(MessageContent::new().bubble(bubble))
}
```

Replace the shimmer with the finished reply as soon as it is complete. A
label that keeps moving after the work ends misleads the reader.

## Styling, theme, and reduced motion

Style the font, size, color, wrapping and layout where you create the
label:

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::shimmer::ShimmerText;
use isonomic_ui::*;

struct Heading;

impl Render for Heading {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ShimmerText::new("Preparing your workspace")
            .text_lg()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(cx.theme().foreground)
            .max_w_full()
    }
}
```

Without an explicit color, the band is worked out from the theme's
foreground, background and light or dark mode, so a custom theme changes
every shimmer at once. A color you pass is yours to check.

If the user asked for reduced motion (`cx.reduce_motion()`), the label is
drawn as still text and asks
for no frames. Marker does the same for its typed text and keeps other
content still. There is no option to set; make sure the label reads well
when it does not move.

## Accessibility guidance

- Keep real words in the label. "Uploading the contract" tells far more
  than a moving band on its own.
- Never let the color, direction or motion stand for success, failure or a
  percentage.
- Once the work is done, has failed or was cancelled, take the shimmer
  away or put the result in its place.
- Reduced motion is handled for you: the text stays, still.
- Shimmer cannot be pressed. Put cancel, retry and links in a `Button` or a
  `Link`.
- Check any color you pass in both themes.

## When not to use Shimmer

Shimmer says that something is happening, not how far it has got.

- A known percentage belongs in `Progress`.
- A small turning indicator is a `Spinner`.
- Several lines of placeholder layout are `Skeleton` blocks.
- Once the state is settled, done or failed, show plain text and stop the
  motion.

## API reference

### `ShimmerStyle`

| Builder | Default | What it does |
| --- | --- | --- |
| `new()` | equals `Default` | A looping, theme-aware style with a two second sweep. |
| `duration(Duration)` | 2 s | One crossing; under 1 ms becomes 1 ms. |
| `highlight_color(impl Into<Hsla>)` | from the theme | A color of your own for the band. |
| `spread(impl Into<ShimmerSpread>)` | `0.3` | Half the band width: an `f32` share kept in `0.05..=1.0`, or `Pixels` of at least 1 px. |
| `reverse(bool)` | `false` | Runs the band from end to start. |
| `once(bool)` | `false` | Plays one crossing instead of looping. |

### `ShimmerText`

| Builder | Default | What it does |
| --- | --- | --- |
| `new(impl Into<SharedString>)` | default style | Loading text. |
| `id(impl Into<ElementId>)` | the text itself | Tells identical sibling labels apart. |
| `with_shimmer_style(ShimmerStyle)` | default style | Applies a shared style. |
| `duration`, `highlight_color`, `spread`, `reverse`, `once` | as above | The same settings, one at a time. |
| `Styled` methods | inherited text style | Font, color, wrapping and layout. |

### `ShimmerSpread`

| Variant | Meaning |
| --- | --- |
| `Relative(f32)` | Half width as a share of the text width; made from an `f32`. |
| `Absolute(Pixels)` | Half width as a fixed length; made from `Pixels`. |

### Related components

- [`Marker`]: status rows that load with a spinner or a shimmer.
- [`AttachmentTitle`]: a file name that shimmers while it uploads.
- [`Progress`]: progress with a known amount.
- [`Spinner`]: a compact indicator without an amount.

[`Marker`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/marker.rs
[`AttachmentTitle`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/attachment.rs
[`Progress`]: https://github.com/isonomic-org/isonomic-ui-kit/tree/main/crates/component/src/progress
[`Spinner`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/spinner.rs

## Overview

Placeholder blocks and shimmering words work as a pair while something
loads: `Skeleton` holds the layout of cards, lists and profiles, and
`ShimmerText` carries a moving label for a reply or a long task.

## More uses

- Cards, lists or profile headers that have not loaded, drawn as
  `Skeleton` blocks in the shape of what is coming.
- A moving status line while a reply or a long job is produced.

## More cases to avoid

- Very short waits, a few hundred milliseconds or less: a flash of
  placeholders feels slower than showing nothing at all.
- Work with a measurable amount: a progress bar shows how much remains.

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

Show placeholders shaped like a comment while it loads, and a moving label
while a reply is written.

```rust
use isonomic_ui::component::shimmer::ShimmerText;
use isonomic_ui::component::skeleton::Skeleton;
use isonomic_ui::component::{h_flex, v_flex};
use isonomic_ui::*;

fn comment_loading() -> impl IntoElement {
    h_flex()
        .gap_3()
        .child(
            Skeleton::new()
                .circle(px(32.))
                .loading_label("comment", "Loading comment"),
        )
        .child(
            v_flex()
                .gap_2()
                .child(Skeleton::new().w(px(140.)))
                .child(Skeleton::new().secondary().w(px(96.))),
        )
}

fn reply_pending() -> impl IntoElement {
    ShimmerText::new("Composing a reply")
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `Skeleton::w` | `impl Into<Length>` | full width | Width of the block. |
| `Skeleton::h` | `impl Into<Length>` | 10 px | Height of the block. |
| `Skeleton::rounded` | `impl Into<AbsoluteLength>` | 6 px | Corner radius. |
| `Skeleton::circle` | `impl Into<Pixels>` | none | A round block of that diameter, for avatars. |
| `Skeleton::secondary` | none | off | A fainter block. |
| `ShimmerText::new` | `impl Into<SharedString>` | none | The label the band crosses. |
| `ShimmerText::duration` | `Duration` | 2 s | Time for one crossing. |
| `ShimmerText` `Styled` methods | text style | inherited | Size, weight and color of the label. |

## Accessibility

- A `Skeleton` is silent unless one block of the area carries a
  `loading_label`, which announces it once.
- `ShimmerText` is still plain text underneath, and assistive technology
  reads it like any other label.

## Motion

- Each skeleton pulses its opacity on its own two second loop.
- With reduced motion on, the blocks hold still and the label is still
  text.

## Responsive behavior

- Skeleton blocks fill their parent's width unless you give them one.
- Both follow the active theme, light or dark.

## Guides

When a reply streams in, keep its container in place from the first frame:
show the shimmering label where the text will start, then swap in the words
as they arrive, so the page does not jump.
