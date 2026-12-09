# Rating

A row of stars that people press to give a score. Stars light up as the
pointer passes over them, a press sets the score, and the component comes in
the kit's sizes, takes any colour and can be shown read-only.

## Import

```rust
use isonomic_ui::component::rating::Rating;
```

## Usage

### Basic rating

Give the rating an id, a starting value and how many stars to draw.
`on_click` hears every new score.

```rust
use isonomic_ui::component::rating::Rating;
use isonomic_ui::*;

fn recipe_score() -> impl IntoElement {
    Rating::new("recipe")
        .value(2)
        .max(5)
        .on_click(|score, _window, _cx| println!("recipe rated {score}"))
}
```

### Keeping the score in your view

The rating remembers the last press under its id, and it resets to `value`
whenever you pass a different one. Store the score in your own view and
write it back from `on_click` so the two never drift apart.

```rust
use isonomic_ui::component::rating::Rating;
use isonomic_ui::*;

struct ReviewForm {
    stars: usize,
}

impl Render for ReviewForm {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Rating::new("review-stars")
            .value(self.stars)
            .on_click(cx.listener(|form, stars: &usize, _window, cx| {
                form.stars = *stars;
                cx.notify();
            }))
    }
}
```

### Sizes

The rating takes the kit's shared sizes through the `Sizable` trait; the
size applies to each star icon.

```rust
use isonomic_ui::component::Sizable as _;
use isonomic_ui::component::rating::Rating;
use isonomic_ui::*;

fn every_size() -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(Rating::new("tiny").xsmall().value(4))
        .child(Rating::new("compact").small().value(4))
        .child(Rating::new("regular").value(4))
        .child(Rating::new("big").large().value(4))
}
```

### Custom colour

Filled and previewed stars use the theme's yellow unless you pick another
colour with `color`.

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::rating::Rating;
use isonomic_ui::*;

fn green_stars(cx: &App) -> impl IntoElement {
    Rating::new("eco-score").value(3).color(cx.theme().green)
}
```

### Disabled

A disabled rating fades back, stops previewing on hover and ignores presses.

```rust
use isonomic_ui::component::rating::Rating;
use isonomic_ui::*;

fn locked() -> impl IntoElement {
    Rating::new("closed-survey").value(1).disabled(true)
}
```

### More or fewer stars

Five stars are drawn unless `max` asks for another number. A value above the
maximum is capped to it.

```rust
use isonomic_ui::component::rating::Rating;
use isonomic_ui::*;

fn out_of_ten() -> impl IntoElement {
    Rating::new("film").max(10).value(8)
}
```

### What a press does

- Pressing a star above the current score sets the score to that star
- Pressing a star that is already lit sets the score to the star before it,
  so pressing the first lit star clears the rating to zero

The callback always receives the score after the press, as `&usize`.

```rust
use isonomic_ui::component::rating::Rating;
use isonomic_ui::*;

fn report_changes() -> impl IntoElement {
    Rating::new("support-reply")
        .value(4)
        .on_click(|after, _window, _cx| match after {
            0 => println!("rating cleared"),
            stars => println!("now {stars} stars"),
        })
}
```

## API Reference

- [`Rating`]

### Methods

- `Rating::new`, given an `impl Into<ElementId>`, starts with no stars lit
- `with_size` takes an `impl Into<Size>` for each star; `Sizable` adds
  `xsmall()`, `small()` and `large()`
- `value` takes a `usize` score, from 0 up to the maximum
- `max` takes a `usize` star count; 5 when not set
- `color` takes an `impl Into<Hsla>` for lit stars; the theme's yellow when
  not set
- `disabled` takes a `bool` and is also available through the
  `Disableable` trait
- `on_click` takes a closure `Fn(&usize, &mut Window, &mut App)` that hears
  the new score after each press

`Rating` also implements `Styled`, so margins and other layout styles work
on the row.

[`Rating`]: https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/rating.rs

## Examples

### Showing a score only

To show a fixed score, such as one a reviewer gave, disable the rating so it
cannot be changed.

```rust
use isonomic_ui::component::rating::Rating;
use isonomic_ui::*;

fn reviewer_score(stars: usize) -> impl IntoElement {
    Rating::new(("reviewer", stars)).value(stars).disabled(true)
}
```

### A rating with a caption

The score lives in the view, so the line under the stars can repeat it.

```rust
use isonomic_ui::component::rating::Rating;
use isonomic_ui::component::v_flex;
use isonomic_ui::*;

struct HotelFeedback {
    stars: usize,
}

