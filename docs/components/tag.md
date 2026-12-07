# Tag

A compact label that sorts or describes content: a category, a state, a
version or some other property shown next to the thing it belongs to. It
comes in semantic tones, in any colour of the kit's palette, filled or
outlined, and holds text, an icon or both.

## Import

```rust
use isonomic_ui::component::tag::{Tag, TagVariant};
```

## Usage

### Basic Tags

Each constructor picks a tone; the text goes in as a child.

```rust
use isonomic_ui::component::h_flex;
use isonomic_ui::component::tag::Tag;
use isonomic_ui::*;

fn tones() -> impl IntoElement {
    h_flex()
        .gap_2()
        .child(Tag::primary().child("Pinned"))
        .child(Tag::secondary().child("Archived"))
        .child(Tag::danger().child("Overdue"))
        .child(Tag::success().child("Shipped"))
        .child(Tag::warning().child("On hold"))
        .child(Tag::info().child("Draft"))
}
```

### Tag Variants

The constructors are shorthands for `TagVariant`. Pass a variant to
`with_variant` when the tone is decided at run time; `Tag::new()` starts as
`Secondary`.

```rust
use isonomic_ui::component::tag::{Tag, TagVariant};
use isonomic_ui::*;

fn for_score(score: u8) -> impl IntoElement {
    let variant = match score {
        0..=3 => TagVariant::Danger,
        4..=6 => TagVariant::Warning,
        _ => TagVariant::Success,
    };
    Tag::new()
        .with_variant(variant)
        .child(format!("Score {score}"))
}
```

### Outline Tags

`outline()` drops the fill and draws an edge in the tone's colour, for a
lighter look in dense rows.

```rust
use isonomic_ui::component::h_flex;
use isonomic_ui::component::tag::Tag;
use isonomic_ui::*;

fn outlined() -> impl IntoElement {
    h_flex()
        .gap_2()
        .child(Tag::primary().outline().child("Owner"))
        .child(Tag::secondary().outline().child("Viewer"))
        .child(Tag::danger().outline().child("Blocked"))
        .child(Tag::success().outline().child("Verified"))
        .child(Tag::warning().outline().child("Expiring"))
        .child(Tag::info().outline().child("Invited"))
}
```

### Tag Sizes

Tags implement `Sizable`. The default is 18 px tall; `small()` and
`xsmall()` make it 16 px, `large()` 20 px.

```rust
use isonomic_ui::component::tag::Tag;
use isonomic_ui::component::{Sizable as _, h_flex};
use isonomic_ui::*;

fn sizes() -> impl IntoElement {
    h_flex()
        .gap_2()
        .items_center()
        .child(Tag::info().small().child("Compact"))
        .child(Tag::info().child("Regular"))
        .child(Tag::info().large().child("Roomy"))
}
```

### Custom Colors

`Tag::color` takes any `ColorName` of the kit's palette and derives a fill,
text and edge from it that work in light and dark themes.

```rust
use isonomic_ui::component::tag::Tag;
use isonomic_ui::component::{ColorName, h_flex};
use isonomic_ui::*;

fn palette() -> impl IntoElement {
    h_flex()
        .gap_2()
        .child(Tag::color(ColorName::Teal).child("Teal"))
        .child(Tag::color(ColorName::Amber).child("Amber"))
        .child(Tag::color(ColorName::Violet).child("Violet"))
        .child(Tag::color(ColorName::Rose).child("Rose"))
        .child(Tag::color(ColorName::Sky).child("Sky"))
        .child(Tag::color(ColorName::Lime).child("Lime"))
}
```

### Custom HSLA Colors

`Tag::custom` takes the fill, the text colour and the edge colour as they
are, for a brand colour outside the palette.

```rust
use isonomic_ui::component::tag::Tag;
use isonomic_ui::*;

fn brand() -> impl IntoElement {
    let fill = hsla(160. / 360., 0.55, 0.92, 1.);
    let text = hsla(160. / 360., 0.7, 0.25, 1.);
    let edge = hsla(160. / 360., 0.5, 0.6, 1.);
    Tag::custom(fill, text, edge).child("Partner")
}
```

### Rounded Corners

Corners follow the theme's radius unless you set one: `rounded_full()` for
a pill, `rounded(px(..))` for any radius, `rounded(px(0.))` for square.

