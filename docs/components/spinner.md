# Spinner

A small animated mark for work that is running right now. By default it is
a faint ring with a quarter arc running round it, drawn in the icon color;
it can also draw a bare arc, eight rays, three dots, or turn any icon you
give it.

## Import

```rust
use isonomic_ui::component::spinner::{Spinner, SpinnerStyle};
```

## Usage

### Basic

```rust
use isonomic_ui::component::spinner::Spinner;
use isonomic_ui::*;

fn busy() -> impl IntoElement {
    Spinner::new()
}
```

### Styles

`SpinnerStyle` picks how the mark is drawn. `arc`, `rays` and `dots` are
shorthands for `style` with the matching value.

- `Ring`: the default, a faint ring with a running quarter arc.
- `Arc`: a three-quarter arc turning on its own, with no ring.
- `Rays`: eight short rays lighting up in turn, for a thinking state.
- `Dots`: three dots lighting up in a row, quiet enough for a line of text.

```rust
use isonomic_ui::component::spinner::{Spinner, SpinnerStyle};
use isonomic_ui::*;

fn every_style() -> impl IntoElement {
    div()
        .flex()
        .gap_4()
        .child(Spinner::new())
        .child(Spinner::new().arc())
        .child(Spinner::new().rays())
        .child(Spinner::new().style(SpinnerStyle::Dots))
}
```

### Color

The spinner draws in the theme's icon ink unless you set a color; the ring
behind the arc uses the same color, faint.

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::spinner::Spinner;
use isonomic_ui::*;

struct Tinted;

impl Render for Tinted {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .flex()
            .gap_3()
            .child(Spinner::new().color(theme.info))
            .child(Spinner::new().color(theme.success))
            .child(Spinner::new().arc().color(theme.primary))
    }
}
```

### Sizes

`Spinner` implements `Sizable`. Pass a pixel value to `with_size` for a size
of your own.

```rust
use isonomic_ui::component::Sizable as _;
use isonomic_ui::component::spinner::Spinner;
use isonomic_ui::*;

fn sizes() -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap_3()
        .child(Spinner::new().xsmall())
        .child(Spinner::new().small())
        .child(Spinner::new())
        .child(Spinner::new().large())
        .child(Spinner::new().with_size(px(48.)))
}
```

### Turning an icon

`icon` replaces the drawn mark with an icon that rotates. A turned icon
eases in and out on each turn; `ease` sets another curve.

```rust
use isonomic_ui::component::spinner::Spinner;
use isonomic_ui::component::{ActiveTheme as _, IconName, Sizable as _};
use isonomic_ui::*;

struct Turning;

impl Render for Turning {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .gap_3()
            .child(Spinner::new().icon(IconName::LoaderCircle))
            .child(
                Spinner::new()
                    .icon(IconName::RefreshCw)
                    .large()
                    .color(cx.theme().cyan),
            )
            .child(Spinner::new().icon(IconName::Loader).ease(linear))
    }
}
```

## Available icons

### Loading icons

- `LoaderCircle`: an open circle that reads well when it turns.
- `Loader`: short spokes around a center.
- `RefreshCw` and `RotateCw`: arrows for a sync or a reload.

### Other icons

- Any `IconName`, or any icon from the full catalog, can be turned, but
  shapes that look the same from every angle turn best.

## Animation

- Speed: one cycle every 800 ms; the dots style slows to 1.2 s so it reads
  as a wave.
- Easing: linear for the drawn styles, ease in and out for a turned icon;
  change it with `ease`.
- Repeat: forever, until the spinner leaves the tree.
- Motion: the ring and arc rotate a full turn per cycle; rays and dots stay
  in place and light up in turn.

## Size reference

| Size | Method | Pixels |
| --- | --- | --- |
| Extra small | `.xsmall()` | 12 px |
| Small | `.small()` | 14 px |
| Medium | default | 16 px |
| Large | `.large()` | 20 px |
| Any other | `.with_size(px(n))` | the value given |

## Examples

### Loading states

```rust
use isonomic_ui::component::spinner::Spinner;
use isonomic_ui::component::{ActiveTheme as _, Sizable as _};
use isonomic_ui::*;

