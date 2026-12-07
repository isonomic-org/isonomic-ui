# Crossfade

Replaces one piece of content with another in the same spot: the outgoing
copy dims as the incoming one appears, and the box around them glides to
the size of the new content instead of jumping.

## When to use

- Labels and status lines that change where they stand, such as a button
  that reads Save, then Saving, then Saved.
- Tips, panels or steps whose contents differ in length, where the layout
  should ease to the new size rather than snap.

## When not to use

- Moving between whole screens or large views: switch the view itself.
- Values that change many times a second, such as a live counter or a
  ticking price: use a rolling number.

## Installation

Crossfade lives in the `isonomic-ui-extra` crate, next to the kit itself.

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

Give the crossfade an id, the key of what should show now, and a builder
that draws the content for a key. When the key changes the swap starts.
The builder is called for the leaving key too, so the old copy can still
be drawn while it fades.

```rust
use isonomic_ui::component::button::{Button, ButtonVariants as _};
use isonomic_ui::*;
use isonomic_ui_extra::crossfade::{Crossfade, Morph};

struct UploadButton {
    stage: usize,
}

impl Render for UploadButton {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let word = ["Upload", "Uploading\u{2026}", "Uploaded"][self.stage];
        let button = cx.entity();
        Button::new("upload")
            .primary()
            .child(
                Crossfade::new("upload-word", word, |key, _, _| {
                    div().child(key.clone()).into_any_element()
                })
                .morph(Morph::Both),
            )
            .on_click(move |_, _, cx| {
                button.update(cx, |this, cx| {
                    this.stage = (this.stage + 1) % 3;
                    cx.notify();
                })
            })
    }
}
```

Content of different heights works the same way. With the default
`Morph::Height` the box keeps its width and only its height glides:

```rust
use isonomic_ui::*;
use isonomic_ui_extra::crossfade::Crossfade;

const HINTS: [&str; 2] = [
    "Pin a chat to keep it at the top.",
    "Archived chats stay searchable. Open the archive from the history menu to bring one back \
     into the list.",
];

fn hint_card(which: usize) -> impl IntoElement {
    div().w(px(300.)).p_3().child(Crossfade::new(
        "hint",
        HINTS[which % HINTS.len()],
        |key, _, _| div().child(key.clone()).into_any_element(),
    ))
}
```

## API Reference

### Crossfade

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `new` | `(impl Into<ElementId>, impl Into<SharedString>, Fn(&SharedString, &mut Window, &mut App) -> AnyElement)` | none | The id, the current key and the builder that draws a key's content. Changing the key starts the swap. |
| `duration` | `Duration` | 420 ms | Length of the fade and of the size glide. |
| `morph` | `Morph` | `Morph::Height` | The sides of the box that follow the size of the new content. |
| `Styled` methods | `StyleRefinement` | none | Applied to the box, such as a width or padding. |

### Morph

| Variant | Description |
| --- | --- |
| `Height` | The height glides; the box keeps its width. |
| `Both` | Height and width glide; the box is as wide as its content. Use it inside buttons and other content that sizes to fit. |
| `None` | The box takes the new size at once; only the content fades. |

Two helpers are public for tests of your own: `progress(elapsed, duration)`
gives the eased progress of a swap, and `fades(progress)` the opacities of
the leaving and arriving copies.

Source: [`crossfade.rs`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/crossfade.rs)

## Accessibility

- When the swap is over, only the current content is drawn.
- The crossfade does not announce anything. When a change should be heard,
  such as a status button that finishes saving, announce it from the
  surrounding element.

## Motion

- The old copy fades out over the first part of the swap and the new one
  fades in over the rest, overlapping in the middle, while the box eases
  to the new height (and width with `Morph::Both`).
- Fast changes stay tidy: at most two copies are on screen, the most
  recent outgoing one and the current one, however quickly the key changes.
- With reduced motion switched on in the system settings, the content
  swaps at once.

## Responsive behavior

- Colours come from whatever you draw, so light and dark follow the theme.
- Outside a swap, content is laid out at its natural size and the box
  clips nothing, so shadows and focus rings stay visible.

## Related

- [Text reveal](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/text_reveal.rs): text that shows up a word or a letter at a time, every piece lifting slightly as it fades in.
- [Gradient text](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/gradient_text.rs): letters filled with a slowly flowing gradient that sweeps in the first time the text is shown.

## Guides

- Streamed answers without the layout jumping: keep the answer in a
  container that holds its place, show a clear thinking state while the
  first words are on their way, and swap status lines such as "Searching"
  and "Writing" with a crossfade so the row never changes height abruptly.
  See [streamed answer](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/streamed_answer.rs).