```rust
use isonomic_ui::component::h_flex;
use isonomic_ui::component::tag::Tag;
use isonomic_ui::*;

fn corners() -> impl IntoElement {
    h_flex()
        .gap_2()
        .child(Tag::secondary().rounded_full().child("Pill"))
        .child(Tag::secondary().rounded(px(6.)).child("Soft"))
        .child(Tag::secondary().rounded(px(0.)).child("Square"))
}
```

### Combined Styles

The options stack freely.

```rust
use isonomic_ui::component::tag::Tag;
use isonomic_ui::component::{ColorName, Sizable as _, h_flex};
use isonomic_ui::*;

fn mixed() -> impl IntoElement {
    h_flex()
        .gap_2()
        .child(Tag::success().small().rounded_full().child("Live"))
        .child(Tag::warning().outline().rounded(px(2.)).child("Review"))
        .child(Tag::color(ColorName::Indigo).outline().child("Workspace"))
        .child(Tag::secondary().mono().child("v3.1.0"))
}
```

`mono()` sets the text in the theme's monospaced font at regular weight, for
identifiers, versions and hashes.

## Tag Categories and Use Cases

### Status Tags

The semantic tones read as states.

```rust
use isonomic_ui::component::tag::Tag;
use isonomic_ui::*;

fn deploy_states() -> [Tag; 4] {
    [
        Tag::success().child("Deployed"),
        Tag::warning().child("Rolling out"),
        Tag::danger().child("Rolled back"),
        Tag::info().child("Scheduled"),
    ]
}
```

### Category Labels

Palette colours help people recognise a topic at a glance.

```rust
use isonomic_ui::component::ColorName;
use isonomic_ui::component::tag::Tag;
use isonomic_ui::*;

fn topics() -> [Tag; 4] {
    [
        Tag::secondary().child("General"),
        Tag::color(ColorName::Cyan).child("Research"),
        Tag::color(ColorName::Emerald).child("Operations"),
        Tag::color(ColorName::Fuchsia).child("Brand"),
    ]
}
```

### Priority Indicators

Strong tones for what is urgent, a quiet one for what can wait.

```rust
use isonomic_ui::component::tag::Tag;
use isonomic_ui::*;

fn priorities() -> [Tag; 3] {
    [
        Tag::danger().child("Urgent"),
        Tag::warning().child("Soon"),
        Tag::secondary().child("Later"),
    ]
}
```

### Feature Tags

Small tags flag what is new or limited about a feature.

```rust
use isonomic_ui::component::Sizable as _;
use isonomic_ui::component::tag::Tag;
use isonomic_ui::*;

fn flags() -> [Tag; 4] {
    [
        Tag::primary().small().child("New"),
        Tag::success().small().child("Stable"),
        Tag::info().small().child("Preview"),
        Tag::warning().small().child("Waitlist"),
    ]
}
```

## API Reference

### Tag Creation Methods

| Method | Description |
| --- | --- |
| `new()` | A tag in the default `Secondary` tone |
| `primary()` | The theme's primary colour |
| `secondary()` | A neutral grey |
| `danger()` | Red, for errors and failures |
| `success()` | Green, for finished and healthy |
| `warning()` | Orange, for caution |
| `info()` | Blue, for neutral information |
| `color(ColorName)` | A colour of the kit's palette |
| `custom(color, foreground, border)` | Your own fill, text and edge colours |
| `with_variant(TagVariant)` | Any of the above as a value |

### Style Methods

| Method | Description |
| --- | --- |
| `outline()` | No fill, an edge in the tone's colour |
| `mono()` | Monospaced text at regular weight |
| `rounded(radius)` | A corner radius of your own |
| `rounded_full()` | Pill-shaped corners |

### Size Methods (Sizable)

| Method | Description |
| --- | --- |
| `xsmall()` / `small()` | 16 px tall, 10 px text |
| `large()` | 20 px tall, 12 px text |
| `with_size(size)` | Any `Size` |

### Content Methods (ParentElement)

| Method | Description |
| --- | --- |
| `child(element)` | Adds text, an icon or any element |
| `children(elements)` | Adds several at once |

Source: [`tag.rs`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/tag.rs)

## Examples

### Tag Collections

Lay tags out with the flex helpers, in a row or a column.

