# Attachment

A card for one file or image: a preview, its name and details, and
optional actions. It draws the upload status itself and comes with a
remove button and a retry control built in. The upload itself, the
selection and what opening a file means stay in your application.

## Overview

`Attachment` is built from optional, `Styled` slots: `AttachmentMedia`
for the preview, `AttachmentContent` for the title and description, and
`AttachmentActions` for your buttons or links. `AttachmentGroup` lines
cards up in a row that scrolls sideways.

## Import

```rust
use isonomic_ui::component::attachment::{
    Attachment, AttachmentActions, AttachmentContent, AttachmentDescription, AttachmentGroup,
    AttachmentMedia, AttachmentStatus, AttachmentTitle,
};
```

## Anatomy and basic usage

The typed builders spell out the usual file card:

```rust
use isonomic_ui::component::attachment::{
    Attachment, AttachmentActions, AttachmentContent, AttachmentDescription, AttachmentMedia,
    AttachmentTitle,
};
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::component::{Icon, IconName, Sizable as _};
use isonomic_ui::*;

fn contract_card() -> impl IntoElement {
    Attachment::new()
        .media(AttachmentMedia::new().child(Icon::new(IconName::FileText)))
        .content(
            AttachmentContent::new()
                .title(AttachmentTitle::new("lease-agreement.pdf"))
                .description(AttachmentDescription::new("PDF · 812 KB")),
        )
        .actions(
            AttachmentActions::new()
                .child(Button::new("lease-open").ghost().xsmall().label("Open")),
        )
}
```

Leave out any slot the item does not need. `AttachmentMedia::file` and
`AttachmentDescription::file` pick the glyph and write the type and size
line from a file name and its size in bytes:

```rust
use isonomic_ui::component::attachment::{
    Attachment, AttachmentContent, AttachmentDescription, AttachmentMedia, AttachmentTitle,
};
use isonomic_ui::*;

fn from_file(name: &str, bytes: u64) -> impl IntoElement {
    Attachment::new()
        .media(AttachmentMedia::file(name))
        .content(
            AttachmentContent::new()
                .title(AttachmentTitle::new(name.to_string()))
                .description(AttachmentDescription::file(name, bytes)),
        )
}
```

| A new card has | Value | Which means |
| --- | --- | --- |
| a status of | `Complete` | Nothing is left to do. |
| a layout of | `Horizontal` | Preview, details and actions sit in one row. |
| a size of | `Medium` | A 38 px preview in a card 56 px tall and, with content, 232 px wide. |
| slots | none | Add only those the item needs. |

## Media and image previews

Children give an icon-style preview; `src` shows an image, cropped to fill
the slot. `overlay` centers an element over the whole preview, such as a
play icon or a spinner.

```rust
use isonomic_ui::component::attachment::{
    Attachment, AttachmentContent, AttachmentDescription, AttachmentMedia, AttachmentTitle,
};
use isonomic_ui::component::{Icon, IconName};
use isonomic_ui::*;

fn clip_card(thumbnail: SharedUri) -> impl IntoElement {
    Attachment::new()
        .media(
            AttachmentMedia::new()
                .src(thumbnail)
                .overlay(Icon::new(IconName::Play)),
        )
        .content(
            AttachmentContent::new()
                .title(AttachmentTitle::new("site-walkthrough.mp4"))
                .description(AttachmentDescription::new("MP4 · 00:42")),
        )
}
```

The slot draws the status too: a dark layer with a spinner over an image
while in progress, and the retry control or an alert glyph once failed;
your overlays sit above it. A vertical card with no content is a square
image tile.

`with_size` gives the preview a size apart from the card's, and style
methods change its shape:

```rust
use isonomic_ui::component::attachment::AttachmentMedia;
use isonomic_ui::component::{ActiveTheme as _, Icon, IconName, Sizable as _, Size};
use isonomic_ui::*;

fn wide_preview(cx: &App) -> AttachmentMedia {
    AttachmentMedia::new()
        .with_size(Size::Large)
        .aspect_ratio(4. / 3.)
        .rounded(cx.theme().radius)
        .child(Icon::new(IconName::Folder))
}
```

## Lifecycle states

`AttachmentStatus` has five states. The card passes its status on to the
typed title, description and preview as it draws them.

| State | What the card does | Content that fits |
| --- | --- | --- |
| `Pending` | Dashed border; the preview is not dimmed. | "Waiting to upload" and a start action. |
| `Uploading` | Spinner, or a progress ring with `progress`; a bar along a card's bottom edge; the title shimmers. | "Uploading"; the percentage is added for you. |
| `Processing` | Spinner; the title shimmers. | "Scanning…" or another wait. |
| `Failed` | Danger border and description; retry control with `on_retry`, a ban glyph without. | The reason, plus `on_retry` or a `tooltip`. |
| `Complete` | Ready; the preview at full opacity. | Type, size and normal actions. |

