# Badge

A small marker pinned to the corner of another element. It shows a number,
a plain dot or an icon, and is the usual way to flag unread items, a
person's presence or a state on an avatar, an icon or a button.

## Import

```rust
use isonomic_ui::component::badge::Badge;
```

## Usage

### Badge with a count

`count` puts a number on the element the badge wraps. The marker only
appears while the count is above zero, so a count of `0` hides it without
any extra code.

Counts above the maximum read as the maximum followed by a plus sign. The
maximum is `99` until you change it with `max`.

```rust
use isonomic_ui::component::badge::Badge;
use isonomic_ui::component::{Icon, IconName};
use isonomic_ui::*;

fn unread() -> impl IntoElement {
    Badge::new().count(7).child(Icon::new(IconName::Inbox))
}
```

### Variants

- Number: the default, a count in a small pill.
- Dot: a tiny dot with no text, for a state rather than a quantity.
- Icon: an icon in a ringed circle at the lower corner.

```rust
use isonomic_ui::component::avatar::Avatar;
use isonomic_ui::component::badge::Badge;
use isonomic_ui::component::{Icon, IconName};
use isonomic_ui::*;

fn as_number() -> impl IntoElement {
    Badge::new()
        .count(12)
        .child(Avatar::new().name("Rosa Lind"))
}

fn as_dot() -> impl IntoElement {
    Badge::new().dot().child(Icon::new(IconName::Bell))
}

fn as_icon() -> impl IntoElement {
    Badge::new()
        .icon(IconName::Star)
        .child(Avatar::new().name("Tomas Ek"))
}
```

### Sizes

`Badge` implements the kit's `Sizable` trait. Match the badge size to the
size of what it decorates.

```rust
use isonomic_ui::component::Sizable as _;
use isonomic_ui::component::avatar::Avatar;
use isonomic_ui::component::badge::Badge;
use isonomic_ui::*;

fn sizes() -> impl IntoElement {
    div()
        .flex()
        .gap_4()
        .child(
            Badge::new()
                .small()
                .count(2)
                .child(Avatar::new().small().name("Ivo")),
        )
        .child(Badge::new().count(8).child(Avatar::new().name("Mei")))
        .child(
            Badge::new()
                .large()
                .count(40)
                .child(Avatar::new().large().name("Noor")),
        )
}
```

### Colors

The marker is red unless you pass another color. Take colors from the
theme so they follow light and dark mode.

```rust
use isonomic_ui::component::avatar::Avatar;
use isonomic_ui::component::badge::Badge;
use isonomic_ui::component::{ActiveTheme as _, Icon, IconName};
use isonomic_ui::*;

struct ColoredBadges;

impl Render for ColoredBadges {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .flex()
            .gap_4()
            .child(
                Badge::new()
                    .count(4)
                    .color(theme.blue)
                    .child(Avatar::new().name("Lena")),
            )
            .child(
                Badge::new()
                    .icon(IconName::Heart)
                    .color(theme.yellow)
                    .child(Avatar::new().name("Ravi")),
            )
            .child(
                Badge::new()
                    .dot()
                    .color(theme.green)
                    .child(Icon::new(IconName::Mic)),
            )
    }
}
```

### Badges on icons

Icons are the most common thing to decorate. A large icon leaves room for
a two or three digit count.

```rust
use isonomic_ui::component::badge::Badge;
use isonomic_ui::component::{Icon, IconName, Sizable as _};
use isonomic_ui::*;

fn alerts() -> impl IntoElement {
    Badge::new()
        .count(5)
        .child(Icon::new(IconName::Bell).large())
}

fn overflowing() -> impl IntoElement {
    // Reads "99+".
    Badge::new()
        .count(318)
        .child(Icon::new(IconName::Inbox).large())
}

fn higher_cap() -> impl IntoElement {
    // Reads "250", since the cap is now 500.
    Badge::new()
        .count(250)
        .max(500)
        .child(Icon::new(IconName::FileText))
}
```

### Badges on avatars

On an avatar a count tells how much is waiting from that person, an icon
gives their role or state, and a dot shows they are online.

```rust
use isonomic_ui::component::avatar::Avatar;
use isonomic_ui::component::badge::Badge;
use isonomic_ui::component::{ActiveTheme as _, IconName};
use isonomic_ui::*;

struct People;

impl Render for People {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let green = cx.theme().green;
        div()
            .flex()
            .gap_4()
            .child(Badge::new().count(3).child(Avatar::new().name("June Ito")))
            .child(
                Badge::new()
                    .icon(IconName::Check)
                    .color(green)
                    .child(Avatar::new().name("Omid Rahimi")),
            )
            .child(
                Badge::new()
                    .dot()
                    .color(green)
                    .child(Avatar::new().name("Kai Berg")),
            )
    }
}
```