```rust
use isonomic_ui::component::tag::Tag;
use isonomic_ui::component::{Sizable as _, h_flex, v_flex};
use isonomic_ui::*;

fn stack_row() -> impl IntoElement {
    h_flex()
        .gap_2()
        .child(Tag::primary().child("Rust"))
        .child(Tag::success().child("GPUI"))
        .child(Tag::info().child("Wasm"))
}

fn severity_column() -> impl IntoElement {
    v_flex()
        .gap_1()
        .child(Tag::danger().small().child("Sev 1"))
        .child(Tag::warning().small().child("Sev 2"))
        .child(Tag::secondary().small().child("Sev 3"))
}
```

### Status Dashboard Tags

A name above each state gives a quick health board.

```rust
use isonomic_ui::component::tag::Tag;
use isonomic_ui::component::{h_flex, v_flex};
use isonomic_ui::*;

fn service(name: &'static str, state: Tag) -> impl IntoElement {
    v_flex().gap_1().child(name).child(state)
}

fn health() -> impl IntoElement {
    h_flex()
        .gap_4()
        .child(service("Search", Tag::success().child("Healthy")))
        .child(service("Billing", Tag::warning().child("Degraded")))
        .child(service("Exports", Tag::danger().child("Offline")))
}
```

### Interactive Tag Lists

A tag has no click handler of its own. Wrap it in an element with an id to
build a filter row.

```rust
use isonomic_ui::component::tag::Tag;
use isonomic_ui::component::{Sizable as _, h_flex};
use isonomic_ui::*;

fn filters(active: usize, on_pick: impl Fn(usize) + Clone + 'static) -> impl IntoElement {
    let names = ["Everything", "Open", "Closed"];
    h_flex()
        .gap_2()
        .children(names.into_iter().enumerate().map(move |(ix, name)| {
            let tag = if ix == active {
                Tag::primary()
            } else {
                Tag::secondary().outline()
            };
            let on_pick = on_pick.clone();
            div()
                .id(("filter", ix))
                .cursor_pointer()
                .on_click(move |_, _window, _cx| on_pick(ix))
                .child(tag.small().child(name))
        }))
}
```

### Color-Coded Categories

One palette colour per kind of issue, wrapping onto new lines when the row
is full.

```rust
use isonomic_ui::component::tag::Tag;
use isonomic_ui::component::{ColorName, h_flex};
use isonomic_ui::*;

fn issue_kinds() -> impl IntoElement {
    let kinds = [
        (ColorName::Red, "Regression"),
        (ColorName::Blue, "Request"),
        (ColorName::Green, "Polish"),
        (ColorName::Purple, "Docs"),
        (ColorName::Yellow, "Support"),
        (ColorName::Pink, "Idea"),
    ];
    h_flex()
        .gap_2()
        .flex_wrap()
        .children(kinds.map(|(color, kind)| Tag::color(color).child(kind)))
}
```

### Pill-Style Tags

Small pills work well for skills or interests.

```rust
use isonomic_ui::component::tag::Tag;
use isonomic_ui::component::{ColorName, Sizable as _, h_flex};
use isonomic_ui::*;

fn skills() -> impl IntoElement {
    let skills = [
        (ColorName::Orange, "Writing"),
        (ColorName::Teal, "Data"),
        (ColorName::Indigo, "Audio"),
    ];
    h_flex().gap_2().flex_wrap().children(
        skills.map(|(color, skill)| Tag::color(color).rounded_full().small().child(skill)),
    )
}
```

## Behavior Notes

- Colours come from the active theme, so tags follow light and dark mode.
- An outlined tag keeps its edge visible on any background.
- Small tags use less padding and smaller text.
- Palette and semantic tones adapt their fill and text to the theme mode;
  `custom` colours are used exactly as given.
- A tag only displays; it has no click, hover or remove handling.
- A tag never wraps its text and never shrinks inside a flex row.
- The corner radius comes from the theme and the size unless you set one,
  and is square when the theme uses square corners.

## Design Guidelines

### When to Use Tags

- **Grouping**: mark content by kind, subject or theme.
- **State**: show where something stands, or how healthy it is.
- **Properties**: show an attribute such as a plan, a region or a version.
- **Filters**: show which filters or choices are in effect.
- **Release stage**: point out what is new, in preview or limited.

### Color Usage

- **Semantic tones**: danger for errors, success for done, warning for
  caution, info for neutral notes.