```rust
use isonomic_ui::component::attachment::{
    Attachment, AttachmentContent, AttachmentDescription, AttachmentMedia, AttachmentStatus,
    AttachmentTitle,
};
use isonomic_ui::*;

fn scanning(name: &str) -> impl IntoElement {
    Attachment::new()
        .status(AttachmentStatus::Processing)
        .media(AttachmentMedia::file(name))
        .content(
            AttachmentContent::new()
                .title(AttachmentTitle::new(name.to_string()))
                .description(AttachmentDescription::new("Checking for viruses…")),
        )
}
```

Readers such as `is_complete`, `is_failed` and `is_in_progress` only
look at the status; `spoken` says it in words.

```rust
use isonomic_ui::component::attachment::AttachmentStatus;

fn can_send(statuses: &[AttachmentStatus]) -> bool {
    statuses.iter().all(|status| status.is_complete())
}
```

## Status inheritance and overrides

A typed title or description follows the card's status; give it a status
of its own to override that.

```rust
use isonomic_ui::component::attachment::{
    Attachment, AttachmentContent, AttachmentDescription, AttachmentStatus, AttachmentTitle,
};
use isonomic_ui::*;

fn second_try_failed() -> impl IntoElement {
    Attachment::new().status(AttachmentStatus::Failed).content(
        AttachmentContent::new()
            .title(AttachmentTitle::new("payroll-november.csv"))
            .description(
                AttachmentDescription::new("Earlier copy is still attached")
                    .status(AttachmentStatus::Complete),
            ),
    )
}
```

Elements added with `child` do not follow the status. A title's shimmer
can be tuned with a `ShimmerStyle`:

```rust
use isonomic_ui::component::attachment::AttachmentTitle;
use isonomic_ui::component::shimmer::ShimmerStyle;
use std::time::Duration;

fn slow_title() -> AttachmentTitle {
    AttachmentTitle::new("site-survey.zip").with_shimmer_style(
        ShimmerStyle::new()
            .duration(Duration::from_secs(2))
            .spread(0.5),
    )
}
```

A failed description turns the danger color, but its words should still
say what went wrong.

## Sizes and axes

`Attachment` takes the kit's sizes through `Sizable`. The whole geometry
scales together, in rems:

| Size | Preview | Title text | Card height | Card width |
| --- | --- | --- | --- | --- |
| `XSmall` | 28 px | 11 px | 40 px | 176 px |
| `Small` | 32 px | 12 px | 48 px | 200 px |
| `Medium` | 38 px | 13 px | 56 px | 232 px |
| `Large` | 44 px | 14 px | 64 px | 272 px |

A horizontal card with content takes the fixed width, so a row lines up;
`w_auto()` lets it hug its content instead.

`axis(Axis::Vertical)` puts the preview above the details, square by
default, with the actions over its upper trailing corner:

```rust
use isonomic_ui::component::Sizable as _;
use isonomic_ui::component::attachment::{
    Attachment, AttachmentContent, AttachmentDescription, AttachmentMedia, AttachmentTitle,
};
use isonomic_ui::*;

fn photo_tile(photo: SharedUri) -> impl IntoElement {
    Attachment::new()
        .axis(Axis::Vertical)
        .large()
        .media(AttachmentMedia::new().src(photo))
        .content(
            AttachmentContent::new()
                .title(AttachmentTitle::new("kitchen-after.jpg"))
                .description(AttachmentDescription::new("JPG · 4032 × 3024")),
        )
}
```

## Content and actions

`AttachmentContent` stacks the lines and takes extra children, such as a
badge. `AttachmentActions` only lays out the controls you give it.

```rust
use isonomic_ui::component::Sizable as _;
use isonomic_ui::component::attachment::{
    AttachmentActions, AttachmentContent, AttachmentDescription, AttachmentTitle,
};
use isonomic_ui::component::badge::Badge;
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::*;

fn reviewed_content() -> AttachmentContent {
    AttachmentContent::new()
        .title(AttachmentTitle::new("brand-guide.pdf"))
        .description(AttachmentDescription::new("PDF · 6.1 MB"))
        .child(Badge::new().count(2))
}

fn file_actions() -> AttachmentActions {
    AttachmentActions::new()
        .child(Button::new("guide-save").ghost().xsmall().label("Save"))
        .child(
            Button::new("guide-delete")
                .danger()
                .xsmall()
                .label("Delete"),
        )
}
```

A tooltip alone does not name a button: give it a label.

## Whole-card click

With an `id`, `on_click` makes the whole card a click target, for example
to open a preview. The click layer sits below the actions, so they stay
clickable on their own, and the card shows a muted hover surface.