struct States;

impl Render for States {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .flex()
            .gap_4()
            .child(Spinner::new().color(theme.muted_foreground))
            .child(Spinner::new().arc().color(theme.info))
            .child(Spinner::new().large().color(theme.primary))
    }
}
```

### Spinners in a status list

A running row shows a spinner where the finished rows show a check, so the
icons line up.

```rust
use isonomic_ui::component::spinner::Spinner;
use isonomic_ui::component::{Icon, IconName, Sizable as _, h_flex, v_flex};
use isonomic_ui::*;

fn check_row(title: &'static str, done: bool) -> impl IntoElement {
    let mark = if done {
        Icon::new(IconName::CircleCheck).small().into_any_element()
    } else {
        Spinner::new().small().into_any_element()
    };
    h_flex().gap_2().child(mark).child(title)
}

fn checks() -> impl IntoElement {
    v_flex()
        .gap_1()
        .child(check_row("Lint", true))
        .child(check_row("Unit tests", true))
        .child(check_row("Integration tests", false))
}
```

### Size variations

```rust
use isonomic_ui::component::spinner::Spinner;
use isonomic_ui::component::{ActiveTheme as _, Sizable as _};
use isonomic_ui::*;

struct BySize;

impl Render for BySize {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .flex()
            .items_center()
            .gap_4()
            // Inline with small text.
            .child(Spinner::new().xsmall().color(theme.muted_foreground))
            // Inside a primary button.
            .child(Spinner::new().small().color(theme.primary_foreground))
            .child(Spinner::new().color(theme.primary))
            // A whole panel waiting.
            .child(Spinner::new().with_size(px(36.)).color(theme.warning))
    }
}
```

### Inside other components

A button shows its own spinner while `loading(true)` is set, in place of
its icon, and ignores clicks until it is cleared.

```rust
use isonomic_ui::component::button::Button;
use isonomic_ui::component::spinner::Spinner;
use isonomic_ui::component::{ActiveTheme as _, Sizable as _, h_flex};
use isonomic_ui::*;

struct Publishing {
    busy: bool,
}

impl Render for Publishing {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let muted = cx.theme().muted_foreground;
        let publish = Button::new("publish")
            .label(if self.busy { "Publishing" } else { "Publish" })
            .loading(self.busy);
        let header = h_flex()
            .gap_2()
            .child("Exporting report")
            .child(Spinner::new().small().color(muted));
        let full_panel = div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(Spinner::new().large());
        div().child(publish).child(header).child(full_panel)
    }
}
```

## Performance considerations

- Each frame paints a few short paths on a small canvas; no images are
  loaded.
- The spinner only asks for new frames while it is on screen.
- Many spinners in one view are fine, but a single spinner for a whole area
  reads more calmly than one per row.

## Common patterns

### Showing a spinner only while loading

```rust
use isonomic_ui::component::Sizable as _;
use isonomic_ui::component::h_flex;
use isonomic_ui::component::spinner::Spinner;
use isonomic_ui::prelude::FluentBuilder as _;
use isonomic_ui::*;

fn sync_status(syncing: bool) -> impl IntoElement {
    h_flex()
        .gap_2()
        .child("Calendar")
        .when(syncing, |row| row.child(Spinner::new().xsmall()))
}
```

### Spinner with text

```rust
use isonomic_ui::component::Sizable as _;
use isonomic_ui::component::h_flex;
use isonomic_ui::component::spinner::Spinner;
use isonomic_ui::*;

fn fetching() -> impl IntoElement {
    h_flex()
        .gap_2()
        .child(Spinner::new().small())
        .child("Fetching invoices")
}
```

### Over the content

```rust
use isonomic_ui::component::spinner::Spinner;
use isonomic_ui::component::{ActiveTheme as _, Sizable as _, v_flex};
use isonomic_ui::*;