- **Palette colours**: give each category its own `ColorName` when colour
  helps people tell them apart.
- **Custom colours**: keep `custom` for brand colours and other fixed needs.

### Size Guidelines

- **Small**: for metadata and tight rows.
- **Medium**: the default, readable in most places.
- **Rounding**: `rounded_full()` for pills, `rounded()` when a design calls
  for a set radius.

## Overview

A short coloured label for a state, a kind or a stage. It takes a soft tint
in one of the semantic tones or a palette colour, can lead with an icon,
and keeps to one line.

## When to use

- The state of a task, run or assistant on a row or card: Running,
  Waiting, Done, Failed.
- A kind or a stage that is not a state, such as Preview, Team or Draft, in
  a neutral or palette colour.
- A short property of an item: a version, a region, a plan.

## When not to use

- Something people press or remove: use a button, or the
  [tag input](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/tag_input.rs)
  for removable chips.
- A count on an icon or an avatar: use the
  [badge](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/badge.rs).
- Counts and summaries in a header: keep them as plain grey text.
- A whole sentence about a state: use a notification or an alert.
- A person or an assistant: use an avatar.

## Installation

Add the kit to your application. The tag lives in the `isonomic-ui` crate.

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

Map your own states to tones in one place and reuse the map on every row.

```rust
use isonomic_ui::component::tag::Tag;
use isonomic_ui::component::{Sizable as _, h_flex};
use isonomic_ui::*;

enum JobState {
    Running,
    Waiting,
    Finished,
    Broken,
    Queued,
}

fn state_tag(state: &JobState) -> Tag {
    match state {
        JobState::Running => Tag::info().child("Running"),
        JobState::Waiting => Tag::warning().child("Needs input"),
        JobState::Finished => Tag::success().child("Finished"),
        JobState::Broken => Tag::danger().child("Broken"),
        JobState::Queued => Tag::secondary().child("Queued"),
    }
}

fn job_row(name: SharedString, state: &JobState) -> impl IntoElement {
    h_flex()
        .gap_3()
        .items_center()
        .child(div().flex_1().min_w_0().truncate().child(name))
        .child(state_tag(state).small())
}
```

## More examples

### With an icon

Any element can go before the text, such as a small icon in the tag's own
text colour.

```rust
use isonomic_ui::component::tag::Tag;
use isonomic_ui::component::{Icon, IconName, Sizable as _};
use isonomic_ui::*;

fn scheduled() -> impl IntoElement {
    Tag::info()
        .child(Icon::new(IconName::Time).xsmall())
        .child("Scheduled")
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `Tag::child` | `impl IntoElement` | none | The text: one or two words, plus an optional icon. |
| `Tag::with_variant` | `TagVariant` | `Secondary` | The tone: `Primary`, `Secondary`, `Danger`, `Success`, `Warning`, `Info`, `Color(ColorName)` or `Custom`. |
| `Tag::outline` | none | filled | An edge instead of a fill. |
| `Tag::mono` | none | off | Monospaced text. |
| `Tag::with_size` | `impl Into<Size>` | `Medium` | 16, 18 or 20 px tall. |
| `Tag::rounded` | `impl Into<AbsoluteLength>` | from theme | The corner radius. |
| Styled methods | `StyleRefinement` | none | Any other style, applied last. |

## Accessibility

- A tag is plain text where it stands, so a row reads as its name followed
  by its state.
- Colour is never the only signal: the word names the state.
- Each tone's text colour is chosen to stay readable on its fill in light
  and dark themes.

## Motion

- A tag does not move. For a dot that pulses while work runs, use the
  [status badge](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/status_badge.rs).

## Responsive behavior

- A tag stays on one line and does not shrink inside a flex row; give the
  text next to it `min_w_0` and `truncate` so the row gives way instead.
- Dark mode follows the active theme.

## Notes

- Decide once which tone stands for which state, and reuse that mapping.
- Keep to one coloured tag per row: several side by side compete and the
  meaning of each is lost.

## Related

- [Badge](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/badge.rs): a count, dot or icon pinned to another element.
- [Status badge](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/status_badge.rs): a state label with a live dot, a capped count and a remove button.
- [Tag input](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/tag_input.rs): several values in one field, as removable chips.
- [Spinner](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/spinner.rs): a turning mark for work in progress.