```rust
use isonomic_ui::component::WindowExt as _;
use isonomic_ui::component::attachment::{
    Attachment, AttachmentContent, AttachmentDescription, AttachmentTitle,
};
use isonomic_ui::*;

fn openable() -> impl IntoElement {
    Attachment::new()
        .id("floor-plan")
        .on_click(|_, window, cx| window.push_notification("Opening the floor plan", cx))
        .content(
            AttachmentContent::new()
                .title(AttachmentTitle::new("floor-plan.png"))
                .description(AttachmentDescription::new("PNG · 940 KB")),
        )
}
```

The click layer takes no focus: offer the same action as a button too.

## Remove and retry controls

`on_remove` puts a small round button on the card's upper trailing
corner, shown on hover on desktops and always on touch screens.
`on_retry` works while the card is failed: a round button over an image,
or a "Retry" link after a typed description. Without it a failed card
reads as rejected. Both need an `id`.

```rust
use isonomic_ui::component::attachment::{Attachment, AttachmentMedia, AttachmentStatus};
use isonomic_ui::*;

struct Upload {
    id: u64,
    status: AttachmentStatus,
    thumb: SharedUri,
}

struct Composer {
    uploads: Vec<Upload>,
}

impl Composer {
    fn card(&self, upload: &Upload, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let id = upload.id;
        Attachment::new()
            .id(("upload", id))
            .status(upload.status)
            .axis(Axis::Vertical)
            .media(AttachmentMedia::new().src(upload.thumb.clone()))
            .on_remove(cx.listener(move |this, _, _, cx| {
                this.uploads.retain(|item| item.id != id);
                cx.notify();
            }))
            .on_retry(cx.listener(move |this, _, _, cx| {
                if let Some(item) = this.uploads.iter_mut().find(|item| item.id == id) {
                    item.status = AttachmentStatus::Uploading;
                }
                cx.notify();
            }))
    }
}
```

While uploading, `progress(percent)` shows a ring, a thin bar along the
bottom edge and the percentage. `tooltip(text)` holds a failure reason.

```rust
use isonomic_ui::component::attachment::{
    Attachment, AttachmentContent, AttachmentDescription, AttachmentStatus, AttachmentTitle,
};
use isonomic_ui::*;

fn halfway() -> impl IntoElement {
    Attachment::new()
        .id("survey-upload")
        .status(AttachmentStatus::Uploading)
        .progress(47.)
        .content(
            AttachmentContent::new()
                .title(AttachmentTitle::new("survey-results.xlsx"))
                .description(AttachmentDescription::new("Uploading")),
        )
}

fn too_large() -> impl IntoElement {
    Attachment::new()
        .id("raw-photo")
        .status(AttachmentStatus::Failed)
        .tooltip("Files over 25 MB can't be sent")
        .on_remove(|_, _, _| {})
}
```

## Groups

`AttachmentGroup` is a full-width row that scrolls sideways with the
kit's gap between cards. Its id keeps the scroll position, so keep it
stable for as long as the row is shown. `with_edge_fade(color)` blends an
edge into `color` whenever more cards lie beyond it, and
`track_scroll` drives the row from a `ScrollHandle` of yours.

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::attachment::{Attachment, AttachmentGroup, AttachmentMedia};
use isonomic_ui::*;

fn draft_files(names: &[&str], scroll: &ScrollHandle, cx: &App) -> impl IntoElement {
    AttachmentGroup::new("draft-files")
        .with_edge_fade(cx.theme().background)
        .track_scroll(scroll)
        .children(
            names
                .iter()
                .map(|name| Attachment::new().media(AttachmentMedia::file(name))),
        )
}
```

## Custom styling and theme tokens

Every part is `Styled`, applied after the defaults. Prefer theme roles to
raw colors.

```rust
use isonomic_ui::component::attachment::{
    Attachment, AttachmentContent, AttachmentDescription, AttachmentMedia, AttachmentTitle,
};
use isonomic_ui::component::{ActiveTheme as _, Icon, IconName};
use isonomic_ui::*;