impl Render for HotelFeedback {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .gap_2()
            .child("How was your stay?")
            .child(Rating::new("stay").value(self.stars).on_click(cx.listener(
                |view, stars: &usize, _window, cx| {
                    view.stars = *stars;
                    cx.notify();
                },
            )))
            .child(format!("You chose {} of 5", self.stars))
    }
}
```

### Large stars in an accent colour

```rust
use isonomic_ui::component::ActiveTheme as _;
use isonomic_ui::component::Sizable as _;
use isonomic_ui::component::rating::Rating;
use isonomic_ui::*;

fn headline_score(cx: &App) -> impl IntoElement {
    Rating::new("headline")
        .large()
        .value(5)
        .color(cx.theme().magenta)
}
```

## Overview

A star score for runs, answers, templates or replies. People hover to see
what a press would give and press to set it; the same component, disabled,
shows a score that cannot be changed.

## When to use

- Scoring an agent's run, a template or a support reply from one star up to
  any maximum
- Showing a fixed score beside a name or in a list, with the rating disabled

## When not to use

- Thumbs up or down under a chat message, together with copy and retry: use
  the message action bar, which carries feedback buttons of its own
- A scale with named steps, such as Low, Medium and High: use a segmented
  switcher or a radio group
- Turning something on or off: use a switch or a checkbox

## Usage with your data

Save each score with the record it belongs to. Here every run in a list
gets its own rating, keyed by the run's index so the ids stay apart.

```rust
use isonomic_ui::component::rating::Rating;
use isonomic_ui::component::{h_flex, v_flex};
use isonomic_ui::*;

struct Run {
    name: SharedString,
    stars: usize,
}

struct RunReview {
    runs: Vec<Run>,
}

impl Render for RunReview {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rows = self.runs.iter().enumerate().map(|(ix, run)| {
            h_flex().gap_3().child(run.name.clone()).child(
                Rating::new(("run-rating", ix))
                    .value(run.stars)
                    .on_click(cx.listener(move |view, stars: &usize, _window, cx| {
                        view.runs[ix].stars = *stars;
                        cx.notify();
                    })),
            )
        });
        v_flex().gap_2().children(rows)
    }
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `Rating::new` | `impl Into<ElementId>` | none | The id under which the rating keeps its last pressed score. |
| `value` | `usize` | `0` | The score shown; passing a new one replaces what was pressed. |
| `max` | `usize` | `5` | How many stars are drawn. |
| `color` | `impl Into<Hsla>` | theme yellow | Colour of lit and previewed stars. |
| `with_size` | `impl Into<Size>` | `Size::Medium` | The size of each star; `xsmall`, `small`, `large` through `Sizable`. |
| `disabled` | `bool` | `false` | Fades the stars, turns hover preview off, ignores presses and keys, leaves the Tab order and reports the rating disabled to assistive technology. |
| `accessibility_label` | `impl Into<SharedString>` | the form field's label, else "Rating" | The name of the rating. |
| `on_click` | `Fn(&usize, &mut Window, &mut App)` | none | Called with the new score whenever it changes: from a press, a key or assistive technology; `0` when it was cleared. |

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Tab` | Focuses the rating; a disabled one is skipped |
| `→` or `↑` | Raises the score by one star; `←` in a right-to-left layout |
| `←` or `↓` | Lowers the score by one star; `→` in a right-to-left layout |
| `Page Up` / `Page Down` | Raises or lowers the score by a fifth of the stars, rounded up and at least one |
| `Home` / `End` | Sets the score to none or to every star |

A press on an unlit star sets the score to it; a press on a lit star sets
the score to the star before it, so pressing the first lit star clears it.

## Accessibility

- Empty stars use the theme's icon ink and lit ones the rating colour, and
  they also differ in shape (outlined or filled), so the score does not rest
  on colour alone
- The rating is one adjustable control named "Rating", or by
  `accessibility_label` or the form field around it. It reads its score as
  "3 of 5", and reports when it is disabled
- When the score matters to a screen reader, repeat it in text beside the
  stars, as the caption example does

## Motion

- Stars light up as the pointer moves over them, previewing the score a
  press would give, and go back when it leaves
- Nothing else moves, so the component is the same with reduced motion

## Responsive behavior

- The stars sit in a single row that does not wrap; with a large `max`,
  give the row room or choose a smaller size
- In right-to-left layouts the row is mirrored, so the first star sits at
  the start side
- Colours follow the active theme, light or dark

## Related

- Message action bar: copy, retry and thumbs feedback under a chat message
- Segmented switcher: two to six named options with a sliding marker
- Toggle button set: buttons in a row that stay pressed, one or several
