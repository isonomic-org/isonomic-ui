# Layout direction

Right-to-left layout is one setting for the whole app, not an option on each
component. Components read it for arrow-key movement, which side a submenu
opens on, and logical paddings and borders. Your own layout can follow it
with the logical style helpers.

## Usage

The direction starts from the system's preferred language. To follow your own
language setting instead, set it; every window redraws.

```rust
use isonomic_ui::base::LayoutDirection;
use isonomic_ui::*;

fn follow_locale(cx: &mut App) {
    LayoutDirection::from_locale("ar-EG").set_global(cx);
}
```

Read it back with `LayoutDirection::global(cx)`. In layout code, use the
logical helpers from `LogicalStyledExt`, which mean the left edge in
left-to-right and the right edge in right-to-left:

```rust
use isonomic_ui::base::{LayoutDirection, LogicalStyledExt as _};
use isonomic_ui::component::{IconName, h_flex};
use isonomic_ui::*;

fn next_link(cx: &App) -> impl IntoElement {
    h_flex()
        .flex_row_dir(cx)
        .ps(px(8.), cx)
        .gap_2()
        .child("Next")
        .child(if LayoutDirection::global(cx).is_rtl() {
            IconName::ChevronLeft
        } else {
            IconName::ChevronRight
        })
}
```

The physical helpers (`pl`, `left`, `flex_row`, `justify_start`) keep their
physical meaning.

## Options

| Method | What it does |
|---|---|
| `LayoutDirection::global` | The direction the app is laid out in. |
| `set_global` | Sets the direction for the whole app. |
| `is_rtl` | Whether the direction is right to left. |
| `LayoutDirection::from_locale` | The direction of a locale such as `ar-EG`. |
| `LayoutDirection::system` | The direction of the system's preferred language. |
| `ps`, `pe` | Padding on the start or end edge. |
| `ms`, `me` | Margin on the start or end edge. |
| `inset_s`, `inset_e` | Offset from the start or end edge of the parent. |
| `border_s`, `border_e` | Border width on the start or end edge. |
| `rounded_s`, `rounded_e` | Radius of the two start or end corners. |
| `flex_row_dir` | A row whose first child sits on the start edge. |
| `justify_flex_start`, `justify_flex_end` | Pack a row's children toward its start or end. |
| `text_start`, `text_end` | Align text to the start or end edge. |