fn highlighted(cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    Attachment::new()
        .w_full()
        .bg(theme.group_box)
        .border_color(theme.ring)
        .media(
            AttachmentMedia::new()
                .bg(theme.primary.opacity(0.1))
                .text_color(theme.primary)
                .child(Icon::new(IconName::File)),
        )
        .content(
            AttachmentContent::new()
                .title(AttachmentTitle::new("pricing.yaml").text_color(theme.primary))
                .description(AttachmentDescription::new("YAML · 3 KB")),
        )
}
```

## Accessibility and state guidance

- Put the file name and its type and size in text; a preview alone does
  not identify a file. With an `id`, `label(name)` makes the card a group
  read as the name and the state, such as "report.pdf, uploading, 40
  percent".
- Say Pending, Uploading, Processing and Failed in words too; the dashed
  border, the shimmer and the danger color only support them.
- The title's shimmer stops under reduced motion.
- Keep an action shown over an image reachable from the keyboard, not only
  on hover.

## Component boundaries

- Use `Button` and `Progress` directly rather than wrappers.
- The card only reports a click; what it opens stays with you.
- Selection and reordering belong in your own container.

## API reference

### The card

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `Attachment::new` | | ready, medium, in a row | An empty card. |
| `id` | `impl Into<ElementId>` | none | Needed by the click layer, remove, retry, tooltip and label. |
| `label` | `impl Into<SharedString>` | none | The name screen readers hear. |
| `on_click` / `on_remove` / `on_retry` | `Fn(&ClickEvent, &mut Window, &mut App)` | none | Card press, corner remove button, retry while failed. |
| `progress` | `f32` | none | Percent from 0 to 100, used while uploading. |
| `tooltip` | `impl Into<SharedString>` | none | Shown on hover. |
| `status` | `AttachmentStatus` | `Complete` | The lifecycle state. |
| `axis` | `Axis` | `Horizontal` | Row or stacked layout. |
| `media` / `content` / `actions` | the slot types | none | The three slots. |
| `xsmall` / `small` / `large` / `with_size` | `Sizable` | medium | The card's scale. |

### The preview slot

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `AttachmentMedia::new` / `file` | `&str` for `file` | empty | An empty slot, or one with the glyph for a file name. |
| `src` | `impl Into<ImageSource>` | none | An image preview. |
| `overlay` | `impl IntoElement` | none | Centered over the preview and its status. |
| `with_size` | `Size` | the card's size | A scale of its own. |

### Title, description and their stack

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `AttachmentContent::title` / `description` | the typed lines | none | Single lines that follow the status. |
| `AttachmentContent::child` | `impl IntoElement` | | Extra content such as a badge. |
| `AttachmentTitle::status` / `with_shimmer_style` | `AttachmentStatus` / `ShimmerStyle` | the card's | Its own state and shimmer. |
| `AttachmentDescription::file` | `&str`, `u64` | | The line written from a name and a size. |

### Actions and rows

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `AttachmentActions::child` | `impl IntoElement` | empty | Lays out your controls. |
| `AttachmentGroup::new` | `impl Into<ElementId>` | | A row that scrolls sideways. |
| `track_scroll` | `&ScrollHandle` | its own | Scrolls with your handle. |
| `with_edge_fade` | `impl Into<Hsla>` | none | Fades edges that hide cards. |

### Related types

- `AttachmentStatus`: `Pending`, `Uploading`, `Processing`, `Failed`,
  `Complete`.
- `FileFamily`, `file_kind`, `format_file_size`, `file_meta`,
  `spoken_label`: the file glyph, detail line and spoken name helpers.
- [Attachment source](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/attachment.rs)

## Installation

Add the kit to your application. `Attachment` lives in the `isonomic-ui`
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

Map each of your file records to a card in a group.

```rust
use isonomic_ui::component::attachment::{
    Attachment, AttachmentContent, AttachmentDescription, AttachmentGroup, AttachmentMedia,
    AttachmentStatus, AttachmentTitle,
};
use isonomic_ui::*;

struct PickedFile {
    key: u32,
    name: SharedString,
    bytes: u64,
    sent: Option<f32>,
}

fn picked_files(files: &[PickedFile]) -> impl IntoElement {
    AttachmentGroup::new("picked-files").children(files.iter().map(|file| {
        let status = match file.sent {
            Some(_) => AttachmentStatus::Uploading,
            None => AttachmentStatus::Complete,
        };
        Attachment::new()
            .id(("picked", file.key))
            .label(file.name.clone())
            .status(status)
            .progress(file.sent.unwrap_or(0.) * 100.)
            .on_remove(|_, _, _| {})
            .media(AttachmentMedia::file(&file.name))
            .content(
                AttachmentContent::new()
                    .title(AttachmentTitle::new(file.name.clone()))
                    .description(AttachmentDescription::file(&file.name, file.bytes)),
            )
    }))
}
```

## Props

| Field of your record | Maps to | Notes |
| --- | --- | --- |
| name | `label`, `AttachmentTitle::new`, `AttachmentMedia::file` | The glyph comes from the extension. |
| size in bytes | `AttachmentDescription::file` | Written as type and size, such as "PDF · 2.4 MB". |
| image source | `AttachmentMedia::src` | Images show as thumbnails. |
| status | `status` | `Uploading`, `Complete` or `Failed`. |
| progress, 0 to 1 | `progress(value * 100.)` | Percent while uploading. |
| error | `tooltip` and the description | Say the reason in words. |