### Nested badges

A badge can wrap another badge, so one element carries a count in the top
corner and an icon in the bottom corner at the same time.

```rust
use isonomic_ui::component::avatar::Avatar;
use isonomic_ui::component::badge::Badge;
use isonomic_ui::component::{ActiveTheme as _, IconName, Sizable as _};
use isonomic_ui::*;

struct Stacked;

impl Render for Stacked {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let verified = Badge::new()
            .large()
            .icon(IconName::CircleCheck)
            .color(theme.cyan)
            .child(Avatar::new().large().name("Ada Moreno"));
        Badge::new().large().count(64).child(verified)
    }
}
```

## API Reference

- [`Badge`]: the wrapper. It holds the children it decorates and draws one
  marker over them: a count, a dot or an icon.

### Sizing

`Badge` implements `Sizable`:

- `small()` and `xsmall()`: a compact marker
- `medium()`: the default
- `large()`: a bigger marker for large icons and avatars

[`Badge`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/badge.rs

## Examples

### Notification counters

```rust
use isonomic_ui::component::badge::Badge;
use isonomic_ui::component::{ActiveTheme as _, Icon, IconName, Sizable as _};
use isonomic_ui::*;

struct Counters;

impl Render for Counters {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .flex()
            .gap_6()
            .child(
                Badge::new()
                    .count(21)
                    .child(Icon::new(IconName::Inbox).large()),
            )
            .child(
                Badge::new()
                    .count(2)
                    .color(theme.danger)
                    .child(Icon::new(IconName::Bell).large()),
            )
            .child(
                Badge::new()
                    .count(4096)
                    .max(999)
                    .color(theme.warning)
                    .child(Icon::new(IconName::TriangleAlert)),
            )
    }
}
```

### Status markers

```rust
use isonomic_ui::component::avatar::Avatar;
use isonomic_ui::component::badge::Badge;
use isonomic_ui::component::{ActiveTheme as _, IconName};
use isonomic_ui::*;

struct Presence;

impl Render for Presence {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .flex()
            .gap_4()
            .child(
                Badge::new()
                    .dot()
                    .color(theme.success)
                    .child(Avatar::new().name("Online")),
            )
            .child(
                Badge::new()
                    .icon(IconName::CircleCheck)
                    .color(theme.info)
                    .child(Avatar::new().name("Checked")),
            )
            .child(
                Badge::new()
                    .icon(IconName::CircleAlert)
                    .color(theme.warning)
                    .child(Avatar::new().name("Away")),
            )
    }
}
```

### Where the marker sits

The variant decides the corner, so there is nothing to position by hand:

- Dot: a 6 px dot at the top end corner.
- Number: a pill at the top end corner that widens with the digits.
- Icon: a circle at the bottom end corner, ringed in the background color
  so it stands apart from the avatar under it.

In right-to-left layouts the end corner is on the left.

### How counts read

```text
count(5)              -> 5
count(99)             -> 99
count(100)            -> 99+
count(1200).max(999)  -> 999+
count(0)              -> no marker
```

## Overview

Next to the corner marker above, the extra crate has `StatusBadge`: a word
in a pill, such as "Running" or "Failed", tinted in one of five tones. It
can lead with a still dot, a pulsing live dot or an icon, carry a capped
count, and offer a remove button.

## When to use

- Where a run, task or agent stands, shown on its row or card: running, waiting
  on someone, finished, failed.
- A count beside a title or a sidebar entry: unread, waiting, errors.
- A short kind that is not a state, such as Beta or Draft, in the neutral
  tone.
- Work happening right now, with the live dot.

## When not to use

- Something to press or dismiss on its own: use a button, or the remove
  button of a `StatusBadge` inside a filter row.
- Totals in a page header: plain muted text is enough there.
- A sentence about a state: use a notification or an alert.
- A person: use `Avatar`, with a corner `Badge` if it needs a marker.

## Installation

Add the kit and its extra crate. `Badge` is in `isonomic-ui`;
`StatusBadge` is in `isonomic-ui-extra`.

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

## Usage with your data

Decide once which tone each of your states gets, and reuse that mapping on
every row.

```rust
use isonomic_ui::component::h_flex;
use isonomic_ui::*;
use isonomic_ui_extra::common::Tone;
use isonomic_ui_extra::status_badge::StatusBadge;

#[derive(Clone, Copy)]
enum JobState {
    Active,
    Blocked,
    Complete,
    Broken,
    Pending,
}

struct Job {
    id: u64,
    name: SharedString,
    state: JobState,
}

fn state_badge(job: &Job) -> StatusBadge {
    let id = ("job-state", job.id as usize);
    match job.state {
        JobState::Active => StatusBadge::new(id, "Active").tone(Tone::Info).live(true),
        JobState::Blocked => StatusBadge::new(id, "Blocked").tone(Tone::Warning).dot(),
        JobState::Complete => StatusBadge::new(id, "Complete").tone(Tone::Success),
        JobState::Broken => StatusBadge::new(id, "Broken").tone(Tone::Danger),
        JobState::Pending => StatusBadge::new(id, "Pending"),
    }
}

fn job_row(job: &Job) -> impl IntoElement {
    h_flex()
        .gap_3()
        .child(div().flex_1().min_w_0().child(job.name.clone()))
        .child(state_badge(job))
}
```

## More examples

### A count on its own

```rust
use isonomic_ui::*;
use isonomic_ui_extra::common::Tone;
use isonomic_ui_extra::status_badge::StatusBadge;

fn awaiting(reviews: u32) -> impl IntoElement {
    StatusBadge::new("awaiting", "Awaiting review")
        .tone(Tone::Warning)
        .count(reviews, 99)
}
```

### Leading with an icon

```rust
use isonomic_ui::assets::IconName;
use isonomic_ui::*;
use isonomic_ui_extra::status_badge::StatusBadge;

fn queued_for_later() -> impl IntoElement {
    StatusBadge::new("later", "Later today").icon(IconName::Time)
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `Badge::count` | `usize` | `0` | The number to show; `0` hides the marker. |
| `Badge::max` | `usize` | `99` | Counts above it read as the cap with a plus sign. |
| `Badge::dot` | none | off | Shows a dot instead of a number. |
| `Badge::icon` | `impl Into<Icon>` | none | Shows an icon in the lower corner instead of a number. |
| `Badge::color` | `impl Into<Hsla>` | `theme.red` | Fill of the marker. |
| `Badge::child` | `impl IntoElement` | none | The element the marker sits on. |
| `StatusBadge::new` | `impl Into<ElementId>`, `impl Into<SharedString>` | neutral | An id and the label, one or two words. |
| `StatusBadge::tone` | `Tone` | `Tone::Neutral` | Neutral, info, success, warning or danger tint. |
| `StatusBadge::medium` | none | small | A taller pill with larger text. |
| `StatusBadge::dot` | none | off | A still dot in the tone before the label. |
| `StatusBadge::live` | `bool` | `false` | The dot pulses while work runs. |
| `StatusBadge::icon` / `tone_icon` | `impl Into<Icon>` / none | none | An icon before the label, or the tone's own icon. |
| `StatusBadge::count` | `u32`, `u32` | none | A count and its cap, shown as `99+` above the cap. |
| `StatusBadge::solid` | `bool` | `false` | Fills the pill with the tone instead of tinting it. |
| `StatusBadge::on_remove` | `Fn(&mut Window, &mut App)` | none | Adds a named remove button. |

## Accessibility

- A `StatusBadge` is read as its label, so a row reads as its title
  followed by the state.
- The word always carries the state; the tone, dot and icon only repeat it.
  The live dot adds "in progress" to what a screen reader hears.
- A corner `Badge` count is only a number. Give the element it decorates a
  label that says what is counted, such as "4 unread messages".
- Each tone's text uses the theme's semantic colors, which stay readable on
  their tint in light and dark themes.

## Motion

- Only the live dot moves: a soft halo grows from it and fades, on a loop.
- With reduced motion on, the dot stays still.

## Responsive behavior

- A `StatusBadge` stays on one line. Give the row a `min_w_0` text cell so
  long titles shorten before the badge does.
- Corner markers grow with their digits instead of wrapping.
- Both follow the active theme, light or dark, with no extra setup.

## Notes

- Map states to tones in one function, as in the example above, and call it
  everywhere a state is drawn.
- Keep one colored badge per row. Several tinted badges side by side compete
  and none of them stands out.

## Related

- [Avatar](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/avatar/avatar.rs):
  a picture or initials for a person, often decorated with a corner badge.
- [Tag](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/tag.rs):
  a colored label for categories.
- [Status badge](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/status_badge.rs):
  the labelled pill with tones and a live dot.
- [Spinner](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/spinner.rs):
  a turning indicator for work in progress.
