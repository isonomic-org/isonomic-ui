# Tilt card

`TiltCard` is a surface that leans toward the pointer. A soft glare tracks
the pointer across it, the shadow swings to the opposite side, and when the
pointer leaves, it settles back flat with a slight overshoot.

## When to use

- A featured object that should invite a hover: a plan or membership card,
  a product image, a highlighted item on a landing view
- One hero card on a screen that deserves to feel physical

## When not to use

- Rows or grids of many cards: when everything moves, nothing stands out
- Cards that hold forms, buttons or long text: a shifting surface makes them
  harder to read and to hit

## Installation

Add both crates to your application. The card lives in
`isonomic-ui-extra`, on top of the kit in `isonomic-ui`.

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

## Usage

Give the card an id, so its lean stays steady from frame to frame, a width,
and any children. It draws its own background, border and shadow.

```rust
use isonomic_ui::component::{ActiveTheme as _, v_flex};
use isonomic_ui::*;
use isonomic_ui_extra::tilt_card::TiltCard;

fn render_offer(cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    TiltCard::new("annual-offer").w(px(280.)).child(
        v_flex()
            .p_6()
            .gap_1()
            .child(div().text_color(theme.muted_foreground).child("Annual"))
            .child(div().text_size(px(28.)).child("$96 a year"))
            .child("Two months free compared with paying monthly."),
    )
}
```

A gentler card, with a smaller lean, no glare and tighter corners:

```rust
use isonomic_ui::*;
use isonomic_ui_extra::tilt_card::TiltCard;

fn subtle_card() -> impl IntoElement {
    TiltCard::new("gift-card")
        .max_tilt(4.)
        .glare(false)
        .radius(px(8.))
        .w(px(220.))
        .child(div().p_4().child("Gift card, any amount"))
}
```

## API Reference

### TiltCard

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `new` | `impl Into<ElementId>` | none | Creates the card; the id keys its pointer and spring state. |
| `child` / `children` | `impl IntoElement` | none | The content, which shifts a little toward the pointer. |
| `max_tilt` | `f32` | `10.0` | The largest lean in degrees, clamped to 0 to 45; sets how far the shadow swings and the content moves. |
| `glare` | `bool` | `true` | Whether a soft highlight follows the pointer. |
| `radius` | `impl Into<Pixels>` | `16px` | Corner radius, shared by the surface, the glare and the shadow. |
| `Styled` methods | `w`, `p_4`, ... | none | Size and spacing of the card. |

Two helpers are public for tests and custom effects: `lean(bounds,
pointer)` maps a pointer position to a lean from -1 to 1 on each axis, and
`glare_angle(x, y)` gives the gradient direction for that lean.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::tilt_card::{glare_angle, lean};

fn glare_at(bounds: Bounds<Pixels>, pointer: (f32, f32)) -> f32 {
    let (x, y) = lean(bounds, pointer);
    glare_angle(x, y)
}
```

## Accessibility

- The effect is visual only: the card adds no role, no tab stop and nothing
  a screen reader announces
- Controls placed inside keep their own focus rings and roles

## Motion

- The lean follows the pointer through a spring, so fast moves stay smooth,
  and the return to rest overshoots softly
- Lifting the card on hover deepens and widens its shadow over 200 ms
- GPUI draws no 3D transforms, so the lean is told with light and shadow:
  the glare on the near edge, the shadow falling away, the content nudged
- With reduced motion turned on, the card stays flat and shows no glare

## Responsive behavior

- The card takes the size you give it, or the size of its content
- Colors come from the active theme; the glare and shadow are tuned for
  light and dark themes
