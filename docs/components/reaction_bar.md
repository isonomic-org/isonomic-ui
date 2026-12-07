# Reaction bar

A row of small toggles that each carry a public count, such as likes, saves
or votes. Pressing one marks it as yours with a light tint, makes its icon
pop and rolls the digits that changed in from below.

## When to use

- Reactions under a post, a comment or a status update in a feed
- Any on and off choice whose total is visible to everyone, such as saving
  or upvoting

## When not to use

- An action that should be confirmed first: a toggle flips straight away

## Installation

Add the kit and its extra components to your application. The reaction bar
lives in the `isonomic-ui-extra` crate.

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

Add one `Reaction` per toggle, seeded with the count and pressed state you
loaded. `on_react` receives the reaction's key and its new state, ready to
send to your server.

```rust
use isonomic_ui::component::IconName;
use isonomic_ui::*;
use isonomic_ui_extra::reaction_bar::{Reaction, ReactionBar};

struct Update {
    hearts: u64,
    hearted: bool,
    bookmarks: u64,
}

fn update_reactions(update: &Update) -> impl IntoElement {
    ReactionBar::new("update-42")
        .reaction(Reaction::like().count(update.hearts).active(update.hearted))
        .reaction(Reaction::save().count(update.bookmarks))
        .reaction(
            Reaction::new("helpful", IconName::ThumbsUp, "Mark helpful")
                .noun("person found this helpful", "people found this helpful"),
        )
        .on_react(|key, state, _window, _cx| {
            println!(
                "{key} is now {} with {} in total",
                state.active, state.count
            );
        })
}
```

## API reference

### ReactionBar

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `ReactionBar::new` | `impl Into<ElementId>` | none | Creates an empty bar; what it shows between frames is kept under this id. |
| `reaction` | `Reaction` | none | Adds the next toggle; toggles show in the order added. |
| `on_react` | `Fn(&SharedString, ReactionState, &mut Window, &mut App)` | none | Called after a toggle with its key and new count and pressed state. |
| `Styled` methods | `StyleRefinement` | none | Margins, gaps and other layout for the row. |

When you later pass a different count or pressed state for a reaction, the
bar follows it, so a count corrected by the server replaces the local one.

## More API reference

### Reaction

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `Reaction::new` | `(key, impl Into<Icon>, label)` | none | A toggle with a key, an icon and its action as a verb, such as "Agree". |
| `Reaction::like` / `Reaction::save` | none | none | Ready made reactions: a heart, and a star that fills when pressed. |
| `count` | `u64` | `0` | The starting count; zero shows no number. |
| `active` | `bool` | `false` | Whether the user has already reacted. |
| `active_icon` | `impl Into<Icon>` | the same icon | The icon to show while pressed, such as a filled version. |
| `noun` | `(one, many)` | none | What is counted, singular and plural, for the spoken label. |

## Keyboard interactions

| Key | Action |
| --- | --- |
| `Tab` | Moves between the toggles |
| `Enter` or `Space` | Flips the focused toggle |

## Accessibility

- Each toggle is a button announced by its action followed by the exact
  count, so a shortened number such as `1.2K` is still read in full
- The rolling digits are drawn for the eye only; the label holds the number

## Motion

- On a press the icon dips, springs past its size and settles, the chip
  takes a light tint, and the digits that changed roll in
- With reduced motion turned on in the app, the state changes without
  any animation

## Responsive behavior

- Colours come from the active theme, so the bar follows light and dark
  themes on its own

## Related

- [`ReactionBar`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/reaction_bar.rs):
  the source of this component
- [`Button`](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/component/src/button/button.rs):
  the kit's button, for actions that do not keep a count