struct Covered;

impl Render for Covered {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let scrim = cx.theme().background.opacity(0.85);
        div().relative().size_full().child("Chart").child(
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .bg(scrim)
                .child(
                    v_flex()
                        .items_center()
                        .gap_2()
                        .child(Spinner::new().large())
                        .child("Recalculating"),
                ),
        )
    }
}
```

## Overview

A compact spinner for work that runs now and ends by itself. It takes the
icon color by default, comes in any size, fits in a button or a status row,
and is announced to screen readers only when you give it a label.

## When to use

- Work that is under way and will finish without the user: a run, a check,
  a connection, saving a file.
- Swapped in for a button's icon during the action it starts, so the
  button does not change width.
- As the status mark on an unfinished row, lined up with the checks of
  finished ones.

## When not to use

- A whole area waiting for data: use `Skeleton` so the layout holds.
- A reply being thought out or written: use a thinking indicator or
  `ShimmerText`.
- Work with a known length: show a `Progress` bar instead.

## Installation

Add the kit to your application. `Spinner` lives in the `isonomic-ui`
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

Swap the button's icon for the built-in spinner while a request runs, and
label a spinner that stands alone.

```rust
use isonomic_ui::component::button::Button;
use isonomic_ui::component::spinner::Spinner;
use isonomic_ui::component::{IconName, Sizable as _};
use isonomic_ui::*;

struct LinkRepository {
    linking: bool,
}

impl Render for LinkRepository {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let button = Button::new("link-repo")
            .icon(IconName::Network)
            .label(if self.linking {
                "Linking"
            } else {
                "Link repository"
            })
            .loading(self.linking)
            .on_click(cx.listener(|this, _, _, cx| {
                this.linking = true;
                cx.notify();
            }));
        // Alone, with no words beside it, the spinner names what it waits for.
        let lone = Spinner::new()
            .xsmall()
            .loading_label("dns-check", "Checking the domain");
        div().flex().gap_3().child(button).child(lone)
    }
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `Spinner::style` | `SpinnerStyle` | `Ring` | How the mark is drawn: ring, arc, rays or dots. |
| `Spinner::arc` / `rays` / `dots` | none | off | Shorthands for `style`. |
| `Spinner::color` | `Hsla` | icon ink | Color of the mark; the ring uses it faintly. |
| `Spinner::icon` | `impl Into<Icon>` | none | Turns this icon instead of drawing a mark. |
| `Spinner::ease` | `Fn(f32) -> f32` | linear, or ease in out for an icon | Easing of each cycle. |
| `Spinner::loading_label` | `impl Into<ElementId>`, `impl Into<SharedString>` | none | Announces the spinner as a named progress indicator. |
| `Sizable` methods | `xsmall`, `small`, `large`, `with_size` | medium, 16 px | The diameter. |

## Accessibility

- With `loading_label`, the spinner is a progress indicator with a name, so
  a screen reader says what is loading.
- Without it, the spinner is decoration and is skipped; the words beside it,
  such as "Linking", carry the meaning and nothing is read twice.
- It draws in the icon ink by default, so it has the same contrast as the
  icons around it.

## Motion

- The ring turns once every 800 ms at an even pace, with the arc on a faint
  copy of its own color.
- It keeps turning under the reduced motion setting: it is the only sign
  that the work is still going.

## Responsive behavior

- A fixed size in pixels that does not shrink, so it never pushes the text
  next to it.
- Center it on a line with `items_center` on the row.
- It follows the theme's icon ink, so dark mode needs nothing extra.

## Related

- [Skeleton](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/skeleton.rs):
  placeholders in the shape of the content that is loading.
- [Button](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/button/button.rs):
  shows a spinner of its own while loading.
- [Shimmer](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/shimmer.rs):
  loading text with a moving highlight.
- [Progress](https://github.com/isonomic-org/isonomic-ui-kit/tree/main/crates/component/src/progress):
  for work with a known length.
